# 04 — Robotics Foundations: Math, Kinematics, Control, Estimation, Planning

This is the theory core of the section. Everything here is implemented (in simplified, testable form) in [`sim/`](sim/README.md), so you can run `cd embedded/sim && cargo test` and read the source alongside the math.

---

## 1. Robot system anatomy & design budgets

A robot is a closed-loop system:

```text
 sensors ──► estimation/state ──► planning ──► control ──► actuators
    ▲                              (slow)       (fast)          │
    │                                                            ▼
    └──────────────────── physical world / robot dynamics ◄──────┘
```

Typical rate hierarchy (orders of magnitude; real values depend on robot):

| Layer | Rate | Where | Notes |
|---|---|---|---|
| Motor current/torque loop (FOC/current) | 10–50 kHz | MCU timer/PWM ISR | Hard real-time; hardware comparator/timer break for overcurrent |
| Velocity/position servo loop | 0.5–5 kHz | MCU timer task | Encoder FIFO/velocity observer, PID+FF, current limits |
| Attitude/rate loop (drones/balance) | 200 Hz–8 kHz | MCU | Gyro high rate, PID + mixer |
| State estimation / odometry / IMU fusion | 50–1000 Hz | MCU | Encoders, IMU, filters |
| Path following / local controller | 20–100 Hz | MCU/host | Pure pursuit, DWA, Stanley |
| Global planning / SLAM / perception | 1–20 Hz | Host (Linux) | Lidar/camera, Nav2, mapping |
| Fleet/UI/logging | 0.1–1 Hz+ | Cloud/host | Telemetry, mission control |

**Design budgets:** decide sensor→actuator latency budget (e.g., 20 ms for safe obstacle stop at 1 m/s: sensing 100 Hz=10 ms + processing + braking distance), loop periods/jitter, compute/memory per task, bus bandwidth, power, thermal, safety stopping distance. Document frames, units, sign conventions, and coordinate axes before coding.

---

## 2. Coordinate frames, units, and transforms

### 2.1 Conventions (REP-105 style)
- **Units:** SI: meters, kilograms, seconds, radians, radians/second, newtons, newton-meters. Convert user inputs/encoder ticks at boundaries; never mix degrees/radians or mm/m implicitly.
- **Right-handed frames:** x forward (or x forward, y left, z up for ROS REP-103: x forward, y left, z up). Right-hand rule for rotations (positive yaw = CCW looking down from +z). Document your robot's convention (some hardware/ROS/vision uses x right/y down/z forward — convert explicitly!).
- **Frame names:** `world`/`map` (fixed global), `odom` (continuous, drifts), `base_link` (robot body), `laser`, `imu_link`, `camera_link`, `tool0`/`ee_link`. Write the transform tree; be explicit which frame each measurement/command is in.
- **Poses:** 2D `Pose2D = (x, y, θ)`; 3D position + orientation (quaternion/rotation matrix); twist = linear + angular velocity; `Twist2D = (v, ω)`.

### 2.2 Rotations & homogeneous transforms
- Rotation matrix `R ∈ SO(3)`: `R^T R = I`, `det R = +1`; columns are body axes expressed in parent frame; `p_parent = R * p_body + t`; `T = [[R, t], [0, 1]] ∈ SE(3)`; composition `T_ac = T_ab * T_bc`; inverse `T^-1 = [[R^T, -R^T t], [0, 1]]`.
- Transforms are applied right-to-left; keep a consistent notation `T_parent_child`. A point `p` in child expressed in parent: `T_parent_child * p_child`. A vector (direction) ignores translation.
- 2D: `x' = x cosθ − y sinθ + tx`, `y' = x sinθ + y cosθ + ty`; compose 2D poses `(x1,y1,θ1) ⊕ (x2,y2,θ2) = (x1 + x2 cosθ1 − y2 sinθ1, y1 + x2 sinθ1 + y2 cosθ1, θ1 + θ2)`; inverse `(x cosθ + y sinθ, -x sinθ + y cosθ, -θ)`? Wait careful sign: inverse of `(t, θ)` is `(-R^T t, -θ)`; compute with formulas in code (write tests!). **Always test composition/inverse roundtrips numerically.**
- Euler angles (roll φ, pitch ψ, yaw θ): intuitive but **gimbal lock** (pitch ±90°), order-dependent (ZYX yaw-pitch-roll vs XYZ), singularities in control. Use quaternions/rotation matrices internally; convert to Euler only for display.
- **Quaternions:** unit quaternion `q = (w, x, y, z) = cos(θ/2) + u sin(θ/2)` for axis `u`, angle `θ`. `q` and `-q` are the same rotation (double cover). Hamilton product `q1*q2` composes rotations (order matters!); conjugate `q* = (w, -x, -y, -z)` equals inverse for unit q; rotate vector via `q v q*` or rotation matrix. Normalize frequently to fight drift; slerp for smooth interpolation (use shortest-path sign check `dot(q0,q1) < 0 → negate`). Watch convention mismatch between libraries/sensors/ROS (`wxyz` vs `xyzw`, Hamilton vs JPL, active vs passive) — this is a classic robotics bug source.
- Angle wrapping: `wrap_to_pi(θ) = atan2(sin θ, cos θ)`, or fmod implementation; heading errors must be wrapped before control (`e = wrap(setpoint − heading)`), otherwise robot spins the long way or sign flips.

---

## 3. Kinematics

### 3.1 Differential drive (the classic rover)

Parameters: wheel radius `r`, track width `L` (distance between wheel contact centers), ticks per wheel revolution `N`.

Wheel angular velocities `ω_l, ω_r` (rad/s) → linear speeds `v_l = r ω_l`, `v_r = r ω_r`.

Forward kinematics (body frame):
```
v     = (v_r + v_l) / 2        # m/s forward
ω     = (v_r - v_l) / L        # rad/s CCW (z)
```
Inverse kinematics (given desired `v, ω`):
```
v_r = v + ω L / 2
v_l = v - ω L / 2
```
Limits: clamp `v_l, v_r` to max wheel speed; preserve curvature when scaling down (scale `v, ω` together if either saturates to keep path shape).

Encoder ticks → wheel distance: `Δs = (Δticks / N) * 2π r`; body increments `Δs_l, Δs_r`:
```
Δs = (Δs_r + Δs_l)/2
Δθ = (Δs_r - Δs_l)/L
```
**Exact arc integration** (better than Euler at high rotation rates): with `Δθ ≈ 0` use `Δx=Δs cos(θ+Δθ/2), Δy=Δs sin(...)`; otherwise arc center radius `R = Δs/Δθ`, `x += R(sin(θ+Δθ) − sin θ)`, `y += R(−cos(θ+Δθ) + cos θ)`, `θ += Δθ`. Alternatively midpoint/Euler for small dt is acceptable if `|Δθ| << 1`. Never use raw Euler with big dt (e.g., 100 Hz turns) without midpoint; incorrect odometry causes drift/curvature bias. Calibrate `r` and `L` empirically (drive straight/turn 360°; `L` error shows as heading drift, `r` error as distance scale error); wheel slip on turns/skid-steer means differential-drive odometry drifts in yaw — use IMU fusion/localization.
- Sign conventions: define positive `ω` CCW; `v_r > v_l` → CCW; verify encoder sign/mounting; keep sim and firmware tests with the same convention.

### 3.2 Other wheeled models
- **Unicycle:** `x' = v cosθ`, `y' = v sinθ`, `θ' = ω`; same interface as differential-drive body twist; nonholonomic (can't move sideways instantly).
- **Mecanum/omni:** 3 DOF (x, y, yaw) with wheel rollers at 45°/90°; wheel speeds from body velocities via geometry matrix; rollers introduce slip/inefficiency and require accurate wheel/mount calibration; odometry much harder (slip) — rely on IMU/vision for yaw/translation; still need kinematics with wheel radius and `Lx, Ly`.
- **Ackermann (car-like):** rear-axle bicycle model: `x' = v cosθ`, `y' = v sinθ`, `θ' = v tanδ / L` where `δ` is front steering angle, `L` wheelbase; minimum turning radius `R_min = L / tan δ_max`; steering angle limits, speed-dependent steering, lateral slip at high speed; parking/low-speed kinematics differs; odometry from rear wheel encoders + steering sensor; pure pursuit outputs curvature `κ = tanδ/L` clamped.
- **Skid-steer/tracks:** kinematics like differential drive but effective track width larger than geometric due to slip; odometry yaw drifts especially on turns; use IMU/EKF.

### 3.3 Robot arm kinematics
- **Joints/links:** revolute/prismatic joints; frames attached per link (Denavit-Hartenberg parameters or product-of-exponentials); homogeneous transforms from joint angles `q` to end-effector pose `T_0_n(q) = T_0_1(q1) ... T_{n-1}_n(qn)` — **forward kinematics (FK)**.
- **2-link planar arm:** link lengths `L1, L2`, joint angles `q1, q2`:
  ```
  x = L1 cos q1 + L2 cos(q1+q2)
  y = L1 sin q1 + L2 sin(q1+q2)
  ```
  Inverse kinematics (IK): `c2 = (x²+y²−L1²−L2²)/(2 L1 L2)`, clamp to [-1,1] (workspace check); `q2 = ±acos(c2)` (elbow up/down), `q1 = atan2(y,x) − atan2(L2 sin q2, L1 + L2 cos q2)`. Singularities at full extension (`q2=0`) and folded (`q2=π`); choose branch based on joint limits/collision/previous config.
- **General serial arms:** DOF < 6 underactuated constrained; 6-DOF generic poses; 7-DOF redundant (nullspace optimization). Analytic IK only for special geometries; numerical IK (Newton/Gauss-Newton/damped least squares, `q ← q + J^+ e`, with joint limit handling, line search, multiple seeds) in practice.
- **Jacobian `J(q) = ∂x/∂q`:** maps joint velocities to end-effector linear/angular velocity `ẋ = J q̇`; singularities where `det J = 0` (loss of DOF, high joint velocities); manipulability; damped least squares `J^T (J J^T + λ² I)^-1` for stable numerical IK near singularities; torque control `τ = J^T F` (virtual work/statics).
- **Trajectories:** joint-space (trapezoidal/S-curve in each joint, synchronized) vs Cartesian space (IK along line/circle, watch singularities/limits); minimum-jerk/spline; velocity/acceleration/jerk limits; lookahead/time parameterization; collision checking (self/environment) in planning; gravity compensation/feedforward.
- **Mobile manipulator:** base + arm; coordinate transforms between base/arm/world; whole-body control/MPC (advanced).

---

## 4. Dynamics (what control needs to know)

- Rigid body: `F = m a`, `τ = I α + ω × (I ω)`; mass, center of mass, inertia tensor (rotation transforms), friction, damping, gearbox reflected inertia/friction/backlash, compliance.
- Motors: torque-speed curve, current ∝ torque (`τ = k_t I`), back-EMF ∝ speed (`V = R I + k_e ω`), thermal limits/continuous vs peak torque; gear ratio multiplies torque (minus efficiency) and divides speed, increases reflected inertia by `ratio²`; backlash/flexibility cause oscillation at high gains — model/compensate or tune conservatively.
- Traction: normal force `N = mg`, friction `F_max = μ N`; acceleration/braking/turning limited by traction circle (`sqrt(Fx²+Fy²) ≤ μN`); differential-drive turning in place vs skid-steer scrub; weight transfer under acceleration; wheel slip detection (encoder acceleration vs IMU/current, sudden velocity mismatch), traction control by derating current/acceleration. For a differential drive, approximate max linear acceleration `a_max = min(μ g, τ_max/(r m_eff))` and max angular accel from torque/inertia; use conservative values in planning.
- Robot arm dynamics: `M(q) q̈ + C(q, q̇) q̇ + g(q) = τ` (inertia, Coriolis/centrifugal, gravity); PD + gravity compensation works for slow/medium motions with gravity feedforward; computed-torque/inverse dynamics for high performance; friction/backlash/elasticity matter on real hardware; identify inertia/COM via CAD or experiments.
- When do you need full dynamics vs kinematics? Kinematic control (position/velocity) suffices for slow rovers/arms with high gear ratios and inner velocity loops; dynamics needed for fast legged robots/drones/BLDC torque control, balancing robots, direct-drive arms, trajectory tracking at speed, MPC. `rapier`/physics engines approximate dynamics for simulation; onboard use simplified models/observers.

---

## 5. Control theory for robotics

### 5.1 PID: intuition and discrete implementation
PID computes `u = Kp e + Ki ∫e dt + Kd de/dt` with `e = r − y` (setpoint minus measurement). P reacts now, I removes steady-state bias (friction, gravity, bias), D damps/anticipates (uses rate of change).

Practical discrete PID (see [`sim/src/pid.rs`](sim/src/pid.rs) for tested implementation):
- **dt:** use actual elapsed time (or fixed timer period); integration scaled by `dt`; avoid `dt=0`/NaN.
- **Integral anti-windup:** when output saturates, stop integrating in the direction that deepens saturation (conditional integration) and clamp integral state to bounds; alternatively back-calculation. Without this, a motor at max duty accumulates integral and overshoots massively when error reverses.
- **Derivative on measurement (not error):** `d/dt(−y)` instead of `d/dt(r−y)` avoids "derivative kick" when setpoint steps; derivative from raw encoder/quantized signal is noisy — use a low-pass filter (`τ_f`, `alpha = dt/(τ_f+dt)`, `d_filt += alpha*(d_raw − d_filt)`) and/or derivative of a filtered/observer velocity.
- **Output clamp & slew limits:** clamp to actuator range (`u_min..u_max`), rate-limit command (`|du/dt| <= slew`) for motors/steppers; enforce in controller and at hardware layer.
- **Deadband/backlash:** small deadband avoids dithering; backlash compensation on direction reversal for gearboxes; hysteresis state machine.
- **Bumpless transfer:** when enabling/switching modes (manual→auto, cascaded loops), initialize integral state so output is continuous; reset PID on mode transitions/faults.
- **Setpoint weighting:** `P` acting on weighted setpoint (`b*r − y`) can reduce overshoot without slowing disturbance rejection; 2-DOF PID.
- **Tuning:** start with `Ki=0, Kd=0`, increase `Kp` until fast oscillation (~critical), back off ~30–50%; add `Kd` for damping (watch noise), add `Ki` slowly to remove steady-state error; use Ziegler–Nichols/step-response/relay autotune as starting point, then refine with metrics (rise time, overshoot %, settling time, steady-state error, control effort/current). Model-based tuning from plant time constant `τ`: e.g., `Kp ≈ τ_loop BW`; velocity loop bandwidth 5–10× position loop, current loop 5–10× velocity loop (cascade separation), but don't amplify sensor noise/structural resonance.
- **Frequency domain:** first-order plant `G=K/(τs+1)`: time constant τ, 63% response at τ, 95% at 3τ, bandwidth ~1/τ; second-order: damping ζ (0.7 nice overshoot ~5%), natural frequency ω_n; integrator adds phase lag; delay reduces phase margin (sample+filter+actuator latency!). Discrete sampling at `f_s`: keep loop bandwidth << `f_s/10` for stability/phase margin; z-domain poles inside unit circle; watch aliasing.
- **Cascade control (motor example):**
  ```
  position error → position PID/PD → velocity setpoint
  velocity error → velocity PID + velocity feedforward → current/torque (or duty) setpoint
  current error → current PI → PWM voltage (or use motor driver current limit)
  ```
  Tune inner (current) → velocity → position; outer loops saturate/clamp their command outputs; use measured velocity/current limits; add feedforward: velocity setpoint → `Kv_ff` duty/torque; desired acceleration → inertia feedforward; gravity/friction feedforward for arms.
- **Feedforward + feedback:** feedback handles disturbances/model error; feedforward handles known reference/plant (`u = u_ff(r, ṙ, r̈) + PID`). Gives much better tracking with lower gains/noise. Examples: velocity FF for position loops; gravity compensation for arms; acceleration FF for rovers; static friction feedforward. See `robotics` docs/papers; implement safe clamps.

### 5.2 State-space, LQR, MPC
- Model `ẋ = A x + B u`, `y = C x + D u`; discretize `x_{k+1} = A_d x_k + B_d u_k` (Euler/ZOH); eigenvalues/stability, controllability/observability.
- **LQR:** minimize `∫ (x^T Q x + u^T R u)`; solution `u = −K x`, `K = R^-1 B^T P`, P solves algebraic Riccati equation (continuous CAREs or discrete DARE). Great for balancing robots, drones attitude/position, trajectory tracking (linearize around trajectory), with constraints handled by saturating/MPC. Intuition: Q penalizes state error (heavier → faster/aggressive), R penalizes control effort (heavier → gentle/energy-efficient). Requires state vector (position/velocity/attitude etc.) often from estimator; compute gain on host or at init if fixed; beware no_std matrix sizes/FPU.
- **MPC:** optimize a finite-horizon sequence of controls with constraints (actuator limits, velocity/acceleration, obstacle/kinematic constraints, thermal), apply first control, re-solve at next step; requires QP solver (OSQP/Clarabel/host), model linearization (linear time-varying around trajectory for nonlinear systems); great for constrained tracking, drones, autonomous racing; latency/compute budget must fit loop period; simplify/offload to host or use linear-time invariants/small horizon on MCU. LQR is the unconstrained infinite-horizon cousin of MPC.
- Practical order: start PID + FF + filters, measure; move to LQR/MPC only when constraints/performance demand it and you can model/validate.

### 5.3 Path following & trajectory tracking
- **Pure pursuit (2D):** look ahead a distance `L_d` along the path (point `(x_g, y_g)` in robot frame); steering curvature `κ = 2 y_g / L_d²`; yaw rate `ω = v κ`; for differential drive: `v_left/right = v ∓ ω L/2`. Lookahead trade-off: too small → oscillation/instability; too large → cutting corners/poor tracking; speed-dependent `L_d = k v + L_min`; stop/rotate if target behind or large heading error. Implemented in [`sim/src/pure_pursuit.rs`](sim/src/pure_pursuit.rs).
- **Stanley controller (car-like):** steering `δ = heading_error + atan2(k * cross_track_error, v)` with clamping; handle reverse/low speed.
- **Trajectory tracking with time:** follow `(x_ref(t), y_ref(t), θ_ref(t), v_ref(t))` with feedforward `v_ref, ω_ref` + feedback on pose error in robot frame: `v = v_ref cos(eθ) + kx ex`, `ω = ω_ref + kv v_ref sin(eθ)/eθ + kθ eθ` (Kanayama-style); LQR on linearized error dynamics for smoother; time-parameterize path respecting velocity/acceleration/curvature constraints; stop conditions/tolerances.
- **Differential-drive specifics:** heading error wrapped; avoid trying to correct lateral error while moving forward/backwards in weird ways; rotate-in-place mode if heading error > ~45–90°; velocity/acceleration limits; wheel slip/saturation handling; dead-reckoning feedback vs localization (odom drifts — tracking in odom frame is okay locally; map-frame path requires localization).

---

## 6. State estimation & sensor fusion

### 6.1 Why sensors need fusion
Each sensor has strengths/weaknesses: encoders accurate short-term but slip/drift; IMU gyro good short-term orientation but bias drift, accel noisy/vibration-sensitive but gravity absolute long-term; magnetometer absolute heading but distorted by motors/steel; GPS absolute but slow/noisy/multipath; lidar/camera accurate relative but computationally heavy/occluded. Fusion combines complementary information with uncertainty weighting.

### 6.2 Low-pass and complementary filters
- **Low-pass (first-order exponential):** `y[k] = α y[k-1] + (1−α) x[k]`, `α = τ/(τ+dt)` or `exp(-dt/τ)`; removes high-frequency noise but adds phase lag (latency!) — trade-off; use for current/velocity/battery smoothing, not for signals needing fast response without considering lag. Moving average (fixed ring buffer, no alloc, integer/fixed-point friendly) for ADC/sensor smoothing; median filter for spikes.
- **Complementary filter (IMU roll/pitch):** gyro integrates short-term accurately but drifts; accelerometer gives absolute tilt (gravity vector) but noisy/vibration. `angle = α (angle + gyro_rate * dt) + (1−α) accel_angle`; `α` derived from time constant: `α = τ/(τ+dt)` (e.g., τ = 0.5–2 s → α ~0.99 at 1 kHz? Compute: dt=1ms, τ=1s → α = 1/(1+0.001)=0.999); cutoff `f_c = 1/(2π τ)`. Tilt from accel: `roll = atan2(ay, az)`, `pitch = atan2(-ax, sqrt(ay²+az²))` (verify axes; gimbal/accelerations corrupt tilt — reject high `|a|` deviations from 1g or use gyro-only during maneuvers). Yaw needs magnetometer/GPS/vision (not observable from accel+gyro alone); magnetometer fusion similar (tilt-compensated heading) or full EKF/Madgwick/Mahony. Implemented in [`sim/src/filters.rs`](sim/src/filters.rs) (1D angle version).
- **Mahony/Madgwick:** lightweight complementary filters on SO(3) using gyro + accel (+ mag) error feedback; open-source algorithms easy to port to MCU; popular on drones/IMUs; handle bias estimation if extended.

### 6.3 Kalman filter (linear)
State `x`, covariance `P`, model `x_k = F x_{k-1} + B u_k + w` (`w ~ N(0,Q)`), measurement `z_k = H x_k + v` (`v ~ N(0,R)`):
```
Predict:
  x = F x + B u
  P = F P F^T + Q
Update:
  y = z - H x                 # innovation
  S = H P H^T + R             # innovation covariance
  K = P H^T S^-1              # Kalman gain
  x = x + K y
  P = (I - K H) P             # (use Joseph form for numerical stability)
```
Scalar 1D version: `P_pred = P + Q`, `K = P_pred / (P_pred + R)`, `x += K(z - x)`, `P = (1-K) P_pred`. `Q` = model/process uncertainty (larger → trust measurements faster), `R` = measurement noise variance (larger → trust model more, smoother). Tune using logged data/innovation statistics (normalized innovation squared, consistency); check units/scaling; avoid filtering non-Gaussian/outlier data without gating (reject `|y| > n σ`); handle variable dt/out-of-sequence timestamps; always use `f64` on host, `f32` carefully on MCU (check covariance symmetry/positive-definiteness; Joseph form).
- **2-state constant-velocity KF (position/velocity):** `F=[[1,dt],[0,1]]`, `H=[1,0]`, process noise from acceleration; good for encoder velocity smoothing/tracking, sensor fusion, battery/current; extend to 3D per axis or coupled models.
- **Odometry + IMU:** wheel odometry `(v, ω)` good for translation/short-term, yaw drifts on slip; gyro yaw rate good short-term but bias drifts. Fuse yaw/yaw-rate (2-state KF or complementary) and use IMU for heading while wheels give forward speed; or full EKF with pose + biases. Watch out: wheel encoder velocity vs body velocity, lever arm if IMU not at rotation center.

### 6.4 Extended/unscented/particle filters
- **EKF:** linearize nonlinear `f(x,u)` and `h(x)` with Jacobians `F = ∂f/∂x`, `H = ∂h/∂x` at current estimate; same predict/update equations; examples: IMU+GPS+odometry pose estimation, range-bearing landmarks, quadrotor attitude/position. Error-state EKF (nominal state + small error, quaternion error 3D) avoids quaternion singularities/normalization issues; standard in VIO/INS. Careful Jacobian signs/frames, process/measurement noise tuning, gating, reinitialization on divergence, consistency.
- **UKF:** sigma points propagate through nonlinear model, no Jacobians; better for strongly nonlinear/low-order; heavier compute.
- **Particle filters:** multi-modal distributions (global localization/AMCL with lidar, robot kidnapped problem); resampling/particle depletion; heavier but parallelizable.
- **ROS 2 `robot_localization`:** EKF/UKF node fusing odom/IMU/GPS with configurable frames; understand its state vector/parameters; for custom fusion, test against simulation/replay.
- **Timing/calibration:** sensor timestamps, time offsets (IMU/camera/lidar), clock sync, out-of-order buffering; extrinsics (lever arms/rotations) calibration; wheel radius/track calibration; temperature bias; sensor health/monitoring/stale detection.

---

## 7. Mapping, localization, SLAM, and planning

### 7.1 Occupancy grids & costmaps
- 2D grid cells store obstacle log-odds (`L = log(p/(1-p))`, update `+l_occ` on hit, `+l_free` on miss, clamp); raycast from sensor pose (Bresenham/DDA) along lidar/ToF beams; inflate obstacles by robot radius + safety margin for costmap; decaying/negative obstacle handling; resolution trade-off (5 cm typical indoor; memory: 100 m × 100 m at 5 cm = 2000² = 4M cells; uint8 log-odds 4 MB, use local rolling windows on MCU/host).
- Costmap/layers: static map + obstacle layer + inflation layer + social/keepout zones; Nav2 costmap filters; local vs global maps.

### 7.2 Localization
- **Odometry** integrates motion (encoders/IMU/visual); drifts unboundedly due to slip/bias/calibration.
- **Absolute landmarks:** GNSS (RTK cm-level outdoor), UWB anchors (trilateration/range), AprilTag/ArUco fiducials (camera pose), lidar reflectors, magnetic lines; **trilateration:** distances `d_i = ||p − p_i||`, solve least squares nonlinear from initial guess; range/angle triangulation; ambiguity/outliers.
- **Particle filter localization (AMCL):** warm-started from prior, motion update with noise, measurement update with lidar likelihood field (distance transform), resample; handles global initialization/multi-modal; 100s–1000s particles; scan matching (ICP) refines pose; kidnapping/recovery.
- **Scan matching/ICP:** align lidar scans/point clouds (point-to-point/point-to-plane ICP, NDT); optimize relative transform; used in front-end SLAM and localization; needs good initial guess/motion prediction; outliers/partial overlap robust kernels.
- **Visual localization:** markers (AprilTag: fast pose from known size), feature matching (ORB/SIFT), place recognition; camera calibration important.

### 7.3 SLAM overview
- **Problem:** estimate trajectory + map simultaneously, with loop closure to correct accumulated drift; back-end optimization (pose graph, factor graph, bundle adjustment), front-end (odometry, scan matching, feature tracking, loop detection), map representation (occupancy grid, landmarks, point cloud, mesh, TSDF, feature map).
- **2D lidar SLAM:** Gmapping (particle filter), Cartographer (submaps + pose graph), SLAM Toolbox (pose graph, lifelong), Hector (scan matching no odom); on host with ROS 2 (slam_toolbox) for indoor rovers; vector field/scan matching.
- **Visual SLAM/VIO:** ORB-SLAM3, VINS-Fusion, ROVIO, etc. (C++ mostly), Rust options/research evolving; depth cameras/IMU; compute heavy for MCU → host/SoC (Jetson/Orin).
- **Graph SLAM:** nodes = poses/landmarks, edges = odometry/loop-closure constraints with covariance; optimize nonlinear least squares (Gauss-Newton/LM, g2o/GTSAM/Ceres); loop closure detection (place recognition, scan context, descriptors) + robust optimization (Huber/Cauchy, switchable constraints) to reject false loops.
- **Practical:**
  - For a small indoor rover: 2D lidar + wheel odom + IMU + host Linux + `slam_toolbox` (SLAM) + `nav2` (localization AMCL + planning/control) is a solid stack; build maps offline then localize.
  - For GNSS outdoor rover: RTK GNSS + IMU + wheel odom fusion (`robot_localization` EKF/UKF) with map frame; terrain/bump sensors.
  - For cheap/hobby robots without lidar: camera markers, ToF wall-following, line following, visual odometry, or pre-mapped landmarks; be realistic about drift and safety.
- **Rust angle:** host-side Rust can implement/consume maps, planners, SLAM front-ends (e.g., `rapier` for physics sim, custom occupancy grid/raycast, `nalgebra` optimization, `rerun` telemetry); MCU handles low-level odometry/IMU/control; ROS 2/MCAP/Zenoh bridges carry data. For high-performance perception, integrating C++/Python/GPU tooling via FFI/services is often pragmatic.

### 7.4 Path planning
- **Graph search on grids/graphs:** BFS (unweighted), Dijkstra (non-negative weights/cost, optimal but explores widely), **A*** (`f = g + h`, admissible/consistent heuristic e.g., Euclidean/octile distance; optimal with admissible h; tie-break/weighted A* for speed), jump point search (grid optimized), D* Lite (dynamic replanning), visibility graphs (polygon obstacles), roadmap graphs (PRM).
- **Grid costmaps:** 8-connected vs 4-connected (diagonal corner-cutting prevention/cost); obstacle inflation/clearance; heuristic over inflated grid with costs; path smoothing (line-of-sight shortcutting, B-spline, gradient descent on cost); kinematic feasibility (turn radius/heading/acceleration — grid paths are piecewise linear with sharp turns; post-process or use hybrid A*/kinodynamic planning for car-like robots).
- **Sampling-based:** PRM (multi-query), RRT (fast single query), RRT* (asymptotically optimal, rewiring), RRT-Connect/bidirectional, Informed RRT* (ellipsoid sampling), kinodynamic RRT (state includes velocity/steering, motion primitives); good for high-DOF arms (6–7 DOF) and complex obstacles; collision checking dominates cost (broad-phase bounding boxes, narrow-phase GJK/parry, point clouds/octrees).
- **Reactive/local planners:** potential fields (attractive goal + repulsive obstacles; local minima/traps; harmonic potential fields), VFH/VFH+, **DWA** (dynamic window approach: sample `(v,ω)` pairs within acceleration limits, simulate trajectories over horizon, score obstacle clearance/goal/velocity; implemented in `dwb`/`dwa_local_planner`), TEB (timed elastic bands optimization), MPPI (sampling-based MPC derivatives; GPU/host; modern ROS 2 controllers).
- **Trajectory optimization / MPC:** formulate path following + obstacle constraints; solve QP/SQP; compute heavy; ideal for car-like/drones/arms at high speed; use warm starts; validate safety/fallbacks.
- **Multi-resolution/3D:** 3D voxel/octree for drones/arms, OMPL for arms (MoveIt 2), sampling in configuration space (C-space), collision meshes, obstacle avoidance in joint space vs Cartesian space; planning with uncertainty/dynamic obstacles (time-indexed A*, velocity obstacles); multi-robot coordination (prioritized planning, CBS).
- **Nav2 architecture (ROS 2):** map_server/AMCL → global planner (NavFn/Nav2 Smac Planner Hybrid-A*/State Lattice for car-like) → controller server (DWB/MPPI/RPP) → velocity smoother → base; behavior trees coordinate recovery (clear costmap, spin, backup, wait); costmap filters/keepout zones; lifecycle nodes, parameters; requires odom→base_link→laser TF, wheel odometry, sensor data; tune footprint, inflation, velocity/acceleration limits, controller frequency; test in sim (Gazebo/Webots) before hardware.

---

## 8. ROS 2 essentials for robotics

- **Concepts:** nodes, topics (pub/sub, message types), services (request/response), actions (long-running goal/feedback/result), parameters, executors (single/multi-threaded), lifecycle nodes, components (composition), launch files, rosbag2 recording/replay, TF2 transform tree, URDF/xacro/SDF robot descriptions, RViz visualization.
- **QoS:** reliability (reliable vs best-effort), durability (volatile vs transient-local for latched maps/descriptions), history (keep last N/depth, keep all), deadline/liveliness; sensor streams often best-effort + depth 1–10 for low latency; control commands reliable or best-effort with watchdog/timeout on receiver; twist mux/velocity smoother; queue overflow/stale data handling; QoS mismatch = no communication (check `ros2 topic info --verbose`).
- **DDS/RMW:** ROS 2 middleware DDS/RTPS (Fast DDS, Cyclone DDS) or Zenoh (`rmw_zenoh_cpp`); discovery, network transports, multicast/unicast (Wi-Fi/robot networks need discovery server/cyclonedds config/zenoh router); latency/jitter not hard real-time; `ros2_control` hardware interfaces/controllers; micro-ROS for MCUs; `rmw`/executor overhead.
- **TF2:** tree of transforms, `base_link`→`laser` static, `odom`→`base_link` from odometry, `map`→`odom` from localization/SLAM; timestamps/interpolation; never create loops; frame_id conventions (REP-103/105); static vs dynamic broadcaster; `tf2_ros`/`rclrs` equivalents; debug with `view_frames`, `tf2_echo`.
- **Robot description & control:** URDF links/joints/visual/collision/inertial, xacro macros, transmission/ros2_control tags, joint limits, `robot_state_publisher`, `joint_state_broadcaster`, `diff_drive_controller`/`joint_trajectory_controller`; MoveIt 2 for arms (SRDF, kinematics, planning/execution, collision, controllers); Nav2 for mobile bases; Gazebo/Webots/Isaac Sim simulation + `ros_gz_bridge`.
- **Simulation:** physics sim with realistic sensors (noise, latency, bias), replay bags, HIL; sim-to-real gap (friction, delays, sensor noise, compliance); use sim for CI regression tests; avoid overfitting to perfect sensors.
- **Architecture rules for real robots:**
  - Separate **hard real-time** firmware (MCU) from **soft real-time** ROS 2 host; never send raw PWM/current through ROS 2 topics at kHz rates.
  - On host: dedicate RT thread/isolated core for local control if needed (`PREEMPT_RT` kernel, `SCHED_FIFO` via `thread_priority`, `mlockall`, CPU affinity), avoid allocations in loop, measure loop jitter (`ros2 topic delay`, custom timestamps, `rclrs`/Rust real-time helpers).
  - Link MCU↔host with framed serial/CAN/Ethernet/Zenoh/micro-ROS; include sequence numbers, timestamps, CRC, heartbeat/failsafe timeout. The host may die/crash/network-stall → firmware must stop/brake safely on command timeout.
  - Timestamp at sensor acquisition, account for transport/serialization delays; clock sync (NTP/PTP/GPS/PPS) across host/MCU if fusing timestamps; monotonic clocks for control loops, wall clock for logs.
  - Parameter/launch reproducibility, safety limits enforced in firmware (not just ROS params), watchdog and E-stop independent of ROS, logging/rosbag + diagnostics, health monitoring (`diagnostic_updater`, custom heartbeats).
  - Security: ROS 2 SROS2/encryption, network isolation, authenticated command channels, signed firmware/OTA, no raw unauthenticated motor topics on shared networks; teleop failsafes.

---

## 9. Exercises

1. **Transforms:** implement `Pose2D` composition/inverse and a quaternion `from_axis_angle` + rotate vector in `embedded/sim`; verify frame composition/inverse roundtrip with tolerance and check quaternion norm after 10k multiplications/normalization.
2. **Differential drive math:** derive forward/inverse kinematics and exact arc integration; simulate a square path and compare Euler vs exact arc odometry error at 10 Hz and 100 Hz; compute how track-width error 2% affects a 10 m straight/1-turn run.
3. **PID lab:** using `sim::Pid`, simulate a first-order motor plant; tune for velocity step; record rise time/overshoot/settling; enable/disable anti-windup under output saturation and compare overshoot/overshoot recovery; add load disturbance and measure steady-state error with/without integral.
4. **Cascade:** extend sim with a position→velocity cascade and velocity/acceleration feedforward for a trapezoidal move; compare tracking error with/without feedforward and with derivative filtering/noise.
5. **IMU fusion:** simulate gyro bias + accelerometer noise; compare raw gyro integration, complementary filter (several τ), and scalar/2-state Kalman filter; compute RMSE and drift; tune Q/R and report.
6. **Odometry + gyro:** simulate a differential-drive robot with wheel slip (e.g., 20% yaw scale error in odometry) and fuse gyro yaw with wheel odometry in a 2-state filter; compare heading/pose error over a figure-8 path.
7. **Arm IK:** implement 2-link planar IK with branch selection and joint limits; test reachable/unreachable/singular points; compute Jacobian and verify `ẋ = J q̇` numerically; add damped least-squares IK for a 3-link arm and plot convergence.
8. **Planning:** implement A* on an occupancy grid with 8-connected moves and obstacle inflation; compare Dijkstra vs A* expansions; implement RRT* in 2D with collision checking against circles and compare path cost/variance over runs; smooth a grid path and test feasibility.
9. **Pure pursuit:** use `sim::robot` / `pure_pursuit` to follow a rectangle/figure-8 at several speeds/lookaheads; measure cross-track error, corner cutting, oscillation; find stable lookahead range; add acceleration limits and re-test.
10. **System design (written):** design a 10 kg differential-drive warehouse rover with 2D lidar, IMU, encoders, 1 m/s max speed, 50 kg payload; specify motor/gearbox torque/speed, battery, sensors, MCU/host split, loop rates, latency/latency safety stop distance, ROS 2 topics/QoS/TF tree, safety layers, and failure modes/fault tree. Compare with a car-like Ackermann design.

Next: [`05_robotics_in_rust.md`](05_robotics_in_rust.md) — the Rust ecosystem, architecture patterns, and concrete code for firmware + ROS 2.
