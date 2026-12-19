//! Simple UDP transport for replacing the in-memory byte loop with real sockets.
//!
//! Each datagram carries one or more protocol frames (bytes). The same
//! [`UdpLink`] + [`HostBridge`](crate::bridge::HostBridge) pattern maps directly
//! to serial (`serialport`/`tokio-serial`), CAN (`socketcan`), or Zenoh links:
//! just send/receive byte buffers.

use std::io;
use std::net::{SocketAddr, UdpSocket};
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
}
