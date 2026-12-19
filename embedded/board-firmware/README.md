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

This binary intentionally contains only bring-up. For a real firmware:

1. Add `robot_firmware = { path = "../firmware-template" }` and `robot_drivers = { path = "../drivers" }`.
2. Choose a HAL (`embassy-stm32` with `stm32f411ce`, `stm32f4xx-hal`, or raw PAC) for clocks, UART DMA, timer PWM, encoder timers, SPI/I2C sensors, watchdog.
3. Wire the main loop/tasks:
   - UART RX bytes → `robot_firmware::protocol::FrameParser` → `RoverApp::handle_setpoint/arm/disarm`;
   - `WheelController` (from `robot_firmware::control`, backed by `embedded_sim` no_std math) + encoder feedback → `MotorPair<SetDutyCycle>` duties;
   - `RoverApp::tick(now_ms)` each 1 ms timer tick (lease timeout/zero safety), `Odometry`/`Heartbeat`/`Fault` frames out over UART/CAN;
   - `robot_drivers::{as5600, mpu6050, icm42688}` for sensors;
   - independent watchdog + hardware e-stop/motor-enable pull-downs.
4. Keep wheels off the ground and current-limited for first tests; see [`../02_embedded_rust_deep_dive.md`](../02_embedded_rust_deep_dive.md) and [`../firmware-template/README.md`](../firmware-template/README.md).
