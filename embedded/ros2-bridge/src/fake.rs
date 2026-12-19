//! Simulated MCU firmware + robot plant for runnable host integration tests.
//!
//! Uses the real `robot_firmware` protocol/app state machine and the
//! `embedded_sim` closed-loop differential-drive robot, so the host bridge talks
//! to the exact framing/safety code intended for hardware.

use embedded_sim::kinematics::Pose2D;
use embedded_sim::robot::{DiffDriveRobot, RobotConfig};
use robot_firmware::app::{FaultReason, Limits, Mode, RoverApp};
use robot_firmware::protocol::{encode_message, FrameParser, Message, ProtocolError};

/// Simulated firmware node: parses host frames, applies the safety app, advances
/// the simulated robot, and emits odometry/heartbeat/fault telemetry frames.
pub struct FakeFirmware {
    app: RoverApp,
    robot: DiffDriveRobot,
    parser: FrameParser,
    odom_seq: u16,
    heartbeat_seq: u16,
    pub protocol_errors: Vec<ProtocolError>,
}

impl FakeFirmware {
    pub fn new(robot_config: RobotConfig, limits: Limits) -> Self {
        Self {
            app: RoverApp::new(limits),
            robot: DiffDriveRobot::new(robot_config),
            parser: FrameParser::new(),
            odom_seq: 0,
            heartbeat_seq: 0,
            protocol_errors: Vec::new(),
        }
    }

    pub fn mode(&self) -> Mode {
        self.app.mode()
    }

    pub fn fault(&self) -> Option<FaultReason> {
        self.app.fault()
    }

    pub fn pose(&self) -> Pose2D {
        self.robot.pose()
    }

    pub fn body_twist(&self) -> (f32, f32) {
        self.robot.body_twist()
    }

    pub fn app(&self) -> &RoverApp {
        &self.app
    }

    pub fn set_estop(&mut self, active: bool) {
        self.app.set_estop(active);
    }

    pub fn clear_fault(&mut self) -> Result<(), robot_firmware::app::AppError> {
        self.app.clear_fault()
    }

    fn handle_message(&mut self, msg: Message, now_ms: u32) {
        match msg {
            Message::Arm { .. } => {
                let _ = self.app.arm(now_ms);
            }
            Message::Disarm { .. } => {
                self.app.disarm();
            }
            Message::Setpoint {
                linear_mm_s,
                angular_mrad_s,
                lease_ms,
                ..
            } => {
                let _ = self.app.handle_setpoint(
                    f32::from(linear_mm_s) / 1000.0,
                    f32::from(angular_mrad_s) / 1000.0,
                    Some(lease_ms),
                    now_ms,
                );
            }
            Message::Heartbeat { .. } | Message::Odometry { .. } | Message::Fault { .. } => {}
        }
    }

    fn push_telemetry(&mut self, msg: Message, out: &mut Vec<u8>) {
        let mut buf = [0u8; 48];
        if let Ok(n) = encode_message(&msg, &mut buf) {
            out.extend_from_slice(&buf[..n]);
        }
    }

    /// Process one firmware tick: bytes received from host this tick are parsed
    /// and applied, the safety app ticks at `now_ms`, the robot steps once with
    /// its configured `dt`, and telemetry frames are appended to `telemetry_out`.
    pub fn step(&mut self, host_bytes: &[u8], now_ms: u32, telemetry_out: &mut Vec<u8>) {
        for &b in host_bytes {
            if let Some(res) = self.parser.push(b) {
                match res {
                    Ok(msg) => self.handle_message(msg, now_ms),
                    Err(e) => self.protocol_errors.push(e),
                }
            }
        }
        let cmd = self.app.tick(now_ms);
        self.robot.step(cmd.linear_m_s, cmd.angular_rad_s);
        let pose = self.robot.pose();
        let (v, omega) = self.robot.body_twist();

        let odom = Message::Odometry {
            seq: self.odom_seq,
            x_mm: scale_i32(pose.x, 1000.0),
            y_mm: scale_i32(pose.y, 1000.0),
            theta_mrad: scale_i16(pose.theta, 1000.0),
            v_mm_s: scale_i16(v, 1000.0),
            omega_mrad_s: scale_i16(omega, 1000.0),
        };
        self.odom_seq = self.odom_seq.wrapping_add(1);
        self.push_telemetry(odom, telemetry_out);

        let hb = Message::Heartbeat {
            seq: self.heartbeat_seq,
            uptime_ms: now_ms,
        };
        self.heartbeat_seq = self.heartbeat_seq.wrapping_add(1);
        self.push_telemetry(hb, telemetry_out);

        if let Some(fault) = self.app.fault() {
            let code = match fault {
                FaultReason::CommandTimeout => 1,
                FaultReason::EmergencyStop => 2,
                FaultReason::Overcurrent => 3,
            };
            self.push_telemetry(Message::Fault { code }, telemetry_out);
        }
    }
}

fn scale_i32(value: f32, scale: f32) -> i32 {
    let v = (value * scale).clamp(i32::MIN as f32, i32::MAX as f32);
    if v.is_finite() {
        v.round() as i32
    } else {
        0
    }
}

fn scale_i16(value: f32, scale: f32) -> i16 {
    let v = (value * scale).clamp(f32::from(i16::MIN), f32::from(i16::MAX));
    if v.is_finite() {
        v.round() as i16
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use robot_firmware::protocol::decode_frame_bytes;

    #[test]
    fn firmware_handles_arm_setpoint_disarm_and_emits_frames() {
        let mut fw = FakeFirmware::new(RobotConfig::default(), Limits::default());
        let mut buf = [0u8; 48];
        let mut telemetry = Vec::new();

        let n = encode_message(&Message::Arm { seq: 0 }, &mut buf).unwrap();
        fw.step(&buf[..n], 0, &mut telemetry);
        assert_eq!(fw.mode(), Mode::Armed);
        assert!(!telemetry.is_empty());
        // Telemetry starts with a valid odometry frame.
        let first_end = telemetry.iter().position(|&b| b == 0).unwrap();
        assert!(matches!(
            decode_frame_bytes(&telemetry[..first_end]).unwrap(),
            Message::Odometry { .. }
        ));

        // Send setpoint and advance a few ticks.
        let mut now = 0u32;
        let mut last_x = 0.0f32;
        for _ in 0..10 {
            now += 10;
            let n = encode_message(
                &Message::Setpoint {
                    seq: now as u16,
                    linear_mm_s: 400,
                    angular_mrad_s: 0,
                    lease_ms: 200,
                },
                &mut buf,
            )
            .unwrap();
            telemetry.clear();
            fw.step(&buf[..n], now, &mut telemetry);
        }
        assert!(fw.pose().x > last_x);
        last_x = fw.pose().x;
        assert!(last_x > 0.0);

        let n = encode_message(&Message::Disarm { seq: 99 }, &mut buf).unwrap();
        fw.step(&buf[..n], now + 10, &mut telemetry);
        assert_eq!(fw.mode(), Mode::Disarmed);
        let x_after_disarm = fw.pose().x;
        fw.step(&[], now + 20, &mut telemetry);
        // Disarmed command is zero; robot decelerates, so position barely advances.
        assert!(fw.pose().x - x_after_disarm < 0.01);
        assert!(fw.protocol_errors.is_empty());
    }

    #[test]
    fn firmware_rejects_disarmed_setpoints_and_survives_bad_bytes() {
        let mut fw = FakeFirmware::new(RobotConfig::default(), Limits::default());
        let mut buf = [0u8; 48];
        let mut telemetry = Vec::new();
        let n = encode_message(
            &Message::Setpoint {
                seq: 1,
                linear_mm_s: 500,
                angular_mrad_s: 0,
                lease_ms: 200,
            },
            &mut buf,
        )
        .unwrap();
        fw.step(&buf[..n], 10, &mut telemetry);
        assert_eq!(fw.mode(), Mode::Disarmed);
        assert_eq!(fw.pose().x, 0.0);

        // Garbage frame: parser errors, no panic; next valid Arm still works.
        let garbage = [0x55u8; 40];
        fw.step(&garbage, 20, &mut telemetry);
        fw.step(&[0], 20, &mut telemetry);
        assert!(!fw.protocol_errors.is_empty());
        let n = encode_message(&Message::Arm { seq: 2 }, &mut buf).unwrap();
        fw.step(&buf[..n], 30, &mut telemetry);
        assert_eq!(fw.mode(), Mode::Armed);
    }
}
