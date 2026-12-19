//! End-to-end fake-hardware integration tests: HostBridge ↔ byte frames ↔
//! FakeFirmware (real firmware protocol + safety app) ↔ embedded_sim robot.

use embedded_sim::robot::RobotConfig;
use robot_firmware::app::{FaultReason, Limits, Mode};
use robot_firmware::protocol::{decode_frame_bytes, encode_message, Message};
use ros2_bridge::bridge::{BridgeConfig, HostBridge, HostWatchdogAction};
use ros2_bridge::fake::FakeFirmware;

fn robot_config() -> RobotConfig {
    RobotConfig {
        dt: 0.01,
        ..RobotConfig::default()
    }
}

#[test]
fn arm_drive_and_receive_telemetry_over_frames() {
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now = 0u32;

    let n = host.arm(&mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    let res = host.ingest(&telemetry, now);
    assert!(res.iter().all(|r| r.is_ok()));
    assert_eq!(fw.mode(), Mode::Armed);
    assert_eq!(host.telemetry().errors, 0);

    for _ in 0..200 {
        now += 10;
        telemetry.clear();
        let n = host.cmd_vel(0.5, 0.0, &mut frame).unwrap();
        fw.step(&frame[..n], now, &mut telemetry);
        let res = host.ingest(&telemetry, now);
        assert!(
            res.iter().all(|r| r.is_ok()),
            "telemetry decode error: {res:?}"
        );
    }
    assert_eq!(host.telemetry().errors, 0);
    assert!(host.telemetry().frames_rx > 100);
    assert!(host.link_alive(now));
    assert_eq!(host.host_watchdog(now), HostWatchdogAction::Ok);

    let o = host.telemetry().odometry.expect("odometry received");
    assert!(o.x_m > 0.5, "x={}", o.x_m);
    assert!(o.y_m.abs() < 0.05, "y={}", o.y_m);
    assert!((o.v_m_s - 0.5).abs() < 0.08, "v={}", o.v_m_s);
    assert!(o.omega_rad_s.abs() < 0.05);
    assert!((fw.pose().x - o.x_m).abs() < 0.01);
}

#[test]
fn command_lease_timeout_stops_robot_and_reports_fault() {
    let mut host = HostBridge::new(BridgeConfig {
        lease_ms: 100,
        ..BridgeConfig::default()
    });
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now = 0u32;

    let n = host.arm(&mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    host.ingest(&telemetry, now);

    // Drive for 500 ms, refreshing the command every 10 ms.
    for _ in 0..50 {
        now += 10;
        telemetry.clear();
        let n = host.cmd_vel(0.5, 0.0, &mut frame).unwrap();
        fw.step(&frame[..n], now, &mut telemetry);
        host.ingest(&telemetry, now);
        assert_eq!(fw.mode(), Mode::Armed);
    }
    let moving_v = fw.body_twist().0;
    assert!(moving_v > 0.3, "v={moving_v}");

    // Stop sending commands: after the 100 ms lease expires the firmware faults.
    let mut saw_fault = false;
    for _ in 0..40 {
        now += 10;
        telemetry.clear();
        fw.step(&[], now, &mut telemetry);
        host.ingest(&telemetry, now);
        if host.telemetry().last_fault_code == Some(1) {
            saw_fault = true;
        }
    }
    assert_eq!(fw.mode(), Mode::Fault);
    assert_eq!(fw.fault(), Some(FaultReason::CommandTimeout));
    assert!(saw_fault);
    assert_eq!(host.telemetry().last_fault_code, Some(1));
    // Robot command was zeroed and motor plant decayed to near rest.
    let stopped_v = fw.body_twist().0.abs();
    assert!(stopped_v < 0.08, "stopped_v={stopped_v}");
    // Host still gets telemetry/heartbeats from MCU, so the host link is alive.
    assert!(host.link_alive(now));
}

#[test]
fn extreme_cmd_vel_is_clamped_encoded_and_robot_stays_bounded() {
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut frame = [0u8; 48];
    let n = host.cmd_vel(100.0, -100.0, &mut frame).unwrap();
    let msg = decode_frame_bytes(&frame[..n - 1]).unwrap();
    assert_eq!(
        msg,
        Message::Setpoint {
            seq: 0,
            linear_mm_s: 800,
            angular_mrad_s: -2000,
            lease_ms: 200,
        }
    );

    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut telemetry = Vec::new();
    let n = encode_message(&Message::Arm { seq: 0 }, &mut frame).unwrap();
    fw.step(&frame[..n], 0, &mut telemetry);
    let mut now = 0u32;
    for _ in 0..200 {
        now += 10;
        telemetry.clear();
        let n = host.cmd_vel(100.0, -100.0, &mut frame).unwrap();
        fw.step(&frame[..n], now, &mut telemetry);
        host.ingest(&telemetry, now);
        let (v, omega) = fw.body_twist();
        assert!(v <= 0.8 + 0.05, "v={v}");
        assert!(omega >= -2.0 - 0.1, "omega={omega}");
        assert!(fw.pose().x.is_finite() && fw.pose().y.is_finite());
    }
    // NaN / inf commands from a buggy ROS node are encoded as zero, not garbage.
    let n = host
        .cmd_vel(f32::NAN, f32::NEG_INFINITY, &mut frame)
        .unwrap();
    match decode_frame_bytes(&frame[..n - 1]).unwrap() {
        Message::Setpoint {
            linear_mm_s,
            angular_mrad_s,
            ..
        } => {
            assert_eq!(linear_mm_s, 0);
            assert_eq!(angular_mrad_s, 0);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn corrupted_frames_are_rejected_and_links_recover() {
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now = 0u32;

    // Garbage bytes into firmware parser and host parser.
    let garbage = [0xAAu8; 64];
    fw.step(&garbage, now, &mut telemetry);
    fw.step(&[0], now, &mut telemetry);
    assert!(!fw.protocol_errors.is_empty());
    let mut garbage_with_delim = garbage.to_vec();
    garbage_with_delim.push(0);
    let res = host.ingest(&garbage_with_delim, now);
    assert!(res.iter().all(|r| r.is_err()));
    assert!(host.telemetry().errors > 0);
    assert!(!host.link_alive(now));

    // Valid arm frame after garbage still works.
    telemetry.clear();
    let n = encode_message(&Message::Arm { seq: 1 }, &mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    host.ingest(&telemetry, now);
    assert_eq!(fw.mode(), Mode::Armed);
    assert!(host.link_alive(now));
    assert!(host.telemetry().odometry.is_some());

    // Corrupt one telemetry frame in stream, followed by a good one.
    let mut bad_stream = Vec::new();
    let n = encode_message(
        &Message::Heartbeat {
            seq: 9,
            uptime_ms: 5,
        },
        &mut frame,
    )
    .unwrap();
    let mut corrupted = frame;
    corrupted[0] ^= 0x55;
    bad_stream.extend_from_slice(&corrupted[..n]);
    telemetry.clear();
    now += 10;
    fw.step(&[], now, &mut telemetry);
    bad_stream.extend_from_slice(&telemetry);
    let before_errors = host.telemetry().errors;
    let results = host.ingest(&bad_stream, now);
    assert!(results[0].is_err());
    assert!(results.iter().skip(1).any(|r| r.is_ok()));
    assert!(host.telemetry().errors > before_errors);
    assert!(host.link_alive(now));
}

#[test]
fn host_watchdog_detects_firmware_link_loss() {
    let mut host = HostBridge::new(BridgeConfig {
        link_timeout_ms: 200,
        ..BridgeConfig::default()
    });
    assert_eq!(host.host_watchdog(0), HostWatchdogAction::StopAndAlert);
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut telemetry = Vec::new();
    fw.step(&[], 100, &mut telemetry);
    host.ingest(&telemetry, 100);
    assert!(host.link_alive(300));
    assert_eq!(host.host_watchdog(300), HostWatchdogAction::Ok);
    assert!(!host.link_alive(301));
    assert_eq!(host.host_watchdog(301), HostWatchdogAction::StopAndAlert);
    let mut frame = [0u8; 48];
    let n = host.safe_stop(&mut frame).unwrap();
    match decode_frame_bytes(&frame[..n - 1]).unwrap() {
        Message::Setpoint {
            linear_mm_s,
            angular_mrad_s,
            ..
        } => {
            assert_eq!(linear_mm_s, 0);
            assert_eq!(angular_mrad_s, 0);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn estop_latches_fault_and_requires_release_clear_and_rearm() {
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now = 0u32;

    let n = encode_message(&Message::Arm { seq: 0 }, &mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    host.ingest(&telemetry, now);
    assert_eq!(fw.mode(), Mode::Armed);

    now += 10;
    let n = host.cmd_vel(0.4, 0.0, &mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    fw.set_estop(true);
    now += 10;
    telemetry.clear();
    let n = host.cmd_vel(0.4, 0.0, &mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    host.ingest(&telemetry, now);
    assert_eq!(fw.mode(), Mode::Fault);
    assert_eq!(fw.fault(), Some(FaultReason::EmergencyStop));
    assert_eq!(host.telemetry().last_fault_code, Some(2));

    // Releasing e-stop does not re-arm; explicit clear then arm required.
    fw.set_estop(false);
    assert_eq!(fw.mode(), Mode::Fault);
    assert_eq!(fw.clear_fault(), Ok(()));
    assert_eq!(fw.mode(), Mode::Disarmed);
    now += 10;
    let n = host.arm(&mut frame).unwrap();
    fw.step(&frame[..n], now, &mut telemetry);
    assert_eq!(fw.mode(), Mode::Armed);
}

#[test]
fn udp_transport_roundtrip_between_host_and_fake_firmware() {
    use ros2_bridge::transport::UdpLink;
    use std::net::UdpSocket;
    use std::time::Duration;

    let host_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let fw_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let host_addr = host_sock.local_addr().unwrap();
    let fw_addr = fw_sock.local_addr().unwrap();
    let host_link = UdpLink::from_socket(host_sock, fw_addr);
    let fw_link = UdpLink::from_socket(fw_sock, host_addr);

    let mut host = HostBridge::new(BridgeConfig::default());
    let mut fw = FakeFirmware::new(robot_config(), Limits::default());
    let mut frame = [0u8; 48];
    let mut telemetry = Vec::new();
    let mut now = 0u32;

    // Arm over UDP.
    let n = host.arm(&mut frame).unwrap();
    host_link.send(&frame[..n]).unwrap();
    let cmd = fw_link
        .recv_timeout(Duration::from_millis(500))
        .unwrap()
        .unwrap();
    fw.step(&cmd, now, &mut telemetry);
    fw_link.send(&telemetry).unwrap();
    let tel = host_link
        .recv_timeout(Duration::from_millis(500))
        .unwrap()
        .unwrap();
    host.ingest(&tel, now);
    assert_eq!(fw.mode(), Mode::Armed);
    assert_eq!(host.telemetry().errors, 0);

    // Drive over UDP for 1 second.
    for _ in 0..100 {
        now += 10;
        telemetry.clear();
        let n = host.cmd_vel(0.5, 0.0, &mut frame).unwrap();
        host_link.send(&frame[..n]).unwrap();
        let cmd = fw_link
            .recv_timeout(Duration::from_millis(500))
            .unwrap()
            .unwrap();
        fw.step(&cmd, now, &mut telemetry);
        fw_link.send(&telemetry).unwrap();
        let tel = host_link
            .recv_timeout(Duration::from_millis(500))
            .unwrap()
            .unwrap();
        let res = host.ingest(&tel, now);
        assert!(res.iter().all(|r| r.is_ok()));
    }
    let o = host.telemetry().odometry.expect("odom over udp");
    assert!(o.x_m > 0.2, "x={}", o.x_m);
    assert!((o.v_m_s - 0.5).abs() < 0.1);
    assert!(host.link_alive(now));
    assert_eq!(host.telemetry().errors, 0);
    assert!(fw.protocol_errors.is_empty());
}

#[test]
fn tcp_transport_roundtrip_between_host_and_fake_firmware() {
    use ros2_bridge::transport::TcpLink;
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let firmware = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut link = TcpLink::from_stream(stream).unwrap();
        let mut fw = FakeFirmware::new(robot_config(), Limits::default());
        let mut telemetry = Vec::new();
        let mut now = 0u32;
        loop {
            match link.recv_timeout(Duration::from_millis(500)) {
                Ok(Some(cmd)) => {
                    telemetry.clear();
                    fw.step(&cmd, now, &mut telemetry);
                    link.send_datagram(&telemetry).unwrap();
                }
                Ok(None) => continue,
                Err(_) => break,
            }
            now += 10;
        }
        (fw.mode(), fw.pose())
    });

    let mut host_link = TcpLink::connect(&addr.to_string()).unwrap();
    let mut host = HostBridge::new(BridgeConfig::default());
    let mut frame = [0u8; 48];
    let mut now = 0u32;

    let n = host.arm(&mut frame).unwrap();
    host_link.send_datagram(&frame[..n]).unwrap();
    let tel = host_link
        .recv_timeout(Duration::from_millis(500))
        .unwrap()
        .unwrap();
    host.ingest(&tel, now);

    for _ in 0..100 {
        now += 10;
        let n = host.cmd_vel(0.5, 0.0, &mut frame).unwrap();
        host_link.send_datagram(&frame[..n]).unwrap();
        let tel = host_link
            .recv_timeout(Duration::from_millis(500))
            .unwrap()
            .unwrap();
        let res = host.ingest(&tel, now);
        assert!(res.iter().all(|r| r.is_ok()));
    }
    let o = host.telemetry().odometry.expect("odom over tcp");
    assert!(o.x_m > 0.2, "x={}", o.x_m);
    assert!((o.v_m_s - 0.5).abs() < 0.1);
    assert!(host.link_alive(now));
    assert_eq!(host.telemetry().errors, 0);
    drop(host_link);
    let (mode, pose) = firmware.join().unwrap();
    assert_eq!(mode, Mode::Armed);
    assert!((pose.x - o.x_m).abs() < 0.02);
}
