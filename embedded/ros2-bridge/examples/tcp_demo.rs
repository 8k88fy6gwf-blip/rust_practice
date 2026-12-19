//! Runnable localhost TCP demo: host bridge ↔ length-prefixed TCP ↔ fake firmware.
//! Run with `cargo run --example tcp_demo`.

use embedded_sim::robot::RobotConfig;
use robot_firmware::app::Limits;
use ros2_bridge::bridge::{BridgeConfig, HostBridge};
use ros2_bridge::fake::FakeFirmware;
use ros2_bridge::transport::TcpLink;
use std::net::TcpListener;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let firmware = std::thread::spawn(move || -> std::io::Result<()> {
        let (stream, _) = listener.accept()?;
        let mut link = TcpLink::from_stream(stream)?;
        let mut fw = FakeFirmware::new(
            RobotConfig {
                dt: 0.01,
                ..RobotConfig::default()
            },
            Limits::default(),
        );
        let mut telemetry = Vec::new();
        let mut now = 0u32;
        loop {
            match link.recv_timeout(Duration::from_millis(500)) {
                Ok(Some(cmd)) => {
                    telemetry.clear();
                    fw.step(&cmd, now, &mut telemetry);
                    link.send_datagram(&telemetry)?;
                }
                Ok(None) => continue,
                Err(_) => break, // host disconnected
            }
            now = now.wrapping_add(10);
        }
        Ok(())
    });

    let mut host_link = TcpLink::connect(&addr.to_string())?;
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut frame = [0u8; 48];

    let n = host.arm(&mut frame).unwrap();
    host_link.send_datagram(&frame[..n])?;
    let tel = host_link.recv_timeout(Duration::from_millis(500))?.unwrap();
    host.ingest(&tel, 0);

    for i in 0..200u32 {
        let n = host.cmd_vel(0.5, 0.0, &mut frame).unwrap();
        host_link.send_datagram(&frame[..n])?;
        let tel = host_link.recv_timeout(Duration::from_millis(500))?.unwrap();
        host.ingest(&tel, 10 * (i + 1));
    }
    if let Some(o) = host.telemetry().odometry {
        println!(
            "TCP demo: x={:.2}m v={:.2}m/s frames_rx={} errors={}",
            o.x_m,
            o.v_m_s,
            host.telemetry().frames_rx,
            host.telemetry().errors
        );
    }
    drop(host_link);
    firmware.join().unwrap()?;
    Ok(())
}
