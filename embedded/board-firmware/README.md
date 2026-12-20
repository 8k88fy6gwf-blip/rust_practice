# `board_firmware` — Flashable Bare-Metal STM32F411 Template

A minimal, genuinely flashable Cortex-M4F firmware binary using only `cortex-m`, `cortex-m-rt`, `panic-halt`, and raw MMIO (no vendor HAL), so the full boot path is visible:

- `src/main.rs` — `#![no_std] #![no_main]`, `#[entry]`, `panic-halt`, enables GPIOC clock via `RCC_AHB1ENR`, configures PC13 as push-pull output via `GPIOC_MODER`, toggles LED via `GPIOC_BSRR` (~0.5 s busy-wait at default 16 MHz HSI).
- `memory.x` — STM32F411CE map: FLASH 512K @ `0x08000000`, RAM 128K @ `0x20000000`.
- `build.rs` — writes `memory.x` to `OUT_DIR`, sets linker search path and `-Tlink.x`.
- `.cargo/config.toml` — default target `thumbv7em-none-eabihf`, `probe-rs` runner for `STM32F411CEUx`.

## Build / flash

```bash
cd embedded/board-firmware
cargo fmt --check
cargo clippy -- -D warnings
cargo build --release                    # produces target/thumbv7em-none-eabihf/release/board_firmware ELF
cargo size --release -- -A               # size breakdown (install cargo-binutils)
probe-rs run --chip STM32F411CEUx --release G target/thumbv7em-none-eabihf/release/board_firmware
# or simply `cargo run --release` with probe-rs installed + board connected
```

CI checks format, clippy, and a target build for `thumbv7em-none-eabihf` without hardware.

## Hardware notes (STM32F411CE Black Pill)

- PC13 LED is usually **active-low** (low = on); other boards differ — adjust polarity/pin.
- Clock after reset is HSI 16 MHz; the busy-wait delay is approximate. For any timing-sensitive work configure PLL/clock tree with a HAL and use hardware timers/DMA.
- SWD header: SWDIO, SWCLK, GND, 3V3 (3.3 V logic; never feed 5 V to GPIO). Connect a probe (ST-Link/CMSIS-DAP/Black Magic) and udev rules if needed.
- If using a different MCU (STM32F401/F405/F407, RP2040, nRF, ESP32), update `memory.x`, register addresses, target triple, and runner chip name.

## Integrating the robot core

`src/robot.rs` compiles and links an integrated firmware core into this binary:

- `robot_firmware::protocol::FrameParser` parses host COBS+CRC frames (`Setpoint`, `Arm`, `Disarm`);
- `robot_firmware::app::RoverApp` enforces arming, command lease/timeouts, slew and limits;
- `robot_firmware::control::WheelController` turns body twist into wheel duties;
- `embedded_sim::kinematics::Pose2D` integrates odometry from measured wheel speeds;
- `robot_firmware::protocol::encode_message` emits `Odometry` / `Heartbeat` frames;
- `read_absolute_angle<I2C>` wraps `robot_drivers::as5600` for any `embedded-hal` I2C bus.

`main.rs` ticks this core each blink loop so the integration stays build-checked. For real hardware:

1. Choose a HAL (`embassy-stm32` with `stm32f411ce`, `stm32f4xx-hal`, or raw PAC) for clocks, UART DMA, timer PWM, encoder timers, SPI/I2C sensors, watchdog.
2. In the main loop/tasks:
   - UART RX bytes → `core.handle_host_bytes(&bytes, now_ms)`;
   - timer 1 ms tick: read encoders/sensors, call `core.tick(now_ms, left_m_s, right_m_s, dt_s)` and write returned duties via `MotorPair<SetDutyCycle>`;
   - encode telemetry with `core.encode_odometry(&mut buf)` / `core.encode_heartbeat(now_ms, &mut buf)` and send over UART/CAN;
   - read steering/joint encoders with `read_absolute_angle(i2c)` (see `robot_drivers::{as5600, mpu6050, icm42688, vl53l0x, tmc2209}`).
3. Keep wheels off the ground and current-limited for first tests; see [`../02_embedded_rust_deep_dive.md`](../02_embedded_rust_deep_dive.md) and [`../firmware-template/README.md`](../firmware-template/README.md).

Safety invariants stay in firmware: independent watchdog, hardware e-stop/motor-enable pull-downs, and never driving actuators from unvalidated host frames.
