//! Runnable in-memory or UDP demo of the host bridge + fake firmware + sim robot.
//!
//! Run with `cargo run` (in-memory) or `cargo run -- --udp` (localhost UDP).
//! No ROS 2 installation or hardware is required; the same bridge logic is what
//! a `roslibrust`/`rclrs`/Zenoh node would call from `/cmd_vel` and telemetry.

use embedded_sim::robot::RobotConfig;
use robot_firmware::app::Limits;
use ros2_bridge::bridge::{BridgeConfig, HostBridge, HostWatchdogAction};
use ros2_bridge::fake::FakeFirmware;
use ros2_bridge::transport::UdpLink;
use std::io;
use std::net::UdpSocket;
use std::time::Duration;

fn robot_config() -> RobotConfig {
    RobotConfig {
        dt: 0.01,
        ..RobotConfig::default()
    }
}

fn run_demo(link: Option<(&UdpLink, &UdpLink)>) -> io::Result<()> {
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now_ms = 0u32;

    let mut exchange = |host_bytes: &[u8],
                        fw: &mut FakeFirmware,
                        host: &mut HostBridge,
                        now: u32|
     -> io::Result<()> {
        if let Some((host_link, fw_link)) = link {
            if !host_bytes.is_empty() {
                host_link.send(host_bytes)?;
            }
            let received = fw_link.recv_timeout(Duration::from_millis(200))?;
            if let Some(cmd) = received {
                telemetry.clear();
                fw.step(&cmd, now, &mut telemetry);
                fw_link.send(&telemetry)?;
                if let Some(tel) = host_link.recv_timeout(Duration::from_millis(200))? {
                    host.ingest(&tel, now);
                }
            } else {
                // No command datagram this tick: still tick firmware/telemetry.
                telemetry.clear();
                fw.step(&[], now, &mut telemetry);
                fw_link.send(&telemetry)?;
                if let Some(tel) = host_link.recv_timeout(Duration::from_millis(200))? {
                    host.ingest(&tel, now);
                }
            }
        } else {
            telemetry.clear();
            fw.step(host_bytes, now, &mut telemetry);
            host.ingest(&telemetry, now);
        }
        Ok(())
    };

    // 1. Arm the MCU.
    let n = host.arm(&mut frame).expect("encode arm");
    exchange(&frame[..n], &mut fw, &mut host, now_ms)?;
    println!("armed: mode={:?}", fw.mode());

    // 2. Drive forward at 0.5 m/s for 2 seconds.
    for _ in 0..200 {
        now_ms += 10;
        let n = host.cmd_vel(0.5, 0.0, &mut frame).expect("encode setpoint");
        exchange(&frame[..n], &mut fw, &mut host, now_ms)?;
    }
    if let Some(o) = host.telemetry().odometry {
        println!(
            "after 2s drive: x={:.2}m y={:.2}m theta={:.2}rad v={:.2}m/s (fw mode={:?})",
            o.x_m,
            o.y_m,
            o.theta_rad,
            o.v_m_s,
            fw.mode()
        );
    }
    println!("host watchdog: {:?}", host.host_watchdog(now_ms));

    // 3. Stop sending commands: firmware lease expires and latches a fault.
    let mut fault_seen = false;
    for _ in 0..40 {
        now_ms += 10;
        exchange(&[], &mut fw, &mut host, now_ms)?;
        if host.telemetry().last_fault_code == Some(1) {
            fault_seen = true;
        }
    }
    let (v, _) = fw.body_twist();
    println!(
        "after command lease timeout: mode={:?} fault={:?} v={:.2}m/s fault_frame_seen={}",
        fw.mode(),
        fw.fault(),
        v,
        fault_seen
    );
    println!(
        "host link alive: {} (watchdog action: {:?})",
        host.link_alive(now_ms),
        host.host_watchdog(now_ms)
    );
    if host.host_watchdog(now_ms) == HostWatchdogAction::StopAndAlert {
        println!("WATCHDOG: publish zero /cmd_vel and alert operator");
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let udp = std::env::args().any(|a| a == "--udp");
    if udp {
        let host_sock = UdpSocket::bind("127.0.0.1:0")?;
        let fw_sock = UdpSocket::bind("127.0.0.1:0")?;
        let host_addr = host_sock.local_addr()?;
        let fw_addr = fw_sock.local_addr()?;
        let host_link = UdpLink::from_socket(host_sock, fw_addr);
        let fw_link = UdpLink::from_socket(fw_sock, host_addr);
        println!("UDP demo: host={host_addr} firmware={fw_addr}");
        run_demo(Some((&host_link, &fw_link)))
    } else {
        println!("In-memory demo (pass --udp for localhost UDP transport)");
        run_demo(None)
    }
}
