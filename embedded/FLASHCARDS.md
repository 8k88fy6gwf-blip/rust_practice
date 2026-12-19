# Embedded Rust & Robotics Flashcards

Fast-recall deck for embedded Rust and robotics. Cover the Back column, answer aloud, then check. Load in the quiz runner:

```bash
cd tools/quiz_cli
cargo run -- --source embedded-cards --count 20 --seed 4
```

## Embedded Rust

| Front | Back |
|---|---|
| `no_std` runtime ingredients? | `#![no_std]`, `#![no_main]` (usually), one `#[panic_handler]`, runtime crate (`cortex-m-rt`/`riscv-rt`/vendor HAL) with `#[entry]`, linker script/`memory.x`, target triple. Uses `core` (+ optional `alloc` with global allocator). |
| PAC vs HAL vs BSP | PAC = raw register blocks from SVD; HAL = safe typed clocks/pins/buses/timers/DMA; BSP = board-specific pins/devices/init. |
| Typestate pin example | `let out = pin.into_push_pull_output();` consumes `Pin<Unconfigured>` and returns `Pin<Output<PushPull>>` with `set_high/low`; `out.into_floating_input()` transitions back to an input type. |
| Peripheral singleton | `Peripherals::take()` returns `Option` once; preventing duplicate ownership/configuration of UART/timers/GPIO. |
| Static allocation crates | `heapless::{Vec,String,Deque,IndexMap}`, `[u8; N]` buffers, `StaticCell`, `static_cell` crate, RTIC/Embassy resources. |
| ISR ↔ main flag pattern | Release-store payload then flag (or use critical section); consumer Acquire-loads flag then reads payload; use `AtomicBool`/`portable-atomic`; compound data under `critical_section::with`/queue. |
| Critical section rule | Keep it to a few instructions; no I2C/SPI/logging/format!/blocking; interrupts disabled increases latency/jitter. |
| DMA buffer requirements | `'static`/aligned buffer, ownership moved to DMA and returned, cache clean/invalidate on D-cache MCUs, check error flags, disable/wait before reuse. |
| Volatile MMIO | `read_volatile`/`write_volatile` with barriers via HAL/PAC; prevents compiler elision/reordering; NOT atomicity or cross-context ordering. |
| `embedded-hal` 1.0 key traits | `OutputPin`, `InputPin`, `DelayNs`, `I2c`, `SpiBus`, `SpiDevice`, `SetDutyCycle`, `Adc`; associated `ErrorType`; async versions in `embedded-hal-async`; sharing via `embedded-hal-bus`. |
| `SpiDevice` vs `SpiBus` | `SpiDevice` manages CS and locks bus for a transaction (`Operation::Read/Write/Transfer`); `SpiBus` is raw bus operations. |
| `nb` vs async | `nb` = poll returning `WouldBlock` (manual state machines); async = futures + executor (`embassy-executor`) yielding at `.await`. |
| Embassy pitfalls | Long CPU work blocks cooperative tasks; use `Timer::at` fixed cadence, overrun counters, interrupt executor for tight loops, watch cancellation and future RAM size. |
| RTIC core idea | Compile-time checked shared/local resources with NVIC priorities and priority ceilings; deterministic interrupt-driven tasks; no async/await. |
| Panic handler for motors | Disable motor enable/PWM outputs, latch fault, log via `defmt`/`probe`, reset/loop; hardware pull-downs/e-stop/watchdog as independent layers. |
| Stack overflow protection | `flip-link` places stack below RAM so overflow faults; stack painting/high-water mark, avoid large locals/recursion/async futures, `cargo-call-stack`. |
| `defmt` vs `core::fmt` | Deferred compact binary formatting over RTT with string interning; far cheaper than formatting machinery/`format!`; filter at compile time via `DEFMT_LOG`. |
| Cortex-M target triple (FPU) | `thumbv7em-none-eabihf` for M4F/M7F; `thumbv6m-none-eabi` for RP2040/M0+ (no FPU, no native CAS atomics); `riscv32imac-unknown-none-elf` for ESP32-C3. |
| `f32` vs `f64` on MCU | M4F/M7 have single-precision FPU (`f32` fast, `f64` emulated/slow); M0+/M3/RP2040 no FPU; trig/exp often need `libm`/`micromath`. |
| Why no heap in ISR/loop | Allocator is nondeterministic/blocking/fragmenting and can OOM/panic; use fixed buffers/`heapless`/static pools. |
| Atomics ordering publish | Producer writes payload then `Release` store flag; consumer `Acquire` loads flag then reads payload. `Relaxed` only for independent counters. |
| Watchdog best practice | Enable independent/window watchdog; feed only from healthy control loop/task; test hang/reset; hardware safe-state on reset; read reset cause at boot. |
| PWM duty update glitch prevention | Use timer shadow/preload registers or update at period boundary/update event; avoid mid-period duty changes. |
| COBS purpose | Consistent Overhead Byte Stuffing replaces zeros so `0x00` can delimit frames over serial streams, enabling resync; pair with CRC. |
| Driver testing without hardware | Mock `embedded-hal` bus with register bank; test endian/status/errors/boundaries; fuzz protocol parser; host math tests. |
| No_std check command | `cargo check --target thumbv7em-none-eabihf` + `cargo clippy --target ...`; for `embedded_sim`: `--no-default-features --features libm`. |
| `StaticCell` use | Obtain one-time `&'static mut T` safely for DMA buffers/task storage without `static mut`. |

## Robotics

| Front | Back |
|---|---|
| Differential drive forward kinematics | `v = (v_r + v_l)/2`, `omega = (v_r - v_l)/L`; inverse: `v_r = v + omega*L/2`, `v_l = v - omega*L/2`. |
| Inverse kinematics saturation rule | Scale `v` and `omega` together when a wheel saturates to preserve commanded curvature. |
| Encoder ticks to distance | `ds = (delta_ticks / ticks_per_rev) * 2*pi*wheel_radius`. |
| Exact arc odometry | With `ds=(dr+dl)/2`, `dtheta=(dr-dl)/L`; if `dtheta` small use midpoint; else `R=ds/dtheta`, `dx=R(sin(theta+dtheta)-sin(theta))`, `dy=R(cos(theta)-cos(theta+dtheta))`. |
| Ackermann bicycle model | `theta' = v*tan(delta)/L`, `x'=v cos theta`, `y'=v sin theta`; turning radius `R=L/tan(delta)`; steer limits/singularities. |
| 2-link planar IK | `c2=(x^2+y^2-L1^2-L2^2)/(2 L1 L2)`; `q2=±acos(c2)` elbow branch; `q1=atan2(y,x)-atan2(L2 sin q2, L1+L2 cos q2)`; unreachable if `c2` outside `[-1,1]`. |
| Planar arm Jacobian columns | For joint j: sum over links k ≥ j of `link_k * [-sin(sum angles to k), cos(sum angles to k)]`. |
| Numerical IK stability | Use damped least squares `dq = J^T (J J^T + lambda^2 I)^-1 e`, step clamp, joint limits, multiple seeds/iteration cap; handle singularities. |
| PID anti-windup | Conditional integration: skip integral update when output saturates in same direction of error; clamp integral state; optionally back-calculation. |
| Derivative kick fix | Derivative on measurement (`-dy/dt`) instead of error (`d(r-y)/dt`), plus setpoint weighting. |
| Derivative noise fix | Low-pass filter derivative (tau), use filtered/observer velocity, moderate Kd; noise amplified by Kd/dt. |
| Cascade loop separation | Inner current loop > velocity loop > position loop; bandwidths separated ~5–10x; clamp each stage's output setpoint. |
| Feedforward purpose | Add known command (velocity/inertia/friction/gravity) so feedback handles errors/noise; lower gains and better tracking. |
| LQR cost intuition | `Q` penalizes state error (higher = more aggressive), `R` penalizes control effort (higher = gentler/less energy); gain `K = R^-1 B^T P` from Riccati. |
| MPC vs LQR | MPC re-solves constrained finite-horizon optimization each step (QP/nonlinear); handles actuator/obstacle constraints/preview but costs compute; LQR is unconstrained infinite-horizon closed-form gain. |
| First-order time constant | 63% response at `tau`, 95% at `3*tau`, bandwidth ~ `1/tau`; phase lag matters for loop stability. |
| Damping ratio good default | `zeta ~ 0.7` gives ~5% overshoot and fast settling for second-order response. |
| Complementary filter alpha | `alpha = tau/(tau+dt)`; angle = `alpha*(angle + gyro*dt) + (1-alpha)*accel_angle`; larger tau trusts gyro more short-term. |
| Accelerometer tilt angles | `roll=atan2(ay,az)`, `pitch=atan2(-ax, sqrt(ay^2+az^2))` (check axes); reject non-1g accelerations/vibration. |
| Kalman Q vs R | Q = process/model uncertainty (higher trusts measurements, faster/noisier); R = measurement noise variance (higher trusts model, smoother/slower). |
| Kalman gain 1D | `K = P_pred/(P_pred + R)`; update `x += K(z-x)`, `P = (1-K)P_pred`. |
| EKF key step | Linearize motion `F=df/dx` and measurement `H=dh/dx` at current estimate, then use standard KF predict/update; wrap angular innovations. |
| Particle filter steps | Sample/predict particles with motion noise, weight by measurement likelihood, normalize, resample systematic when ESS low; estimate weighted mean (circular mean for yaw). |
| Odometry drift causes | Wheel radius/track calibration, slip, uneven floor, gear backlash, encoder quantization/direction, integration method/dt; fix with calibration/IMU/localization/SLAM. |
| Nonholonomic meaning | Velocity constraint not reducing reachable states (no sideways motion for car/diff drive); holonomic platforms move all directions instantly. |
| Pure pursuit curvature | `kappa = 2*y_target / (x_target^2 + y_target^2)` in robot frame; `omega = v*kappa`; lookahead small = oscillatory, large = corner cutting. |
| A* heuristic admissibility | Heuristic never overestimates true cost to goal; consistent heuristic ensures each node expanded once and optimal path on first goal pop. |
| Octile heuristic (straight=10, diag=14) | `10*max(dx,dy) + 4*min(dx,dy)` (same as `10*(dx+dy) - 6*min(dx,dy)`). |
| RRT vs RRT* | RRT grows random tree, probabilistically complete, path non-optimal; RRT* rewires neighbors for asymptotic optimality at more compute. |
| DWA local planner | Sample `(v,omega)` in dynamic window, forward simulate rollouts, score goal/obstacle/velocity; local minima possible; needs recovery. |
| Occupancy grid log-odds update | `L = log(p/(1-p))`; add `l_occ` on hit, `l_free` on miss, clamp; raycast sensor model; inflate costmap for robot radius. |
| Loop closure in SLAM | Recognizing a revisited place adds a graph constraint correcting accumulated odometry drift/global map deformation; needs robust rejection of false loops. |
| ROS 2 QoS mismatch | Best-effort publisher cannot satisfy reliable subscriber; sensor streams best-effort/small depth; commands reliable/small depth + watchdog; maps transient-local. |
| TF tree for rover | `map -> odom` (SLAM/localization), `odom -> base_link` (odometry), `base_link -> laser/imu_link/camera` (static calibrated). Single parent, timestamped, acyclic. |
| Hard real-time split | MCU handles kHz motor/current/encoder/safety loops; Linux/ROS 2 host handles soft real-time perception/planning; link with framed protocol + lease timeout. |
| Safety layering | Hardware e-stop/pull-downs/fuses/comparator break -> watchdog -> firmware lease/limits/fault latch -> host/planner limits -> mechanical guards; independent layers, tested failures. |
| OTA A/B safety | Signed images + verified boot, CRC/hash, atomic slot metadata swap, rollback/confirmation flag, power-loss safe writes, recovery mode, motors safe during update. |
| Encoder velocity low speed | Time-between-pulses (M/T method) or observer/filter; fixed-period tick count quantizes poorly at low speed. |
| Steering/robot frame sign check | Verify +x forward, +y left, +theta CCW across encoders, IMU, kinematics, ROS; write roundtrip tests; swap/invert signs at a single documented boundary. |
