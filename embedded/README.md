# Embedded Rust & Robotics

A large, practical learning section for **embedded Rust** and **robotics** — the stack from blinking an LED on a bare-metal microcontroller, through async firmware and motor control, up to coordinate frames, sensor fusion, planning, ROS 2 integration, and a real autonomous robot.

This section assumes you already know basic Rust (ownership, traits, generics, error handling). If not, start with [`../ROADMAP.md`](../ROADMAP.md) phases 1–2 and [`../interview/RUST_LANGUAGE_GUIDE.md`](../interview/RUST_LANGUAGE_GUIDE.md). For the systems-performance background useful for low-level reasoning, see [`../sort-bench/RUST_TECHNIQUES.md`](../sort-bench/RUST_TECHNIQUES.md).

> **Why embedded Rust + robotics?** Robots are a full-stack systems problem: hard real-time motor control, noisy sensors, tight memory, power budgets, concurrency, networking, geometry, control theory, and safety. Rust's compile-time ownership, typestate HALs, `no_std` support, and growing async/firmware ecosystem map unusually well onto these constraints — and robotics is one of the fastest-growing Rust application areas (firmware, ROS 2 bindings, simulation, drivers, drones, industrial automation).

---

## The section map

| # | Document | What you learn |
|---|---|---|
| 1 | [`01_embedded_rust_fundamentals.md`](01_embedded_rust_fundamentals.md) | MCU mental model, `no_std`, targets/cross-compilation, PAC/HAL/BSP, linker/memory, interrupts basics, tooling (`probe-rs`, `defmt`, `flip-link`), board selection, first firmware in Embassy/RTIC/PAC |
| 2 | [`02_embedded_rust_deep_dive.md`](02_embedded_rust_deep_dive.md) | Ownership as hardware safety (typestate pins, singleton peripherals), `embedded-hal` 1.0 traits, interrupt safety/atomics/critical sections, DMA lifetimes, Embassy vs RTIC vs bare interrupts, memory/panic strategies, real-time timing & jitter, testing/HIL, safety standards (Ferrocene, IEC 61508, ISO 26262) |
| 3 | [`03_hardware_buses_and_drivers.md`](03_hardware_buses_and_drivers.md) | Electrical essentials, GPIO/timers/PWM/ADC, DC/BLDC/stepper/servo actuators, encoders/IMU/ToF/lidar/current sensors, UART/I2C/SPI/CAN/CAN-FD/USB/Ethernet/wireless, RC/DShot, driver-development patterns in Rust |
| 4 | [`04_robotics_foundations.md`](04_robotics_foundations.md) | Frames & transforms, quaternions, mobile/arm kinematics, dynamics intuition, PID/cascade/feedforward/LQR/MPC, Kalman/EKF/complementary filters, odometry, SLAM, planning, trajectory tracking, ROS 2 architecture |
| 5 | [`05_robotics_in_rust.md`](05_robotics_in_rust.md) | Rust robotics ecosystem (`nalgebra`, `glam`, `parry`/`rapier`, `rclrs`/`ros2_rust`, `roslibrust`, `zenoh`, `mavlink`, `rerun`, drivers), firmware/host split architectures, real-time control loops, no_std algorithm portability, ROS 2/micro-ROS/Zenoh/CAN integration, testing/CI/safety |
| 6 | [`06_projects_and_exercises.md`](06_projects_and_exercises.md) | 12-week project ladder from host simulation → blinky → UART protocol → datasheet driver → PID motor loop → odometry/IMU → line follower → ROS 2 rover → arm IK/trajectory → CAN network/HIL capstone, with hardware tiers and acceptance criteria |
| 7 | [`07_interview_review_resources.md`](07_interview_review_resources.md) | 60+ embedded/robotics interview Q&A, system-design prompts, debugging playbooks, code-review checklist, portfolio rubric, books/crates/communities, glossary |
| 8 | [`08_advanced_topics.md`](08_advanced_topics.md) | FOC/BLDC current loops, perception/visual SLAM/embedded ML, drones/MAVLink/PX4, RTOS/multi-core/Zephyr/FreeRTOS, advanced control/estimation/planning implementation, security/verification/formal (Kani/Miri/fuzzing), STM32/RP2040/ESP32/nRF bring-up notebooks, specialization roadmap |
| ⚙ | [`sim/`](sim/README.md) | **Runnable simulation/algorithm crate (86 tests, `no_std` + `libm` core)** — PID, differential-drive/Ackermann kinematics, odometry, filters, quaternions, profiles, pure pursuit, arm FK/IK/Jacobian/DLS, noise models, EKF, particle filter, A*/RRT* planning, closed-loop rover sim |
| 🔌 | [`drivers/`](drivers/README.md) | Generic `no_std` `embedded-hal` 1.0 driver crate: AS5600 (I2C), MPU6050 (I2C), ICM-42688-P (SPI), typed errors, status/range checks, mock-bus tests (17 tests) |
| 🧱 | [`firmware-template/`](firmware-template/README.md) | `no_std` firmware core: COBS+CRC protocol/parser, safety state machine (arm/disarm/e-stop/lease timeout/slew/clamp), generic PWM `MotorPair`, `WheelController` using `embedded_sim` no_std PID/kinematics (21 tests) |
| 🧪 | [`board-firmware/`](board-firmware/README.md) | Flashable bare-metal STM32F411 template (`cortex-m-rt`, raw MMIO blinky, `memory.x`, `.cargo/config.toml`, builds a real 3.7 KB ELF) |
| 🌉 | [`ros2-bridge/`](ros2-bridge/README.md) | ROS 2 / micro-ROS / Zenoh host-bridge tutorial project: `/cmd_vel` ↔ firmware frames ↔ telemetry, host watchdog, fake-hardware integration tests, real localhost **UDP transport** (`--udp`), ROS 2/Zenoh integration notes (14 tests) |
| 🃏 | [`QUESTIONS.md`](QUESTIONS.md), [`FLASHCARDS.md`](FLASHCARDS.md) | 40 embedded/robotics Q&A cards + 66 flashcards loaded by the ratatui [`tools/quiz_cli`](../tools/quiz_cli/README.md) study workspace (`--source embedded-questions`, `embedded-cards`, `embedded`; 4-level grading, review queue, bookmarks, Pair Study `--pair`, custom group decks `--deck`, Markdown export `--export`, semantic themes + `NO_COLOR`/`--color`, scrim help modal; design doc in [`DESIGN.md`](../tools/quiz_cli/DESIGN.md)) |

---

## Hands-on crates in this section

```bash
cd embedded/sim              && cargo test && cargo doc --open   # 86 tests; no_std core check below
cd embedded/drivers          && cargo test                       # 17 tests (AS5600/MPU6050/ICM-42688 + mocks)
cd embedded/firmware-template && cargo test                      # 21 tests (protocol + safety app + PWM + wheel control)
cd embedded/ros2-bridge      && cargo test && cargo run -- --udp # 14 tests + runnable fake-hardware/UDP demo
cd embedded/board-firmware   && cargo build --release            # real STM32F411 ELF (configured target)
cargo check --manifest-path embedded/sim/Cargo.toml --no-default-features --features libm --target thumbv7em-none-eabihf
cargo check --manifest-path embedded/firmware-template/Cargo.toml --target thumbv7em-none-eabihf
```

## Recommended path (12 weeks, ~8–10 h/week)

You do **not** need to buy hardware to start: weeks 1–4 can run entirely on your laptop using `sim/`, host tests, and optionally QEMU/Renode.

```text
Weeks 1–2   Embedded Rust fundamentals + toolchain + first firmware
            Read 01; do exercises; flash blinky + button + UART shell on a board
Weeks 3–4   Drivers, interrupts, async/RTIC + hardware buses
            Read 02 + 03; write a generic I2C/SPI sensor driver with mock tests
Weeks 5–6   Robotics math + control theory + motor control
            Read 04 (first half); extend embedded/sim; closed-loop motor PID
Weeks 7–8   Kinematics, odometry, sensor fusion, estimation
            Read 04 (second half); build differential-drive robot + IMU fusion
Weeks 9–10  Rust robotics ecosystem + ROS 2 integration + planning
            Read 05; bridge MCU ↔ ROS 2; path following / SLAM demo
Weeks 11–12 Capstone project + HIL/CI + safety review + write-up
            Read 06/07; ship a portfolio robot with tests, demo, architecture doc
```

**Weekly rhythm**
- **Read (2–3 h):** one doc section + crate docs/source for one library you use.
- **Build (4–5 h):** implement the week's project slice on host sim first, then on hardware if available.
- **Verify (1–2 h):** unit tests, HIL smoke test, measure timing/jitter, update notes.
- **Explain (30 min):** answer 5 questions from [`07_interview_review_resources.md`](07_interview_review_resources.md) aloud or write a short note.

**Prove it:** each project ends with tests + a README/architecture note + a measured result (latency, step-response metrics, tracking error, bus utilization). That artifact is what interviews and portfolios reward.

---

## Hardware tiers

You can follow the whole path at several budgets; each tier maps to the projects in [`06_projects_and_exercises.md`](06_projects_and_exercises.md).

| Tier | Hardware | Best for |
|---|---|---|
| **0 — No hardware** | Laptop + `embedded/sim` + optional QEMU/Renode | Rust embedded patterns, control/kinematics/filter labs, protocol parsers, unit tests, ROS 2 on Linux |
| **1 — Starter MCU (~$10–30)** | Raspberry Pi Pico / RP2040, STM32F4 "Black Pill" or Nucleo, ESP32-C3/C6, nRF52840 DK | Blinky, timers, UART, I2C/SPI sensors, PWM, interrupts, Embassy/RTIC, debugging |
| **2 — Motor + sensors (~$60–150)** | MCU + TB6612/DRV8833 H-bridge, 2× DC gear motors with quadrature encoders, MPU6050/ICM-42688 IMU, VL53L0X ToF, battery + buck regulator, chassis | Closed-loop motor control, differential-drive odometry, IMU fusion, line follower/maze |
| **3 — ROS 2 rover (~$150–400)** | Tier 2 + Raspberry Pi Zero 2 W / Pi 4/5 / Jetson Orin Nano, 2D lidar (LD19/RPLIDAR), better IMU, CAN transceivers or USB-UART | ROS 2 integration (`rclrs`/micro-ROS/Zenoh), Nav2/custom planning, SLAM, autonomous navigation |
| **4 — Advanced** | STM32G4/H7, ODrive/SimpleFOC BLDC, 6-DOF arm with steppers/servos, CAN-FD network, depth camera, flight-controller testbed, HIL rig | FOC, arm IK/MoveIt, CAN actuator networks, HIL CI, drones, safety-critical design |

**Board recommendations**
- **RP2040 / Pico:** cheap, superb docs, PIO (programmable I/O) for encoders/WS2812/DShot, `embassy-rp` and `rp2040-hal` support; no FPU (good discipline for fixed-point/f32 math).
- **STM32F4/F7/G4/H7:** industry-standard, excellent timers/ADC/CAN/FDCAN, `embassy-stm32` + `stm32-*xx-hal`; **G4** is motor-control focused (advanced timers, op-amps, comparators); **H7** for high-performance robotics with cache/DMA.
- **ESP32-C3/C6/S3:** Wi-Fi/BLE + RISC-V (S3 dual-core Xtensa), `esp-hal` + `esp-idf` options; great for connected robots/telemetry; mind flash/PSRAM and vendor tooling differences.
- **nRF52/53:** BLE + low power, great for wearables/small robots; `embassy-nrf`/`nrf-hal`.
- **Linux SBC + MCU combo:** the practical robotics architecture — MCU owns hard real-time motor/sensor loops, Linux owns perception, planning, ROS 2, cameras/lidar; connect over UART/CAN/USB/Ethernet.

---

## Core mental model (keep this on a sticky note)

```text
┌────────────────────────────────────────────────────────────────────┐
│  Application: state machines, control loops, protocols, safety     │
│  Drivers:     sensors/actuators via embedded-hal traits + HAL      │
│  HAL:         stm32f4xx-hal / embassy-stm32 / esp-hal / rp2040     │
│  PAC:         register access generated from SVD (stm32f4::...)    │
│  cortex-m / riscv-peripheral: NVIC, SysTick, SCB, core intrinsics  │
│  Runtime:     cortex-m-rt / riscv-rt / esp-hal / embassy startup   │
│  core:        no_std Rust: Result, Option, iterators, traits       │
│  Hardware:    CPU, flash, RAM, MMIO peripherals, interrupts, DMA   │
└────────────────────────────────────────────────────────────────────┘
```

Three rules that prevent most embedded-Rust pain:
1. **Model hardware state in types** (unconfigured vs configured pin, singleton peripheral, clock enabled) so misuse is a compile error.
2. **Keep the hard real-time inner loop small, deterministic, and allocation-free**; push parsing, planning, and logging to tasks/host.
3. **Every loop needs a timeout, every actuator needs a safe state, every watchdog must actually be tested** (including deliberate fault injection).

---

## Runnable simulation crate (`embedded/sim`)

The [`sim/`](sim/README.md) crate is a no-hardware lab implementing the math and control you will port to firmware. It is standard-library-only and tested in CI:

```bash
cd embedded/sim
cargo test
cargo doc --open   # library docs for every controller/filter/module
```

| Module | What it models | Embedded/robotics counterpart |
|---|---|---|
| `pid` | Discrete PID with conditional-integration anti-windup, output/integral clamping, derivative-on-measurement, derivative low-pass filter | Motor velocity/position loop, attitude loop, line follower |
| `kinematics` | Differential-drive forward/inverse kinematics, exact-arc pose integration, encoder ticks↔distance, Ackermann bicycle model | Wheel odometry, base controller, `cmd_vel` conversion |
| `odometry` | Incremental wheel-tick odometry producing `Pose2D` | Encoder-driven pose estimate on MCU/ROS 2 base node |
| `filters` | Low-pass, complementary filter (gyro + accel angle), scalar Kalman filter, fixed-capacity moving average | IMU attitude, sensor smoothing, battery/current filtering |
| `transform` | `Vec3`, unit quaternion (`from_axis_angle`, Euler, composition, rotate, slerp), angle wrapping | IMU orientation, arm/link frames, frame transforms |
| `profile` | Trapezoidal/triangular velocity profile with position/velocity/acceleration samples | Stepper/servo/arm joint trajectories, smooth `cmd_vel` ramps |
| `pure_pursuit` | Lookahead curvature / yaw-rate command for path following | Local controller for rover/AMR |
| `robot` | Closed-loop differential-drive simulation (two motor plants + wheel PIDs + odometry + lookahead path follower) | End-to-end firmware control loop before touching hardware |

Start every firmware control algorithm here: write tests, verify edge cases (saturation, sign conventions, wrapping, dt jitter), then port the pure logic unchanged to a `#![no_std]` module on the MCU (see [`05_robotics_in_rust.md`](05_robotics_in_rust.md)).

---

## How to use this section well

- **Don't skip fundamentals for robotics math (or vice versa).** Reading control theory without flashing a board leaves you unable to debug timing; flashing LEDs without control/estimation leaves you with a toy car that drives into walls.
- **Sim-first, hardware second.** Model the plant/controller on host; add hardware only for the parts that need real physics (timing, noise, power, EMI, mechanical tolerances).
- **Keep a lab notebook** (`embedded/notes/` in your own fork or a personal wiki): wiring, pin maps, measured jitter, PID gains, battery voltage, bus speeds, failure modes, oscilloscope captures, calibration constants.
- **Safety is part of the lesson.** Motors and batteries can hurt people and start fires: secure the robot, use fuses/current limits, add a physical emergency stop that cuts motor power, keep a fire-safe battery setup, and never test untrusted code on hardware without limits.
- **Active recall:** run `cd tools/quiz_cli && cargo run -- --source embedded-questions --count 15 --seed 7` and `--source embedded-cards`; combine with [`07_interview_review_resources.md`](07_interview_review_resources.md) for mock drills.
- **Portfolio:** after weeks 6, 10, and 12 you should have (at least) a host-tested control library, a real-time motor controller, and an autonomous ROS 2 rover/arm project with architecture docs and measured results.

---

## Cross-links to the rest of the repo

- Rust language depth & interview prep: [`../interview/RUST_LANGUAGE_GUIDE.md`](../interview/RUST_LANGUAGE_GUIDE.md), [`../interview/QUESTIONS.md`](../interview/QUESTIONS.md)
- Async/Tokio/Axum patterns (useful for host-side robot services/telemetry): [`../projects/tokio-service/README.md`](../projects/tokio-service/README.md), [`../projects/web-api/README.md`](../projects/web-api/README.md)
- Performance/CPU/memory mental model: [`../sort-bench/JOURNEY.md`](../sort-bench/JOURNEY.md), [`../sort-bench/RUST_TECHNIQUES.md`](../sort-bench/RUST_TECHNIQUES.md)
- Roadmap integration: [`../ROADMAP.md`](../ROADMAP.md) (Specialization tracks → **Embedded Rust & Robotics**)
