# 08 — Advanced Topics & Specialization Map

This guide maps the next layer beyond the core curriculum: motor drives/FOC, visual perception & embedded ML, drones/MAVLink, RTOS/multi-core integration, advanced control/estimation/planning, security/verification, and hardware-specific bring-up. Each section gives the mental model, Rust ecosystem pointers, pitfalls, and exercises so you can go deep on whichever branch of embedded/robotics you choose.

---

## 1. Brushless motors & Field-Oriented Control (FOC)

**When you need it:** quiet/high-efficiency torque, precise position/velocity with BLDC/PMSM, drones/robotic joints/gimbals, direct-drive actuators. For many rovers, a brushed DC motor + H-bridge with velocity PID is enough; FOC is the next tier.

**Core idea:** A 3-phase motor is driven by PWM on three half-bridges. With rotor electrical angle `θ_e`:
1. Measure two/three phase currents (shunt + op-amp/comparator/ADC, synchronized with PWM; often low-side shunts in center/valley of PWM).
2. **Clarke transform:** `i_α, i_β` from `i_a, i_b, i_c` (balanced: `i_c = -i_a - i_b`).
3. **Park transform:** rotate into rotor frame using `sin/cos θ_e` → `i_d` (flux) and `i_q` (torque).
4. **PI current loops:** `i_d → 0` (or field weakening) and `i_q → torque command` produce `v_d, v_q`.
5. **Inverse Park + Space Vector PWM (SVPWM):** generate three duty cycles; account for dead-time, bus voltage, current polarity/sign, and ADC/PWM timing.
6. **Rotor angle:** absolute encoder/AS5047/AS5600 (SPI/I2C/PWM/ABI), Hall sensors with interpolation, or sensorless observer (back-EMF/flux/state observer) with open-loop startup/alignment.
7. **Outer loops:** velocity loop → `i_q` command; position loop → velocity; torque/current limits, thermal/overcurrent, field weakening for high speed.

**Hardware details that bite:**
- **Current sensing:** shunt value/gain/offset, bidirectional offset calibration at zero current, PWM-synchronized sampling, switching noise/filtering, ADC resolution/range, comparator + timer break input for fast overcurrent shutoff.
- **PWM & dead-time:** high-frequency PWM (10–40+ kHz), dead-time insertion to avoid shoot-through, current ripple, bootstrap gate-driver refresh, minimum pulse widths, phase resistance/inductance influencing control bandwidth.
- **Angle alignment:** electrical vs mechanical angle (`poles/2`), encoder offset calibration (align rotor to known electrical angle), direction sign, sensor delay/latency, interpolation for low-resolution sensors.
- **Sensorless:** BEMF/flux observer or high-frequency injection at low speed; startup ramp/align; observer bandwidth vs noise; loss of sync detection; keep hardware current protection independent.
- **Control timing:** FOC current loop typically 10–40 kHz; ADC/PWM/ISR jitter directly injects current noise; keep transforms/PI/observers bounded and FPU-friendly (`f32` on M4F/G4/H7/M33); set timer break/comparator hardware protection first.

**Rust ecosystem:** STM32G4/H7 with advanced timers/op-amps/comparators; `embassy-stm32`/`stm32g4xx-hal`/PAC; crates for FOC/ODrive-like firmware exist but maturity varies — verify against hardware. Rust strengths: memory safety for DMA/ADC buffers, typestate gate-driver arming, deterministic math, tests for transforms/PI/observer against host simulation. Start with host FOC math unit tests (Clarke/Park/SVPWM inverse) before touching power electronics, and always test with a current-limited supply/current-limited driver and a motor on a secure bench.

**Exercises:** (1) Implement Clarke/Park/inverse-Park and verify power invariance and round-trip in host tests; (2) implement SVPWM duty generation from `v_α, v_β` and verify sector/symmetry/limits; (3) simulate a PMSM + current PI + velocity loop in host sim; (4) on a BLDC + driver with current sensing, spin open-loop then closed-loop current/velocity with current limit and timer-break protection.

---

## 2. Perception, Visual SLAM & Embedded ML

**Robot perception stack (host/SBC first):**
- **Cameras:** USB/MIPI CSI, global vs rolling shutter, exposure/trigger sync, calibration (intrinsics/distortion), stereo/depth (stereo matching, structured light/ToF like RealSense/OAK-D), lens/FOV/mounting.
- **Classical vision:** image pipeline (`image`, `opencv` bindings, `kornia-rs`), color/threshold/contours/line detection (lane/line following), feature detectors/descriptors (ORB/FAST/BRIEF), optical flow, camera models/undistortion, homography/PnP, **AprilTag/ArUco** fiducials for pose/docking (fast, robust; great first perception project).
- **Visual odometry/SLAM/VIO:** feature tracking + keyframes + bundle adjustment/pose graph, IMU preintegration, loop closure/relocalization; systems: ORB-SLAM3, VINS-Fusion, OpenVINS, RTAB-Map, Kimera (C++ mostly). Rust ecosystem is emerging (research/experimental crates; FFI/bridging common). Key ideas: epipolar/essential matrix, triangulation, PnP/RANSAC, scale ambiguity/monocular, IMU-camera time sync/extrinsics, rolling-shutter compensation, dynamic scenes, relocalization.
- **3D perception:** point clouds (lidar/depth), filtering/voxel grids, segmentation/ICP/NDT, octrees, ground plane/RANSAC, clustering, occupancy/ESDF maps, object detection/segmentation/navigation costmaps.
- **ROS 2 integration:** camera/lidar drivers, `image_transport`/`camera_info`, TF frames (`camera_link`, `optical_frame` conventions differ: z-forward/x-right/y-down for optical!), calibration (`camera_calibration`), perception nodes/composition, GPU acceleration (CUDA/TensorRT/OpenCL), real-time pitfalls (image memcpy/QoS/queue depth, zero-copy, DDS bandwidth).

**Embedded ML / tinyML:**
- **On MCU:** small CNNs/classifiers on Cortex-M (CMSIS-NN/TFLite Micro via C bindings), keyword spotting, anomaly detection, simple sensor fusion; constraints: flash/RAM, int8 quantization, no dynamic allocation, fixed input shapes, latency/power; Rust crates `tract` (no_std inference on some targets), `candle`, `burn`, `ort` (ONNX Runtime bindings, host); often export model → quantize → C/ONNX runtime → FFI on MCU or run on host/SoC.
- **On Linux SBC/GPU:** ONNX Runtime (`ort`), `tract`, `candle`, OpenCV DNN, TensorRT; batching/preprocessing overhead often dominates; measure end-to-end latency, memory, power/thermal; pipeline with ROS 2 nodes or Tokio services; privacy/security of model/input; consider safe fallback when perception fails (stop/slow down, confidence gating, redundant sensors).
- **Rust strengths:** safe image buffers/DMA, zero-copy pipelines, `ndarray`/`nalgebra` math, strong CLI/tooling/service integration, `rerun` logging for debugging detections/point clouds/transforms; FFI to best-in-class C++/CUDA stacks is pragmatic.

**Exercises:** (1) AprilTag detection/docking pose on USB camera with calibration + TF; (2) line/lane detection pipeline on host controlling a simulated/real rover; (3) record stereo/lidar + odometry, run SLAM offline, compare trajectory drift; (4) train/convert a tiny classifier, quantize to int8, run on host `tract`/`ort`, measure latency and accuracy; (5) design perception failure gating (low confidence/stale frames) that commands safe stop.

---

## 3. Drones, MAVLink, PX4/ArduPilot & Companion Computers

- **Architecture:** flight controller (FC) runs hard real-time attitude/rate loops/ESC outputs (PX4/ArduPilot/Betaflight or custom); companion computer (Raspberry Pi/Jetson) runs mission/vision/ROS 2/telemetry; link over MAVLink (UART/UDP telemetry radio/Wi-Fi), ROS 2 ↔ MAVLink bridge (`uXRCE-DDS`/micro-ROS, `mavros`, `mavlink` Rust crate, `mav-sdk`).
- **MAVLink:** message framing/CRC, heartbeats, system/component IDs, commands (`MAV_CMD`)/missions/parameters, telemetry streams, `COMMAND_LONG`/`SET_MODE`, arming preconditions; Rust `mavlink` crate has generated dialects/codecs; design link loss/companion failure failsafes (FC RTL/land, geofence, battery/RC failsafe).
- **Flight-control essentials:** IMU high-rate (SPI/DMA), temperature/calibration, vibration isolation/filtering, attitude estimators (EKF2/UKF, Mahony), sensor fusion (IMU + baro + mag + GPS/RTK + optical flow + rangefinder), control cascade (rate PID → attitude → velocity/position), motor mixer/ESC protocol (DShot/PWM/CAN), timing sync, failsafes/pre-arm checks, logging.
- **Safety/regulations:** props off for bench work, tether/guards, battery safety, airspace/local regulations, geofence/height/speed limits, redundant links, parachute not assumed on small drones; never bypass arming/failsafe checks; test in sim (PX4 SITL/Gazebo) then tethered.
- **Rust angle:** companion services (mission planner, vision guidance, telemetry dashboard with Tokio/Axum, log analysis with `mcap`/`rerun`), MAVLink encoding/decoding, custom flight controller firmware on STM32H7/G4 or RP2350 with cautious staged bring-up; don't fly untrusted custom firmware without extensive bench/sim/HIL validation.
- **Alternatives if drones feel risky:** 1-DOF reaction wheel/inverted pendulum, balancing robot, or tethered thrust test stand teach attitude control/estimators with far less risk.

**Exercises:** decode MAVLink HEARTBEAT/ATTITUDE from SITL/telemetry log; write a companion monitor publishing diagnostics; simulate 2D drone/attitude model in Rust with rate PID + LQR and compare; design failsafe state machine on RC/companion loss.

---

## 4. RTOS, multi-core & mixed-criticality systems

- **RTOS + Rust:** Zephyr (C kernel, Rust support via `zephyr`/`zephyr-sys`/FFI; Rust apps + C drivers), FreeRTOS (Rust `freertos-rust` bindings or C tasks + Rust static libs), NuttX, RT-Thread; RTOS provides tasks/priorities/queues/mutexes/timers/FAT/network stacks; Rust gives safe application modules/FFI boundaries.
- **Mixed criticality:** hard real-time ISR/task for motor/safety, RTOS/Embassy tasks for comms/logging, Linux host for planning; isolate by priorities/cores/MPU/watchdogs; shared memory queues with ownership/sequence locks; avoid unbounded priority inversion (priority inheritance/ceilings), blocking allocations, deadlocks.
- **Multi-core MCUs:** RP2040 dual Cortex-M0+ (PIO + multicore FIFO/spinlocks/`critical-section` multicore impl), ESP32 dual-core Xtensa/RISC-V (FreeRTOS SMP), STM32H7 dual M7/M4 (inter-processor communication, OpenAMP), nRF53 app+network cores. Challenges: cross-core memory ordering/atomics/cache coherency/DMA; partition peripherals/ownership; per-core startup/linker; inter-core queues/ring buffers with memory barriers; testing races/faults.
- **Zephyr specifics:** device tree/Kconfig, `no_std`/`alloc`, `cargo` integration via `zephyr-lang-rust`/modules; thread priorities/preemption, `k_sem`/`k_msgq`/`k_work`, logging/shell, power management; good for product firmware needing mature stacks (BLE, networking, filesystems, OTA) while writing application logic in Rust.
- **Embassy multi-executor:** thread-mode executor + interrupt executors (priority tiers), `CriticalSectionRawMutex`/`NoopRawMutex`/`ThreadModeRawMutex` correctness; `embassy-sync` channels/signals/watch; avoid blocking high-priority executor; use `StaticCell`/task pools carefully; WFI/idle power.
- **IPC/messaging patterns:** fixed-size ring buffers/SPSC queues with Acquire/Release, seqlock for telemetry snapshots, shared memory with cache maintenance, mailbox/IPC interrupts; versioned protocol between cores; test host-side models and stress on target.

**Exercises:** RP2040 dual-core producer/consumer ring buffer with `portable-atomic`/spinlock + stress test; port a firmware-template task loop into an RTOS task/Zephyr thread with watchdog; interrupt-executor high-priority control loop + logging task with overrun counters.

---

## 5. Advanced control, estimation & planning implementation

- **System identification:** collect step/chirp/PRBS data, estimate motor `(K, τ)`/friction/backlash, inertia/gravity for arms, delay from input→output; fit first/second-order models; design PID/LQR from model; validate with step/tracking/disturbance tests.
- **Observers:** Kalman filters/2-state velocity observer/Luenberger observers; sensorless BEMF/flux observers for motors; disturbance observers/feedforward friction; EKF/UKF for pose/attitude fusion; error-state EKF and quaternion conventions; covariance tuning/consistency (NEES/NIS), gating/outlier rejection, numerical stability (Joseph form, square-root filters, `f64` or careful `f32` scaling).
- **LQR/MPC implementation:** discretization (Euler/zoh), Riccati offline (host) → fixed gains on MCU; constraints via saturation + anti-windup; MPC QP solver options (OSQP/Clarabel on host; small active-set/projected-gradient/first-order on MCU or offload at lower rate); real-time latency budgets, warm starts, feasibility/fallback. Always compare against well-tuned PID+FF first; document gains/units/linearization point.
- **Planning/trajectory advances:** Hybrid A*/state lattice for car-like robots, kinodynamic RRT, RRT*, PRM, trajectory optimization (minimum snap/jerk, CHOMP/STOMP concepts), time-optimal parameterization, obstacle constraints, dynamic obstacles/velocity obstacles, MPC path tracking, multi-robot coordination; collision checking (`parry`/GJK/broad-phase R-tree/octree) dominates cost — profile before optimizing.
- **SLAM back-end:** pose graph/factor graph optimization (Gauss-Newton/LM, robust kernels, sparse/solve), loop closure verification, map representations (occupancy/ESDF/TSDF/mesh/landmarks), relocalization; try existing C++/Python frameworks on host before writing a full SLAM stack; use Rust for front-end utilities, bridges, custom planners, simulation, and tooling.
- **Simulation fidelity:** noise/bias/latency/dropout models (`embedded/sim/src/noise.rs`), actuator saturation/dead-time/backlash, sensor mounting extrinsics, wheel slip/terrain, physics engines (`rapier`), deterministic seeds/regression tests, sim-to-real gap checklist; replay real logs through estimators/controllers.
- **Exercises:** identify a motor model from logs and design velocity PI/feedforward; implement EKF with joint position/velocity sensor and outlier gating; implement discrete LQR for a 2D unicycle/balance model on host and port gains to MCU; compare PID/pure pursuit vs MPC on constrained path.

---

## 6. Security, robustness & verification

- **Attack surface:** debug ports (SWD/JTAG production readout protection), bootloader/OTA (signature verification, rollback protection, encrypted keys, secure boot), network transports (TLS/mTLS/PSK, auth tokens, replay protection via sequence/timestamps/nonces), CAN/ROS 2 (no auth by default; SROS2/isolated networks/gateways), USB/DFU, sensor/bus hostile input (parser fuzzing, bounds/CRC, rate limits), physical tampering/glitching (watchdog, brownout, tamper detection).
- **OTA/updates:** signed A/B slots, atomic metadata, power-loss-safe flash, boot confirmation/rollback, recovery mode, anti-downgrade, staged rollout/fleet version gating; test power cut at every flash stage; secure key storage (MCU option bytes/secure element/TPM/HSM).
- **Robust coding/verification:**
  - `#![deny(unsafe_code)]` in application/driver crates unless tiny audited exceptions; `// SAFETY:` invariants; Miri on host-testable code; `cargo-geiger`/`cargo-deny`/`cargo-audit`; fuzz/proptest parsers/protocols (`cargo-fuzz`/`proptest`).
  - **Model checking/formal:** Kani (`kani` verifier) for Rust functions/state machines (bounded proofs of no panic/overflow/invariants); Creusot/Prusti research tools; TLA+/Alloy for protocol/state-machine design; property-based testing for invariants.
  - **Static analysis:** clippy `-D warnings`, `clippy::pedantic` selectively, `unsafe_op_in_unsafe_fn`, `#[must_use]`; integer overflow checks in debug/targeted release; MISRA-like rules for safety projects; coverage (LLVM source-based coverage, MC/DC for safety standards).
  - **Fault injection/HIL:** watchdog, brownout, bus errors (NACK/CRC/bus-off), sensor stuck/NaN/outlier, packet loss/duplication/reordering, clock drift, flash corruption, task hang; verify safe state/recovery/timeouts and log reset cause. Build automated HIL regression suites with probe-rs + serial/CAN/socket drivers.
  - **Safety standards:** IEC 61508/ISO 13849/ISO 10218/TS 15066 (industrial/cobots), ISO 26262 (automotive), DO-178C (avionics), IEC 62304 (medical); qualified Rust toolchain (Ferrocene) qualification scope/evidence; requirements traceability, hazard analysis (FMEA/FTA), independent review, tool qualification, configuration management, MC/DC/structural coverage, coding standards, safety architecture (dual-channel, lockstep, ECC, MPU, watchdogs, safe state).
- **Exercises:** fuzz the COBS/CRC parser for 10M iterations/crashes; add Kani proof for `RoverApp` lease/safe-zero invariant; threat-model your rover bridge and add replay protection; implement signed A/B OTA in `embassy-boot`/MCUboot and test power-loss injection; run a fault-injection matrix on your HIL bench and write the safety case summary.

---

## 7. Hardware-specific bring-up notebooks

### STM32 (F4/G4/H7)
- Clocks: HSI default → configure PLL/flash wait states/voltage scaling (`RCC`, `FLASH_ACR`); bus prescalers affect timers/UART/ADC clocks; H7 has D-cache/I-cache + MPU — DMA buffers need cache maintenance/alignment or non-cacheable MPU regions; G4 has op-amps/comparators/advanced timers (dead-time/break) ideal for motor control.
- Timers: advanced timers for complementary PWM + dead-time + break input (overcurrent comparator), encoder mode, input capture for ultrasonic/RC, trigger/DMA for ADC; timer sync/TRGO; RCR/repetition counter for ADC triggering.
- DMA: stream/channel mapping per peripheral, FIFO/direct modes, circular double-buffer, error flags (TE/FE/DME), DMAMUX on newer parts, BDMA on H7; cache coherency traps.
- Boot/OTA: STM32 system bootloader (UART/USB/DFU), custom bootloader with vector table offset (`SCB->VTOR`), flash sector layout/A-B slots, option bytes, RDP/debug protection (careful not to lock yourself out).
- Debug: SWD, SWO/ITM, RTT via probe-rs, fault registers (`CFSR/HFSR/MMFAR/BFAR`), hard fault handler decoding, DWT cycle counter for profiling.

### RP2040 / Pico
- Dual Cortex-M0+ (no FPU, no native atomics CAS → `portable-atomic`/critical section, spinlocks), 264KB SRAM + external QSPI flash (XIP/cache; `boot2`), 2MB flash typical; UF2 bootloader/probe-rs debug probe.
- **PIO (Programmable I/O):** deterministic state machines for WS2812, DShot, quadrature encoders, custom protocols, HDMI/DVI tricks; `embassy-rp`/`rp2040-hal` PIO APIs or `pio` crate; timing-cycle exact; great for avoiding interrupt jitter.
- Peripherals: PWM slices (wrap/level, free-running), ADC (temperature sensor, 4 channels), UART/I2C/SPI, USB device, DMA (12 channels, DREQ), RTC, watchdog, XIP cache behavior; clock tree (PLL sys/usb/adc/rtc) with `fugit` types.
- Tooling: `probe-rs`/`picotool`/UF2 drag-and-drop; `embedded_hal` ecosystem; good first board for media/lighting/robotics low-cost.

### ESP32 (C3/C6/S3)
- RISC-V (C3/C6) or Xtensa (S3/S2) with Wi-Fi/BLE; `esp-hal` (no_std) vs `esp-idf-hal`/`esp-idf-sys` (vendor RTOS/Wi-Fi/BLE stacks); ESP32-C3 single-core RISC-V (no FPU? C3 has no FPU? check: C3 has no FPU? Actually ESP32-C3 RV32IMC no FPU; C6 has FPU; S3 has FPU + dual core), flash/PSRAM variants, eFuse/secure boot/flash encryption, TWAI (CAN), USB-Serial/JTAG, strapping pins/boot mode, ADC calibration/nonlinearity, deep sleep/RTC memory, brownout detector.
- Wi-Fi/BLE power/latency: modem sleep, reconnect handling, TLS, OTA partitions; good for telemetry/cloud-connected robots; avoid hard real-time over Wi-Fi.
- Tooling: `espflash`/`cargo-espflash`, `espup` for Xtensa toolchain, `esp-idf` toolchain installation; `probe-rs` support varies by chip; monitor serial output.

### nRF52/53
- BLE (SoftDevice or `trouble`/`bt-hci`/`nrfx`), low power modes/RTC/timers/PPI, easyDMA, NFC, USB (53), radio scheduling/coexistence; `embassy-nrf`/`nrf-hal`; good for wearables/small wireless robots; nRF53 dual-core app+network with IPC.

---

## 8. Specialization roadmap (pick 1–2 after the 12-week core)

| Track | 4–8 week goal | Suggested artifacts |
|---|---|---|
| **Motor-drive / FOC engineer** | Current-loop FOC on STM32G4/H7 with current limits/timer break; sensor/sensorless angle; velocity/position servo; thermal/overcurrent; oscilloscope/logic analyzer captures | FOC math tests, firmware repo, HIL bench, step response/current/efficiency report |
| **Robot software / ROS 2** | Rust bridge + Nav2/SLAM rover, custom planner/controller, fleet/telemetry dashboard; HIL/CI; safety cases | ROS 2 package + bridge, rosbag replay tests, demo video, latency/reliability metrics |
| **Perception / autonomy** | Camera/lidar calibration, AprilTag docking, VIO/SLAM pipeline, obstacle detection, embedded/ONNX inference optimization | Calibrated perception stack, latency/accuracy benchmarks, failure-mode gating, demo |
| **Embedded systems / firmware platform** | no_std product firmware with RTOS/Embassy, bootloader/OTA, power management, watchdogs/MPU/cache/DMA, security, HIL CI | Portable firmware core, signed OTA test, fault-injection matrix, power/profile report |
| **Drones / control** | Sim + tethered bench attitude/position control, MAVLink companion, failsafes/geofences, logs/analysis | SITL logs, bench test reports, companion service, safety/failsafe documentation |
| **Safety-critical / verification** | Formal/static analysis, Kani proofs, coverage/MC/DC, qualification research (Ferrocene), safety architecture for a robot subsystem | Verification plan/report, proof/fuzz artifacts, FMEA/FTA, safety case |

**Habits that compound:** keep sim + host tests fast and deterministic; measure before optimizing; write down root causes/measurements; keep hardware bring-up logs/pin maps; review your own code against the checklists in [`02_embedded_rust_deep_dive.md`](02_embedded_rust_deep_dive.md) and [`07_interview_review_resources.md`](07_interview_review_resources.md); contribute fixes/examples back to crates you rely on.

---

**Nothing here replaces bench time with real hardware and a scope — the advanced topics are where careful measurement, safety discipline, and written analysis distinguish strong engineers from hobbyists.**
