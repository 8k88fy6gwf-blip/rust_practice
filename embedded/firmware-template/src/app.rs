//! Safety/state machine for a differential-drive rover: arm/disarm/fault,
//! command lease timeout, clamping, acceleration slew limiting, e-stop latch.

/// Firmware operating mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Disarmed,
    Armed,
    Fault,
}

/// Latched fault reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultReason {
    CommandTimeout,
    EmergencyStop,
    Overcurrent,
}

/// Errors returned by state transitions/commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    NotArmed,
    AlreadyArmed,
    FaultLatched,
    EmergencyStopActive,
    InvalidCommand,
}

/// Body velocity command.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Command {
    pub linear_m_s: f32,
    pub angular_rad_s: f32,
}

impl Command {
    pub const ZERO: Self = Self {
        linear_m_s: 0.0,
        angular_rad_s: 0.0,
    };
}

/// Safety/kinematic limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub max_linear_m_s: f32,
    pub max_angular_rad_s: f32,
    pub max_linear_accel_m_s2: f32,
    pub max_angular_accel_rad_s2: f32,
    pub default_lease_ms: u32,
    pub max_lease_ms: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_linear_m_s: 0.8,
            max_angular_rad_s: 2.0,
            max_linear_accel_m_s2: 1.5,
            max_angular_accel_rad_s2: 6.0,
            default_lease_ms: 200,
            max_lease_ms: 1000,
        }
    }
}

/// Rover application safety state machine.
#[derive(Debug, Clone, Copy)]
pub struct RoverApp {
    limits: Limits,
    mode: Mode,
    fault: Option<FaultReason>,
    command: Command,
    last_update_ms: u32,
    last_command_ms: u32,
    lease_ms: u32,
    estop: bool,
}

impl RoverApp {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            mode: Mode::Disarmed,
            fault: None,
            command: Command::ZERO,
            last_update_ms: 0,
            last_command_ms: 0,
            lease_ms: limits.default_lease_ms,
            estop: false,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn fault(&self) -> Option<FaultReason> {
        self.fault
    }

    pub fn command(&self) -> Command {
        self.command
    }

    pub fn lease_ms(&self) -> u32 {
        self.lease_ms
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Arm the rover (requires no active e-stop and no latched fault).
    pub fn arm(&mut self, now_ms: u32) -> Result<(), AppError> {
        if self.estop {
            return Err(AppError::EmergencyStopActive);
        }
        if self.mode == Mode::Fault {
            return Err(AppError::FaultLatched);
        }
        if self.mode == Mode::Armed {
            return Err(AppError::AlreadyArmed);
        }
        self.mode = Mode::Armed;
        self.command = Command::ZERO;
        self.last_update_ms = now_ms;
        self.last_command_ms = now_ms;
        self.lease_ms = self.limits.default_lease_ms;
        Ok(())
    }

    /// Immediately disarm and zero the command.
    pub fn disarm(&mut self) {
        self.mode = Mode::Disarmed;
        self.command = Command::ZERO;
        self.fault = None;
    }

    /// Latch/release e-stop input. Releasing the button does not auto-arm.
    pub fn set_estop(&mut self, active: bool) {
        if active {
            self.estop = true;
            self.fault = Some(FaultReason::EmergencyStop);
            self.mode = Mode::Fault;
            self.command = Command::ZERO;
        } else {
            self.estop = false;
        }
    }

    /// Latch an external fault (e.g., overcurrent/temperature).
    pub fn latch_fault(&mut self, reason: FaultReason) {
        self.fault = Some(reason);
        self.mode = Mode::Fault;
        self.command = Command::ZERO;
    }

    /// Clear a latched fault (allowed only if e-stop is not active). Returns to Disarmed.
    pub fn clear_fault(&mut self) -> Result<(), AppError> {
        if self.estop {
            return Err(AppError::EmergencyStopActive);
        }
        if self.mode == Mode::Fault {
            self.fault = None;
            self.mode = Mode::Disarmed;
            self.command = Command::ZERO;
        }
        Ok(())
    }

    /// Apply a host velocity setpoint. Requires Armed, finite values; clamps to
    /// limits and rate-limits changes by acceleration limits using elapsed time.
    pub fn handle_setpoint(
        &mut self,
        linear_m_s: f32,
        angular_rad_s: f32,
        lease_ms: Option<u16>,
        now_ms: u32,
    ) -> Result<(), AppError> {
        if !linear_m_s.is_finite() || !angular_rad_s.is_finite() {
            return Err(AppError::InvalidCommand);
        }
        if self.mode != Mode::Armed {
            return Err(AppError::NotArmed);
        }
        let target_linear =
            linear_m_s.clamp(-self.limits.max_linear_m_s, self.limits.max_linear_m_s);
        let target_angular = angular_rad_s.clamp(
            -self.limits.max_angular_rad_s,
            self.limits.max_angular_rad_s,
        );

        let dt_ms = now_ms.saturating_sub(self.last_update_ms);
        let dt = dt_ms as f32 / 1000.0;
        let max_dv = self.limits.max_linear_accel_m_s2 * dt;
        let max_dw = self.limits.max_angular_accel_rad_s2 * dt;
        let next_linear = move_toward(self.command.linear_m_s, target_linear, max_dv);
        let next_angular = move_toward(self.command.angular_rad_s, target_angular, max_dw);
        self.command = Command {
            linear_m_s: next_linear,
            angular_rad_s: next_angular,
        };
        self.last_update_ms = now_ms;
        self.last_command_ms = now_ms;
        self.lease_ms = match lease_ms {
            Some(ms) => u32::from(ms).clamp(1, self.limits.max_lease_ms.max(1)),
            None => self.limits.default_lease_ms,
        };
        Ok(())
    }

    /// Periodic tick: enforces the command lease and returns the safe output
    /// command. When disarmed/faulted or stale, returns zero and latches a fault
    /// on timeout.
    pub fn tick(&mut self, now_ms: u32) -> Command {
        if self.mode != Mode::Armed {
            return Command::ZERO;
        }
        if now_ms.saturating_sub(self.last_command_ms) > self.lease_ms {
            self.fault = Some(FaultReason::CommandTimeout);
            self.mode = Mode::Fault;
            self.command = Command::ZERO;
            return Command::ZERO;
        }
        self.command
    }
}

fn move_toward(current: f32, target: f32, max_delta: f32) -> f32 {
    if !max_delta.is_finite() || max_delta < 0.0 {
        return target;
    }
    let diff = target - current;
    if diff.abs() <= max_delta {
        target
    } else if diff > 0.0 {
        current + max_delta
    } else {
        current - max_delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> RoverApp {
        RoverApp::new(Limits::default())
    }

    #[test]
    fn arm_disarm_lifecycle() {
        let mut a = app();
        assert_eq!(a.mode(), Mode::Disarmed);
        assert_eq!(
            a.handle_setpoint(0.5, 0.0, None, 10),
            Err(AppError::NotArmed)
        );
        a.arm(100).unwrap();
        assert_eq!(a.mode(), Mode::Armed);
        assert_eq!(a.arm(100), Err(AppError::AlreadyArmed));
        a.handle_setpoint(0.5, 0.0, None, 150).unwrap();
        assert!(a.command().linear_m_s > 0.0);
        a.disarm();
        assert_eq!(a.mode(), Mode::Disarmed);
        assert_eq!(a.command(), Command::ZERO);
        assert_eq!(a.tick(200), Command::ZERO);
    }

    #[test]
    fn setpoint_clamps_and_rate_limits() {
        let mut a = app();
        a.arm(0).unwrap();
        // 50 ms elapsed with max accel 1.5 m/s² => max delta 0.075 m/s.
        a.handle_setpoint(10.0, -10.0, None, 50).unwrap();
        let c = a.command();
        assert!((c.linear_m_s - 0.075).abs() < 1e-4, "lin={}", c.linear_m_s);
        // Angular accel 6 rad/s² * 0.05 = 0.3 rad/s.
        assert!(
            (c.angular_rad_s + 0.3).abs() < 1e-4,
            "ang={}",
            c.angular_rad_s
        );
        // After enough time, target clamps at limits.
        for t in [200, 500, 1000, 2000] {
            a.handle_setpoint(10.0, -10.0, None, t).unwrap();
        }
        let c = a.command();
        assert!((c.linear_m_s - 0.8).abs() < 1e-5);
        assert!((c.angular_rad_s + 2.0).abs() < 1e-5);
    }

    #[test]
    fn command_lease_timeout_latches_fault_and_zeroes() {
        let mut a = app();
        a.arm(0).unwrap();
        a.handle_setpoint(0.5, 0.2, Some(100), 100).unwrap();
        assert!(a.command().linear_m_s > 0.0);
        // Within lease: still active.
        let c = a.tick(200);
        assert!(c.linear_m_s > 0.0);
        assert_eq!(a.mode(), Mode::Armed);
        // 101 ms after command > 100 ms lease => fault and zero output.
        let c = a.tick(201);
        assert_eq!(c, Command::ZERO);
        assert_eq!(a.mode(), Mode::Fault);
        assert_eq!(a.fault(), Some(FaultReason::CommandTimeout));
        // Cannot command or arm until fault cleared.
        assert_eq!(
            a.handle_setpoint(0.1, 0.0, None, 210),
            Err(AppError::NotArmed)
        );
        assert_eq!(a.arm(210), Err(AppError::FaultLatched));
        a.clear_fault().unwrap();
        assert_eq!(a.mode(), Mode::Disarmed);
        a.arm(300).unwrap();
        assert_eq!(a.mode(), Mode::Armed);
    }

    #[test]
    fn lease_is_clamped_to_limits() {
        let mut a = app();
        a.arm(0).unwrap();
        a.handle_setpoint(0.1, 0.0, Some(65535), 10).unwrap();
        assert_eq!(a.lease_ms(), 1000);
        a.handle_setpoint(0.1, 0.0, Some(0), 20).unwrap();
        assert_eq!(a.lease_ms(), 1);
        a.handle_setpoint(0.1, 0.0, None, 30).unwrap();
        assert_eq!(a.lease_ms(), 200);
    }

    #[test]
    fn estop_latches_until_released_and_cleared() {
        let mut a = app();
        a.arm(0).unwrap();
        a.handle_setpoint(0.4, 0.1, None, 50).unwrap();
        a.set_estop(true);
        assert_eq!(a.mode(), Mode::Fault);
        assert_eq!(a.fault(), Some(FaultReason::EmergencyStop));
        assert_eq!(a.command(), Command::ZERO);
        assert_eq!(a.tick(60), Command::ZERO);
        assert_eq!(a.clear_fault(), Err(AppError::EmergencyStopActive));
        assert_eq!(a.arm(70), Err(AppError::EmergencyStopActive));
        a.set_estop(false);
        // Releasing the button keeps the fault latched; explicit clear + arm required.
        assert_eq!(a.mode(), Mode::Fault);
        assert_eq!(a.arm(80), Err(AppError::FaultLatched));
        a.clear_fault().unwrap();
        assert_eq!(a.mode(), Mode::Disarmed);
        a.arm(90).unwrap();
        assert_eq!(a.mode(), Mode::Armed);
    }

    #[test]
    fn invalid_commands_are_rejected() {
        let mut a = app();
        a.arm(0).unwrap();
        assert_eq!(
            a.handle_setpoint(f32::NAN, 0.0, None, 10),
            Err(AppError::InvalidCommand)
        );
        assert_eq!(
            a.handle_setpoint(0.1, f32::INFINITY, None, 10),
            Err(AppError::InvalidCommand)
        );
        assert_eq!(a.command(), Command::ZERO);
        // Overcurrent latch requires explicit clear.
        a.latch_fault(FaultReason::Overcurrent);
        assert_eq!(a.tick(20), Command::ZERO);
        assert_eq!(a.fault(), Some(FaultReason::Overcurrent));
    }

    #[test]
    fn rearm_after_timeout_resets_slew_reference() {
        let mut a = app();
        a.arm(0).unwrap();
        a.handle_setpoint(0.5, 0.0, Some(10), 50).unwrap();
        let _ = a.tick(100);
        assert_eq!(a.mode(), Mode::Fault);
        a.clear_fault().unwrap();
        a.arm(200).unwrap();
        assert_eq!(a.command(), Command::ZERO);
        a.handle_setpoint(0.3, 0.0, None, 250).unwrap();
        let c = a.command();
        assert!((c.linear_m_s - 0.075).abs() < 1e-4);
    }
}
