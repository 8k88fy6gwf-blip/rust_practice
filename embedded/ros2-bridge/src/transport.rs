//! Simple UDP transport for replacing the in-memory byte loop with real sockets.
//!
//! Each datagram carries one or more protocol frames (bytes). The same
//! [`UdpLink`] + [`HostBridge`](crate::bridge::HostBridge) pattern maps directly
//! to serial (`serialport`/`tokio-serial`), CAN (`socketcan`), or Zenoh links:
//! just send/receive byte buffers.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

/// UDP endpoint that sends datagrams to a fixed peer and receives from any sender.
#[derive(Debug)]
pub struct UdpLink {
    socket: UdpSocket,
    peer: SocketAddr,
}

impl UdpLink {
    /// Bind to `local` (e.g., `"127.0.0.1:0"`) and send to `peer` (`"127.0.0.1:9000"`).
    pub fn bind(local: &str, peer: &str) -> io::Result<Self> {
        let socket = UdpSocket::bind(local)?;
        let peer: SocketAddr = peer
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("bad peer: {e}")))?;
        Ok(Self { socket, peer })
    }

    pub fn from_socket(socket: UdpSocket, peer: SocketAddr) -> Self {
        Self { socket, peer }
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    pub fn socket(&self) -> &UdpSocket {
        &self.socket
    }

    /// Send one datagram containing protocol bytes.
    pub fn send(&self, bytes: &[u8]) -> io::Result<usize> {
        self.socket.send_to(bytes, self.peer)
    }

    /// Blocking receive (returns the datagram bytes).
    pub fn recv_blocking(&self) -> io::Result<Vec<u8>> {
        let mut buf = [0u8; 4096];
        let (n, _from) = self.socket.recv_from(&mut buf)?;
        Ok(buf[..n].to_vec())
    }

    /// Receive with a timeout; returns `Ok(None)` on timeout/would-block.
    pub fn recv_timeout(&self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        self.socket.set_read_timeout(Some(timeout))?;
        let mut buf = [0u8; 4096];
        match self.socket.recv_from(&mut buf) {
            Ok((n, _from)) => Ok(Some(buf[..n].to_vec())),
            Err(e)
                if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
}

/// Length-prefixed TCP transport (`u16` big-endian length + payload) for the
/// same protocol frames. Unlike UDP, TCP gives reliable ordered delivery and
/// connection-loss detection (EOF/error), making it a good fit for Wi-Fi/robot
/// links; still keep the firmware lease/watchdog for host/link failures.
#[derive(Debug)]
pub struct TcpLink {
    stream: TcpStream,
}

impl TcpLink {
    pub fn connect(addr: &str) -> io::Result<Self> {
        let stream = TcpStream::connect(addr)?;
        Self::from_stream(stream)
    }

    pub fn from_stream(stream: TcpStream) -> io::Result<Self> {
        stream.set_nodelay(true)?;
        Ok(Self { stream })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.stream.local_addr()
    }

    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.stream.peer_addr()
    }

    /// Send one length-prefixed datagram; rejects payloads > 4096 bytes.
    pub fn send_datagram(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "frame batch exceeds 4096 bytes",
            ));
        }
        let len = bytes.len() as u16;
        self.stream.write_all(&len.to_be_bytes())?;
        self.stream.write_all(bytes)?;
        self.stream.flush()?;
        Ok(bytes.len())
    }

    /// Blocking receive of one length-prefixed datagram; EOF is an error.
    pub fn recv_blocking(&mut self) -> io::Result<Vec<u8>> {
        let mut len_buf = [0u8; 2];
        self.stream.read_exact(&mut len_buf)?;
        let len = usize::from(u16::from_be_bytes(len_buf));
        if len > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "oversized frame batch",
            ));
        }
        let mut buf = vec![0u8; len];
        self.stream.read_exact(&mut buf)?;
        Ok(buf)
    }

    /// Receive with a timeout; `Ok(None)` on timeout (no data), error on EOF.
    pub fn recv_timeout(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        self.stream.set_read_timeout(Some(timeout))?;
        let mut first = [0u8; 1];
        match self.stream.read(&mut first) {
            Ok(0) => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "tcp peer closed connection",
            )),
            Ok(_) => {
                let mut len_buf = [0u8; 2];
                len_buf[0] = first[0];
                self.stream.read_exact(&mut len_buf[1..])?;
                let len = usize::from(u16::from_be_bytes(len_buf));
                if len > 4096 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "oversized frame batch",
                    ));
                }
                let mut buf = vec![0u8; len];
                self.stream.read_exact(&mut buf)?;
                Ok(Some(buf))
            }
            Err(e)
                if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
}

#[cfg(feature = "serial")]
fn write_length_prefixed<W: Write>(w: &mut W, bytes: &[u8]) -> io::Result<usize> {
    if bytes.len() > 4096 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "frame batch exceeds 4096 bytes",
        ));
    }
    let len = bytes.len() as u16;
    w.write_all(&len.to_be_bytes())?;
    w.write_all(bytes)?;
    w.flush()?;
    Ok(bytes.len())
}

#[cfg(feature = "serial")]
fn read_length_prefixed<R: Read>(r: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut first = [0u8; 1];
    match r.read(&mut first) {
        Ok(0) => Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "peer closed connection",
        )),
        Ok(_) => {
            let mut len_buf = [0u8; 2];
            len_buf[0] = first[0];
            r.read_exact(&mut len_buf[1..])?;
            let len = usize::from(u16::from_be_bytes(len_buf));
            if len > 4096 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "oversized frame batch",
                ));
            }
            let mut buf = vec![0u8; len];
            r.read_exact(&mut buf)?;
            Ok(Some(buf))
        }
        Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// Optional serial (UART/USB-CDC/RS-485 adapter) transport with the same
/// length-prefixed framing as [`TcpLink`]. Enable with `--features serial`.
#[cfg(feature = "serial")]
#[derive(Debug)]
pub struct SerialLink {
    port: Box<dyn serialport::SerialPort>,
}

#[cfg(feature = "serial")]
impl SerialLink {
    /// Open a serial port (e.g., `/dev/ttyUSB0`, `COM3`) at `baud`.
    pub fn open(port_name: &str, baud: u32) -> io::Result<Self> {
        let port = serialport::new(port_name, baud)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(Self { port })
    }

    pub fn send_datagram(&mut self, bytes: &[u8]) -> io::Result<usize> {
        write_length_prefixed(&mut self.port, bytes)
    }

    pub fn recv_timeout(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        self.port
            .set_timeout(timeout)
            .map_err(|e| io::Error::other(e.to_string()))?;
        read_length_prefixed(&mut self.port)
    }

    pub fn recv_blocking(&mut self) -> io::Result<Vec<u8>> {
        self.port
            .set_timeout(Duration::from_secs(60))
            .map_err(|e| io::Error::other(e.to_string()))?;
        loop {
            match read_length_prefixed(&mut self.port)? {
                Some(frame) => return Ok(frame),
                None => continue,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_and_receives_datagrams_and_times_out() {
        let a = UdpSocket::bind("127.0.0.1:0").unwrap();
        let b = UdpSocket::bind("127.0.0.1:0").unwrap();
        let a_addr = a.local_addr().unwrap();
        let b_addr = b.local_addr().unwrap();
        let link_a = UdpLink::from_socket(a, b_addr);
        let link_b = UdpLink::from_socket(b, a_addr);
        assert_eq!(link_a.peer(), b_addr);

        assert_eq!(
            link_a.recv_timeout(Duration::from_millis(10)).unwrap(),
            None
        );
        assert_eq!(link_a.send(b"hello").unwrap(), 5);
        assert_eq!(link_b.recv_blocking().unwrap(), b"hello");
        link_b.send(&[1, 2, 3, 4]).unwrap();
        // No traffic is sent to link_b, so its timeout returns None.
        let got = link_b.recv_timeout(Duration::from_millis(50)).unwrap();
        assert_eq!(got, None);
        let got_a = link_a
            .recv_timeout(Duration::from_millis(200))
            .unwrap()
            .expect("datagram");
        assert_eq!(got_a, vec![1, 2, 3, 4]);
    }

    #[test]
    fn bind_errors_on_invalid_peer_or_local() {
        assert!(UdpLink::bind("127.0.0.1:0", "not-an-address").is_err());
        assert!(UdpLink::bind("256.256.256.256:99999", "127.0.0.1:9").is_err());
    }

    #[test]
    fn tcp_frames_multiple_datagrams_and_times_out() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut link = TcpLink::from_stream(stream).unwrap();
            assert_eq!(link.recv_blocking().unwrap(), b"hello".to_vec());
            assert_eq!(link.recv_blocking().unwrap(), vec![1, 2, 3, 4]);
            link.send_datagram(b"world").unwrap();
            // Wait for EOF when client disconnects.
            assert!(link.recv_timeout(Duration::from_millis(500)).is_err());
        });
        let mut client = TcpLink::connect(&addr.to_string()).unwrap();
        assert!(client.local_addr().is_ok());
        assert!(client.peer_addr().is_ok());
        assert_eq!(
            client.recv_timeout(Duration::from_millis(10)).unwrap(),
            None
        );
        assert_eq!(client.send_datagram(b"hello").unwrap(), 5);
        assert_eq!(client.send_datagram(&[1, 2, 3, 4]).unwrap(), 4);
        assert_eq!(client.recv_blocking().unwrap(), b"world".to_vec());
        drop(client);
        server.join().unwrap();
        assert!(TcpLink::connect("127.0.0.1:1").is_err());
    }

    #[cfg(feature = "serial")]
    #[test]
    fn serial_open_missing_port_errors() {
        assert!(SerialLink::open("/dev/does-not-exist-quiz-cli", 115_200).is_err());
    }
}
