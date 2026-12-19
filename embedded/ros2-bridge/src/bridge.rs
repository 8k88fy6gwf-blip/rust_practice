//! Host bridge logic: ROS-style command intake, framing, telemetry state, watchdog.

use robot_firmware::protocol::{encode_message, FrameParser, Message, ProtocolError};

/// Bridge configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BridgeConfig {
    pub max_linear_m_s: f32,
    pub max_angular_rad_s: f32,
    pub lease_ms: u16,
    pub link_timeout_ms: u32,
}

impl Default for BridgeConfig {
    fn default() -> Self {
        Self {
            max_linear_m_s: 0.8,
            max_angular_rad_s: 2.0,
            lease_ms: 200,
            link_timeout_ms: 500,
        }
    }
}

/// Decoded odometry telemetry in SI units.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Odometry {
    pub x_m: f32,
    pub y_m: f32,
    pub theta_rad: f32,
    pub v_m_s: f32,
    pub omega_rad_s: f32,
}

/// Latest telemetry/link status maintained by the host bridge.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TelemetryState {
    pub odometry: Option<Odometry>,
    pub last_heartbeat_ms: Option<u32>,
    pub last_fault_code: Option<u8>,
    pub last_rx_ms: Option<u32>,
    pub frames_rx: u32,
    pub errors: u32,
}

/// Action recommended by the host-side link watchdog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostWatchdogAction {
    Ok,
    /// Telemetry/link is stale: publish zero `/cmd_vel`, alert/log, attempt reset.
    StopAndAlert,
}

/// Host bridge between ROS-style topics and the MCU binary protocol.
#[derive(Debug, Clone)]
pub struct HostBridge {
    config: BridgeConfig,
    parser: FrameParser,
    seq: u16,
    telemetry: TelemetryState,
}

impl HostBridge {
    pub fn new(config: BridgeConfig) -> Self {
        Self {
            config,
            parser: FrameParser::new(),
            seq: 0,
            telemetry: TelemetryState::default(),
        }
    }

    pub fn config(&self) -> &BridgeConfig {
        &self.config
    }

    pub fn telemetry(&self) -> &TelemetryState {
        &self.telemetry
    }

    pub fn reset_link_state(&mut self) {
        self.parser.reset();
        self.telemetry.last_rx_ms = None;
        self.telemetry.last_heartbeat_ms = None;
        self.telemetry.errors = 0;
        self.telemetry.frames_rx = 0;
    }

    fn next_seq(&mut self) -> u16 {
        let s = self.seq;
        self.seq = self.seq.wrapping_add(1);
        s
    }

    /// Encode an arm command.
    pub fn arm(&mut self, out: &mut [u8]) -> Result<usize, ProtocolError> {
        let seq = self.next_seq();
        encode_message(&Message::Arm { seq }, out)
    }

    /// Encode a disarm command.
    pub fn disarm(&mut self, out: &mut [u8]) -> Result<usize, ProtocolError> {
        let seq = self.next_seq();
        encode_message(&Message::Disarm { seq }, out)
    }

    /// Convert a ROS `geometry_msgs/Twist`-style `(linear.x, angular.z)` command
    /// into a clamped firmware `Setpoint` frame. Non-finite values become safe zero.
    pub fn cmd_vel(
        &mut self,
        linear_m_s: f32,
        angular_rad_s: f32,
        out: &mut [u8],
    ) -> Result<usize, ProtocolError> {
        let lin = if linear_m_s.is_finite() {
            linear_m_s.clamp(-self.config.max_linear_m_s, self.config.max_linear_m_s)
        } else {
            0.0
        };
        let ang = if angular_rad_s.is_finite() {
            angular_rad_s.clamp(
                -self.config.max_angular_rad_s,
                self.config.max_angular_rad_s,
            )
        } else {
            0.0
        };
        let linear_mm_s = scale_i16(lin, 1000.0);
        let angular_mrad_s = scale_i16(ang, 1000.0);
        let seq = self.next_seq();
        let msg = Message::Setpoint {
            seq,
            linear_mm_s,
            angular_mrad_s,
            lease_ms: self.config.lease_ms,
        };
        encode_message(&msg, out)
    }

    /// Encode a zero setpoint frame (safe stop command).
    pub fn safe_stop(&mut self, out: &mut [u8]) -> Result<usize, ProtocolError> {
        self.cmd_vel(0.0, 0.0, out)
    }

    /// Feed received telemetry bytes into the streaming parser and update state.
    /// Returns each completed frame result; malformed frames increment `errors`
    /// and are skipped without panicking.
    pub fn ingest(&mut self, bytes: &[u8], now_ms: u32) -> Vec<Result<Message, ProtocolError>> {
        let mut results = Vec::new();
        for &b in bytes {
            if let Some(res) = self.parser.push(b) {
                match &res {
                    Ok(msg) => {
                        self.telemetry.last_rx_ms = Some(now_ms);
                        self.telemetry.frames_rx = self.telemetry.frames_rx.saturating_add(1);
                        match *msg {
                            Message::Odometry {
                                x_mm,
                                y_mm,
                                theta_mrad,
                                v_mm_s,
                                omega_mrad_s,
                                ..
                            } => {
                                self.telemetry.odometry = Some(Odometry {
                                    x_m: x_mm as f32 / 1000.0,
                                    y_m: y_mm as f32 / 1000.0,
                                    theta_rad: theta_mrad as f32 / 1000.0,
                                    v_m_s: v_mm_s as f32 / 1000.0,
                                    omega_rad_s: omega_mrad_s as f32 / 1000.0,
                                });
                            }
                            Message::Heartbeat { uptime_ms, .. } => {
                                let _ = uptime_ms;
                                self.telemetry.last_heartbeat_ms = Some(now_ms);
                            }
                            Message::Fault { code } => {
                                self.telemetry.last_fault_code = Some(code);
                            }
                            _ => {}
                        }
                    }
                    Err(_) => {
                        self.telemetry.errors = self.telemetry.errors.saturating_add(1);
                    }
                }
                results.push(res);
            }
        }
        results
    }

    /// True if a valid telemetry frame was received within `link_timeout_ms`.
    pub fn link_alive(&self, now_ms: u32) -> bool {
        match self.telemetry.last_rx_ms {
            Some(t) => now_ms.saturating_sub(t) <= self.config.link_timeout_ms,
            None => false,
        }
    }

    /// Recommend a host action based on link liveness.
    pub fn host_watchdog(&self, now_ms: u32) -> HostWatchdogAction {
        if self.link_alive(now_ms) {
            HostWatchdogAction::Ok
        } else {
            HostWatchdogAction::StopAndAlert
        }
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
    fn cmd_vel_encodes_clamped_scaled_setpoint() {
        let mut host = HostBridge::new(BridgeConfig::default());
        let mut buf = [0u8; 48];
        let n = host.cmd_vel(100.0, -100.0, &mut buf).unwrap();
        let msg = decode_frame_bytes(&buf[..n - 1]).unwrap();
        assert_eq!(
            msg,
            Message::Setpoint {
                seq: 0,
                linear_mm_s: 800,
                angular_mrad_s: -2000,
                lease_ms: 200,
            }
        );
        let n = host.safe_stop(&mut buf).unwrap();
        let msg = decode_frame_bytes(&buf[..n - 1]).unwrap();
        assert_eq!(
            msg,
            Message::Setpoint {
                seq: 1,
                linear_mm_s: 0,
                angular_mrad_s: 0,
                lease_ms: 200,
            }
        );
        let n = host.cmd_vel(f32::NAN, f32::INFINITY, &mut buf).unwrap();
        let msg = decode_frame_bytes(&buf[..n - 1]).unwrap();
        assert!(matches!(
            msg,
            Message::Setpoint {
                linear_mm_s: 0,
                angular_mrad_s: 0,
                ..
            }
        ));
        let n = host.arm(&mut buf).unwrap();
        assert_eq!(
            decode_frame_bytes(&buf[..n - 1]).unwrap(),
            Message::Arm { seq: 3 }
        );
        let n = host.disarm(&mut buf).unwrap();
        assert_eq!(
            decode_frame_bytes(&buf[..n - 1]).unwrap(),
            Message::Disarm { seq: 4 }
        );
    }

    #[test]
    fn ingest_updates_telemetry_and_counts_bad_frames() {
        let mut host = HostBridge::new(BridgeConfig::default());
        let mut buf = [0u8; 48];
        let mut stream = Vec::new();
        let n = encode_message(
            &Message::Odometry {
                seq: 1,
                x_mm: 1500,
                y_mm: -500,
                theta_mrad: 250,
                v_mm_s: 400,
                omega_mrad_s: -100,
            },
            &mut buf,
        )
        .unwrap();
        stream.extend_from_slice(&buf[..n]);
        let n = encode_message(
            &Message::Heartbeat {
                seq: 2,
                uptime_ms: 1000,
            },
            &mut buf,
        )
        .unwrap();
        stream.extend_from_slice(&buf[..n]);
        // Corrupt frame in between valid data.
        let n = encode_message(&Message::Fault { code: 1 }, &mut buf).unwrap();
        let mut bad = buf;
        bad[1] ^= 0x22;
        stream.extend_from_slice(&bad[..n]);
        let n = encode_message(&Message::Fault { code: 7 }, &mut buf).unwrap();
        stream.extend_from_slice(&buf[..n]);

        let results = host.ingest(&stream, 500);
        assert_eq!(results.len(), 4);
        assert!(results[0].is_ok());
        assert!(results[1].is_ok());
        assert!(results[2].is_err());
        assert_eq!(results[3], Ok(Message::Fault { code: 7 }));

        let t = host.telemetry();
        let odom = t.odometry.unwrap();
        assert!((odom.x_m - 1.5).abs() < 1e-5);
        assert!((odom.y_m + 0.5).abs() < 1e-5);
        assert!((odom.theta_rad - 0.25).abs() < 1e-5);
        assert!((odom.v_m_s - 0.4).abs() < 1e-5);
        assert!((odom.omega_rad_s + 0.1).abs() < 1e-5);
        assert_eq!(t.last_heartbeat_ms, Some(500));
        assert_eq!(t.last_fault_code, Some(7));
        assert_eq!(t.errors, 1);
        assert_eq!(t.frames_rx, 3);
        assert_eq!(t.last_rx_ms, Some(500));
    }

    #[test]
    fn host_link_watchdog() {
        let cfg = BridgeConfig {
            link_timeout_ms: 300,
            ..BridgeConfig::default()
        };
        let mut host = HostBridge::new(cfg);
        assert!(!host.link_alive(0));
        assert_eq!(host.host_watchdog(0), HostWatchdogAction::StopAndAlert);
        let mut buf = [0u8; 48];
        let n = encode_message(
            &Message::Heartbeat {
                seq: 0,
                uptime_ms: 1,
            },
            &mut buf,
        )
        .unwrap();
        host.ingest(&buf[..n], 100);
        assert!(host.link_alive(100));
        assert!(host.link_alive(400));
        assert_eq!(host.host_watchdog(400), HostWatchdogAction::Ok);
        assert!(!host.link_alive(401));
        assert_eq!(host.host_watchdog(401), HostWatchdogAction::StopAndAlert);
        host.reset_link_state();
        assert_eq!(host.telemetry().frames_rx, 0);
        assert!(!host.link_alive(401));
    }
}
