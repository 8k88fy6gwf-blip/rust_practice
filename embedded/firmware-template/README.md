# `robot_firmware` — no_std Firmware Template

A hardware-independent `no_std` robot firmware core with real, tested building blocks:

- **`protocol`** — allocation-free COBS + CRC16 binary protocol with streaming `FrameParser`, fixed buffers (`MAX_FRAME_BYTES = 32`), messages: `Setpoint`, `Arm`, `Disarm`, `Odometry`, `Heartbeat`, `Fault`.
- **`app`** — safety state machine (`Disarmed`/`Armed`/`Fault`): arm/disarm, e-stop latch, overcurrent/fault latch, command lease timeout, clamping to velocity limits, acceleration slew limiting, guaranteed safe zero command when disarmed/fault/stale.
- **`board`** — generic PWM pair abstraction over `embedded-hal::pwm::SetDutyCycle`, normalized duty fractions, error propagation, `emergency_off`.
- **`control`** — `WheelController` using the `no_std` `embedded_sim` core: clamps body twist to wheel speed targets (curvature-preserving), runs two wheel velocity PIDs to duties, and integrates pose from encoder ticks/velocities — all fixed-size/no allocation.

It is a *library* template: the HAL-specific `#![no_std] #![no_main]` entry, clocks, pin muxing, timer interrupts/DMA, and watchdog live in your board crate, linking this core. Host tests and cross-compile checks verify the core without hardware:

```bash
cd embedded/firmware-template
cargo test                                               # 21 host tests
cargo clippy --all-targets -- -D warnings
cargo check --target thumbv7em-none-eabihf               # no_std Cortex-M4F target check
```

## Architecture

```text
UART/CAN/USB IRQ + DMA ──bytes──► FrameParser ──Message──► RoverApp (safety state)
                                                               │ Command(v,ω)
                                                               ▼
                                                      Diff-drive kinematics / PID
                                                               │ duties
                                                               ▼
                                                     MotorPair<PwmLeft, PwmRight>
                                                               
Sensor/encoder task ──► odometry/telemetry ──► encode_message(Odometry/Heartbeat/Fault) ──► DMA TX
Watchdog/estop/safety task ──► RoverApp::tick/set_estop/latch_fault
```

## Real board integration sketch (Embassy-style, pseudo-code)

```rust,ignore
#![no_std]
#![no_main]
use embassy_executor::Spawner;
use embassy_time::{Duration, Instant, Timer};
use robot_firmware::app::{AppError, Limits, RoverApp};
use robot_firmware::board::MotorPair;
use robot_firmware::protocol::{encode_message, FrameParser, Message};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default()); // or embassy-rp / esp-hal
    // 1. Configure clocks, UART (with DMA RX ring buffer/idle IRQ), timer PWM @ 20 kHz,
    //    encoder timer/PIO, IMU SPI, current-sense ADC, watchdog, e-stop input (pull-up).
    // 2. Construct MotorPair from PWM channels + direction/enable pins (enable pull-down!).
    let mut motors = MotorPair::new(pwm_left, pwm_right);
    let mut app = RoverApp::new(Limits::default());
    let mut parser = FrameParser::new();
    let mut next = Instant::now();

    // Control loop @ e.g. 1 kHz (timer interrupt / interrupt executor / RTIC task):
    loop {
        // a) Drain UART RX DMA/ring bytes into parser:
        //    for b in rx_bytes { if let Some(Ok(msg)) = parser.push(b) {
        //        match msg { Arm{..} => { let _ = app.arm(now_ms()); }
        //                     Disarm{..} => app.disarm(),
        //                     Setpoint{linear_mm_s, angular_mrad_s, lease_ms, ..} =>
        //                         let _ = app.handle_setpoint(linear_mm_s as f32/1000.0,
        //                             angular_mrad_s as f32/1000.0, Some(lease_ms), now_ms()),
        //                     _ => {} } } }
        // b) Safety checks: IMU stale? overcurrent? temperature? e-stop GPIO? -> latch_fault()
        // c) cmd = app.tick(now_ms());
        // d) Wheel velocity PIDs (from embedded_sim core ported to no_std) produce duties
        //    from encoders; slew/clamp; motors.set_fractions(|duty_l|, |duty_r|);
        // e) Every tick/decimated: encode Odometry/Heartbeat/Fault into TX buffer -> UART/CAN.
        // f) Feed independent watchdog only if loop alive and no fault; hardware enable pins safe.
        Timer::at(next).await;
        next += Duration::from_micros(1000);
    }
}
```

Notes:
- **Safe state by hardware:** motor driver enable pins must have pull-downs / E-stop cutting motor power; firmware zero command is a second layer, not the only one.
- **Lease:** host sends `Setpoint` with `lease_ms`; if no valid setpoint within lease (default 200 ms), `tick` latches `CommandTimeout`, zeros output, and emits `Fault{1}`. Host must explicitly `clear_fault` then `Arm`.
- **Slew limiting:** `handle_setpoint` clamps to `Limits` and limits acceleration using elapsed ms; on first command after arm, output ramps from zero.
- **Bus timing:** on MCU keep `odometry`/PID math `no_std`, use `f32` on FPU targets; send frames at 50–100 Hz (not every 1 kHz tick) to bound UART/CAN load; use DMA for TX/RX and avoid blocking in the control loop.
- **Watchdog:** feed only from the healthy control loop/task (window watchdog where available); test inject hang/fault and verify hardware safe reset.

## Wiring with other section crates

- `../drivers` — generic AS5600 I2C angle sensor driver (embedded-hal 1.0, mock-tested) for absolute joint/steering/encoder position.
- `../sim` — host-tested PID/kinematics/odometry/filters; core modules build `no_std` with `--no-default-features --features libm` and can be ported into the firmware binary.
- `../ros2-bridge` — host bridge + fake firmware integration tests using this crate's protocol and app; use it as the blueprint for real ROS 2 / micro-ROS / Zenoh transport.

## Extending

- Add messages (e.g., `Imu`, `SetMotorMode`, `Calibrate`) in `protocol.rs` with tests for round-trip, malformed lengths, CRC, overflow.
- Add sensor drivers in `../drivers` using mocks; add motor/encoder/IMU tasks in your board crate.
- Add a target-specific binary crate with `cortex-m-rt`/`memory.x`/`.cargo/config.toml` and HIL tests (probe-rs + serial/CAN transport) when hardware is available.
