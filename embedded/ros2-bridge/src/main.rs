//! Runnable in-memory demo of the host bridge + fake firmware + simulated robot.
//!
//! Run with `cargo run`. No ROS 2 installation or hardware is required; the same
//! bridge logic is what a `roslibrust`/`rclrs`/Zenoh node would call from its
//! `/cmd_vel` subscriber and telemetry timer callbacks.

use embedded_sim::robot::RobotConfig;
use robot_firmware::app::Limits;
use ros2_bridge::bridge::{BridgeConfig, HostBridge, HostWatchdogAction};
use ros2_bridge::fake::FakeFirmware;

fn main() {
    let bridge_cfg = BridgeConfig::default();
    let robot_cfg = RobotConfig {
        dt: 0.01,
        ..RobotConfig::default()
    };
    let mut host = HostBridge::new(bridge_cfg);
    let mut fw = FakeFirmware::new(robot_cfg, Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now_ms = 0u32;

    // 1. Arm the MCU.
    let n = host.arm(&mut frame).expect("encode arm");
    fw.step(&frame[..n], now_ms, &mut telemetry);
    host.ingest(&telemetry, now_ms);
    println!("armed: mode={:?}", fw.mode());

    // 2. Drive forward at 0.5 m/s for 2 seconds.
    telemetry.clear();
    for _ in 0..200 {
        now_ms += 10;
        telemetry.clear();
        let n = host.cmd_vel(0.5, 0.0, &mut frame).expect("encode setpoint");
        fw.step(&frame[..n], now_ms, &mut telemetry);
        host.ingest(&telemetry, now_ms);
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
        telemetry.clear();
        fw.step(&[], now_ms, &mut telemetry);
        host.ingest(&telemetry, now_ms);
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
}
