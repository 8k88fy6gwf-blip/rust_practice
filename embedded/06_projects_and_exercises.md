# 06 — Projects & Exercises: From Blinky to Autonomous Robot

Projects are where embedded and robotics knowledge sticks. This document gives a **12-week build ladder** with increasing difficulty, hardware tiers, acceptance criteria, and portfolio deliverables. Each project can be done at several hardware tiers (including no-hardware via simulation).

---

## 0. Before you start

### 0.1 Choose your hardware tier
See [`README.md`](README.md#hardware-tiers). Start with Tier 0/1 if you're new to embedded; add motors/sensors at Tier 2; move to ROS 2/lidar at Tier 3; advanced Tier 4.

### 0.2 Safety rules for every project
- Battery-powered robots: use a fuse on the battery positive, correct wire gauge, BMS/balance charger for LiPo, never short/over-discharge/puncture cells, charge in a fire-safe area.
- Test motors **off the ground / wheels removed** first, with a current-limited bench supply if possible; secure the robot before enabling motors.
- Implement a **physical emergency stop** that cuts motor power (or at least the driver enable) independent of firmware before running any motor project.
- Keep software limits (velocity/accel/current/torque/position/temperature) plus watchdog + command timeout in firmware; don't rely on host/ROS safety alone.
- Never run untrusted code on motor hardware; keep firmware minimal and reviewed before powering actuators.

### 0.3 What every project must deliver
1. **Code** in your repo/fork with README, wiring/pin table, architecture note, and tests (`cargo test`, host + target checks where applicable).
2. **Verification evidence:** test output, logic analyzer/scope capture or plot/metrics (step response, tracking error, loop jitter, bus load), and a short "what failed/why it failed" postmortem.
3. **Reproducibility:** pinned Cargo.toml/Cargo.lock/toolchain, build/flash/test commands, config/calibration constants documented.
4. **Safety & failure analysis:** safe state, timeout/watchdog behavior, limits, what happens on sensor/bus/host loss, and how you tested it.
5. **Portfolio write-up:** 1–2 page README + 1 diagram + demo GIF/video + measured numbers; prepare 2–3 interview stories from each.

---

## 1. 12-week curriculum overview

| Weeks | Theme | Core docs | Projects | Deliverable |
|---|---|---|---|---|
| 1–2 | Embedded Rust fundamentals & tooling | [01](01_embedded_rust_fundamentals.md) | P0 host sim lab, P1 blinky-plus, P2 UART command shell | Firmware skeleton with blinky, debounced button, timer, UART shell, panic safe-state, size/stack report |
| 3–4 | Drivers, interrupts, async/RTIC, buses | [02](02_embedded_rust_deep_dive.md), [03](03_hardware_buses_and_drivers.md) | P3 datasheet sensor driver, P4 protocol frame + host parser, P5 encoder + PWM motor open-loop | Generic driver crate with mock tests; protocol with fuzz/error tests; safe motor bring-up |
| 5–6 | Control theory + motor control | [04](04_robotics_foundations.md) §5 | P6 closed-loop PID velocity/position motor control; P0 extended plant sim | Tuned cascade/velocity control with step-response plots, anti-windup/limits, safety fault test |
| 7–8 | Kinematics, odometry, sensor fusion | [04](04_robotics_foundations.md) §2–6 | P7 differential-drive odometry + IMU fusion; P8 line/maze follower | Robot that drives straight/turns accurately, fused heading, telemetry logs + error metrics |
| 9–10 | Rust robotics ecosystem, ROS 2, planning | [05](05_robotics_in_rust.md), [04](04_robotics_foundations.md) §7–8 | P9 host↔MCU bridge + ROS 2 rover, Nav2/SLAM or custom planner; P10 arm IK/trajectory | ROS 2 rover publishing `/odom`/`/imu`, consuming `/cmd_vel` with watchdog, autonomous nav demo |
| 11–12 | Capstone, HIL, safety, polish | [02](02_embedded_rust_deep_dive.md) §6, [07](07_interview_review_resources.md) | P11 capstone (choose: autonomous warehouse rover, CAN actuator arm, drone testbed, HIL bench) | Capstone with CI, HIL script, safety analysis, architecture doc, demo, interview prep |

**Weekly rhythm:** ~2–3 h reading, 4–5 h building, 1–2 h verifying/measuring, 30 min explaining answers. If working full-time, stretch to 16–20 weeks; if full-time, compress but never skip the verification/safety steps.

---

## 2. Project ladder (detailed)

### P0 — Host simulation lab (Tier 0; weeks 1–2 and ongoing)
**Goal:** use and extend [`embedded/sim`](sim/README.md) to understand control, kinematics, filters, profiles, and closed-loop simulation without hardware.
**Tasks:**
1. Run `cargo test` and read every module (`pid`, `kinematics`, `odometry`, `filters`, `transform`, `profile`, `pure_pursuit`, `robot`).
2. Add tests/experiments: step response metrics (rise time, overshoot, settling, steady-state error) for a first-order motor plant under several PID gains, saturation, and anti-windup on/off.
3. Add a **second-order plant/integrator** or a **noisy encoder/imu** model (quantization, bias, Gaussian noise) and compare filter/controller variants.
4. Add a small **trait-based HAL abstraction** (`Motor`, `Encoder`, `Imu`) so the same control code can later be backed by either sim or real hardware; run a host test with mock HAL.
**Acceptance:** new tests pass; report with plots/tables of metrics and a paragraph explaining each tuning trade-off.
**Stretch:** implement 2-state Kalman filter (position+velocity) and compare against complementary/low-pass on noisy data.

### P1 — Blinky-plus: real-time basics (Tier 1; weeks 1–2)
**Goal:** bring up a board and internalize timers, GPIO, interrupts, logging, panic, and build/debug tooling.
**Tasks:**
1. Blink LED at 1 Hz three ways: blocking delay, hardware timer interrupt, Embassy task (and RTIC if using RTIC).
2. Debounce a button (20 ms state machine, non-blocking); short press toggles pattern, long press (>1 s) changes blink rate. Log events via `defmt` RTT.
3. Read a potentiometer/ADC or internal temperature, print/filter value over UART/defmt.
4. Configure `panic-probe` + custom safe-state function (drive a "motor enable" pin low on panic), watchdog reset, and measure boot-to-blink time.
5. Measure loop timing with a GPIO toggle + logic analyzer/probe; produce `cargo size`/`cargo bloat` output.
**Acceptance:** reproducible flash/run commands; code split into `board`/`app`/`control`; timer frequency measured correct; watchdog reset tested; safe pin verified on panic/watchdog reset.
**Stretch:** do it on two ecosystems (e.g., STM32 Embassy + RP2040 Pico) and compare tooling/code.

### P2 — UART command shell + non-blocking input (Tier 1; week 2)
**Goal:** robust non-blocking communication and protocol state machine with no allocation.
**Tasks:**
1. UART RX via interrupt/DMA ring buffer; line-based shell with `heapless::String` buffer; commands: `ping`, `led on/off`, `adc`, `uptime`, `reboot`, `help`, `set pid kp=...` (store in RAM/flash).
2. Handle overflow, backspace, unknown commands, CRLF/LF, idle timeout, no partial-line blocking.
3. Move parser to a pure host-testable module with tests/fuzzing for arbitrary byte streams (never panic).
4. Optional: switch to binary framed protocol (COBS + CRC16 + sequence) and a host Rust/Python CLI to send commands/parse responses.
**Acceptance:** shell responsive while LED blinks at 100 Hz and ADC streams; malformed/partial frames tested on host and hardware; no `std`; no panics on hostile input.

### P3 — Datasheet driver with mock tests (Tier 1/2; weeks 3–4)
**Goal:** turn a real datasheet into a generic, safe, tested Rust driver.
**Pick one:** AS5600 magnetic angle sensor (I2C), MPU6050/ICM-42688 IMU (I2C/SPI), VL53L0X ToF (I2C), TMC2209 (UART), or SSD1306/ST7789 display (I2C/SPI).
**Tasks:**
1. Wire per datasheet (pull-ups, decoupling, address/CS, INT pin); scan bus / check WHO_AM_I.
2. Implement driver generic over `embedded-hal` `I2c`/`SpiDevice` + `DelayNs`: init/config, register constants, burst reads, signed/endian decoding, status/CRC checks, units types, `Error` enum, calibration (offset/scale), `is_ready`/data-ready handling.
3. Mock-based unit tests (valid reads, bad chip ID, bus errors, malformed lengths, calibration math); fuzz decoding if protocol variable.
4. Hardware demo streaming calibrated values at target rate; measure bus utilization and jitter; verify against a second reference (multimeter/protractor/known angle/oscilloscope).
5. Optional: async driver variant or publish the driver crate with docs/examples + `embedded-hal-mock` tests.
**Acceptance:** driver crate/docs/examples; test coverage of error paths; no blocking busy-waits in sample loop; measured rate/accuracy; README with wiring table and calibration procedure.

### P4 — Encoder + motor open-loop bring-up (Tier 2; weeks 3–4)
**Goal:** safely control a DC motor + read position/velocity before closing the loop.
**Tasks:**
1. Wire H-bridge driver + motor + quadrature encoder (hardware timer/PIO if possible), separate motor power rail, enable pin with pull-down, e-stop, fuse. Wheels off ground first.
2. PWM at 20 kHz with duty ramp; forward/reverse/brake/coast modes matching driver truth table; verify with scope (period, duty, dead-time/glitch-free updates).
3. Encoder decode: ticks, direction, index; compute velocity via filtered delta/dt or time-between-pulses; handle overflow/rollover; calibrate ticks/rev and verify direction sign against PWM.
4. Safety: current limit/overcurrent sense or bench supply limit; stall detection (high duty + no movement) → disable output; watchdog.
5. Host-test pure kinematics/velocity-estimator code; collect step/ramp data over UART and plot in Python/Rust.
**Acceptance:** motor direction/encoder sign documented and tested; PWM verified on scope; encoder velocity reasonably smooth without missed counts across speed range; safe-stop verified when e-stop/overcurrent/comm loss triggered; bring-up log with photos/diagram.

### P5 — Closed-loop velocity & position PID (Tier 2 or Tier 0 sim; weeks 5–6)
**Goal:** turn the plant into a precise, stable servo with tuned cascaded control and safety.
**Tasks:**
1. Port/extend PID (`sim/src/pid.rs`): anti-windup, derivative-on-measurement + low-pass, output/integral clamps, slew/acceleration limit, reset/bumpless mode transitions.
2. Fixed-rate loop (e.g., 500 Hz–1 kHz timer/Embassy/RTIC task) reading encoder delta/velocity and updating PWM at timer period boundary.
3. Tune **velocity loop** first: step response (+0.5, +1, +2 rad/s, reversals, load disturbance) — record rise time, overshoot, settling, steady-state error, current/duty slew. Then add **position loop** cascade / trapezoidal profile moves with velocity feedforward.
4. Test safety: setpoint clamp, acceleration limit, stall/current limit, command timeout → zero, e-stop, panic/watchdog safe state; verify wheels-off-ground then floor.
5. Host simulation comparison: same gains/model in `embedded/sim`; explain differences (friction, backlash, delay, quantization).
**Acceptance:** metrics table for at least 5 tuning variants (P/PI/PID with/without filter/feedforward); max overshoot/steady error targets you set and justify; no oscillation/instability across full battery voltage range and load; safety tests recorded.
**Stretch:** velocity observer/PLL (M/T method), friction feedforward, auto-tune/relay test, current loop.

### P6 — Differential-drive odometry + IMU fusion (Tier 2; weeks 7–8)
**Goal:** estimate robot pose/heading accurately enough for closed-loop driving and ROS 2/telemetry.
**Tasks:**
1. Port `kinematics.rs`/`odometry.rs` to `no_std`; integrate wheel ticks at 50–100 Hz using exact arc/midpoint; compute body twist `(v, ω)`.
2. Calibrate wheel radius/track width: drive straight 2–5 m (measure lateral drift), spin 360°/multiple turns (measure heading error); iterate; document calibration.
3. IMU: read gyro/accel (SPI/FIFO if available), calibrate gyro bias at rest; implement complementary filter (roll/pitch) and yaw gyro integration; fuse gyro yaw rate with wheel odometry yaw (complementary/EKF) to reject turn-slip drift; test on figure-8 and carpet vs hard floor.
4. Log `(wheel v,ω, encoders, gyro, fused pose, timestamps)` at 50–100 Hz; host analysis script computes errors vs known marks/distance and plots trajectories (Rerun/CSV/matplotlib/Rust).
5. Add safety/health: stale IMU/encoder detection, NaN/plausibility checks, slip/jump detection, telemetry frames with quality/stamps.
**Acceptance:** report with pose error over 10 m straight, 5×360° turns, and figure-8; show fused heading improves over wheel-only on slippery/uneven surface; code host-tested + on-target; calibration procedure reproducible.
**Stretch:** 2-state Kalman filter for yaw/velocity, accel-based tilt compensation, magnetometer heading fusion (with hard/soft-iron calibration), low-power/sleep strategy.

### P7 — Line follower / maze rover (Tier 2; weeks 7–8)
**Goal:** integrate sensors + control + state machine into a fun autonomous behavior.
**Tasks:**
1. IR reflectance array (e.g., 5–8 sensors) or camera/ToF; calibrate thresholds per sensor on the track (white/black, ambient light); optional sensor fusion/averaging.
2. Control: PID on line position error → differential-drive `(v, ω)` with speed-dependent gain/lookahead; search/reacquire state machine on line loss; dead-end/turn detection; speed limits + slew. Simulate sensor/plant in host sim first.
3. Maze upgrade: wall-following (ToF/ultrasonic) or left/right-hand rule / flood-fill with path memory; state machine for junctions/dead ends; log decisions/telemetry.
4. Tune on track at multiple speeds/lighting; measure lap time, line-loss recovery, overshoot; test battery voltage low condition; watchdog/safety.
**Acceptance:** reliable laps at target speed across lighting changes; documented tuning procedure and state machine diagram; safety/limits; demo video + metrics.
**Stretch:** adaptive threshold auto-calibration at start, PID auto-tune, shortest-path maze exploration, camera-based lane detection on host.

### P8 — Host ↔ MCU bridge + ROS 2 rover (Tier 3; weeks 9–10)
**Goal:** real robotics architecture — MCU hard real-time firmware + Linux host ROS 2 stack + autonomous navigation.
**Tasks:**
1. **Protocol crate** shared host/firmware: COBS/CRC frames or postcard; messages for setpoint, odometry, IMU, status/faults, heartbeat; sequence/timestamps/version; commands padded/clamped; lease timeout; host tests (fuzz/malformed/roundtrip).
2. **Firmware:** setpoint yaw/velocity → wheel targets with acceleration/steering limits; telemetry 50–100 Hz; heartbeat/lease timeout → safe stop; e-stop/fault latch; optionally IMU on MCU and fused pose.
3. **Host Rust bridge** (Tokio service; use serialport/socketcan or Zenoh): publish `nav_msgs/Odometry` `/odom`, `sensor_msgs/Imu` `/imu`, TF `odom→base_link`; subscribe `/cmd_vel` → send setpoints; diagnostics/battery/temperature/loop stats; log frames/MCAP/Rerun; clean shutdown sends zero command.
4. **ROS 2 integration:** choose `rclrs` native or `roslibrust` or a thin Python/C++ ROS node + Rust bridge service (document trade-off). Package launch file, params, RViz config, static TFs (`base_link`→`laser`/`imu_link`), URDF/xacro robot description.
5. **Autonomy:** 2D lidar (LD19/RPLIDAR) driver on host; SLAM (`slam_toolbox`) offline map + AMCL localization or custom; Nav2 (or custom A* + pure pursuit/DWA) to waypoints; obstacle avoidance, recovery, velocity limits; hand-drawn test arena/obstacles.
6. **Verify:** end-to-end waypoint mission; measure cross-track error, stop distance in front of obstacle, latency from command to motion, loop jitter, comms loss behavior (kill host process → robot stops within timeout), battery runtime; record rosbag/Rerun logs; replay tests in simulation/fake firmware.
**Acceptance:** robot autonomously navigates mapped area to goals without collisions at safe speed; firmware stops on command loss/heartbeat/e-stop; TF tree and topics documented (`ros2 topic list/info`, `view_frames`); metrics + demo video + architecture doc; integration test in CI with fake firmware/hardware sim.
**Stretch:** Zenoh bridge for remote telemetry/fleet; local planner DWA/MPPI tuning; AprilTag docking; dynamic obstacle avoidance; voice/web dashboard (Tokio+Axum) exposing status/e-stop/telemetry (auth-secured).

### P9 — Robot arm IK + trajectory + control (Tier 2/4; weeks 9–10)
**Goal:** apply kinematics/dynamics/safety to a multi-joint arm.
**Tasks:**
1. Model a 2-link planar (sim) or 3–6 DOF arm (real or simulated); derive DH transforms/FK; implement 2-link analytic IK + general damped least-squares numerical IK with joint limits, branch choice, singularity handling; Jacobian test `ẋ≈J q̇`.
2. Trajectory: trapezoidal/S-curve joint or Cartesian profiles (see `sim/src/profile.rs`); synchronized joints; velocity/acceleration limits; Cartesian straight-line IK with small step interpolation; collision/workspace checks.
3. Hardware (steppers/servos/bus servos): homing/limit switches, microstepping/steps-per-rev, current/torque limits, gravity feedforward/PD+FF, smooth trajectories, joint limits soft/hard, e-stop, watchdog, current/temperature monitoring; backdrivability/safety around people.
4. Optional ROS 2/MoveIt 2 integration or Rerun visualization; calibration (zero offsets, link lengths, tool frame); repeatability/accuracy test with markers/paper grid.
**Acceptance:** arm reaches target poses/points along trajectories with measured accuracy/repeatability; IK fails gracefully outside workspace/singularities; limit/e-stop/overcurrent tests; demo + math derivation doc.
**Stretch:** 6-DOF IK/IKFast-like solver/RRT in joint space, gravity compensation torque model, force/tactile safety, bus-servo sync read/write, MoveIt/RViz integration.

### P10 — Advanced / capstone options (Tier 3/4; weeks 11–12)
Pick one substantial project; combine everything and emphasize testing/safety/measurement.

**A. Autonomous AMR/warehouse rover (recommended capstone)**
- Tier 3 rover + custom arena with obstacles/waypoints/charging station; ROS 2 Nav2 (+ SLAM/localization) or custom planner/local controller; docking/AprilTag; telemetry dashboard; fault injection (comm loss, sensor dropout, e-stop, low battery); HIL regression; measure success rate across ≥20 runs, localization error, obstacle stop distance, latency/jitter, battery runtime; safety analysis/FMEA; architecture doc + demo.

**B. CAN actuator network / multi-joint arm or quadruped**
- STM32G4/FDCAN or Linux socketcan + 4–8 nodes (motor controllers/sensors); custom or CANopen-like protocol with IDs, heartbeats, timeouts, firmware update; host Rust `socketcan` tool; synchronized joint commands; measure bus load/latency/jitter; safety: node loss → fail-safe, E-stop broadcast; HIL with simulated nodes.

**C. Drone/quadcopter flight-controller testbed (careful! props off for bench)**
- Custom flight controller firmware or companion; IMU SPI high-rate, attitude estimation (Mahony/EKF), rate/attitude PID cascade, motor mixer, ESC PWM/DShot, arming/failsafe; bench test with motor test stand/one-axis gimbal + HIL simulator; **safety:** props off, tether/guard, never indoor untethered; measure attitude tracking/step response, motor latency, failsafe. (Alternatively build a 1-DOF balancing reaction-wheel or inverted pendulum — safer and teaches attitude control + LQR/PID.)

**D. HIL bench + OTA/robustness capstone**
- HIL test rig (host drives GPIO/analog/CAN/serial, reads outputs/logs) running automated regression scenarios on every commit; bootloader/OTA with signed A/B partitions and rollback; fault-injection suite (brownout, watchdog, comm errors, sensor disconnect, corrupted frames); CI + nightly HIL artifacts; safety traceability matrix. Great systems/embedded portfolio piece even without a fancy robot.

**E. Embedded ML / vision on robot**
- Camera + Rust perception on host (AprilTag/object detection/line detection/segmentation with `candle`/`ort`/OpenCV) → commands to MCU rover; measure end-to-end latency/accuracy/power; safety layering with lidar/ToF/bumpers; document model export/quantization/inference pipeline; privacy/security considerations.

**Capstone acceptance (all):** CI + tests green; repeated reliability measurements; documented failure modes + mitigations; safety/hardware e-stop verified; complete README with BOM, wiring, architecture diagram, calibration, build/flash/run instructions, demo media, and interview-ready explanation.

---

## 3. Extra exercises (short, do them alongside projects)

1. **Type-state robot mode:** `Robot<Disarmed>`/`Robot<Armed>`/`Robot<Fault>` with `arm()`/`disarm()`/`tick()` only valid in states; write compile-fail tests or unit tests for transitions; compare with runtime enum state machine.
2. **Timeout/safety table:** enumerate failure modes (host crash, UART disconnect, IMU stuck, encoder disconnect, overcurrent, brownout, watchdog reset, stack overflow) and write the detection + safe response + test for each.
3. **Quaternion edge cases:** test 180° rotations, near-identity slerp, gimbal-lock Euler conversion, normalization drift after many updates; fix/verify in `transform.rs`.
4. **Bus timing budget:** calculate I2C/SPI/UART/CAN utilization and worst-case latencies for a given sensor/actuator set at chosen loop rates; identify bottlenecks; propose architecture.
5. **Kalman tuning lab:** simulate sudden sensor outlier/step bias; compare innovation gating, Q/R changes, and covariance reset; write a short report.
6. **Frame bug hunt:** deliberately introduce a 90° yaw frame error in a simulated lidar/TF transform and explain the symptoms in map/costmap; then fix and add a test for frame consistency.
7. **No_std portability:** compile your control crate with `#![no_std]` and a `thumbv7em-none-eabihf` target (`cargo check --target ...`); remove `std`/allocation; replace `sin/cos` with `libm`/`micromath`; compare results to host `f64` reference within tolerance.
8. **Power budget:** for your rover, estimate average/peak current for MCU, sensors, lidar, host SBC, motors; choose battery capacity/C-rating/regulators; measure actual runtime and compare.
9. **ROS 2 QoS mismatch:** create a publisher/subscriber pair with incompatible QoS; observe no messages; fix; write notes on sensor vs command QoS and test reliability on flaky Wi-Fi.
10. **Portfolio review:** record a 7–10 minute demo video with architecture diagram, live robot, failure-mode demonstration (e-stop/comm loss), measured metrics, and lessons learned; list 10 interview questions you can now answer.

---

## 4. Self-assessment rubric (embedded + robotics)

| Area | 1 (beginner) | 3 (working) | 5 (job-ready / strong) |
|---|---|---|---|
| Embedded Rust basics | Blinks LED with examples | Builds `no_std` firmware with HAL, interrupts, timers, UART, DMA, debugging | Designs reusable no_std architecture, typestate HAL, handles stack/size/power/errors, reads datasheets and writes drivers |
| Concurrency/async | Uses blocking loops | Embassy/RTIC tasks, shared state safely, interrupt priorities | Designs deterministic multi-rate real-time firmware, analyzes WCET/jitter, DMA/cache correctness, safe fault handling |
| Hardware/buses | Wires modules with guides | UART/I2C/SPI sensors, PWM motors, encoders, protocol framing | CAN/CAN-FD/network, bus budgeting, electrical noise/power/safety, driver crates + HIL |
| Control & estimation | Implements PID from formulas | Tunes PID/cascade, filters, odometry, understands drift/windup/noise | Models plants, FF/LQR/MPC intuition, sensor fusion (KF/EKF), robust to saturation/noise/delay, measures |
| Robotics math | Uses transforms with help | Kinematics/IK/transforms/quaternions correctly, frames/units disciplined | Derives FK/IK/Jacobian, plans trajectories, handles singularities/constraints, debugging frame/math bugs |
| Planning/ROS 2 | Runs examples | ROS 2 pub/sub/TF/QoS/Nav2/SLAM stack; custom planner/bridge | Designs end-to-end robot architecture, real-time split, localization/nav tuning, fleet/telemetry, sim/HIL testing |
| Safety/engineering | Aware of risks | E-stop/watchdog/timeouts/limits, tests failures, documents | Hazard analysis/FMEA, layered safety architecture, standards awareness, secure boot/OTA, reproducible builds |
| Portfolio | Follows tutorial | Personal projects with README/tests/demo | Measured results, HIL/CI, architecture/safety docs, polished demos, can defend trade-offs |

**You are job-ready for embedded/robotics roles when:** you have shipped (and can explain in depth) at least 3 projects across firmware, control, and robotics integration; you can debug timing/memory/bus/hardware issues with instruments and code; you can derive/verify robot math and control designs; you can explain safety architecture beyond "the software stops the motors"; and you consistently measure and document results.
