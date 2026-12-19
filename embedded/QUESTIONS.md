# Embedded Rust & Robotics Questions

Active-recall bank for embedded Rust and robotics. Cover the answer, say it out loud, then reveal. Load into the quiz runner with:

```bash
cd tools/quiz_cli
cargo run -- --source embedded-questions --count 15 --seed 7
```

## Embedded Rust fundamentals

<details><summary>1. What is `no_std` and what replaces `std` on a bare-metal MCU?</summary>
`no_std` removes the standard library; the program uses `core` (Option, Result, slices, iterators, traits) and optionally `alloc` with a custom global allocator. Runtime/startup (`cortex-m-rt`/`riscv-rt`/vendor HAL) initializes memory and calls `#[entry]`, with `#![no_main]` and exactly one `#[panic_handler]`. No OS, threads, files, or default allocator.
</details>

<details><summary>2. What is the difference between a PAC, a HAL, and a BSP?</summary>
A PAC (Peripheral Access Crate) exposes raw SVD-generated register blocks for an MCU. A HAL wraps the PAC in safe typed APIs (clocks, pins, buses, timers, DMA). A BSP/board crate configures a specific board (named pins/LEDs, external devices). Generic driver crates sit above `embedded-hal` traits so they work across HALs.
</details>

<details><summary>3. How does ownership improve hardware safety?</summary>
Peripherals are singletons taken once; moving a pin or peripheral into a driver prevents aliasing/conflicting use; typestate APIs encode pin/clock configuration in types so invalid sequences do not compile; the borrow checker prevents simultaneous mutable access to shared state; RAII can enforce safe cleanup. It eliminates many C bugs (double init, pin conflicts, use-after-free) at compile time.
</details>

<details><summary>4. What is a typestate pin API? Give an example.</summary>
The pin's state is encoded in type parameters: an unconfigured pin has no output methods; `into_push_pull_output()` consumes it and returns `Pin<Output<PushPull>>` with `set_high`/`set_low`; `into_floating_input()` returns an input pin with `is_high`. Invalid transitions fail to compile at zero runtime cost.
</details>

<details><summary>5. Why is `static mut` discouraged in Rust embedded? What should you use instead?</summary>
Taking references to `static mut` can create aliasing and data races across interrupts/threads and defeats compiler assumptions. Use `StaticCell` for one-time `&'static mut`, `Mutex<RefCell<T>>` with a critical section, atomics, RTIC/Embassy managed resources, or a carefully documented `UnsafeCell` abstraction.
</details>

<details><summary>6. How do you safely share data between an ISR and main?</summary>
For flags/counters use atomics with Release/Acquire ordering around payload publication. For compound data use `critical_section::with` around `RefCell` access (keep tiny), lock-free single-producer/single-consumer ring buffers, double buffering, Embassy `Signal`/`Channel`, RTIC shared resources, or DMA ownership handoff. Never use unprotected `RefCell`/`static mut` across contexts.
</details>

<details><summary>7. What is a critical section and what is its cost?</summary>
A region where interrupts are disabled (or a lock is taken on multi-core/RTOS targets) so access is atomic relative to other contexts. Cost is added interrupt latency/jitter, so keep critical sections to a few instructions or a short copy; never call buses, format, or block inside one.
</details>

<details><summary>8. Explain DMA buffer lifetimes and common pitfalls.</summary>
DMA accesses memory asynchronously outside the borrow checker. Pitfalls: CPU touching or freeing/moving a buffer while DMA is active; missing cache clean/invalidate on D-cache MCUs or unaligned buffers; reusing a stream before completion; ignoring error flags. Use `'static` aligned buffers (`StaticCell`), ownership-transfer APIs that return buffers on completion/cancel, proper cache maintenance/barriers, and disable/wait before reuse.
</details>

<details><summary>9. What is volatile and why do MMIO registers need it?</summary>
Volatile tells the compiler accesses have side effects and must not be removed, coalesced, or reordered; hardware registers can change externally. HAL/PAC accessors use `read_volatile`/`write_volatile` plus barriers. Volatile is not synchronization: it does not make accesses atomic or order other memory across contexts.
</details>

<details><summary>10. Explain `embedded-hal` 1.0 traits and the difference from async/nb.</summary>
`embedded-hal` 1.0 defines blocking traits such as `OutputPin`, `InputPin`, `DelayNs`, `I2c`, `SpiDevice`/`SpiBus`, `SetDutyCycle`, `Adc` with associated `ErrorType`. `embedded-hal-async` mirrors them with `async fn`; `embedded-hal-bus` adds bus sharing adapters; `embedded-io`/`embedded-io-async` cover byte streams; `nb` is the older non-blocking WouldBlock convention. `SpiDevice` owns chip-select transaction semantics; `SpiBus` is raw bus access.
</details>

<details><summary>11. How do you write a HAL-independent driver and test it?</summary>
Bound generics on embedded-hal traits (`I2c`, `SpiDevice`, `DelayNs`), avoid vendor types, use fixed buffers and a typed `Error<E>` enum, decode endianness/status/units, validate chip IDs, and document init timing. Unit-test with a mock bus (`embedded-hal-mock` or a small register-bank mock) covering valid reads, malformed lengths, bad IDs, and bus errors.
</details>

<details><summary>12. Embassy vs RTIC vs bare interrupts: how do you choose?</summary>
RTIC gives priority-based interrupt concurrency with compile-time resource ceilings, ideal for deterministic periodic hard real-time control without async. Embassy gives async/await cooperative tasks, timers, async HALs and I/O stacks (USB/Ethernet/BLE), with interrupt executors for high-priority loops. Bare interrupts/super-loop suits tiny firmware or bring-up. Choice also depends on HAL support and team familiarity.
</details>

<details><summary>13. What are cooperative-scheduling pitfalls in Embassy?</summary>
Async tasks only yield at `.await`; long CPU work or blocking waits starve other tasks. Use `Timer::at` with fixed cadence and overrun detection, break long work into steps, keep tight loops in an interrupt executor/high-priority task, be careful with cancellation at `select`/timeouts, and size static task pools/futures because futures live in RAM.
</details>

<details><summary>14. Panic strategies for a robot MCU?</summary>
`panic-halt` loops forever (bad if motors stay driven); `panic-probe` logs via RTT/defmt and halts; a custom handler can disable motor outputs/driver enable pins, latch a fault, log, and reset. Always combine with hardware watchdog, motor enable pull-downs/relays, and a physical e-stop so the robot is safe even if the MCU dies.
</details>

<details><summary>15. How do you size stack and detect overflow on an MCU?</summary>
Stack size comes from linker/memory layout; large locals/recursion/async futures consume it. Use `flip-link` to place the stack below RAM so overflow faults instead of corrupting data, stack painting/high-water-mark checks in debug, `cargo-call-stack`/map files, avoid large ISR locals, and test a deliberate overflow path.
</details>

<details><summary>16. What is PWM frequency/resolution choice for a DC motor?</summary>
Choose ~15–30 kHz to be above audible noise while limiting switching loss; resolution = log2(timer_clock / PWM_freq), check it is enough (often ~10+ bits is fine). Update duty via shadow/preload registers at period boundaries to avoid glitches, respect driver truth tables (brake vs coast), and add dead-time for complementary H-bridge outputs.
</details>

<details><summary>17. How do you estimate wheel velocity cleanly at low speed?</summary>
Fixed-period tick counting quantizes badly when few pulses arrive. Measure time between pulses with a high-resolution timer (M/T method) or use a velocity observer/Kalman filter fusing position increments with a motor model; low-pass filter appropriately, handle direction changes and timer overflow, and never divide by near-zero dt.
</details>

<details><summary>18. How do you read an incremental quadrature encoder reliably?</summary>
Prefer hardware timer encoder mode or PIO (RP2040) at high speed; handle 4x decoding, direction, index/Z pulse, overflow and glitches. Software EXTI decoding may miss edges at high RPM. Verify encoder sign matches motor polarity; calibrate ticks/rev and wheel radius; watch gear backlash.
</details>

<details><summary>19. What is the IMU calibration and fusion pipeline?</summary>
Calibrate gyro bias at rest (and temperature drift where needed), accelerometer offset/scale, magnetometer hard/soft iron, and mounting rotation to the robot frame. Fuse gyro (short-term accurate, drifts) with accelerometer (absolute gravity/tilt, noisy/vibration) using a complementary/Mahony/Madgwick filter or EKF; yaw needs magnetometer/GPS/odometry/vision. Validate with static and figure-8 tests.
</details>

<details><summary>20. UART/I2C/SPI/CAN: when choose which?</summary>
UART: simple point-to-point async, debug/GPS/lidar/host link, needs framing. I2C: 2-wire multi-drop medium speed, low-rate sensors/config, pull-ups/clock stretching. SPI: 4-wire high speed full-duplex, CS per device, IMUs/displays/flash. CAN: differential robust multi-drop with arbitration/error handling for noisy actuator/sensor networks. Ethernet/high bandwidth for host perception/planning.
</details>

<details><summary>21. What does a robust binary serial protocol include?</summary>
COBS or length-prefixed framing with a sync/resync delimiter, version, message ID, sequence number, timestamps, bounded max length, CRC, resync behavior on corruption, timeout for partial frames, and decode tests/fuzzing for malformed/hostile bytes. Fixed-size buffers avoid allocation/fragmentation. Heartbeat/lease plus safe timeout behavior at the actuator.
</details>

<details><summary>22. How does CAN arbitration work and why limit bus load?</summary>
Nodes send dominant/recessive bits; a node losing arbitration (recessive while another sends dominant) stops non-destructively and retries; lower numeric IDs win. Error frames/counters can eventually bus-off a faulty node. Above ~70–80% utilization worst-case latency/jitter rise and deadlines can be missed; budget bandwidth and prioritize safety commands.
</details>

<details><summary>23. How do you test embedded firmware without hardware?</summary>
Split pure logic (control, kinematics, filters, protocol, state machine) into host-testable modules; mock embedded-hal traits for drivers; run CI `cargo check --target thumbv7em-none-eabihf`, clippy/fmt/size/deny; use simulation/replay; on target use `defmt-test`/`embedded-test` and hardware-in-the-loop for timing/peripherals/safety, including fault injection.
</details>

<details><summary>24. What should be verified in a HIL test for a motor controller?</summary>
Flash firmware, drive commands/e-stop/fault inputs, measure PWM/current/encoder response, test step/disturbance response, limit saturation/slew, command timeout stops within budget, e-stop and overcurrent paths, watchdog reset/recovery, panic safe-state, boot self-test, and bootloader/OTA rollback. Hardware rig must have current limits, fusing, guards.
</details>

## Robotics math, control, and systems

<details><summary>25. Differential-drive forward/inverse kinematics and odometry?</summary>
Forward: `v = (v_r + v_l)/2`, `omega = (v_r - v_l)/L`. Inverse: `v_r = v + omega*L/2`, `v_l = v - omega*L/2`. Encoder distances `ds = (ticks/CPR)*2*pi*r`; integrate exact arc `R = ds/dtheta` or midpoint for small rotation. Calibrate wheel radius (distance scale) and track width (heading drift); wheel slip/carpet causes yaw drift, so fuse IMU/localization.
</details>

<details><summary>26. Why does gyro integration drift and how do you fix it?</summary>
Gyro bias, noise, and temperature drift integrate into unbounded angle error. Calibrate bias at rest, fuse with accel for roll/pitch (complementary/Mahony/EKF), fuse yaw with magnetometer/GPS/odometry/vision, optionally estimate bias as a filter state, apply zero-velocity updates, and reject saturated/noisy samples.
</details>

<details><summary>27. PID: windup, derivative kick, and derivative noise fixes?</summary>
Anti-windup: conditional integration/back-calculation plus integral limits. Derivative kick: differentiate measurement (`-dy/dt`) instead of error and/or weight setpoint. Noise: low-pass filter the derivative, use a velocity observer/filtered measurement, limit Kd. Also clamp output, slew-limit commands, apply deadband/backlash compensation, reset on mode changes, and use actual dt.
</details>

<details><summary>28. Explain cascade control and feedforward for motors/arms.</summary>
Inner loops are faster: current/torque -> velocity -> position; outer loops produce setpoints for inner loops with clamps and bandwidth separation (typically 5–10x). Feedforward adds known command (velocity FF for position, inertia/friction FF, gravity compensation for arms) so feedback mainly corrects errors/noise, improving tracking and allowing lower gains.
</details>

<details><summary>29. LQR vs MPC?</summary>
LQR solves an infinite-horizon linear quadratic problem offline/at init for a gain K (`u = -Kx`), cheap online, no hard constraints; Q penalizes state error, R control effort. MPC optimizes a finite-horizon constrained problem each step (QP/nonlinear), handles actuator/velocity/obstacle constraints and preview, but costs compute/implementation complexity; use when constraints matter and compute fits the loop.
</details>

<details><summary>30. Complementary vs EKF for IMU attitude?</summary>
Complementary: cheap high-pass gyro + low-pass accel blend with time constant tau; simple, no covariance, empirical tuning, accelerations/vibration corrupt tilt. EKF: probabilistic fusion with process/measurement noise Q/R, handles bias/multiple sensors/variable rates/gating/uncertainty, more math/tuning/compute. Mahony/Madgwick are lightweight SO(3) complementary filters widely used on MCUs.
</details>

<details><summary>31. Explain pure-pursuit lookahead trade-offs.</summary>
Curvature `kappa = 2*y_robot / d^2` (or `2y/L_d^2` with lookahead distance L_d); `omega = v*kappa`. Small lookahead tracks tightly but oscillates/amplifies noise/latency; large lookahead cuts corners and is sluggish. Use speed-dependent lookahead, clamp curvature/rate, slow down for large heading errors, and add a velocity profile for timing.
</details>

<details><summary>32. Quaternion conventions and gimbal lock?</summary>
Unit quaternion `w + xi + yj + zk`, Hamilton product composition (order matters, non-commutative), conjugate/inverse, rotate via `q v q*`, `q` and `-q` are the same rotation, slerp along shortest path with sign check. Euler angles have gimbal lock and order dependence; keep quaternions/rotations internally and convert to Euler only for display. Watch `wxyz` vs `xyzw`, Hamilton vs JPL, active/passive conventions.
</details>

<details><summary>33. A* vs Dijkstra vs RRT/RRT* vs DWA?</summary>
Dijkstra expands by cost g (optimal, broad); A* adds admissible heuristic h (`f=g+h`) to focus search; weighted A* is faster/suboptimal. RRT samples random tree nodes for high-DOF/kinodynamic planning (probabilistically complete, non-optimal); RRT* rewires for asymptotic optimality. DWA is a local reactive planner sampling velocity commands, simulating short trajectories, and scoring clearance/goal/velocity; it can hit local minima.
</details>

<details><summary>34. How does SLAM work and why is loop closure important?</summary>
Front-end estimates motion/odometry/landmarks/scan matching; back-end optimizes poses and map (pose graph/factor graph/bundle adjustment). Odometry drifts, so recognizing a revisited place creates a loop-closure constraint that corrects accumulated drift/map deformation; false loops need robust kernels/verification. 2D lidar SLAM (slam_toolbox/Cartographer) runs on a host; MCU handles low-level control/odometry.
</details>

<details><summary>35. How do you fuse wheel odometry with IMU yaw?</summary>
Wheel yaw `(v_r - v_l)/L` drifts on turns/slip and isn't observable when stationary; gyro yaw rate is accurate short-term but has bias/saturation. Use a complementary filter or 2-state KF (yaw + gyro bias) with gyro rate prediction and wheel/heading measurements, weight gyro more during slip/fast turns, reject outliers via innovation gating, and validate on figure-8/floor-vs-carpet tests.
</details>

<details><summary>36. Design an e-stop/safety architecture for a motorized robot.</summary>
Independent layers: physical e-stop cuts motor power/enable; hardware overcurrent comparator/timer break/fuses; MCU safety supervisor checks heartbeat/lease/current/temperature/sensor health and latches faults with zero output; control clamps velocity/accel/current/torque/position; host/ROS watchdog/limits; mechanical guards/brakes/limit switches. Test every failure mode and require explicit fault clear + re-arm.
</details>

<details><summary>37. Why split a robot across an MCU and a Linux/ROS 2 host?</summary>
MCU provides deterministic hard real-time motor/sensor loops, low latency, bare-metal safety, immediate boot; Linux/ROS 2 provides perception, SLAM, planning, rich libraries, GPU/network. Link via framed UART/CAN/USB/Ethernet/Zenoh/micro-ROS with heartbeat/lease timeout so host/Wi-Fi/ROS failure stops the robot; timestamps/TF frames must be consistent.
</details>

<details><summary>38. What is the MCU ↔ ROS 2 topic/TF mapping for a differential rover?</summary>
Bridge `/cmd_vel` (Twist: linear.x, angular.z) -> clamped/scaled Setpoint with lease; MCU telemetry -> `/odom` (pose/twist) and TF `odom -> base_link`; static TFs `base_link -> laser/imu_link/camera`; diagnostics/faults on another topic. map->odom comes from SLAM/localization (AMCL/pose graph). Keep hard real-time loop off ROS topics.
</details>

<details><summary>39. What is a nonholonomic constraint and how does it affect planning?</summary>
Nonholonomic constraints restrict instantaneous velocities (a car/differential drive cannot translate sideways immediately) without reducing reachable configurations; trajectory/path must respect turning radius/turning-in-place/heading. Holonomic platforms (mecanum/omni, arms) can move in all directions instantly. Planners need kinematic feasibility (Hybrid A*, state lattice, DWA) or smoothing/heading control.
</details>

<details><summary>40. How do you structure firmware so tests and ports stay easy?</summary>
Keep pure logic (control, kinematics, filters, protocol, state machine) separate from HAL/board wiring; use embedded-hal traits and mocks at boundaries; put safety/supervisor state machine in its own module; use typed units/frames; host-test and simulate; enforce fixed-rate loop with bounded allocation-free math; make board config explicit and documented.
</details>
