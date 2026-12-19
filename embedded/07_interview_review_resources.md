# 07 — Embedded & Robotics Interview Review, Debugging Playbooks, Resources

Use this document for active recall and interview practice after working through the other docs and projects. Answer questions aloud or in writing before reading the answer; revisit weekly with spaced repetition.

---

## 1. Embedded Rust interview questions

### 1.1 `no_std`, toolchain, architecture

**Q1. What is `no_std` and how does a Rust program run on a bare-metal MCU?**
`no_std` disables the `std` crate; the program uses `core` (and optionally `alloc` with a global allocator). The runtime crate (`cortex-m-rt`, `riscv-rt`, or vendor startup) supplies the vector table, startup code that initializes `.data`/`.bss`, and calls the `#[entry]` function, which is `-> !`. The crate is `#![no_main]`, provides exactly one `#[panic_handler]`, and links against a memory layout (`memory.x`/linker script) matching the MCU's flash/RAM/peripheral addresses. There is no OS, threads, or dynamic loader; interrupts and a main loop/tasks form concurrency.

**Q2. Difference between `core`, `alloc`, and `std` on embedded?**
`core` is always available: `Option`, `Result`, iterators, slices, traits, `fmt`, atomics (target-dependent). `alloc` adds heap types (`Vec`, `Box`, `String`, `Rc`) but requires a `#[global_allocator]` and reserved RAM; avoid in ISRs/control loops due to unpredictability/fragmentation. `std` adds OS facilities (files, threads, networking, time, unwinding) and isn't available on bare-metal MCUs (use `heapless`/fixed buffers/static storage instead).

**Q3. How do you cross-compile and flash?**
Install the target (`rustup target add thumbv7em-none-eabihf`), configure `.cargo/config.toml` with target + runner (e.g., `probe-rs run --chip ...`), provide `memory.x`/`build.rs` link args; build/flash with `cargo run`/`probe-rs`/`espflash`. Debug with probe-rs/GDB/RTT/`defmt`, scope/logic analyzer for timing/buses.

**Q4. PAC vs HAL vs BSP?**
PAC (Peripheral Access Crate) exposes raw SVD-generated register blocks (unsafe-ish/low-level). HAL wraps PAC with safe typed APIs (pins, clocks, buses, DMA, typestate). BSP/board crate fixes a specific board (named LEDs/pins, external devices, init). Drivers are generic over `embedded-hal` traits so they work across HALs.

**Q5. What does the linker script/memory layout control?**
Places vector table, `.text`/`.rodata` in flash, `.data`/`.bss`/stack/heap in RAM (some sections in tightly coupled memory/DMA-capable RAM); enforces size limits (overflow errors); defines stack placement/size. `flip-link` moves stack below RAM to turn overflow into a fault rather than corrupting data.

**Q6. Explain `#[entry]`, `#[panic_handler]`, and `#[no_mangle]`.**
`#[entry]` marks the reset-handler entry point (from `cortex-m-rt`), called by startup with `-> !`. `#[panic_handler]` defines what happens on panic (halt, log via probe, safe-state actuators, reset); exactly one in the binary. `#[no_mangle]`/`#[unsafe(no_mangle)]` (edition 2024) prevents symbol mangling for C ABI/FFI, interrupt vectors, or linker-required symbols.

**Q7. How do you decide between Embassy, RTIC, and bare interrupts?**
RTIC: deterministic interrupt priorities, compile-time checked shared resources/priority ceilings, periodic hard real-time tasks, no async/await. Embassy: async/await ergonomics, timers, async I/O stacks (USB/Ethernet/BLE), cooperative tasks/executors, interrupt executors for priority. Bare interrupts: simple/small firmware or minimal bring-up; harder once multiple rates/stacks exist. Choice also depends on HAL ecosystem support and team familiarity.

### 1.2 Ownership, HALs, peripherals

**Q8. How does Rust's ownership help embedded hardware access?**
Peripherals are singletons (`Peripherals::take()` once), pins/peripherals move into drivers/configurators so two pieces can't alias the same hardware, typestates encode pin/clock state in types (unconfigured vs output vs alternate function), and borrow rules prevent simultaneous conflicting access. This eliminates many C bugs (double-init, use-after-deinit, pin conflicts).

**Q9. What is a typestate API? Give an embedded example.**
State encoded in generic type parameters so only valid operations exist in each state: e.g., `Pin<Input<Floating>>` has `is_high()`, `Pin<Output<PushPull>>` has `set_high()`; `into_push_pull_output()` consumes the old pin and returns a new state; `I2c` must be configured before `write_read` methods compile; robot mode types `Disarmed/Armed/Fault`. Prevents misuse at compile time with zero runtime cost (at the cost of type complexity/code size).

**Q10. How do you write a HAL-independent driver?**
Bound generics on `embedded-hal` traits (`I2c`, `SpiDevice`, `DelayNs`, `OutputPin`, `SetDutyCycle`), avoid HAL/vendor types; use fixed buffers, typed `Error` enum, unit conversions/calibration; keep hardware init sequence documented; test with mock implementations (`embedded-hal-mock`/custom); optionally feature-gate async variant and `defmt`.

**Q11. Why `SpiDevice` instead of `SpiBus`?**
`SpiDevice` owns chip-select behavior and guarantees a transaction holds the bus/locks it, asserts CS, performs operations, flushes, deasserts CS, unlocks. `SpiBus` is raw bus operations without CS management. For multiple devices on one SPI bus, create per-device `SpiDevice` handles (with separate CS pins) wrapped in `RefCell`/`Mutex`/`embedded-hal-bus` adapters.

**Q12. How do you share an I2C/SPI bus between tasks/drivers?**
Single-threaded: wrap in `RefCell`/`embedded-hal-bus` `RefCellDevice` (checked borrow, panics on conflicting borrow if misused). Interrupt/multi-task: use a `Mutex` with appropriate raw mutex (`CriticalSectionRawMutex`/async mutex) or a bus-manager task that serializes transactions. Keep transactions short; avoid holding a lock across delays; use DMA/async where appropriate; handle errors/recovery.

**Q13. What is `embedded-hal` 1.0 vs `embedded-hal-async` vs `nb`?**
`embedded-hal` 1.0 defines blocking traits (`OutputPin`, `I2c`, `SpiDevice`, `DelayNs`, `SetDutyCycle`, etc.) with associated `ErrorType`. `embedded-hal-async` mirrors them with `async fn` for async executors/HALs (Embassy). `nb` (`nb::Result`) is the older non-blocking/WouldBlock convention still used by some drivers/APIs; not the same as async (no executor, manual polling/state). `embedded-io`/`embedded-io-async` replace serial traits; `embedded-hal-bus` provides sharing wrappers.

### 1.3 Interrupts, concurrency, memory

**Q14. How do you safely share data between an ISR and main/tasks?**
Simple flags/counters: atomics (`AtomicBool/U32`, `portable-atomic` if target lacks CAS) with `Release`/`Acquire` ordering around payload publication. Compound data: `critical_section::with` around `RefCell` access (keep tiny), lock-free ring buffer/SPSC queue, double-buffering, `Signal`/`Channel` (Embassy), RTIC shared resources with ceilings, or DMA ownership handoff. Never unsynchronized `static mut`/`RefCell` across contexts (data race = UB). Ensure compiler/CPU ordering; volatile/MMIO via HAL/PAC with barriers.

**Q15. What is a critical section and what's the cost?**
Code region where interrupts are disabled (or a lock is held on multi-core/RTOS), giving atomic access relative to interrupt handlers. Cost: adds interrupt latency/jitter; keep sections to a few loads/stores/arithmetic; never bus I/O, logging, formatting, or long loops inside. `critical-section` crate abstracts platform implementation; nesting counted.

**Q16. Explain atomics memory ordering (`Relaxed`, `Acquire`, `Release`, `SeqCst`) briefly.**
`Relaxed`: atomicity only, no ordering of surrounding accesses. `Release` store: prior writes become visible before this store to a thread that performs an `Acquire` load seeing that store. `Acquire` load: subsequent reads see everything published before the matching release store. Together implement publish/consume (ISR writes buffer then release-stores flag; consumer acquire-loads flag then reads buffer). `SeqCst` adds a global total order (rarely needed on single-core MCUs; stronger/higher cost). Use `Relaxed` for independent statistics counters.

**Q17. Why is `static mut` discouraged? How to replace it?**
Taking references to `static mut` can create aliasing/data races across interrupts/threads and across compiler optimizations; safe Rust cannot enforce uniqueness. Use `StaticCell` for one-time `&'static mut` initialization, `Mutex<RefCell<T>>`/critical sections, atomics, RTIC/Embassy managed statics, or `UnsafeCell` behind a carefully documented safe abstraction. On embedded, prefer static allocation primitives (`heapless`, `StaticCell`) over wide unsafe statics.

**Q18. Explain DMA ownership/lifetimes and common pitfalls.**
DMA accesses memory asynchronously outside Rust's borrow checker. Pitfalls: buffer moved/freed/reallocated while DMA active; CPU accessing buffer during transfer (race); missing cache clean/invalidate on D-cache MCUs or unaligned buffers (stale/garbled data); forgetting to disable/wait for DMA before reuse; ignoring error flags; IRQ races on completion. Solution: `'static`/aligned buffers (`StaticCell`, `#[repr(align(...))]`), API that transfers ownership/takes buffer and returns it on completion/cancel, explicit cache ops/barriers, disable stream + check flags, careful ISR signaling/ownership states.

**Q19. What is `volatile` and why do registers need it?**
Volatile tells the compiler accesses have side effects and must not be optimized away/reordered/coalesced, and values may change externally (MMIO registers, DMA-updated memory). HAL/PAC register accessors use `read_volatile`/`write_volatile` with appropriate barriers. Not a synchronization primitive: volatile doesn't make access atomic or order other memory across cores/tasks; use atomics/critical sections for shared data ordering.

**Q20. Why avoid heap allocation in interrupts/control loops?**
Allocator can block/take a lock, cause worst-case latency/indeterminacy, fragmentation, and OOM panics; ISR latency spikes harm control. Use fixed buffers/`heapless`/pools sized at init; allocate during setup if necessary (network stacks/large MCUs) and monitor; never allocate/free in ISR/high-priority loops.

**Q21. How do you size stack and detect overflow?**
Main stack size via linker/memory.x; task futures/static storage count in RAM; large local arrays/formatting/recursion/deep async call states consume stack. Use `flip-link` (stack below RAM → fault), map files/`cargo-call-stack`, stack painting/fill pattern + high-water-mark check in debug, avoid large locals in ISRs, move buffers to static/DMA sections. Test deliberate overflow in dev to verify fault handler/safe state.

**Q22. Panic strategies on robots?**
`panic-halt`/`panic-abort` loop/halt (simple, bad if motors keep driven); `panic-probe` logs via RTT/defmt then halts; custom handler/`#[panic_handler]` sets motor enable pins/driver to safe state, logs fault, optionally triggers reset; hardware watchdog + pull-downs/relays ensure safe state even if MCU dies. Test panic/watchdog/safe state.

**Q23. What is priority inversion? How do RTIC/Embassy/critical sections relate?**
A high-priority task waits on a lock held by a low-priority task, while a medium-priority task preempts the low one, delaying the high task. Solutions: priority ceiling protocol (RTIC's shared resources raise task ceiling to max user priority during access), priority inheritance, keep critical sections short/disabling preemption appropriately, avoid blocking in high-priority tasks, use message passing/queues instead of shared locks. On single-core Cortex-M, critical sections prevent preemption during access; correctness and latency depend on short sections and correct resource assignment.

**Q24. Cooperative scheduling pitfalls in Embassy?**
Async tasks only yield at `.await`; CPU-heavy work or blocking calls starve lower/equal-priority tasks; missed timer cadence; cancellation (dropping a future at `select`/timeout) may leave partial state; large futures consume task RAM. Use interrupt executors/high-priority tasks for tight loops, break long work into steps, use `Timer::at` fixed cadence with overrun detection, ensure cancel-safety/RAII guards, size pools/statics carefully, measure jitter.

### 1.4 Real-time, testing, safety

**Q25. Hard vs soft real-time? Define jitter, WCET, utilization.**
Hard: missing deadline = failure (motor current/flight rate loops, safety stop). Soft: occasional miss degrades quality (telemetry, logging, planning updates). Jitter = variation in period/latency; WCET = longest execution time of a task/ISR; utilization = sum of periodic task WCET/period (keep margin, e.g., <50–70% for main control plus ISR load). Measure with GPIO toggles/scope/DWT cycle counter; design bounded loops/no blocking/allocation.

**Q26. A 1 kHz control loop runs late sometimes — how do you debug?**
Measure loop duration/jitter with GPIO toggle + scope/logic analyzer and DWT counters; find longer paths/long interrupts: logging/`format!`, blocking I2C/SPI waits, flash writes, dynamic allocation, long critical sections, higher-priority ISR storms, cache misses/flash wait states, DMA/IRQ contention, power-mode wake latency, overrun from catch-up scheduling. Fix: move work out of ISR/loop, use DMA/FIFO, precompute, raise control task priority/interrupt executor, optimize critical sections, avoid catch-up bursts (resync + count overruns), add test asserting p99/max thresholds.

**Q27. How do you test embedded Rust firmware without hardware?**
Separate pure logic (`no_std`/std-testable) from HAL; host unit tests for control, filters, kinematics, protocol parsing; mock `embedded-hal` traits for drivers; simulation (`embedded/sim`/kinematic/physics sim) for closed-loop scenarios; QEMU/Renode for some targets; golden/replay logs; CI cross-compile checks (`cargo check --target ...`), clippy/fmt, size budgets. Then on-target tests (`defmt-test`/`embedded-test`) and HIL for timing/peripherals/safety.

**Q28. What should be in a HIL test for a motor controller?**
Host flashes firmware; drives e-stop/fault inputs/commands; measures PWM/current/encoder via instruments/simulated plant; tests step response/limits/timeouts, command loss → safe stop, e-stop, overcurrent/thermal, watchdog reset/recovery, panic safe-state, boot self-test, bootloader/OTA rollback; captures logs/timing; runs regression suite gating merges. Hardware rig has safe power limits/fusing/guards.

**Q29. Safety standards touching embedded robotics?**
IEC 61508 (functional safety SIL), ISO 13849 (machinery PL), ISO 10218/TS 15066 (industrial/collaborative robots), ISO 26262 (automotive ASIL), DO-178C (avionics), IEC 62304 (medical). They demand lifecycle/process, hazard/risk analysis (FMEA/FTA), requirements traceability, coding standards, verification/coverage, tool qualification, configuration management, independent review. Rust helps memory/thread safety but not logic/timing/hardware hazards; qualified toolchains (Ferrocene) cover part of tool qualification for defined scopes/standards — verify exact scope.

**Q30. What are common embedded Rust pitfalls?**
Unsafe `static mut`/aliasing, blocking in ISR/high-priority task, long critical sections, DMA/cache buffer bugs, forgetting clock enable/voltage level, float trig unavailable `no_std`, `f64` slow on FPU-less MCUs, large futures/stack overflow, feature unification enabling `std`, duplicate panic handlers, ignored errors/NaN, timing assumptions without measuring, un-tested safe-state/watchdog, stale calibration, missing timeouts on buses, memory barriers/ordering, sign/frame/endian/unit bugs.

---

## 2. Robotics interview questions

**Q31. Differential-drive kinematics and odometry?**
Forward: `v=(v_r+v_l)/2`, `ω=(v_r−v_l)/L`; inverse: `v_r=v+ωL/2`, `v_l=v−ωL/2`; encoder distances `Δs=(Δticks/CPR)·2πr`; pose updates via midpoint/exact arc (`R=Δs/Δθ`). Errors: wheel radius/track calibration, slip (especially yaw on turns/carpet), quantization, encoder direction; fuse IMU/localization to correct drift. Nonholonomic: can't translate sideways without turning/moving.

**Q32. Why does gyro integration drift? How do you fix it?**
Gyro measures angular rate with bias/noise/temperature drift; integrating accumulates angle error (`θ = ∫ω dt`). Fix: bias calibration at rest/temperature compensation, fuse with accelerometer (complementary/Mahony/EKF) for roll/pitch, magnetometer/GPS/odometry/vision for yaw, zero-velocity updates, filter noise, avoid integrating when saturated; estimate bias in filter state.

**Q33. Complementary vs Kalman filter for IMU tilt?**
Complementary: cheap, high-pass gyro (trust short-term) + low-pass accel (trust long-term), simple `α` time constant; no covariance/uncertainty, accelerations/vibration corrupt tilt, tuning empirical. Kalman/EKF: probabilistic optimal fusion with process/measurement covariance `Q/R`, handles bias, variable rates, multiple sensors/gating/uncertainty; more compute/code/tuning; both need calibration and axis conventions.

**Q34. PID windup, derivative kick, noise — how do you fix?**
Windup: integral accumulates during actuator saturation → overshoot; fix conditional integration/back-calculation + integral clamping. Derivative kick: derivative on step change in error → spike; fix derivative on measurement (`−dy/dt`) + setpoint weighting. Noise: raw derivative amplifies encoder/sensor noise; fix low-pass derivative filter, observer/filtered velocity, moderate Kd. Also clamp output/slew limit, deadband/hysteresis, feedforward, reset on mode transitions, fixed dt/actual dt.

**Q35. Cascade control and feedforward for a motor/arm?**
Inner loop faster: current/torque → velocity → position; outer loops output setpoints to inner loops with clamps; tune inner first, bandwidth separation 5–10× so loops don't interact; feedforward adds known command (velocity FF for position loop, gravity/inverse dynamics for arm, friction/inertia for motor) so feedback only corrects errors/noise, improving tracking and allowing lower gains. Saturate each stage and coordinate limits.

**Q36. LQR vs MPC?**
LQR: infinite-horizon linear quadratic regulator, closed-form gain `K` from Riccati (solve offline/at init), no hard constraints, cheap online (`u=−Kx`), great for balancing/drone/tracking linearized; tuning via Q/R. MPC: finite-horizon optimization with constraints (actuator/velocity/obstacle/thermal), re-solved each step (QP/nonlinear), handles preview/constraints/saturation explicitly, more compute/implementation complexity/latency; use when constraints/horizon matter and compute fits.

**Q37. Pure pursuit tuning/trade-offs?**
Lookahead `L_d`: `κ=2y/L_d²`, `ω=vκ`; small lookahead tracks tightly but oscillates/amplifies noise/latency; large cuts corners and is sluggish; use speed-dependent lookahead, heading-error handling/rotate-in-place for large errors, clamp curvature/angular rate, account for latency/wheel saturation; pure pursuit tracks paths not timing (add speed profile/time parameterization).

**Q38. Explain quaternion composition/rotation and gimbal lock.**
Unit quaternion `q=w+xi+yj+zk`; Hamilton product composes rotations (order matters, non-commutative), conjugate/inverse rotates opposite; rotate vector `q v q*`; `q`/`−q` same rotation; normalize; slerp interpolates along shortest arc. Euler angles have gimbal lock at ±90° pitch and order dependence → avoid in filters/control; use quaternions/rot matrices internally, convert to Euler only for display. Common bugs: `wxyz` vs `xyzw`, Hamilton vs JPL, frame vs body rotations.

**Q39. Explain occupancy grids/log-odds and costmaps.**
Cells store probability of occupancy in log-odds (`log(p/(1−p))`), updates are additive (`+l_occ` hit, `+l_free` miss, clamp) with raycasting from sensor pose; costmaps add inflation around obstacles by robot radius/safety margin, layers for static map/obstacles/keepouts; resolution/memory trade-off; local rolling window vs global map; update/recovery when dynamic obstacles move.

**Q40. A* vs Dijkstra, RRT/RRT*, DWA?**
Dijkstra expands all directions by `g` (optimal, more explored); A* adds heuristic `h` (`f=g+h` admissible/consistent → optimal, goal-directed, faster); weighted A* faster suboptimal; grid issues: connectivity, corner cutting, heuristic, path smoothing/kinematic feasibility. RRT: random tree sampling, fast probabilistic completeness, non-optimal, good high-DOF/kinodynamic with motion primitives; RRT*: rewiring → asymptotic optimality, slower; PRM multi-query. DWA: local reactive sampling of velocity commands within dynamic window, forward-simulates trajectories, scores goal/obstacle/velocity; local minima/traps (potential fields too); Nav2 hybrid-A*/state lattice for car-like.

**Q41. How does SLAM work and why loop closure?**
Front-end estimates motion/odometry (encoders/IMU/scan matching/features/landmarks), back-end optimizes poses+map (pose graph/factor graph/bundle adjustment) across history. Odometry drifts; loop closure detects revisiting a place and adds a constraint that corrects accumulated trajectory/map deformation globally; outliers/false loops require robust kernels/verification (scan matching consistency, descriptors). Kalman/EKF-SLAM, particle filter/SLAM, graph SLAM (Cartographer/slam_toolbox); mapping representation occupancy grid/landmarks/point cloud. Host-class compute for 2D lidar/visual SLAM; MCU handles low-level odom/IMU/control.

**Q42. How do you fuse IMU yaw + wheel odometry?**
Wheel odometry gives forward speed and yaw from `(v_r−v_l)/L` but slips (yaw drift on turns/uneven floor); gyro yaw rate is accurate short-term but biased (and may saturate). Use a complementary filter or 2-state KF with state `[yaw, gyro_bias]` or `[yaw]` fusing gyro rate prediction and wheel yaw-rate measurement (or attitude heading from magnetometer when available); weight gyro higher during fast turns/slip detection, calibrate gyro bias, monitor innovations/outliers; fuse velocity too (encoder forward speed + IMU accel) if needed. Validate with figure-8/floor-vs-carpet tests.

**Q43. Motor stall, slip, and thermal protection?**
Stall: high duty/current but encoder velocity ~0 → detect via current threshold + velocity/time window, disable/limit current, retry/error. Slip: wheel speed high but robot motion (IMU/ground truth) low, or velocity mismatch → reduce torque/acceleration, traction control, log. Thermal: motor/driver temperature sensors or current-time model/thermistor; derate/limit/disable; hardware thermal shutdown/fuse; monitor battery voltage sag/current/temperature; all safe-state tests in HIL.

**Q44. What is nonholonomic vs holonomic?**
Nonholonomic: instantaneous velocity constraints that don't reduce reachable states (car/diff-drive can't move purely sideways; must maneuver/reorient; constraints on velocities, not configuration). Holonomic: can move in all directions (omni/mecanum/robot arm XYZ), full instantaneous DOF; mecanum rollers enable holonomic but slip/lower efficiency. Affects planning (path feasibility/turning radius), control (heading-error behavior), and localization.

**Q45. How do you choose motor/gearbox/power for a robot?**
Estimate mass/load, desired max speed/acceleration/slope, wheel radius, traction (`F≤μN`), torque `τ=F r / (gear efficiency·ratio)` + acceleration inertia/gravity, motor speed (`v/r · ratio`), continuous/peak current/torque limits, voltage/back-EMF/thermal margins (e.g., 1.5–2× margin; stall torque not continuous), driver current/voltage ratings, battery energy/average+peak current/C-rating, wiring/fuses/regulators. Validate with experiments/sim and current logs; conservative limits.

**Q46. Design an emergency stop/safety architecture for a motorized robot.**
Layers: (1) physical E-stop loop cuts motor power/driver enable (hardware, independent of software), motor enable pull-downs/relays; (2) hardware overcurrent comparator→timer break disables PWM, fuses/current-limited supply; (3) MCU safety task/watchdog/fault latch monitors heartbeats, current/temp/limits/sensor health, commands zero/disables on fault/comm loss, requires explicit re-arm after fault; (4) firmware/control clamps velocity/accel/current/torque/position soft limits; (5) host/ROS watchdog/velocity smoother/limits; (6) mechanical guards/brakes/limit switches. Test each failure mode (kill processes, disconnect wires, inject errors, power loss) and log faults; never rely on a single layer. For collaborative robots also risk assessment/ISO standards/force limits.

**Q47. How do you debug a robot that drives in a curve when commanded straight?**
Possible: wheel radius/track calibration errors, encoder mismatch/counts or direction, motor/gear differences/friction, wheel slip/Mechanical drag, axle alignment, IMU/frame sign, PID/velocity loop imbalance, battery sag/current limits, odometry vs physical curve distinction. Procedure: verify kinematics/math/tests, check encoder ticks per wheel manually over a set distance, swap/invert signs, log wheel target/actual velocities and duties, compare physical marks vs estimated pose, calibrate radius/track, test open-loop wheel speeds on blocks, check mechanical binding/alignment, use closed-loop velocity PID per wheel, then IMU heading correction.

**Q48. Robot oscillates or runs away when PID enabled — debug?**
Check sign of feedback (motor/encoder/PID error direction) — positive feedback → runaway; ensure angles wrapped/sign conventions; start with low P only, disable I/D; check dt units/actual timing; output clamps/saturation; derivative noise/windup; loop delay/bandwidth too high; mechanical backlash/compliance; cascade inner loop unstable/un-tuned; control loop not actually running at fixed rate; encoder quantization/velocity estimate bad; safety limits/e-stop ready. Use step-response logs internal P/I/D/output/measurement; lower gains, verify open-loop first, add filtering/limits, retune systematically; always test wheels off ground with current limits.

**Q49. How do you design ROS 2 QoS for a robot?**
Sensor streams (lidar/camera/IMU): best-effort, small depth, low latency, drop stale data acceptable; `/cmd_vel`: reliable with depth 1–10 or best-effort + velocity smoother + firmware lease/watchdog (stale commands must not persist); maps/robot_description: transient-local/reliable so late subscribers get data; services/actions: reliable; check compatibility (reliable pub + best-effort sub is incompatible in ROS 2; best-effort pub + reliable sub is compatible? Actually RELIABLE publisher can match BEST_EFFORT subscriber; BEST_EFFORT publisher cannot satisfy RELIABLE subscriber). On flaky Wi-Fi use discovery server/Zenoh/appropriate DDS config, monitor drops/latency, avoid large messages at high rate; keep safety in firmware independent of ROS QoS.

**Q50. MCU vs Linux split for a ROS 2 robot — why and how?**
Hard real-time motor/sensor loops need deterministic timing/low latency/bare-metal safety on MCU; perception/SLAM/planning/ROS 2 need Linux/GPU/rich libraries. Split: MCU handles PWM/encoder/current/IMU/safety at 500 Hz–kHz, frames telemetry/commands over UART/CAN/USB/Ethernet/Zenoh; host Rust bridge + ROS 2 publishes `/odom`,`/imu`, TF, subscribes `/cmd_vel`, logs; firmware enforces command lease timeout, limits, E-stop, watchdog. Host crash/network loss → robot stops; firmware OTA/bootloader safe; timestamps/frame/TF conventions synchronized; test with simulated link/fake firmware and HIL.

### 2.1 Rapid-fire questions (Q51–Q60)

**Q51. Watchdog vs brownout detector vs reset cause?**
Watchdog resets if software fails to feed it in time (hang/deadlock); window watchdog also catches feeding too early/too frequently. Brownout detector resets/holds MCU when supply voltage dips below safe operating threshold (often during motor inrush). Always log/read reset cause flags at boot (power-on, watchdog, brownout, software, external pin) and put actuators in safe state before/at reset; test each reset source.

**Q52. I2C vs SPI vs UART vs CAN — when choose which?**
I2C: 2 wires, multiple devices, medium speed (~100k–1M), good for low-rate sensors/config, pull-ups/clock stretching. SPI: 4 wires, highest speed (MHz–tens of MHz), full-duplex, CS per device, good for IMUs/displays/flash; more pins/wiring. UART: 2 wires point-to-point async, simple/ubiquitous (debug/GPS/lidar/host link), no clock sharing, framing/protocol needed. CAN: differential, robust multi-drop, arbitration/error handling, good for actuators/sensors in noisy robots up to 1 Mbit/s classic or CAN-FD; higher protocol/termination complexity. Ethernet: high bandwidth/host networking; BLE/Wi-Fi for wireless telemetry/config.

**Q53. What is the difference between stack and heap on an MCU? Why does it matter?**
Stack: fixed per-context (main + high-priority exception stacks on ARMv8-M/RTOS tasks), LIFO, fast, holds locals/return addresses/futures spill; overflow corrupts adjacent memory unless protected (`flip-link`/MPU). Heap: global allocator over reserved RAM, dynamic lifetimes, fragmentation/indeterminate allocation time/OOM; avoid in ISRs/control loops. Prefer static allocation/`heapless`/fixed buffers; size stacks with measurements/margins and test overflow faults.

**Q54. How does CAN arbitration work and why does bus load matter?**
All nodes transmit dominant/recessive bits; a node sending recessive while another sends dominant loses arbitration non-destructively and retries later; lowest numeric ID has highest priority. Errors are detected globally (bit/stuff/CRC/form/ACK) and nodes signal error frames; counters eventually bus-off a faulty node. Bus load above ~70–80% increases worst-case latency/jitter and can cause missed deadlines; budget frames/bandwidth and prioritize safety/E-stop IDs.

**Q55. How do you measure encoder velocity well at low speed?**
Counting ticks per fixed period quantizes badly when few ticks arrive; use time-between-pulses / M/T method (measure period between edges with a high-resolution timer) or a velocity observer/Kalman filter fusing position increments and model; filter noise appropriately; handle direction changes and timer overflow; at high speed count over window; never divide by near-zero dt; calibrate effective CPR/gear radius.

**Q56. What is the intuition for Kalman filter Q and R?**
`Q` is process/model uncertainty (how much the true state may change between steps beyond the model, e.g., acceleration/random walk); larger Q → trust new measurements more, faster tracking, more noise. `R` is measurement noise variance (sensor uncertainty); larger R → trust model/lower gain, smoother/slower response. Tune with logged data and innovation/consistency checks (normalized innovation squared ≈1 on average under correct model), not by eyeballing only one trace.

**Q57. Explain TF tree in ROS 2 for a differential-drive rover.**
`map → odom` comes from localization/SLAM (AMCL/pose graph; corrects drift), `odom → base_link` comes from wheel/IMU odometry (continuous, may drift), `base_link → laser/imu_link/camera_link` are static calibrated mounts. Each transform has a timestamp and parent/child; tree must be acyclic/single parent. If `odom`/`base_link` frequency or timestamps are wrong, Nav2/costmap/RViz show jumps/wrong positions; verify with `tf2_tools view_frames`, `tf2_echo`, and ensure sensor messages frame_id/times align.

**Q58. What does an A/B OTA bootloader need to be safe?**
Signed images + verified boot (public key in ROM/bootloader), version/rollback protection, image CRC/hash, A/B slots with atomic metadata (active slot + boot confirmation + rollback flag), power-loss-safe flash writes (write new slot fully, verify, then swap metadata), watchdog/reset during update handled, recovery/bootloader entry (button/command), motor outputs safe during boot/update, test power loss at every stage, secure key provisioning/anti-downgrade.

**Q59. Why is recursive/indirect code risky on MCUs, and what about FPU precision?**
Recursion/indirect calls make worst-case stack usage/WCET hard to bound; prefer bounded loops/state machines/iterative algorithms in control/safety paths. FPU: Cortex-M4F/M7/M33 single-precision `f32` is hardware fast; `f64` may be emulated/slow (or absent double FPU); trig/exp/log/sqrt may call `libm`/software on some targets; avoid mixing types/conversions in hot loops, measure, use fixed-point/lookup tables where needed, and verify NaN/range guards.

**Q60. What would you measure to prove your robot is safe enough for a demo?**
Evidence per layer: physical E-stop cuts motor power (measured stop time/distance), firmware command timeout/heartbeat-loss stops within limit, watchdog reset recovers to safe state, overcurrent/thermal/limits tested, obstacle stop distance at max speed across sensor/latency conditions, loop jitter/overruns over a long run, comms error/CRC/parser robustness/fuzz, repeated reliability runs (e.g., 20/20 waypoint missions with no collisions), battery/thermal margins, logs of faults/recoveries, and a documented hazard/failure-mode table with mitigations + test references. Safety is a measured system property, not a code feature.

---

## 3. System design prompts

Practice 30–45 minute whiteboard/verbal designs; cover requirements, hardware/BOM, architecture diagram, interfaces/protocols, loop rates/latency budgets, power/thermal, safety/failure modes, testing/CI, observability, trade-offs/alternatives.

1. **Differential-drive warehouse rover:** 20 kg payload, 1.5 m/s, 2D lidar + IMU + encoders + bumper + E-stop, ROS 2 Nav2, 8 h battery target, indoor Wi-Fi telemetry. Design compute split, motor/drivetrain sizing, firmware tasks/rates, protocol, TF/QoS/topics, safety layers/latency budget, map/localization/planning, docking/charging, OTA/security, test plan.
2. **6-DOF robot arm controller:** steppers/servos or BLDC with encoders, gravity load, 1 kg payload, 50 Hz joint trajectory commands, e-stop/limits, teach/calibration, host MoveIt/custom IK. Choose actuators/gearboxes, firmware rates, trajectory/interpolation, safety torque/limits, homing/calibration, bus architecture/bandwidth, obstacle/self-collision checking, verification.
3. **Motor controller firmware:** H-bridge + encoder + current/temperature sensing, CAN-FD interface, velocity/position/torque modes, 10 kHz current loop, safety. Design tasks/ISRs, state machine, protocol frames/IDs/heartbeats/watchdog, calibration, control loops, hardware protections, HIL tests.
4. **Multi-actuator CAN network** for 8 joints + sensors at 1 kHz with safety: bus load/bitrate topologies (CAN-FD, segmented buses/gateways), message prioritization/IDs, timing sync, node failure/fail-safe, firmware update over CAN, diagnostics, HIL/simulation.
5. **Battery-powered outdoor rover** GNSS-RTK + IMU + wheel odom + ToF/bumpers: power budget, navigation/localization fusion, terrain/slip, failsafe geofence/loss of RTK/loss of link, return-to-home, logging, weather/IP rating, safety.
6. **Pick-and-place cell** camera + 4-DOF arm + conveyor: vision latency/calibration (hand-eye), coordinate frames, trigger sync, cycle time budget, collision/safety light curtain/e-stop, error recovery, throughput testing.
7. **Drone companion + flight controller:** PX4/ArduPilot + companion Rust service for mission/vision/telemetry; MAVLink/ROS 2 bridge, companion failure behavior (FC failsafe), latency/bandwidth, logs, geofence, safety/pre-arm checks.
8. **Embedded driver crate API design:** temperature/humidity sensor or IMU; blocking+async features, errors/recovery, calibration, tests/mocks, docs, no_std/no allocation, versioning/maintenance.

---

## 4. Embedded/robotics debugging playbooks

| Symptom | First checks | Deeper causes |
|---|---|---|
| HardFault right after reset/startup | Linker `memory.x`/stack size, clocks config, vector table/runtime crate, `.data`/`.bss`, debugger fault registers (`CFSR/HFSR/MMFAR/BFAR`) | Stack overflow/`flip-link`, unaligned access, flash wait states/clock too high, bad pointer/MMIO, interrupt before init, bootloader jump issues |
| Random resets/brownouts when motors start | Battery voltage sag, wiring gauge/connectors, bulk capacitance, regulator current/headroom, common ground, motor inrush/braking current | Brownout detector threshold, EMI on reset pin, ground bounce, overheating, watchdog reset (read reset flags) |
| I2C reads hang/fail/NACK | Wiring/pull-ups/address/ground, bus scan, logic analyzer capture, clock stretching support, device powered/reset delay | Stuck bus (recovery 9 clocks), capacitance/length/speed too high, address conflict/mux, noise, HAL timeout missing, device sleep/reset |
| SPI data shifted/garbled | CPOL/CPHA mode, bit order, CS timing/polarity, clock too fast, burst dummy bytes, sample edge, shared bus locks | DMA/cache coherency, alignment, multi-op CS gaps, signal integrity/long wires, wrong word size, uninitialized pins/AF |
| UART garbage/dropped bytes | Baud/clock accuracy, common ground, TX/RX crossover, framing/parity, buffer overrun/DMA setup | Polling too slow, IRQ latency, ISR blocking/slow, missing idle/IDLE handling, queue overflow, noise/RS-485 termination/DE timing |
| CAN errors/bus-off | Termination 120 Ω both ends, bitrate/bit timing, TX/RX pins/transceiver, common ground, bus load | Stub length/wiring, missing ACK (only one node), error counters/flags, wrong sample point, transceiver mode/standby, ground offset |
| Motor spins wrong way/oscillates | Motor/encoder polarity, driver truth table/mode, PWM frequency/duty, feedback sign, output clamps, loop rate/dt | PID tuning/derivative noise/windup, delay/phase lag, mechanical backlash/compliance, velocity estimate quantization, driver fault/current limit |
| Encoder velocity noisy/jumpy | Quadrature decoding (4× vs 1×), missed edges/glitches, sampling period, overflow, direction changes | Software EXTI too slow; use timer/PIO encoder mode; time-between-pulses at low speed; low-pass/observer; wiring/shielding/noise |
| IMU heading/tilt drifts | Gyro bias calibration, axis/rotation conventions, integration dt/timestamps, accel vibration/linear acceleration, magnetometer distortion | Temperature drift/saturation, uncalibrated scale, wrong fusion gains, frame mismatch vs robot/ROS, time offset/latency |
| Odometry drifts/poses wrong | Wheel radius/track calibration, encoder sign/counts, integration method (Euler vs arc), dt/timestamps, slip | Carpet/uneven floor, skid-steer slip, gear backlash, motor mismatch, odom frame vs map/TF errors, timestamp ordering |
| Control loop jitter/overruns | Measure loop time via GPIO/DWT, higher-priority ISR storms, blocking I2C/SPI/logging/format!/flash/DMA waits, long critical sections | Cache/flash wait, FPU soft-float cost on M0, dynamic allocation, scheduler/timer priority, interrupt coalescing, busy-wait delay |
| Robot doesn't follow `/cmd_vel` / moves wrong | Topic/QoS/remap/TF frames, bridge transforms, firmware lease/watchdog, units/sign (rad/s vs deg/s, v max clamp), controller output | Wheel scaling/kinematics mismatch, local planner oscillations, costmap inflation/obstacle stuck, timer not publishing, node namespace, robot_state/TF timing |
| Sensor/camera timestamp mismatch | Clock sync, source timestamps vs receive time, TF lookup times, buffering/delay compensation | Time offsets between IMU/camera/lidar, latency in transport/QoS queue depth, out-of-order/duplicate packets, unsynced clocks/MCU vs host |
| Flash/OTA bricked or corrupt config | Board ID/version/signature/CRC, A/B partition/power-loss atomic write, bootloader entry/failsafe recovery, vector table offset | Missing rollback flag, flash erase/program timing, writes while DMA/ISR active, wrong linker addresses, watchdog during update, no recovery mode |

**General method:** reproduce reliably; isolate (unit/sim/mock/HIL); instrument (GPIO toggle, scope, logic analyzer, RTT/defmt timestamps, DWT cycle counter, bus captures, logs); compare against known-good/reference; change one variable at a time; write a regression test/replay; document root cause.

---

## 5. Code-review checklist

### Embedded Rust
- [ ] No blocking/busy-wait/format!/allocation in ISRs/high-priority control loops; ISRs short (read/clear flags, enqueue/signal, return).
- [ ] Shared state uses atomics/critical-section/RTIC/Embassy-safe primitives; critical sections tiny; no `static mut`/unprotected `RefCell`; memory ordering documented.
- [ ] DMA buffers `'static`/aligned, ownership clear, cache clean/invalidate on cached MCUs, error/abort paths handled.
- [ ] Clock/pin/peripheral config matches board; pin map/safety pins documented; enable pins pull to safe state.
- [ ] Stack/heap/futures sized; `flip-link`/stack measurement; no unbounded recursion/large locals; fixed-capacity buffers checked for overflow/truncation.
- [ ] Panic handler safe-states actuators + logs/resets; watchdog enabled/checked + tested; faults latch/require explicit re-arm.
- [ ] Timeouts/retries on all external I/O (I2C/SPI/UART/CAN/sensors); malformed/NaN/stale/out-of-range data rejected; no panics on untrusted input.
- [ ] Timing: fixed-rate loop uses actual/nominal dt safely, overruns detected/resynced, measured jitter/WCET, hardware-timed PWM updates; no blocking calls in loop.
- [ ] `unsafe` encapsulated/documented (`// SAFETY:`), minimized, `#![deny(unsafe_code)]` at app level where possible; FFI ABI/lifetimes validated.
- [ ] Unit conversions/frames/signs documented and tested; integer overflow/division-by-zero/NaN/bounds checked; `f32` vs `f64`/FPU considered.
- [ ] Tests: pure logic host tests, driver mock tests, protocol fuzz/boundary tests, on-target/HIL smoke, fault injection, size/stack budgets; CI fmt/clippy/check/test/size/deny.
- [ ] `no_std` purity: dependencies/default-features checked; no accidental `std`/alloc; panic handler unique; target builds cleanly.

### Robotics architecture/control
- [ ] Requirements/units/frames/sign conventions documented; TF tree consistent; clock/time sync considered.
- [ ] Loop rates and latency budget calculated/measured; hard real-time on MCU/RT thread, ROS 2 soft real-time not in inner loop; telemetry/logging decoupled/non-blocking.
- [ ] Safety layered: hardware E-stop/limits/fuses/comparator/timer break → watchdog/pull-downs → firmware limits/timeouts/fault state machine → host/planner constraints; all failure modes tested.
- [ ] Command timeout/lease behavior: host loss/freeze/network stall → robot stops/safe state within defined time; explicit re-arm after fault; no unsafe default after reset.
- [ ] Limits: velocity/acceleration/current/torque/temperature/position/joint limits in firmware and planning; slew/ramp; stall/slip detection; battery low/sag handling.
- [ ] Control: sign/wrapping/anti-windup/derivative filtering/output clamps/feedforward/cascade tuning documented; step/disturbance/tracking metrics recorded; saturation/backlash/delay considered; sim vs real differences explained.
- [ ] Estimation: calibration procedure (bias/scale/extrinsics), noise/outlier handling, stale detection, covariance/consistency checks, frame/timestamp correctness, drift/accuracy measured over representative paths.
- [ ] Planning: collision margins/footprint, costmap inflation, kinematic feasibility/smoothing, recovery behaviors, emergency stop path; sim/replay regression tests.
- [ ] Protocol/bridge: versioning/sequence/CRC/heartbeat/limits/parsing fuzz tests, bus load/latency measured, malformed/duplicate/out-of-order handling, QoS/TF/topic names documented and checked with ROS tools.
- [ ] Observability: structured logs/telemetry/Rerun/MCAP with timestamps/states/faults/jitter counters; reproducible calibration/config in flash/git; signed OTA/rollback and boot self-test.
- [ ] Portfolio: README/BOM/wiring/architecture diagram/demo/metrics/postmortem/interview explanation prepared.

---

## 6. Resources

### Books & docs
- *The Embedded Rust Book* (rust-embedded.org/book) and *Discovery* (micro:bit/STM32) — official embedded Rust onboarding.
- *Embedded Rust: The Developer's Guide* / Rust Embedded docs; Embassy book (embassy.dev/book), RTIC book (rtic.rs), `embedded-hal` docs, `probe-rs` docs, `defmt` book.
- *Making Embedded Systems* (Elecia White) — embedded architecture/design patterns from C perspective (still gold).
- *The Definitive Guide to ARM Cortex-M* (Yiu) / MCU reference manuals & datasheets (STM32, RP2040, ESP32, nRF) — always read the register/timing sections.
- *Modern Robotics: Mechanics, Planning, and Control* (Lynch & Park; free PDF/website + code) — best modern robotics math foundation.
- *Robotics: Modelling, Planning and Control* (Siciliano et al.) — kinematics/dynamics/control reference.
- *Probabilistic Robotics* (Thrun, Burgard, Fox) — Kalman/EKF/particle filters, localization, mapping, SLAM.
- *Planning Algorithms* (LaValle; free online) — search/sampling/kinodynamic planning.
- *Small Unmanned Aircraft* (Beard & McLain) / *Feedback Systems* (Åström & Murray, free) — control/filters for robotics.
- *Programming Robots with ROS* / official ROS 2 docs (Tutorials, Nav2, MoveIt 2, micro-ROS, REP-103/105, QoS, TF2).
- *Real-Time C++* / *Embedded Control Systems in C/C++* (optional) — control implementation patterns transferable to Rust.
- *Rust for Embedded Systems* / blog posts from Rust embedded community, `awesome-embedded-rust` list, Embassy/RTIC examples, `awesome-robotics` lists.
- Functional safety: IEC 61508/ISO 13849/ISO 10218/ISO 26262 overviews; Ferrocene docs/qualification scope; MISRA-like Rust clippy/guide (`clippy::pedantic`, Rust API guidelines, `unsafe` guidelines).

### Hardware/tooling
- Boards: Raspberry Pi Pico/RP2040, STM32 Nucleo/BlackPill/F4/G4/H7, ESP32-C3/C6/S3 DevKit, nRF52840 DK, Teensy 4.x, Linux SBC: Raspberry Pi 4/5, Jetson Orin Nano.
- Debug/instruments: probe-rs-compatible probes (ST-Link/CMSIS-DAP/J-Link/RP2040 debug probe), USB logic analyzer (8–16 ch), oscilloscope (>= 2 ch, 50–100 MHz for PWM/bus signal quality), bench power supply with current limit, multimeter.
- Robotics: RP2040/STM32 + TB6612/DRV8833, DC gear motors with quadrature encoders, MPU6050/ICM-42688, VL53L0X, AS5600, VL53L1X, LD19/RPLIDAR, 2D chassis, battery/BMS/fuse/buck, Raspberry Pi/Jetson, USB CAN adapter (CANable/gs_usb/PCAN), logic level shifters, emergency stop switch/relay.

### Communities
- Rust Embedded Working Group (Matrix/Discord/Zulip, weekly meetings/blog), `r/rust_embedded`/`r/robotics`, Embassy/RTIC Discord/GitHub discussions, `rust-embedded/awesome-embedded-rust`, ROS 2 Robotics Stack Exchange, ROS Discourse, `ros2_rust` and `roslibrust` communities, `rerun`/Zenoh communities, local robotics/FPV/maker clubs.

---

## 7. Review schedule & portfolio rubric

**4-week spaced review after finishing the curriculum**
- Week 1: re-answer §1 questions Q1–Q30 aloud; redo one P0 sim experiment; review code-review checklist against your firmware.
- Week 2: re-answer §2 Q31–Q50; derive kinematics/PID/Kalman equations from memory; debug one deliberate bug.
- Week 3: 2 timed system-design prompts (45 min each, whiteboard + diagram); review answers/trade-offs with notes.
- Week 4: mock interview with a peer/recorded self: 10 embedded questions + 10 robotics questions + 1 design + project deep-dive; fix gaps; update portfolio README.

**Portfolio evidence checklist**
- [ ] Host-tested shared control/kinematics/filter crate (`no_std`-capable) with tests/benchmarks.
- [ ] Real firmware project (repo, README/pin map, build/flash/test commands, size/stack/jitter metrics, safety tests).
- [ ] Robot project with closed-loop control + estimation + measured performance + demo video.
- [ ] ROS 2 / host bridge integration with TF/topics/QoS/diagnostics, rosbag/Rerun logs, architecture diagram, fault tests.
- [ ] Capstone with HIL/CI/safety/FMEA-style failure analysis + OTA/robustness or advanced robotics feature.
- [ ] Written postmortems/tuning reports with numbers (step response, drift, tracking error, latency, battery runtime).
- [ ] 3 interview stories: hardest bug (debugging method), performance/timing improvement (measured), safety/architecture decision (trade-offs).

---

## 8. Glossary

- **ADC/DAC:** analog-to-digital / digital-to-analog converter.
- **AHB/APB:** ARM bus matrices (peripheral buses/clocks).
- **Ackermann:** car-like steering geometry (front wheels angle, bicycle model).
- **CAN/CAN-FD:** Controller Area Network (differential fieldbus; FD = flexible data-rate up to 64-byte frames).
- **COBS:** Consistent Overhead Byte Stuffing (framing for binary serial streams using zero delimiter).
- **DMA:** Direct Memory Access — peripheral/memory transfer without CPU copy loops.
- **DShot/OneShot:** digital/analog ESC throttle protocols.
- **EKF/UKF:** Extended/Unscented Kalman Filter (nonlinear state estimation).
- **FOC:** Field-Oriented Control for BLDC/PMSM motors (dq-frame current control).
- **HAL/PAC/BSP:** Hardware Abstraction Layer / Peripheral Access Crate / Board Support Package.
- **HIL:** Hardware-in-the-Loop testing.
- **IMU:** Inertial Measurement Unit (accelerometer + gyroscope, sometimes magnetometer/barometer).
- **ISR/NVIC:** Interrupt Service Routine / Nested Vectored Interrupt Controller (ARM).
- **KF:** Kalman Filter.
- **LQR/MPC:** Linear Quadratic Regulator / Model Predictive Control.
- **MMIO/RCC:** Memory-Mapped I/O / Reset and Clock Control (STM32).
- **M/T method:** encoder velocity estimation using pulse count and pulse timing.
- **odom/base_link/map:** ROS frames: continuous odometry, robot body, global map.
- **PWM/PIO:** Pulse-Width Modulation / Programmable I/O (RP2040 hardware state machines).
- **PPK/RTK:** GNSS carrier-phase correction for cm-level positioning.
- **QoS/DDS/RMW:** ROS 2 Quality of Service / Data Distribution Service / middleware interface.
- **RRT/RRT\*:** Rapidly-exploring Random Tree (optimal variant).
- **SLAM:** Simultaneous Localization and Mapping.
- **TF2:** ROS 2 transform library/tree.
- **WCET:** Worst-Case Execution Time.
- **ZOH:** Zero-Order Hold (discretization of continuous dynamics).

---

**You're ready to move on when** you can explain the whole rover architecture from sensor read to motor PWM and ROS 2 navigation, justify the loop rates/splits/safety layers, debug its failure playbooks from memory, and show measured results from real builds. Now go build something that moves — safely.
