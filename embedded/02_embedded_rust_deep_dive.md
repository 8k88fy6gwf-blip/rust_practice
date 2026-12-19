# 02 — Embedded Rust in Depth

Once blinky works, the real embedded Rust skills are: designing safe hardware abstractions with ownership and typestates, sharing data correctly across interrupts/tasks/DMA, choosing a concurrency model (bare interrupts, RTIC, Embassy), keeping timing deterministic, testing without hardware where possible, and engineering for safety.

---

## 1. Ownership as hardware safety

Rust's affine types and ownership map directly onto hardware invariants:

### 1.1 Singletons and unique ownership

- `Peripherals::take()` returns `Option<Peripherals>` once; after that it returns `None`. This prevents two pieces of code from independently configuring the same UART/timer/clock.
- Moving a `Pin` into a driver transfers exclusive control; the borrow checker prevents using a pin for two peripherals simultaneously.
- Splitting a port (`gpioc.split()`) creates one owner per pin type; you cannot create two handles to the same physical pin (except through explicit, carefully documented `unsafe`/`Steal`).

### 1.2 Typestate: configuration in the type system

HALs encode pin/peripheral state in generic type parameters so invalid sequences don't compile:

```rust
// Conceptual typestate (simplified shape used by many HALs)
let pin = gpioc.pc13;                             // PC13<Unconfigured>
let out = pin.into_push_pull_output();            // PC13<Output<PushPull>>
let inp = out.into_floating_input();              // PC13<Input<Floating>> — old typestate gone
```

Beyond pins:
- Pin **alternate functions** (`into_alternate::<7>()` / `into_af7_push_pull`) ensure you pick a valid AF and speed before a peripheral uses it.
- **I2C/SPI/UART types** enforce configuration (baud, mode, pins) before read/write methods exist.
- **Clock config** consumed to freeze clocks; peripheral constructors require the right clock/register block.
- **Typestate state machines** are excellent for robot modes too: `Robot<Idle>`, `Robot<Armed>`, `Robot<Fault>` with only valid transitions (e.g., can't command motors from `Fault` without explicit reset).

Trade-off: typestate increases type complexity and code size/complexity; use it at API boundaries where misuse is dangerous (pin muxing, motor arming, calibration state), not everywhere.

### 1.3 Driver ownership patterns

- Store HAL peripherals inside your driver struct, borrow them mutably for operations (`&mut self`), or borrow traits (`&mut impl SpiDevice`) for testability.
- Use `embedded-hal` traits in bounds so drivers work on any HAL and can be tested with mocks.
- Don't hide ownership of shared buses inside multiple drivers; see bus sharing below.

---

## 2. The `embedded-hal` 1.0 trait model

`embedded-hal` defines blocking hardware traits; `embedded-hal-async` mirrors them for async; `embedded-hal-bus` provides adapters for sharing.

| Trait area | Key traits (v1.0) | Notes |
|---|---|---|
| Digital I/O | `InputPin::is_high/is_low`, `OutputPin::set_high/set_low/set_state`, `StatefulOutputPin` | All via `ErrorType`; `toggle` on stateful pins |
| Delay | `delay::DelayNs` (`delay_ns/us/ms`) | Blocking busy-wait or timer-based; fine for init timing, avoid in tasks |
| SPI | `spi::SpiBus`, `spi::SpiDevice` | `SpiDevice` owns chip-select semantics (`transaction`); `SpiBus` is raw bus; ops: `read`, `write`, `transfer`, `transfer_in_place` |
| I2C | `i2c::I2c` (`read`, `write`, `write_read`, `transaction`) | Address mode generic (`SevenBitAddress` default, `TenBitAddress`) |
| PWM | `pwm::SetDutyCycle` | `set_duty_cycle`, `max_duty_cycle`, fraction helpers |
| ADC | `adc::OneShot` / `adc::Channel` | Render sample; calibration/averaging left to HAL/driver |
| GPIO/SPI/I2C errors | `ErrorType::Error`, `ErrorKind` | Generic drivers should propagate or map errors |

Serial moved to `embedded-io` (`Read`, `Write`, `ReadReady`, `WriteReady`) and `embedded-io-async` for async; `embedded-storage` covers NOR flash/EEPROM-like block storage; `embedded-nal`/`embedded-nal-async` cover network stacks; `embedded-can` covers CAN frames/controllers.

### 2.1 Writing a generic blocking driver

```rust
use embedded_hal::i2c::I2c;

pub struct MyImu<I2C> {
    i2c: I2C,
    addr: u8,
}

#[derive(Debug)]
pub enum ImuError<E> {
    Bus(E),
    InvalidChip(u8),
}

impl<I2C, E> MyImu<I2C>
where
    I2C: I2c<Error = E>,
{
    pub fn new(i2c: I2C, addr: u8) -> Self {
        Self { i2c, addr }
    }

    pub fn read_chip_id(&mut self) -> Result<u8, ImuError<E>> {
        let mut buf = [0u8; 1];
        self.i2c
            .write_read(self.addr, &[0x75], &mut buf) // WHO_AM_I register example
            .map_err(ImuError::Bus)?;
        if buf[0] == 0x70 || buf[0] == 0x68 {
            Ok(buf[0])
        } else {
            Err(ImuError::InvalidChip(buf[0]))
        }
    }

    pub fn read_accel(&mut self) -> Result<[i16; 3], ImuError<E>> {
        let mut raw = [0u8; 6];
        self.i2c
            .write_read(self.addr, &[0x3B], &mut raw) // register layout example
            .map_err(ImuError::Bus)?;
        Ok([
            i16::from_be_bytes([raw[0], raw[1]]),
            i16::from_be_bytes([raw[2], raw[3]]),
            i16::from_be_bytes([raw[4], raw[5]]),
        ])
    }
}
```

Design notes:
- **No allocation:** use fixed arrays/slices; return fixed-size measurements; let caller provide buffers for larger transfers.
- **Register constants** as a private module/enum; document bitfields and reset values.
- **Errors:** typed enum preserving bus error + protocol-specific errors (`InvalidChip`, `Timeout`, `NotCalibrated`).
- **Async variant:** either make a second impl using `embedded_hal_async::i2c::I2c` with identical logic (or a macro/generic over a small internal trait) — keep API consistent.
- **Calibration/units:** convert raw counts to `Vec3`/typed newtypes (`Acceleration`, `AngularRate`) once; store offsets/scale; expose `bias()`/`calibrate()` routines.
- **Timeouts:** `embedded-hal` blocking bus ops can hang on a stuck bus; some HALs have timeouts, or implement retries with delays/bus recovery (e.g., 9 I2C clock pulses) in the application layer.
- **Test with mocks:** implement a `MockI2c` in tests (or use `embedded-hal-mock`) that returns register bytes and records transactions; verify parsing, endianness, error paths, retries.

### 2.2 Bus sharing: `SpiDevice` vs `SpiBus`, `RefCell`/`Mutex`
Multiple chips often share one SPI bus with separate CS pins, or several devices share I2C.
- Use `embedded-hal-bus::spi::ExclusiveDevice` to create per-device `SpiDevice` handles from a bus + CS `OutputPin`. For multiple drivers each needing `&mut SpiDevice`, share via `RefCell<ExclusiveDevice<...>>` (single-threaded) + `SpiDevice` blanket impls for `RefCell`, or `Mutex<RawMutex, RefCell<...>>`.
- For concurrent tasks/interrupts, wrap shared bus in an async `Mutex` (Embassy) or RTIC shared resource; beware holding a bus lock across long waits and keep transactions small to bound latency.
- `embedded-hal-bus` provides `CriticalSectionDevice`/`MutexDevice`/`RefCellDevice` etc.; check the crate version for exact names.
- **Sharing an I2C bus** similarly via `RefCell`/`Mutex` + `I2c` forward impls, or a bus manager that performs transactions through one owner.

---

## 3. Interrupts, critical sections, atomics, and DMA

### 3.1 Shared state patterns

| Context pair | Recommended mechanism |
|---|---|
| Main ↔ ISR, single simple flag/counter | `AtomicBool` / `AtomicU32` (`portable-atomic` for M0+/RISC-V), `Ordering::Release`/`Acquire` |
| Main ↔ ISR, compound struct | `critical_section::with` around `RefCell` access; or double-buffer/queue; keep critical section minimal |
| Multiple async tasks (same priority, thread mode) | `embassy_sync::{Mutex, Signal, Channel, Watch}` with appropriate raw mutex |
| ISR → task (Embassy) | `Signal`/`Channel`/`Waker`; interrupt executor for high priority |
| RTIC tasks | `#[shared]` resources with priority ceilings; `#[local]` resources |
| DMA buffer | `'static` buffer, ownership moves from CPU to DMA and back; careful fences/invalidate caches |

**Do not** put a `RefCell` in a `static` without a critical section/mutex wrapper — it is UB (data race) if accessed from two contexts. `static mut` is similarly unsafe; use `StaticCell`/atomics/critical sections/framework resources.

### 3.2 Critical sections and latency
`critical-section` gives a platform-agnostic `critical_section::with(|cs| ...)` that disables interrupts (or takes a lock on multi-core/RTOS targets). Each critical section adds interrupt latency; keep them to a few loads/stores or short arithmetic, never I2C/SPI/formatting/logging. If two cores (RP2040/ESP32 dual-core), critical sections use hardware spinlocks/multicore-aware implementation; cross-core data needs appropriate atomics/critical sections.

### 3.3 Atomics and memory ordering
- Use `Ordering::Release` when publishing data (write payload, then release-store flag/counter) and `Ordering::Acquire` when consuming (acquire-load flag, then read payload). On single-core Cortex-M, compiler ordering still matters (MMIO/DMA interplay); use volatile/PAC accessors and fences appropriately.
- `Relaxed` is only for independent counters/flags where no data visibility edge is needed (e.g., statistics).
- `portable-atomic` provides atomics beyond target support (no CAS on thumbv6m); enable its `critical-section` feature.

### 3.4 DMA: moving without the CPU

DMA engines copy between peripherals and RAM (UART TX/RX, SPI, ADC, PWM waveforms, memory-to-memory). Rust's rules matter:
- DMA reads/writes memory asynchronously; the compiler/borrowck does not know. You must ensure the buffer is valid, not moved/reallocated, and not accessed by CPU while DMA owns it (except in documented half-transfer/double-buffer patterns).
- Use `'static` buffers (`StaticCell<[u8; N]>`, `#[repr(align(32))]` if cache line alignment matters) and pass ownership/borrow with clear start/stop API that returns the buffer after completion/cancel.
- **Cache coherency:** on MCUs with D-cache (STM32H7, some ESP32/RP2350), CPU cache and DMA memory must be cleaned/invalidated around transfers, and buffers aligned to cache lines; HALs usually expose cache-clean/invalidate helpers or use non-cacheable regions. Skipping this produces stale/garbled data that appears random.
- **Half-transfer / circular DMA:** used for audio, ADC sampling, motor PWM updates, high-rate IMU streams. With interrupts on transfer-complete/half-complete, keep processing fast or double-buffer.
- **DMA races:** disable the stream/channel and wait for completion before reusing the buffer; check error flags (transfer error, FIFO error, direct mode) and abort/recover.
- **PWM via DMA:** e.g., WS2812 timing (or use RP2040 PIO), stepper step pulses, DShot frames.

### 3.5 Safe encapsulations (`unsafe` policy)
Application code should aim for `#![deny(unsafe_code)]`; confine `unsafe` to:
- register/PAC wrappers (ideally vendor-generated crates),
- DMA/FFI types with documented safety invariants,
- interrupt vector/static resource initialization if not handled by framework.
Every `unsafe` block needs a `// SAFETY:` comment stating the invariant (aliasing, validity, lifetime, alignment, thread/interrupt context). Use `cargo-geiger` to monitor dependency unsafe, and Miri on host-testable logic. Unsafe code should be reviewed and tested harder than safe code.

---

## 4. Embedded async: Embassy vs RTIC vs bare interrupts

### 4.1 Embassy (async/await on MCU)

Embassy provides:
- an executor (`#[embassy_executor::main]`, `#[embassy_executor::task]`, `Spawner::spawn`),
- interrupt-driven timers (`embassy_time::{Timer, Instant, Duration}`),
- async HALs (`embassy-stm32`, `embassy-rp`, `embassy-nrf`, `embassy-net`, `embassy-usb`, `embassy-sync`),
- `select`, `join`, channels (`Channel`, `Signal`, `Watch`, `PubSubChannel`), async `Mutex`.

```rust
use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer, Instant};

static EMERGENCY_STOP: Signal<CriticalSectionRawMutex, ()> = Signal::new();

#[embassy_executor::task]
async fn control_loop() {
    let mut next = Instant::now();
    loop {
        next += Duration::from_micros(2_000); // fixed 500 Hz cadence
        // 1. read sensors / update state
        // 2. run controller
        // 3. write actuators
        Timer::at(next).await; // maintains cadence without drift
    }
}

#[embassy_executor::task]
async fn safety_monitor() {
    loop {
        Timer::after(Duration::from_millis(10)).await;
        if EMERGENCY_STOP.try_take().is_some() {
            // disable motors, latch fault
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    spawner.spawn(control_loop()).unwrap();
    spawner.spawn(safety_monitor()).unwrap();
    // main can sleep/run low-priority work
    loop { Timer::after(Duration::from_secs(1)).await; }
}
```

Patterns and pitfalls:
- **Cooperative scheduling:** an async task only yields at `.await`. Long CPU work (floating-point matrix math, blocking sensor waits without async) delays all tasks at that priority. Break work into steps or offload to lower-priority/interrupt executor.
- **Fixed cadence:** use `Timer::at(next)` and advance `next += period` to avoid drift; if a deadline is missed, log/jitter-monitor and resync carefully (don't accumulate catch-up bursts).
- **Interrupt priorities in Embassy:** tasks on the main executor run in thread mode (lowest); `InterruptExecutor` can run high-priority tasks in interrupt context (`#[interrupt]` executor init) for tight control loops. Synchronize with thread-mode via atomics/signals/channels; never block in high-priority executor.
- **Cancellation safety:** `select`/timeouts can drop a future; partial bus transactions might need cleanup (RAII guards, explicit abort/reset). Know which async ops are cancel-safe.
- **Memory:** each spawned task's future lives in a `static` `Task` pool sized by `pool_size`; future size counts against RAM. Avoid huge arrays/futures in tasks.

### 4.2 RTIC (Real-Time Interrupt-driven Concurrency)

RTIC is a framework (no async/await) built around NVIC priorities and **compile-time resource ownership**:
- `#[shared]` resources are protected by priority ceilings / lock-based access; the compiler prevents deadlock/priority inversion by associating a ceiling with each resource and generating only safe access patterns.
- `#[local]` resources belong to exactly one task (no locks).
- Software tasks with `#[task(binds = ..., priority = ...)]`, `spawn`, `schedule` (monotonic timers with feature), message passing via task arguments and `rtic::Mutex`.
- Zero-cost message passing through static queues for tasks; core peripherals and interrupt priorities configured declaratively.
- Strengths: deterministic priorities, excellent for hard real-time periodic control with several interrupt-driven sensors, small code, no async state-machine complexity, static memory checks.
- Trade-offs: no async/await; sharing peripherals across tasks requires `rtic::Mutex` closures; timer scheduling/monotonic requires setup; CPU doesn't sleep automatically when idle unless you add WFI.

### 4.3 Bare interrupts + super-loop
For simple firmware: a `loop` with `wfi()` (wait for interrupt) + interrupt handlers setting flags/queues. Fine for LED/button/simple sensors; gets hard once you have multiple periodic rates, communication stacks, and blocking I/O. Use a small scheduler/timer tick, or graduate to RTIC/Embassy.

### 4.4 Choosing a concurrency model

| Need | Best fit |
|---|---|
| Hard real-time periodic control + many sensor interrupts, very predictable priorities | **RTIC** (or custom interrupts + executor/high-priority interrupt) |
| Async I/O stacks (USB, Ethernet, BLE, many timers, protocol state machines with timeouts) | **Embassy** |
| Existing HAL/blocking drivers or tiny bring-up | Bare interrupts/super-loop, optionally with RTIC tasks |
| Linux host robotics services | Tokio (see [`../projects/tokio-service/README.md`](../projects/tokio-service/README.md)) |

You can combine: Embassy low-level HAL + an interrupt executor task for the control loop; or RTIC handling control + an Embassy-style/event-driven network stack if needed. Measure and keep critical paths deterministic.

---

## 5. Real-time timing, jitter, and control-loop architecture

### 5.1 Vocabulary
- **Hard real-time:** missing a deadline is a system failure (motor current/commutation loop, flight attitude rate loop, airbag). **Soft real-time:** occasional deadline miss degrades quality (telemetry, path updates, logging).
- **Latency:** input event → output reaction (sensor sample → PWM update). **Jitter:** variation in loop period/latency.
- **WCET:** worst-case execution time of a task/ISR. **CPU load:** sum of periodic task WCET / period.
- **Deadline:** e.g., 1 kHz loop = 1 ms period; sensor read + math + actuation must finish with margin (aim <50–70% utilization for safety).

### 5.2 A robust fixed-rate control loop

```text
Timer interrupt / Embassy timer at fixed rate (e.g., 1 kHz)
  ├─ latch sensor data (encoder deltas / IMU samples from DMA/ISR buffers)
  ├─ compute dt from a monotonic timer (nominal fixed dt but use actual for consistency)
  ├─ controller (PID/observer/state machine) — allocation-free, bounded time
  ├─ clamp + slew-rate-limit + safety checks (e-stop, watchdog, limits)
  ├─ update PWM/DAC outputs atomically (shadow register or timer compare update at period boundary)
  └─ push telemetry sample to lock-free ring buffer (logged later at lower rate)
```

Guidelines:
- **Run control in a timer/interrupt or high-priority task**, not in the main async task alongside logging/network.
- **Use hardware-timed output updates** (timer update event/CCR preload, DMA) so PWM duty changes at period boundaries and never glitches/mid-period.
- **Measure, don't guess:** toggle a GPIO at loop start/end (scope/logic analyzer) or read DWT `CYCCNT` (`cortex_m::peripheral::DWT`) to record loop time/jitter/overruns; log max/percentiles.
- **Keep ISR/control math float-simple and allocation-free:** precompute constants, avoid `format!`, avoid variable-length loops over large data; use `f32` on FPU targets or fixed-point on M0.
- **Handle missed deadlines explicitly:** if overrun counter rises, log it, fail-safe/reduce rate or reset, never silently drift.
- **Timer clock accuracy:** crystals vs RC oscillators have ppm drift/temperature dependency; for long-term timing, use RTC/clock sync (GPS/PTP/NTP) and account for drift; motor PWM from timer clocks is fine short-term.
- **Watchdogs:** enable independent watchdog (IWDG) + window watchdog (WWDG) where available; feed only from a liveness-checked task/state machine, never from a timer ISR blindly. Test that a hung loop resets and motors default to safe (hardware pull-down on enable pin!).
- **Safe state by hardware:** choose motor driver enable pins with pull-downs/relays so MCU reset, crash, or floating pins de-energize motors. Software safety is layered on top of physical fail-safe.

### 5.3 Power modes & battery life
- MCU current scales with clock and enabled peripherals; use `wfi()`/sleep when idle (Embassy executor does WFI when no tasks ready), gate unused peripheral clocks, lower CPU frequency if deadlines permit, use DMA so CPU can sleep during transfers.
- Radios (Wi-Fi/BLE) dominate energy; duty-cycle telemetry, batch logs, choose BLE/LoRa for low-rate links.
- Battery budget: compute average current from active/idle/radio/motor usage; measure with a USB power meter/INA219; monitor voltage under load (motor inrush causes brownout/reset) — add bulk capacitance/regulator headroom and brownout detector thresholds.

---

## 6. Testing, CI, and verification

### 6.1 Test pyramid for embedded/robotics
1. **Pure-logic host tests (fast, high coverage):** control math, filters, kinematics, protocol parsers, state machines compile with `std` cfg(test) and run under `cargo test` (like `embedded/sim`). Structure firmware so these modules don't depend on hardware registers.
2. **Driver tests with mocks:** generic `embedded-hal` driver tested against mock I2C/SPI/GPIO implementations; test register sequences, endianness, error/retry/calibration, boundary values. Fuzz/proptest protocol decoders (never panic on malformed bytes).
3. **Cross-compile checks in CI:** `cargo check --target thumbv7em-none-eabihf` (or your target) catches no_std/feature/target issues without hardware. Add `cargo clippy --target ... -- -D warnings`, `cargo fmt --check`, size diff (`cargo size` budget gate), and `cargo deny`/`cargo audit` for license/advisory policy.
4. **On-target unit tests:** `defmt-test`/`embedded-test` run `#[test]` functions on the MCU via probe-rs/runner; verify HAL config, timer frequencies, DMA paths.
5. **Hardware-in-the-loop (HIL):** a host script flashes firmware, drives inputs (GPIO/analog/serial/CAN), reads outputs/logs, checks timing and safety. For robots, a test bench with a simulated plant (motor with encoder, HIL rig) or full robot on blocks.
6. **Simulation:** host physics/kinematics sim + replayed sensor logs/bags; test planning/control/state machines against noise/latency/loss scenarios. Fault injection: killed tasks, dropped packets, I2C NACKs, sensor NaNs, watchdog resets, brownouts.
7. **Manual/bench tests:** scope captures of PWM/comm buses, step-response tests, e-stop test, stall/thermal tests, range/accuracy tests on the floor.

### 6.2 Defmt/RTT and observability
- `defmt` stores format strings in flash and sends compact binary frames over RTT; far cheaper than `core::fmt`/`format!`, and timestamps can show jitter and event ordering.
- Use `defmt` log levels (`error/warn/info/debug/trace`), compile-time filtering via `DEFMT_LOG`; avoid logging in ISR/control loop except rate-limited error counters.
- Record telemetry samples (setpoint, measurement, output, loop time, faults) in a ring buffer and stream at lower rate; for host analysis, send binary (postcard/COBS) over UART/USB/CAN and log/plot with Rerun/Foxglove/custom scripts.
- `panic-probe`: print panic message + location; combined with a panic handler that safe-states actuators.
- Use `rtt-target` or `defmt-rtt`; SWO/ITM alternative on some boards.

### 6.3 Safety-critical engineering and standards

Robotics/embedded spans hobby to safety-regulated products. Know the landscape:

| Domain | Standard | Notes |
|---|---|---|
| Industrial machinery/robots | IEC 61508 (SIL 1–4), ISO 13849 (PL), ISO 10218/ISO/TS 15066 (industrial/collaborative robots) | Safety functions, e-stop, dual-channel monitoring, risk assessment |
| Automotive | ISO 26262 (ASIL A–D) | Process/tool qualification, traceability, coding standards |
| Avionics | DO-178C (DAL A–E) | Very strict process/coverage; Rust use is emerging/research |
| Medical | IEC 62304 | Software lifecycle/safety classes |
| Railway | EN 50128 | SIL levels |
| IoT/cyber | IEC 62443, ETSI EN 303 645 | Network security, secure boot/updates |

**Rust's role:** memory safety removes large classes of bugs (buffer overflows, use-after-free, data races) — a major hazard source in C/C++ systems; strong type systems help enforce state machines/units/permissions; `no_std` and zero-cost abstractions fit resource-constrained devices. However, Rust does **not** eliminate logic errors, timing bugs, stack overflows, DMA/cache issues, unsafe FFI bugs, or supply-chain risk. Qualified toolchains exist (e.g., **Ferrocene** qualified to ISO 26262 ASIL D / IEC 61508 SIL 4 for specific configurations — always verify the qualification scope/version/artifacts against your project's standard), but certification requires the full process: requirements traceability, coding standards, static analysis, unit/integration/MC/DC coverage, independent review/verification, tool qualification, configuration management, hazard analysis (FMEA/FTA), and safety architecture (watchdogs, lockstep cores, ECC, MPUs, dual-channel outputs).

Practical safety design checklist for a robot:
- Hardware e-stop/reset path that removes motor power independent of firmware.
- Motor enable pins pulled to safe state; PWM defaults to neutral/off; brakes engaged on power loss.
- Watchdog with external hardware watchdog or window watchdog; verify reset recovery.
- Command timeout/lease/heartbeat: if host command stream stops, rovers/arms stop within a defined time.
- Soft limits + hard limit switches/mechanical stops; velocity/acceleration/current/temperature limits; stall detection.
- Sensor plausibility checks (range, variance, stale data, NaN, cross-check redundant sensors); fail-safe state machine.
- Logs of faults/resets, nonvolatile fault counters; boot self-test (peripherals, sensor IDs, bus scan, motor current zero-check at low power).
- Update/OTA safety: signed images, A/B partitions, rollback, power-loss atomic writes, bootloader recovery.
- Threat model network interfaces; don't expose raw motor commands unauthenticated.

---

## 7. Firmware architecture & code organization

A maintainable robot firmware typically separates crates/modules:

```text
robot-fw/
  src/main.rs              entry, HAL init, task wiring
  src/board.rs             pins, clock config, bus/devices wiring (board-specific)
  src/drivers/             sensor/actuator drivers (embedded-hal generic + tests)
  src/control/             pure PID, kinematics, filters (no_std, host-tested, shared with sim)
  src/protocol/            framing (COBS/CRC), commands/telemetry, parser (fuzz-tested)
  src/app/                 state machine, safety supervisor, mode manager
  tests/                   host tests for pure modules
```

Patterns:
- **HAL-boundary:** keep hardware access at edges; core logic takes plain data in/out. Makes host tests possible and code portable between boards.
- **State machines:** explicit `enum Mode { Boot, Idle, Armed, Run, Fault(FaultCode) }` with transitions guarded by preconditions; use typestate only where compile-time enforcement helps.
- **Units/newtypes:** wrap `Meters`, `RadiansPerSecond`, `Volts`, `Amps`, `Ticks`, `Seconds` to avoid sign/unit bugs; define canonical SI units and frame names in docs/code.
- **Config/calibration:** store calibration constants in flash with CRC/versioning (or compile-time defaults + runtime calibration mode); never silently use uninitialized calibration for safety-relevant values.
- **Bootloader/OTA:** keep bootloader minimal, verify signature+CRC, A/B swap with fallback, atomic state flag; ensure motor PWM pins are not driven during boot/update (pull-downs).
- **Logging/telemetry:** bounded buffers, rate limiting, explicit event IDs; host tooling to decode and plot.

---

## 8. Exercises

1. Write a generic `embedded-hal` driver for a small I2C sensor (real datasheet or fake) with typed registers, error enum, fixed buffers, and 10+ mock-based unit tests including bad chip ID and bus errors.
2. Rewrite a blocking motor-control loop as: (a) RTIC timer task, (b) Embassy timer task; compare code size, latency/jitter (GPIO toggle + scope), and ergonomics.
3. Implement an interrupt-safe `Signal<TelemetrySample>` queue: ISR pushes (non-blocking, drop-oldest counted), task drains. Test overflow behavior on host.
4. Set up a DMA UART receive ring buffer with idle-line detection and a COBS+CRC frame parser; verify no dropped bytes at 921600 baud under load; inject framing/CRC errors.
5. Add `flip-link`, watchdog, and a panic handler that disables motor enable; then deliberately infinite-loop a task and confirm reset + safe pins via logic analyzer.
6. Measure a 1 kHz control loop's jitter for 60 seconds using DWT/GPIO; report min/median/p99/max and CPU utilization; optimize until p99 < 100 µs jitter.
7. Write a CI workflow for firmware: fmt, clippy (host + target), host tests, target `cargo check`, size budget, `cargo deny`; add a HIL script stub that checks firmware boot log over probe-rs.

Next: [`03_hardware_buses_and_drivers.md`](03_hardware_buses_and_drivers.md) — the hardware and protocols you actually wire up.
