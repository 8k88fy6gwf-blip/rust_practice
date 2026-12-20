//! Integration core for the board firmware template.
//!
//! Combines the hardware-independent crates from this repo into one small
//! structure that a real HAL main loop can drive:
//!   - `robot_firmware::app::RoverApp`       : safety state machine + lease/slew/clamp
//!   - `robot_firmware::protocol`            : COBS+CRC16 frames + incremental parser
//!   - `robot_firmware::control::WheelController` : body twist -> wheel duties via `embedded_sim`
//!   - `robot_drivers::as5600`               : generic I2C absolute-angle sensor helper
//!
//! Kept allocation-free and `no_std`; timing and actual PWM/encoder/I2C access are
//! delegated to the board HAL in `main.rs`.

#![allow(dead_code)]

use embedded_sim::kinematics::Pose2D;
use robot_firmware::app::{AppError, Limits, RoverApp};
use robot_firmware::control::{WheelControlConfig, WheelController};
use robot_firmware::protocol::{encode_message, FrameParser, Message, ProtocolError};

/// Integrated rover firmware core (no HAL types; pure control/protocol/safety).
pub struct RoverCore {
    app: RoverApp,
    wheels: WheelController,
    parser: FrameParser,
    pose: Pose2D,
    odom_seq: u16,
    heartbeat_seq: u16,
    last_rx_ms: u32,
}

impl RoverCore {
    pub fn new() -> Self {
        Self {
            app: RoverApp::new(Limits::default()),
            wheels: WheelController::new(WheelControlConfig::default()),
            parser: FrameParser::new(),
            pose: Pose2D::default(),
            odom_seq: 0,
            heartbeat_seq: 0,
            last_rx_ms: 0,
        }
    }

    /// Feed bytes received from the host UART/CAN link.
    pub fn handle_host_bytes(&mut self, bytes: &[u8], now_ms: u32) {
        for &b in bytes {
            if let Some(res) = self.parser.push(b) {
                let parsed: Result<Message, ProtocolError> = res;
                if let Ok(msg) = parsed {
                    self.last_rx_ms = now_ms;
                    match msg {
                        Message::Arm { .. } => {
                            let _ = self.app.arm(now_ms);
                        }
                        Message::Disarm { .. } => self.app.disarm(),
                        Message::Setpoint {
                            linear_mm_s,
                            angular_mrad_s,
                            lease_ms,
                            ..
                        } => {
                            // Errors (e.g., NotArmed / InvalidCommand) leave safety
                            // state unchanged; the host sees faults via telemetry.
                            let _: Result<(), AppError> = self.app.handle_setpoint(
                                f32::from(linear_mm_s) / 1000.0,
                                f32::from(angular_mrad_s) / 1000.0,
                                Some(lease_ms),
                                now_ms,
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Advance safety state, wheel PIDs, and odometry by one control tick.
    /// Returns normalized motor duties `(left, right)` in `[-1, 1]`.
    pub fn tick(
        &mut self,
        now_ms: u32,
        measured_left_m_s: f32,
        measured_right_m_s: f32,
        dt_s: f32,
    ) -> (f32, f32) {
        let cmd = self.app.tick(now_ms);
        self.wheels
            .set_body_command(cmd.linear_m_s, cmd.angular_rad_s);
        let duties = self
            .wheels
            .update_duties(measured_left_m_s, measured_right_m_s, dt_s);
        self.pose = self.wheels.integrate_velocities(
            self.pose,
            measured_left_m_s,
            measured_right_m_s,
            dt_s,
        );
        duties
    }

    /// Encode an odometry telemetry frame into `out` (COBS+CRC, trailing 0).
    pub fn encode_odometry(&mut self, out: &mut [u8]) -> Result<usize, ProtocolError> {
        let (v, omega) = self.wheels.drive().forward(0.0, 0.0);
        let msg = Message::Odometry {
            seq: self.odom_seq,
            x_mm: (self.pose.x * 1000.0) as i32,
            y_mm: (self.pose.y * 1000.0) as i32,
            theta_mrad: (self.pose.theta * 1000.0) as i16,
            v_mm_s: (v * 1000.0) as i16,
            omega_mrad_s: (omega * 1000.0) as i16,
        };
        self.odom_seq = self.odom_seq.wrapping_add(1);
        encode_message(&msg, out)
    }

    /// Encode a heartbeat frame; increases liveness visibility on the host.
    pub fn encode_heartbeat(
        &mut self,
        now_ms: u32,
        out: &mut [u8],
    ) -> Result<usize, ProtocolError> {
        let msg = Message::Heartbeat {
            seq: self.heartbeat_seq,
            uptime_ms: now_ms,
        };
        self.heartbeat_seq = self.heartbeat_seq.wrapping_add(1);
        encode_message(&msg, out)
    }

    pub fn pose(&self) -> Pose2D {
        self.pose
    }

    pub fn last_rx_ms(&self) -> u32 {
        self.last_rx_ms
    }

    pub fn app(&self) -> &RoverApp {
        &self.app
    }
}

/// Generic helper showing how to read a calibrated absolute angle from an
/// AS5600 magnetic encoder via any `embedded-hal` I2C bus (wire this into the
/// steering/joint code with the board HAL's I2C instance).
pub fn read_absolute_angle<I2C>(i2c: I2C) -> Result<f32, robot_drivers::as5600::Error<I2C::Error>>
where
    I2C: embedded_hal::i2c::I2c,
{
    let mut encoder = robot_drivers::as5600::As5600::new(i2c);
    encoder.read_angle_checked()
}
