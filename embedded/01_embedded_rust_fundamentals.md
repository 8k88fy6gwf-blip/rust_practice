# 01 — Embedded Rust Fundamentals

This document builds the mental model you need before writing firmware: what a microcontroller actually is, how Rust runs without an operating system, how the embedded crates are layered, how to cross-compile and debug, and how to write your first programs in PAC, RTIC, and Embassy styles.

---

## 1. What a microcontroller is (from the program's point of view)

A microcontroller (MCU) is a CPU + flash (code storage) + SRAM (data) + a set of **memory-mapped peripherals** (GPIO, timers, UART, I2C, SPI, ADC, CAN, DMA, …) connected on a bus/silicon. Unlike a Linux process:

- There is **no OS**, no virtual memory, no page faults, no threads/processes unless you build scheduling yourself.
- Code runs from **flash** (or is copied to RAM); `.data`/`.bss` initialization is done by startup code before `main`.
- RAM is often **4 KB–1 MB**; flash **32 KB–2 MB** (some ESP32/H7 parts have more/PSRAM/external flash).
- Peripherals are controlled by reading/writing **registers** at fixed addresses. A register write can start a motor, enable a clock, or fire an interrupt — order and timing matter.
- **Interrupts** asynchronously divert execution to handlers (ISRs). Data shared between an ISR and main code needs careful synchronization.
- **DMA** can move bytes between peripherals/memory without CPU involvement, which is essential for high-rate SPI/I2C/UART/ADC and for not missing deadlines.
- **Clocks** are configurable: CPU frequency, bus clocks, peripheral clock enables (`RCC` registers on STM32). Nothing works until its peripheral clock is enabled.
- Power can be gated: low-power modes (sleep/stop/standby) turn off clocks/regulators; wake sources include interrupts, RTC, timers.

### 1.1 Typical boot sequence

```text
reset vector → startup code (cortex-m-rt) → copy .data, zero .bss → runtime init
→ main() → configure clocks → configure pins/peripherals → loop / scheduler
```

On Cortex-M, `cortex-m-rt` (or a vendor runtime such as `esp-hal`'s startup) provides the vector table, `Reset` handler, memory initialization, and calls `#[entry] fn main() -> !`. Panics call a `#[panic_handler]` you must provide in `no_std`.

### 1.2 Memory map and linker script

Every MCU has a fixed memory map, e.g. STM32F401:

- `FLASH` at `0x0800_0000` (512 KB)
- `RAM` at `0x2000_0000` (96 KB)
- peripheral registers at `0x4000_0000+` (AHB/APB buses)

`cortex-m-rt` uses `memory.x` (linker script fragment) to place `.vector_table`, `.text`, `.rodata` in flash and `.data`, `.bss`, `.stack` in RAM. If your binary exceeds flash/RAM, the linker fails with a region overflow — that is your size budget alarm. `flip-link` can place the stack below RAM so stack overflows trigger a clean hard fault instead of corrupting data; `cargo size`/`cargo bloat` show where bytes go.

---

## 2. `no_std`, `core`, `alloc`, `std`

Rust's standard library is split into layers:

| Layer | What it provides | Availability on MCU |
|---|---|---|
| `core` | `Option`, `Result`, iterators, slices, `fmt`, traits, atomics (target-dependent), math intrinsics | Always available (`no_std` uses `core`) |
| `alloc` | `Box`, `Vec`, `String`, `Rc`, `BTreeMap` — requires a global allocator | Optional: provide an allocator over a fixed heap (e.g., `embedded-alloc`, `linked_list_allocator`) or use `heapless` instead |
| `std` | Files, threads, network, `HashMap` (randomized), time, OS integration, panic unwinding | Not available on bare metal; available on Linux SBC/desktop |

A minimal `no_std` firmware crate:

```rust
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;       // provides #[panic_handler] -> loop {}
use cortex_m as _;         // links the runtime / vector table

#[entry]
fn main() -> ! {
    loop {
        // tick / sleep / do work forever
    }
}
```

Key rules:
- `#![no_main]` because the Rust `main` ABI expects an OS; the runtime's `#[entry]` becomes the reset handler target.
- Exactly **one** `#[panic_handler]` in the final binary (usually from `panic-halt`, `panic-probe`, `panic-itm`, or custom).
- `cargo` must link the runtime crate (`cortex-m-rt`, `riscv-rt`, or vendor runtime) so the vector table and startup symbols exist.
- `core` has no `f32::sin/cos/sqrt/exp` on many targets (they are in `std` or require `libm`/`micromath`/compiler-builtins features). On MCUs with an FPU, basic arithmetic is hardware; trig/exp/log need `libm` or approximations.
- Floats: Cortex-M4F/M7/M33 have single-precision FPUs (`f32` fast, `f64` software/slow). Cortex-M0/M0+/M3 and RP2040 (M0+) have no FPU — prefer integers/fixed-point in hot paths or accept soft-float costs. `f32` is usually the default choice for control math.

### 2.1 So when do I use `std`?
- On a **Linux SBC** (Raspberry Pi, Jetson, x86 robot PC) or desktop simulator/visualizer/ROS 2 host, use full `std` (and async Tokio, `nalgebra`, `rclrs`, etc.).
- On an **MCU**, stay `no_std`; if you truly need dynamic allocation, bring a controlled allocator and avoid it in ISRs/control loops.
- A **hybrid** is normal: `#![cfg_attr(not(test), no_std)]` lets the same algorithm crate compile `no_std` on target and use `std` for host tests/tools.

---

## 3. Targets, toolchains, and cross-compilation

Embedded targets are named by architecture + ABI + FPU. Common ones:

| Target triple | Typical hardware | Notes |
|---|---|---|
| `thumbv7em-none-eabihf` | STM32F4/F7/G4/H7, nRF52 (Cortex-M4F/M7F) | Hardware `f32` FPU; `eabihf` = hard-float ABI |
| `thumbv7em-none-eabi` | Cortex-M4/M7 without FPU use | Soft-float ABI |
| `thumbv6m-none-eabi` | RP2040, Cortex-M0/M0+ | No FPU, no atomics CAS on M0+ (use `portable-atomic` / critical sections) |
| `thumbv8m.main-none-eabihf` | Cortex-M33 (nRF53, STM32U5, RP2350) | TrustZone-capable |
| `riscv32imac-unknown-none-elf` | ESP32-C3/C6, CH32V, GD32VF | RISC-V; `esp-hal`/`esp-idf-hal` variants |
| `xtensa-esp32s3-none-elf` | ESP32-S3 | Needs Espressif toolchain (`espup`) or `esp-idf` |
| `aarch64-unknown-linux-gnu` | Raspberry Pi 4/5, Jetson | Full `std`; robotics host |

Setup for a Cortex-M board (STM32/RP2040/nRF):

```bash
rustup target add thumbv7em-none-eabihf        # or thumbv6m-none-eabi for RP2040
cargo install probe-rs-tools --locked          # flash/run/debug/RTT
cargo install flip-link                        # stack overflow protection
cargo install cargo-binutils                   # cargo size / objdump wrappers
rustup component add llvm-tools-preview
```

For ESP32-C3/C6 (RISC-V) with `esp-hal`, add the RISC-V target and install `espflash`; for ESP32/S2/S3 (Xtensa) install `espup` for the Xtensa toolchain or use `cargo espflash`/`esp-idf-hal`. Always check the board's HAL README for the current target and flashing command — embedded toolchains change faster than desktop Rust.

Typical `.cargo/config.toml` for a Cortex-M project:

```toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F411CEUx"

[env]
DEFMT_LOG = "info"
```

(For RP2040: target `thumbv6m-none-eabi`, runner `probe-rs run --chip RP2040`; for ESP32-C3: `riscv32imc-unknown-none-elf` + `cargo espflash flash --monitor`.)

### 3.1 Build, flash, debug loop

- `cargo build` / `cargo run` (with runner configured) compiles, flashes, resets, and may attach RTT logs.
- `probe-rs run --chip <chip>` works with ST-Link, CMSIS-DAP, J-Link, Black Magic Probe, and RP2040 (debug probe) — one tool for most boards.
- `probe-rs attach`, GDB via `probe-rs gdb`, `defmt`/RTT logging, and SWO/ITM are your debugger; `panic-probe` prints panic messages over RTT/defmt.
- **Logic analyzer / oscilloscope:** for PWM, UART, I2C/SPI, encoder edges, and control-loop timing, a ~$10–30 USB logic analyzer (or Saleae/DSLogic) is as important as the debugger. Toggle a GPIO at loop start/end to measure loop time and jitter.
- **Semihosting** (if enabled) halts the CPU on each I/O operation — never use it in timing-sensitive code; prefer RTT/defmt.

### 3.2 Common build errors

| Symptom | Likely cause / fix |
|---|---|
| `cannot find linker script memory.x` | Missing `memory.x` in project root + `build.rs` printing `link-arg=-Tmemory.x` / `link-search` |
| `region FLASH overflowed` / `RAM overflowed` | Binary too big or large static buffers; use `cargo size`/`cargo bloat`; move buffers/DMA to right sections |
| `undefined reference to Reset` / no vector table | Runtime crate not linked/initialized; check `cortex-m-rt` dependency + `#[entry]` |
| `the global allocator may not be used with no_std` | You used `Vec`/`String` without `extern crate alloc` + `#[global_allocator]`, or a dependency enables `std` |
| `duplicate lang item panic_impl` | Two panic handlers linked (e.g., `panic-halt` + `panic-probe`) |
| `can't find crate for std` | Dependency has default `std` feature enabled; use `default-features = false` / `no_std` features |
| `HardFault` at startup | Clock/pin/linker/stack misconfig; attach debugger, inspect `SCB->CFSR/HFSR/MMFAR/BFAR`, check stack size and `flip-link` |
| `probe-rs` permission error (Linux) | udev rules for your probe; add user to `plugdev`/install vendor udev rules |
| `Error: no probe was found` | Cable/power/debug pins (SWDIO/SWCLK/GND/3V3), chip held in reset, or wrong `--chip` |

---

## 4. The embedded crate stack: PAC, HAL, BSP, traits

Rust's embedded ecosystem deliberately separates concerns:

```text
Board crate / BSP      (pin names, LEDs, board init, external chips)
        │
HAL crate              (stm32f4xx-hal, embassy-stm32, esp-hal, rp2040-hal, nrf52840-hal)
  • safe typed API: configure pins as alternate functions, clocks, timers, I2C/SPI/UART,
    PWM, ADC, DMA, interrupts
        │
PAC crate              (stm32f4, esp32c3, rp2040-pac) — register blocks generated from SVD
        │
cortex-m / riscv       (core peripherals: NVIC, SysTick, SCB, MPU, intrinsics)
embedded-hal           (platform-agnostic traits implemented by HALs & drivers)
```

- **PAC (Peripheral Access Crate):** raw register blocks with typed fields (e.g., `stm32f4::stm32f411::Peripherals::take()`), `read()`, `write()`, `modify()`. Vendor-generated; low-level but safe-ish; you manage ownership/state. `unsafe` `Steal::steal()` exists — avoid unless you understand the aliasing consequences.
- **HAL (Hardware Abstraction Layer):** wraps the PAC with safe, typed APIs: `gpioa.pa5.into_push_pull_output()`, `i2c1`, `timer`, clock config, DMA streams. Usually takes ownership of PAC peripherals and uses **typestate** to track pin/clock configuration at compile time.
- **BSP / board crate:** fixed board (e.g., `nucleo-f411re`), exports named pins/LEDs/buttons and board init.
- **Generic driver crates** (`embedded-hal` ecosystem): e.g., `mpu6050`, `ssd1306`, `vl53l0x`, `tmc2209`, `as5600` — generic over `embedded-hal` traits so they work on any HAL.
- **`embedded-hal` traits (v1.0):** the contracts between HALs and drivers:
  - `digital::{InputPin, OutputPin, StatefulOutputPin}` (pin errors via `ErrorType`)
  - `delay::DelayNs` (`delay_ns/us/ms`)
  - `spi::{SpiBus, SpiDevice}` (bus vs chip-select device; `SpiDevice::transaction` controls CS)
  - `i2c::I2c` (`read`, `write`, `write_read`, `transaction`)
  - `pwm::SetDutyCycle`; `adc::OneShot`/`Channel`
  - `serial` moved to `embedded-io` (`Read`/`Write`/`ReadReady`/`WriteReady`), `embedded-io-async` for async
  - `embedded-hal-async` mirrors blocking traits with `async fn`; `embedded-hal-bus` provides `RefCell`/`Mutex`-based shared buses (`SpiDevice` sharing, `I2c` sharing)
  - `nb` (`nb::Result<T, E>`) for non-blocking/`WouldBlock` style APIs; `embedded-storage` for flash/EEPROM; `embedded-nal`/`embedded-nal-async` for network sockets.
- **Async runtime crates:** `embassy-executor`, `embassy-time`, `embassy-sync`, `embassy-stm32`/`embassy-rp`/`embassy-nrf`/`embassy-net`/`embassy-usb`; **RTIC** (real-time interrupt-driven concurrency framework built on Cortex-M NVIC + static priorities).
- **Foundational crates:** `critical-section`, `portable-atomic`, `heapless` (fixed-capacity `Vec`/`String`/`Deque`/`IndexMap`), `static_cell` (safe `&'static` statics), `fugit` (duration/frequency types), `defmt` (deferred formatting logging), `panic-probe`, `panic-halt`, `probe-rs`, `cortex-m`, `cortex-m-rt`, `cortex-m-semihosting`, `bitflags`, `embedded-hal-mock` (testing drivers without hardware).

### 4.1 Choosing HAL vs Embassy HAL vs vendor SDK
- **`embassy-stm32` / `embassy-rp` / `embassy-nrf` / `embassy-time`:** async HAL with runtime included; great default for new projects wanting async, timers, networking, USB.
- **Traditional HAL (`stm32f4xx-hal`, `rp2040-hal`, `esp-hal`, `nrf52840-hal`):** blocking/`nb` style APIs, often generated from the same PAC; combine with RTIC or bare interrupts. `esp-hal` also has blocking APIs and integrates with Embassy.
- **Vendor SDK (ESP-IDF via `esp-idf-sys`/`esp-idf-hal`, STM32Cube via bindings):** more existing C drivers/RTOS; heavier; useful for Wi-Fi/BLE stacks or existing vendor code. You may mix C drivers with Rust via FFI.
- **Bare PAC:** only for learning, tiny bring-up, or when no HAL exposes a register/peripheral feature; still safe if encapsulated.

---

## 5. First programs

> Version note: embedded crate APIs evolve (especially Embassy/`esp-hal`/`rp2040-hal`). The snippets below show the *shape* and important concepts; match exact module paths/features to the crate docs for the version in your `Cargo.toml`.

### 5.1 Bare PAC blink (STM32F4-style, blocking)

```rust
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f4xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();          // owning the peripherals once
    let cp = cortex_m::Peripherals::take().unwrap();     // SysTick etc.
    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.sysclk(84.MHz()).freeze();     // configure clocks
    let gpioc = dp.GPIOC.split();
    let mut led = gpioc.pc13.into_push_pull_output();    // typestate pin
    let mut delay = cp.SYST.delay(&clocks);
    loop {
        led.set_high();
        delay.delay_ms(500u32);
        led.set_low();
        delay.delay_ms(500u32);
    }
}
```

Concepts to notice: `Peripherals::take()` is a singleton (`Option` so you cannot alias peripherals); `split()` gives pins; `into_push_pull_output()` consumes an unconfigured pin and returns a configured output pin (typestate); clock config is owned/frozen before use; `#[entry]` is `-> !`.

### 5.2 Embassy async blink

```rust
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use embassy_stm32::gpio::{Level, Output, Speed};
use panic_probe as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    let mut led = Output::new(p.PC13, Level::Low, Speed::Low);
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }
}
```

Embassy gives you an executor and interrupt-driven timers; `.await` yields to other tasks instead of busy-waiting. Multiple `#[embassy_executor::task]` functions can run concurrently cooperatively; see [`02_embedded_rust_deep_dive.md`](02_embedded_rust_deep_dive.md).

### 5.3 RTIC blink

```rust
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f4xx_hal::{pac, prelude::*};

#[rtic::app(device = stm32f4xx_hal::pac, dispatchers = [TIM2])]
mod app {
    use super::*;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: stm32f4xx_hal::gpio::gpioc::PC13<
            stm32f4xx_hal::gpio::Output<stm32f4xx_hal::gpio::PushPull>,
        >,
    }

    #[init]
    fn init(_: init::Context) -> (Shared, Local) {
        let dp = pac::Peripherals::take().unwrap();
        let cp = cortex_m::Peripherals::take().unwrap();
        // ... clocks / split as above ...
        rtic::pend(stm32f4xx_hal::pac::Interrupt::TIM2);
        todo!()
    }

    // #[task(binds = TIM2, local = [led])] fn tick(...) { ... }
}
```

(That skeleton is intentionally partial; RTIC's full configuration depends heavily on device/features — the key idea is `#[shared]` resources with priority ceilings and `#[local]` resources owned by one task, all checked at compile time.)

---

## 6. Memory, static allocation, and panics

### 6.1 Prefer static/heapless allocation
On MCU `no_std`, avoid `Vec`/`String` unless you have a clear allocator plan. Use:

- Fixed buffers: `[u8; 256]`, `&mut [u8]` slices.
- `heapless::{Vec, String, Deque, IndexMap, FnvIndexMap}` — fixed capacity, no allocator, returns `Err` when full.
- `static_cell::StaticCell<T>` or `static mut` + `UnsafeCell` wrappers to obtain `&'static mut` buffers for DMA/tasks safely.
- `embassy_sync`/`rtic` static resources for shared state.
- `defmt` formatting writes directly over RTT; avoid `format!`/`alloc::format!` in ISRs/hot paths.

When you *must* allocate (e.g., networking stack on larger MCU), use an allocator crate (`embedded-alloc`, `tlsf`, `linked_list_allocator`) with a statically reserved arena, monitor free memory, and never allocate in interrupt context. Fragmentation and OOM panics are real failure modes.

### 6.2 Stack sizing
- The main stack size is set in `memory.x` (e.g., `_stack_start`/`.stack` region). Deep call chains, large local arrays, `format!`, recursion, and async futures (which store state in task storage) all consume stack/static RAM.
- With `flip-link`, the stack grows downward toward a hardware fault boundary rather than into `.bss`; combine with `cargo-call-stack` static analysis and stack painting/fill patterns in debug builds.
- Avoid large arrays on the stack in ISR paths; use static/DMA buffers and pass slices.
- Async task futures are stored inside the `Task` storage (static allocation by the executor); large futures at an `.await` point consume that RAM — keep async functions small, box large futures on `alloc` if available, or split tasks.

### 6.3 Panic strategies
- `panic-halt`: loop forever. Simple; bad for robots (motors keep running!).
- `panic-probe`: log via `defmt`/RTT and halt. Great for development; still halts.
- `panic-abort` + custom `#[panic_handler]`: put the robot in a **safe state** (disable motor outputs, engage brakes) then log/reset. On robots, your panic handler or a high-priority fault handler should cut actuator power; also use an external hardware emergency stop.
- `panic=abort` is the default/only supported behavior on most bare-metal targets (unwinding is unavailable); no `catch_unwind` for recovery. Design for fail-safe.

### 6.4 Interrupt fundamentals

- **NVIC** manages interrupts on Cortex-M: enable, pending, priority (lower number = higher priority on most Cortex-M; check architecture), preemption. Keep ISRs short: read/clear flags, push to a queue/signal a task, return. Do long work in main/task context.
- **Shared data:** ISR ↔ main requires `static` data with interior mutability and synchronization:
  - `AtomicBool`/`AtomicU32` from `portable-atomic` (for M0+/RISC-V without native CAS, `portable-atomic` emulates with critical sections) with proper `Ordering` (`Release` in producer, `Acquire` in consumer).
  - `critical_section::with(|cs| ...)` disables interrupts briefly to access a `RefCell`/`Mutex<CriticalSectionRawMutex, RefCell<T>>`; keep critical sections tiny (microseconds) so latency stays bounded.
  - `Mutex<ThreadModeRawMutex, ...>` in Embassy when only thread-mode tasks access it.
  - Never hold a blocking lock in an ISR or spin waiting on another context.
- **Volatile/MMIO:** hardware registers can change without the compiler knowing; access via the HAL/PAC (which use `read_volatile`/`write_volatile` and proper memory barriers). Don't cast arbitrary addresses to `&mut T` unless you understand aliasing/volatile rules; `unsafe` MMIO wrappers must prevent the compiler from optimizing accesses away or reordering them across barriers.
- **`static mut` is unsafe** (and discouraged): use `StaticCell`, `Mutex<RefCell<...>>`, atomics, or RTIC/Embassy resources instead.

---

## 7. Board bring-up checklist

1. **Power:** correct voltage (3.3 V logic; 5 V only on 5V-tolerant pins), common ground, decoupling caps, current available.
2. **Debug connection:** SWDIO/SWCLK (or RP2040 SWD), GND, target voltage; `probe-rs list`, udev rules.
3. **Target configured:** `.cargo/config.toml` target + runner; `memory.x` matches exact chip (flash/RAM).
4. **Minimal blink:** confirm toolchain/clock/GPIO; measure with LED or scope.
5. **Logging/panic:** `defmt` + `panic-probe` working; verify panic shows a message and (robot!) actuator safe state.
6. **Clock tree:** CPU/bus/peripheral clocks match assumptions; baud rates/timer periods derived from real clocks (`fugit` types/`Hertz`).
7. **Size + stack:** `cargo size`, `cargo bloat`, `flip-link`, stack headroom.
8. **Failure modes:** watchdog enabled and fed only when healthy; brownout on motor start tested; reset cause readable (`cortex_m::peripheral::SCB` reset reason / `PWR` flags).

---

## 8. Exercises (do these before moving on)

1. **No-hardware sanity:** in `embedded/sim`, run `cargo test`, then add a test for `Pid` that checks output is clamped and integral does not wind up during 10 s of saturation.
2. **Blinky variants:** blink an LED at 1 Hz using (a) a blocking delay, (b) a hardware timer interrupt, (c) Embassy `Timer`, (d) RTIC task. Toggle a second GPIO around the loop body and measure with a logic analyzer/probe.
3. **Button + debounce:** read a button with pull-up, implement a 20 ms debounce state machine without blocking (no `delay_ms` inside the input read), and toggle LED on press. Count bounces with a logic analyzer.
4. **UART echo shell:** implement non-blocking line-based command parser over UART interrupt/DMA using `heapless` buffer, commands `led on`, `led off`, `ping`, invalid command handling, overflow behavior.
5. **Memory budget:** add a 1 KB ring buffer and 4 KB DMA buffer; check linker memory usage, stack usage with `flip-link`/map file; cause an intentional stack overflow in a branch and observe the fault handler.
6. **Panic → safe state:** implement a panic handler that disables a PWM/motor-enable pin and logs a `defmt` error, then trigger `panic!()` via a command.
7. **Choose a board:** write a one-page hardware decision note comparing RP2040, STM32G4, ESP32-C3, and a Linux Pi + MCU combo for a differential-drive robot. Justify with timing, peripherals, connectivity, power, and tooling.

Next: [`02_embedded_rust_deep_dive.md`](02_embedded_rust_deep_dive.md) — ownership-driven hardware APIs, async/RTIC, DMA, real-time design, testing, and safety.
