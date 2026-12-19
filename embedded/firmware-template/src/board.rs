//! Generic PWM/motor abstraction over `embedded-hal::pwm::SetDutyCycle`.

use embedded_hal::pwm::SetDutyCycle;

/// Error from setting a motor duty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorError<EL, ER> {
    Left(EL),
    Right(ER),
}

/// A pair of PWM channels (left/right motors) that accept normalized duty
/// fractions in `[-1, 1]` (sign handled by direction pins/H-bridge elsewhere,
/// or magnitude here; fractional value is clamped to `[0, 1]` because PWM duty
/// is non-negative).
pub struct MotorPair<L, R> {
    left: L,
    right: R,
}

impl<L, R> MotorPair<L, R>
where
    L: SetDutyCycle,
    R: SetDutyCycle,
{
    pub fn new(left: L, right: R) -> Self {
        Self { left, right }
    }

    /// Helpers for direction pins can live next to this type; this method sets
    /// duty magnitudes (clamped to `[0, 1]`; negative/NaN treated as 0).
    pub fn set_fractions(
        &mut self,
        left_fraction: f32,
        right_fraction: f32,
    ) -> Result<(), MotorError<L::Error, R::Error>> {
        set_one(&mut self.left, left_fraction).map_err(MotorError::Left)?;
        set_one(&mut self.right, right_fraction).map_err(MotorError::Right)?;
        Ok(())
    }

    /// Command zero duty on both channels (safe state; keep direction/enable pins safe too).
    pub fn emergency_off(&mut self) -> Result<(), MotorError<L::Error, R::Error>> {
        self.set_fractions(0.0, 0.0)
    }

    pub fn release(self) -> (L, R) {
        (self.left, self.right)
    }
}

fn set_one<T: SetDutyCycle>(pwm: &mut T, fraction: f32) -> Result<(), T::Error> {
    let max = pwm.max_duty_cycle();
    if max == 0 {
        return Ok(());
    }
    let f = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let duty = (f * f32::from(max) + 0.5) as u16;
    pwm.set_duty_cycle(duty.min(max))
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal::pwm::ErrorType;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct PwmErr;

    impl embedded_hal::pwm::Error for PwmErr {
        fn kind(&self) -> embedded_hal::pwm::ErrorKind {
            embedded_hal::pwm::ErrorKind::Other
        }
    }

    struct MockPwm {
        max: u16,
        duty: u16,
        fail: bool,
    }

    impl MockPwm {
        fn new(max: u16) -> Self {
            Self {
                max,
                duty: 0,
                fail: false,
            }
        }
    }

    impl ErrorType for MockPwm {
        type Error = PwmErr;
    }

    impl SetDutyCycle for MockPwm {
        fn max_duty_cycle(&self) -> u16 {
            self.max
        }

        fn set_duty_cycle(&mut self, duty: u16) -> Result<(), Self::Error> {
            if self.fail {
                return Err(PwmErr);
            }
            self.duty = duty;
            Ok(())
        }
    }

    #[test]
    fn sets_fractions_and_clamps() {
        let mut pair = MotorPair::new(MockPwm::new(1000), MockPwm::new(1000));
        pair.set_fractions(0.25, 1.0).unwrap();
        let (l, r) = pair.release();
        assert_eq!(l.duty, 250);
        assert_eq!(r.duty, 1000);

        let mut pair = MotorPair::new(MockPwm::new(1000), MockPwm::new(1000));
        pair.set_fractions(-3.0, 9.0).unwrap();
        let (l, r) = pair.release();
        assert_eq!(l.duty, 0);
        assert_eq!(r.duty, 1000);

        let mut pair = MotorPair::new(MockPwm::new(1000), MockPwm::new(1000));
        pair.set_fractions(f32::NAN, 0.5).unwrap();
        let (l, r) = pair.release();
        assert_eq!(l.duty, 0);
        assert_eq!(r.duty, 500);
    }

    #[test]
    fn emergency_off_zeroes_and_errors_propagate() {
        let mut pair = MotorPair::new(MockPwm::new(65535), MockPwm::new(100));
        pair.set_fractions(1.0, 1.0).unwrap();
        pair.emergency_off().unwrap();
        let (l, r) = pair.release();
        assert_eq!(l.duty, 0);
        assert_eq!(r.duty, 0);

        let mut bad_left = MockPwm::new(100);
        bad_left.fail = true;
        let mut pair = MotorPair::new(bad_left, MockPwm::new(100));
        let err = pair.set_fractions(0.5, 0.5).unwrap_err();
        assert_eq!(err, MotorError::Left(PwmErr));
        assert_eq!(pair.emergency_off().unwrap_err(), MotorError::Left(PwmErr));

        let mut bad_right = MockPwm::new(100);
        bad_right.fail = true;
        let mut pair = MotorPair::new(MockPwm::new(100), bad_right);
        assert_eq!(
            pair.set_fractions(0.5, 0.5).unwrap_err(),
            MotorError::Right(PwmErr)
        );
    }

    #[test]
    fn zero_max_duty_is_noop() {
        let mut pair = MotorPair::new(MockPwm::new(0), MockPwm::new(0));
        pair.set_fractions(1.0, 1.0).unwrap();
        let (l, r) = pair.release();
        assert_eq!(l.duty, 0);
        assert_eq!(r.duty, 0);
    }
}
