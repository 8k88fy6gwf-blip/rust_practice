# 05 — Robotics in Rust: Ecosystem, Architecture, and Integration

This document maps the Rust robotics ecosystem and shows how to structure real robots: what runs on the microcontroller, what runs on the Linux host/ROS 2, how they talk, how to keep control loops real-time, and how to port tested algorithms to `no_std`.

> Versions move fast in embedded/robotics. Treat crate APIs below as orientation and check the exact crate docs/versions you depend on. Prefer pinning versions in `Cargo.toml`/`Cargo.lock` and reading the source when in doubt.

---

## 1. Ecosystem map

### 1.1 MCU runtime & HAL
| Layer | Crates | Notes |
|---|---|---|
| Core/runtime | `cortex-m`, `cortex-m-rt`, `riscv`, `riscv-rt`, `cortex-m-semihosting` | NVIC/SCB/SysTick intrinsics, vector table/startup; runtime for Cortex-M/RISC-V bare metal |
| HALs | `stm32f4xx-hal`, `stm32-hal2`, `embassy-stm32`, `embassy-rp`, `rp2040-hal`, `esp-hal`, `nrf52840-hal`, `embassy-nrf`, `msp430-hal`, `avr-hal` | Vendor/variant HALs; Embassy HALs expose async APIs plus runtime |
| Async execution | `embassy-executor`, `embassy-time`, `embassy-sync`, `embassy-net`, `embassy-usb`, `embassy-boot` | Cooperative executor, timers, sync primitives, network/USB/bootloaders |
| RTIC | `rtic` (+ `rtic-monotonics`, `rtic-time`) | Priority-based interrupt concurrency framework |
| Hardware traits | `embedded-hal` (1.0), `embedded-hal-async`, `embedded-hal-bus`, `embedded-io`, `embedded-io-async`, `embedded-storage`, `embedded-can`, `embedded-nal`, `embedded-nal-async` | Platform-agnostic traits used by drivers |
| Utilities | `heapless`, `static_cell`, `fugit`, `nb`, `critical-section`, `portable-atomic`, `bitflags`, `defmt`, `panic-probe`, `panic-halt`, `probe-rs`, `flip-link` | Fixed-capacity collections, safe statics, time units, sync/safety, logging/debug/size |
| DSP/math (no_std) | `libm`, `micromath`, `fixed`, `cordic`, `num-traits`, `nalgebra` (no_std + libm features), `glam` (no_std), `micromath` | `core` lacks trig/exp/sqrt for floats on many targets; hardware FPU handles basic ops |
| Simulation/debug | `renode`/QEMU targets, `probe-rs`, `defmt-rtt`, `rtt-target`, `embedded-hal-mock`, `defmt-test`, `embedded-test` | Host/target testing and observability |

### 1.2 Robotics math, geometry, simulation, control
| Purpose | Crates | Notes |
|---|---|---|
| Linear algebra | `nalgebra` (`f32/f64`, `no_std` + `libm`, fixed-size matrices/Quaternion/Isometry), `glam`, `euclid`, `mint` (interop) | `nalgebra` rich for kinematics/control; `glam` lightweight game/robotics SIMD-friendly; `mint` bridges conventions |
| Collision/geometry | `parry2d`, `parry3d` (shapes, GJK/EPA, queries), `geo` (2D geometry), `spade`/`delaunator` (triangulation), `rstar` (R-tree) | Collision checking for planning, geometry ops |
| Physics simulation | `rapier2d`, `rapier3d` (rigid bodies, joints, motors), `bevy_rapier`, `avian` (Bevy physics), `rapier` + custom robot models | Test controllers/planning in simulation; sim-to-real caveats |
| Control/filters | `pid` (simple PID crate; often implement custom for anti-windup/features), `nalgebra` for LQR/Kalman, `kalman`-style crates, custom | For production code, own tested implementations (`embedded/sim`) with clear units/limits; avoid opaque black boxes for safety-critical loops |
| Trajectory/splines | `splines`, `kurbo` (Bézier), `nalgebra`, `interpolation` crates, custom trapezoidal/S-curve | Joint/path smoothing, time parameterization |
| Optimization | `nalgebra`, `argmin`, `levenberg-marquardt`, `osqp`/`clarabel` (host QP for MPC/IK), `good_lp` | IK, calibration, QP-MPC, pose graph |
| Robotics middleware | `ros2_rust`/`rclrs` (official-ish ROS 2 Rust bindings), `roslibrust` (ROS 1/2 via rosbridge WebSocket), `r2r` (ROS 1/2); `zenoh` + `zenoh-plugin-ros2dds`; `micro-ros` via C/FFI or custom; `dust-dds`/`dds-rs` (Rust DDS), `humble`/RMW crates | `rclrs` covers pub/sub/TF/services/actions as bindings mature; `roslibrust` talks to `rosbridge_suite`; `zenoh` is Rust-native pub/sub with ROS 2 bridge, great for custom fleets/telemetry |
| Drones/MAVLink | `mavlink`, `mav-sdk`, `px4` ecosystem bindings, `embedded-mavlink`? (check crates), `dshot` drivers | MAVLink framing/telemetry, companion computers, PX4/ArduPilot bridge |
| Visualization/telemetry | `rerun` (logging/viewer SDK, excellent for robotics), `foxglove`/MCAP crates (`mcap`), `plotters`, `egui`/`bevy` dashboards | Log states/scans/point clouds/transforms and inspect; MCAP read/write for rosbag2 v2 bags |
| Robot description | `urdf-rs`, `urdf` parsers, `k` (kinematics), `xacro` handling (host) | Parse URDF for FK/collision/simulation; often easier in Python/ROS tools at first |
| Vision/AI (host) | `image`, `opencv` bindings, `kornia-rs`, `nokhwa`/`v4l` camera capture, `candle`, `ort` (ONNX Runtime), `tract` | Perception usually on Linux SBC/GPU; Rust bindings usable; MCU vision limited to simple sensors/accelerators |
| Serial/CAN/network (host) | `serialport`, `tokio-serial`, `socketcan`, `nusb`, `rusb`, `tokio`/`rtnetlink`, `udp`/`quinn` (QUIC), `zenoh`, `rumqttc`, `tokio-modbus`, `postcard`/`bincode`/`cobs`/`crc` | Bridge MCU↔Linux, fleet telemetry, cloud dashboards |
| Embedded drivers | `embedded-hal` driver crates: `mpu6050`, `icm42688`/`icm426xx` (check names), `bno055`, `as5600`, `vl53l0x`/`vl53l1x`, `tmc2209`, `tmc5160`, `ssd1306`, `st7789`, `embedded-graphics`, `rplidar` (host/serial crates), `dht-sensor`, `ina219`/`ina226`, `ads1x1x`, `mcp23017`, `hmc5883l`, `qmc5883l`, `lsm6ds` family, `sx126x` (LoRa), `usb-device`, `embassy-usb`, `embassy-net` drivers | Check maintenance/API quality; writing your own generic driver is often straightforward and educational |

### 1.3 ROS 2 + Rust integration options

| Option | How it works | Pros | Cons / when to use |
|---|---|---|---|
| **`rclrs` (`ros2_rust`)** | Native ROS 2 client library bindings to `rcl`/`rclcpp`; nodes/pub/sub/services/actions/parameters/TF crates (`rclrs`, `ros2_rust` message crates) | Native DDS/QoS/TF/tooling compatibility; real ROS 2 node in Rust; active community | Build needs ROS 2 sources + `colcon`/`cargo` integration; API/feature coverage evolves; message codegen setup; check distro support |
| **`roslibrust`** | Rust client speaking rosbridge JSON/WebSocket to `rosbridge_suite` | Pure Cargo workflow, no ROS 2 linkage; quick host tools/telemetry/dashboards | Extra rosbridge hop/latency/JSON overhead; not for hard real-time/control; features limited vs native |
| **`micro-ROS`** | Runs a ROS 2 node/executor on MCU (C library via FFI or custom bridge in Rust) over UART/UDP; micro-ROS Agent on host connects to ROS 2 | MCU appears as ROS 2 entity; standard messages; nice for slow telemetry/commands | MCU memory/latency limits; not for kHz motor loops; C dependency/build complexity; Rust support is via FFI/bridging, not first-class native yet |
| **Zenoh (`zenoh` / `zenoh-pico`)** | Rust-native pub/sub mesh (router/peer); `zenoh-plugin-ros2dds` or `zenoh-bridge-dds` bridges ROS 2 topics/services; can run directly on host/SBC/MCU (zenoh-pico C, Rust embedded efforts) | Very low overhead, Rust-friendly on both ends, works over unreliable/wireless links, remote access, fleet-grade; optional ROS 2 bridge | Not ROS 2 API by itself (if you need Nav2/MoveIt/RViz, bridge to ROS 2); topic/type mapping via bridge config; still need own safety/framing |
| **Custom protocol (UART/CAN/UDP)** | Firmware frames (COBS/CRC/postcard) ↔ host Rust daemon ↔ ROS 2 node (`rclrs`/Python/C++) | Full control, deterministic latency, minimal MCU footprint, simple firmware | You implement protocol/parsing/heartbeat/versioning; host daemon converts to ROS messages/TF; most common for real robots |
| **DDS Rust implementations** | `dust-dds` / `dds-rs` crates (RTPS/DDS in Rust) | Pure Rust DDS without C++ RMW; research/embedded-friendly | Maturity/interop with ROS 2 tools varies; test carefully |

**Practical recommendation:**
- **Rover with Nav2/SLAM/RViz:** MCU firmware (Rust embedded) does motor control/encoders/IMU/safety at high rate; host (Raspberry Pi/Jetson, Linux) runs ROS 2 (C++/Python Nav2/SLAM) and a Rust bridge node (`rclrs` or smaller host service) translating `/cmd_vel` ↔ firmware frames and publishing `/odom`, `/imu`, battery, diagnostics. Use custom UART/CAN/Zenoh link; add watchdog/safety in firmware. Learn ROS 2 concepts/tools; don't reimplement Nav2 from scratch unless that's the goal.
- **Pure-Rust host tools/dashboards/telemetry/sim:** use Rust with `rclrs`/`roslibrust`/`zenoh`, `nalgebra`, `rerun`, `tokio`/`axum` (see [`../projects/web-api`](../projects/web-api/README.md) and [`../projects/tokio-service`](../projects/tokio-service/README.md)).
- **MCU-only small robot (line follower, balancing bot, simple arm):** no ROS 2 needed; Rust firmware + Embassy/RTIC + host tests/sim; optional telemetry/dashboard over UART/BLE/Wi-Fi/Zenoh.

---

## 2. Reference robot architecture (differential-drive rover)

```text
┌────────────────────────────── Robot ──────────────────────────────┐
│                                                                   │
│  ┌───────────── MCU firmware (Rust, no_std, hard real-time) ────┐ │
│  │ Timer/ISR/task 1 kHz:                                        │ │
│  │   encoders → velocity observer → wheel PID → PWM + current   │ │
│  │   1 kHz IMU SPI/DMA burst → bias/filter → attitude           │ │
│  │   500 Hz safety task: e-stop, watchdog, current/temp limits, │ │
│  │           cmd timeout (lease) → disable PWM on fault         │ │
│  │  100 Hz odometry integration (v,ω from encoders/IMU)         │ │
│  │ Comms task (UART/CAN/Zenoh): bounded parser, CRC, sequence,  │ │
│  │   telemetry frames (binary/defmt/postcard), failsafe timeout │ │
│  │ Hardware safety: motor enable pull-down, timer break, e-stop │ │
│  └──────────────────────────────────────────────────────────────┘ │
│          │ framed serial/CAN/USB/Ethernet/Zenoh                    │
│  ┌───────────── Host Linux (Rust service + ROS 2) ──────────────┐ │
│  │ Rust bridge node: subscribe /cmd_vel, /goal; send setpoints  │ │
│  │   at 20–50 Hz with heartbeat; parse telemetry → /odom, /imu, │ │
│  │   /battery, /diagnostics, TF odom→base_link; log MCAP/Rerun  │ │
│  │ ROS 2 stack: robot_state_publisher, slam_toolbox/Nav2/AMCL,  │ │
│  │   RViz, camera/lidar drivers; perception/SLAM on CPU/GPU     │ │
│  │ Optional: Zenoh router/ros2dds bridge for remote fleet       │ │
│  └──────────────────────────────────────────────────────────────┘ │
│  Power: battery → BMS/fuse → motor driver rail + 5V buck → Pi/MCU │
│  E-stop: physical loop cuts motor power / disables driver         │
└───────────────────────────────────────────────────────────────────┘
```

Key properties:
- **Hard real-time stays on MCU** with small bounded loops; **ROS 2 is soft real-time** and never directly in the motor loop.
- **Command timeout:** host sends `cmd_vel`/setpoint at e.g., 20 Hz; firmware stops/ramps to zero if no valid command for 100–300 ms; host sends zero and disables on shutdown; Nav2 velocity smoother/controller still needs firmware watchdog.
- **Safety independent of comms:** E-stop hardware, motor driver fault/overcurrent, max current/velocity/acceleration, temperature, tilt/rollover, stall detection; fault latches and requires explicit reset.
- **Telemetry:** binary frames with timestamps/sequence; host logs to Rerun/MCAP for debugging/replay; rate-limited/decimated over slow links.
- **TF tree:** `map → odom` (SLAM/localization) → `base_link` (odometry) → `laser`/`imu_link`/`camera` (static or calibrated). Publish with consistent timestamps; document frames.

---

## 3. Firmware building blocks (Rust)

### 3.1 Porting `embedded/sim` algorithms to `no_std`
Keep control/kinematics/filter math in a plain `no_std` module crate shared between host tests and firmware:
- **No `std`**: use `core`, fixed arrays/slices, `f32` on FPU MCUs (Cortex-M4F/M7/M33); `f64` on host for tests/reference or MCUs with double FPU; on M0+/no-FPU avoid heavy float in kHz loops or use fixed-point.
- **Trig/exp**: use `libm` or `micromath` (single-precision approximations) on `no_std`; wrap in your own `math` module and test accuracy vs host `f32::sin/cos/sqrt`. Some HALs/targets provide `libm` via compiler-builtins; dependency features matter.
- **No allocation / no panics**: avoid bounds-check panics on malformed input by validating indices; fixed arrays and `heapless`; integer/enum states; handle division by zero/NaN at boundaries (`if !x.is_finite() { fault }`); use `Option`/`Result` and propagate faults to safe state.
- **Feature flags:** `#![cfg_attr(not(test), no_std)]`; optional `libm` feature for trig; host `std` tests run the exact same code.
- **Units/frames:** write doc comments and typed newtypes; keep sign conventions identical to sim (`+x forward`, `+y left`, `+ω CCW`).

Example port skeleton:

```rust
#![no_std]

// Same PID math as embedded/sim/src/pid.rs, using f32 and no allocation.
#[derive(Clone, Copy)]
pub struct PidConfig {
    pub kp: f32,
    pub ki: f32,
    pub kd: f32,
    pub output_min: f32,
    pub output_max: f32,
    pub integral_min: f32,
    pub integral_max: f32,
    pub derivative_filter_tau: f32,
}

#[derive(Clone, Copy)]
pub struct Pid {
    cfg: PidConfig,
    integral: f32,
    prev_measurement: f32,
    derivative_filtered: f32,
    initialized: bool,
}

impl Pid {
    pub const fn new(cfg: PidConfig) -> Self {
        Self {
            cfg,
            integral: 0.0,
            prev_measurement: 0.0,
            derivative_filtered: 0.0,
            initialized: false,
        }
    }

    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.initialized = false;
        self.derivative_filtered = 0.0;
    }

    pub fn update(&mut self, setpoint: f32, measurement: f32, dt: f32) -> f32 {
        if dt <= 0.0 || !dt.is_finite() {
            return 0.0;
        }
        let error = setpoint - measurement;
        let p = self.cfg.kp * error;

        let mut d_raw = 0.0;
        if self.initialized {
            d_raw = -(measurement - self.prev_measurement) / dt;
        }
        let alpha = if self.cfg.derivative_filter_tau > 0.0 {
            dt / (self.cfg.derivative_filter_tau + dt)
        } else {
            1.0
        };
        self.derivative_filtered += alpha * (d_raw - self.derivative_filtered);
        self.prev_measurement = measurement;
        self.initialized = true;
        let d = self.cfg.kd * self.derivative_filtered;

        // Conditional integration + clamp against saturation.
        let unclamped_with_i = p + d + self.cfg.ki * (self.integral + error * dt);
        let lower = self.cfg.output_min.min(self.cfg.output_max);
        let upper = self.cfg.output_min.max(self.cfg.output_max);
        let candidate = self.integral + error * dt;
        let candidate_clamped = candidate.clamp(self.cfg.integral_min, self.cfg.integral_max);
        let output_candidate = p + d + self.cfg.ki * candidate_clamped;
        let saturated_high = output_candidate > upper && error > 0.0;
        let saturated_low = output_candidate < lower && error < 0.0;
        if !(saturated_high || saturated_low) {
            self.integral = candidate_clamped;
        }
        let _ = unclamped_with_i;
        (p + d + self.cfg.ki * self.integral).clamp(lower, upper)
    }
}
```

(Production code should match the tested semantics exactly; keep the host tests as the source of truth and add on-target tests via `defmt-test`/`embedded-test`.)

### 3.2 Fixed-rate control with Embassy tasks + signals

```rust
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Instant, Timer};

static FAULT: AtomicBool = AtomicBool::new(false);
static OVERRUNS: AtomicU32 = AtomicU32::new(0);
static TELEMETRY: Channel<CriticalSectionRawMutex, Telemetry, 32> = Channel::new();

#[embassy_executor::task]
async fn control_1khz(mut plant: Plant) {
    let mut next = Instant::now() + Duration::from_micros(1000);
    let mut controller = WheelController::new();
    loop {
        if FAULT.load(Ordering::Acquire) {
            plant.disable_outputs(); // PWM low, enable pin low, brake as designed
            Timer::after_millis(10).await;
            continue;
        }
        let now = Instant::now();
        let dt_us = now.duration_since(next - Duration::from_micros(1000)).as_micros();
        let sample = plant.read_sensors();
        let cmd = controller.update(sample, dt_us as f32 * 1e-6);
        plant.apply_safe(cmd);
        let _ = TELEMETRY.try_send(Telemetry::from(&plant, dt_us));
        next += Duration::from_micros(1000);
        if now > next {
            OVERRUNS.fetch_add(1, Ordering::Relaxed);
            next = now + Duration::from_micros(1000); // resync, never burst-catch-up
        } else {
            Timer::at(next).await;
        }
    }
}
```

Notes:
- `Timer::at` keeps phase/cadence; detect and count overruns.
- Fault handling disables outputs in the loop AND hardware safety/watchdog independently.
- Telemetry uses `try_send` so the control loop never blocks on slow logging; drop + count when full.
- For highest priority use an `InterruptExecutor` or RTIC task bound to a timer interrupt; keep its code short.

### 3.3 Generic sensor/actuator driver setup (board wiring)

```rust
// Board bring-up sketch (HAL names depend on chip/crate version).
use embedded_hal_bus::spi::ExclusiveDevice;

pub struct Board {
    pub imu: Imu<ExclusiveDevice<SpiBus, CsPin, Delay>>,
    pub motor_left: MotorDriver<PwmCh, DirPin>,
    pub motor_right: MotorDriver<PwmCh, DirPin>,
    pub encoders: Encoders,
    pub estop: EstopInput<ExtiPin>,
}
```

Pin map documentation is mandatory: table with pin, function (AF), electrical notes (pull-up, voltage, transistor, series resistor), and whether it is safety-relevant. Keep board init in `board.rs`, pure logic in `control/`, and use mock buses in tests.

### 3.4 Host↔MCU protocol design

A minimal binary link (UART/CAN/USB/Ethernet payload) should include:
- **Framing:** delimiter/length + COBS or sync magic + length + payload + CRC16/32; bounded max length; reject/flag malformed frames; resync after errors.
- **Header:** protocol version, message type/id, sequence number, timestamp (source clock; specify units/wrap), payload length.
- **Messages:**
  - Host→MCU: `Setpoint { v_mps, omega_radps, lease_ms? }`, `Arm`, `Disarm`, `ClearFault`, `SetPid`, `Calibrate`.
  - MCU→Host: `Odometry { x, y, theta, v, omega, stamps, quality }` at 50–100 Hz, `Imu { quat, gyro, accel }` 100–200 Hz (or decimated), `MotorStatus { currents, duty, temp, fault_flags }` 10–50 Hz, `Heartbeat`, `Fault`.
- **Reliability/safety:** sequence counters + drop detection; heartbeat at e.g. 10 Hz; firmware stops actuators if valid Setpoint/heartbeat times out (e.g., 150–300 ms); commands clamped + slew-limited; no safety-critical logic solely on host; protocol version negotiation/refuse mismatch; CRC and parser tests + fuzz.
- **Serialization:** `postcard` (serde, compact, `no_std` with `heapless`) or custom little-endian fixed layouts; define structs in shared `robot-protocol` crate with `#[derive(Serialize, Deserialize)]` and features `alloc`/`heapless`; test roundtrips + malformed decode on host/proptest. On CAN, frames ≤8 bytes (classic) so pack compactly or use CAN-FD; use IDs per message/priority, sequence/lease/heartbeat.

Host Rust bridge with Tokio (see existing projects for patterns):

```rust
// Host side sketch: serial/CAN task ↔ ROS 2 or Zenoh/Tokio.
// - parse telemetry frames -> latest state (watch channel) + publish /odom, /imu, TF
// - subscribe /cmd_vel (20-50 Hz) -> send Setpoint frames; send 0 on stale/shutdown
// - heartbeat monitor: if no telemetry for 500 ms -> log fault, attempt reset, alert
// - log raw frames + decoded states to MCAP/Rerun for replay/tests
```

### 3.5 Host ROS 2 node in Rust — what it looks like conceptually

With **`rclrs`** (ROS 2 Rust bindings), a node has the same structure as `rclcpp`:
- create node `rover_bridge`, declare parameters (`serial_port`, `odom_frame`, `base_frame`, `publish_rate`);
- publishers: `nav_msgs/Odometry` on `/odom`, `sensor_msgs/Imu` on `/imu`, `tf2_msgs/TFMessage` or `tf2_ros` broadcaster for `odom→base_link`;
- subscription: `geometry_msgs/Twist` on `/cmd_vel` (QoS sensor/command appropriate) → convert to wheel/body setpoints with limits → send to MCU;
- timers: 50 Hz telemetry timer, 1 Hz diagnostics/heartbeat; lifecycle/shutdown handling to send zero command;
- actions/services optional (calibrate, set mode, dock).
Exact `rclrs` APIs depend on the ros2_rust release/distro; the same architecture works with **`roslibrust`** (rosbridge WebSocket JSON, faster to prototype without ROS 2 build chain) or with a Python/C++ rclpy/rclcpp bridge node if `rclrs` setup blocks you — the Rust firmware/host logic stays the same.

**TF frames example:**
- Static: `base_link → laser` (x/y/z/yaw from mount), `base_link → imu_link` (rotation from calibration), `base_link → camera_link`.
- Dynamic: `odom → base_link` from odometry/EKF (timestamped), `map → odom` from SLAM/AMCL.
- Verify with `ros2 run tf2_tools view_frames` and `ros2 run tf2_ros tf2_echo odom base_link`; quaternion/axis errors show up as rotated/offset costmaps or robot in wrong place.

---

## 4. Host-side Rust robotics tooling

- **Simulation:** Use `rapier2d/3d` for physics, or custom kinematic sims (like `embedded/sim`) for control development; render with `bevy`/`egui`/Rerun; verify controllers against noise, delay, saturation, sensor dropout; log scenarios and regressions in CI (`cargo test` plus deterministic seeded sims).
- **Visualization/logging:** `rerun` SDK logs transforms, poses, point clouds, trajectories, PID internal signals, timing traces; you can run viewer locally/remote. `mcap` crate reads/writes ROS 2 MCAP bags for offline replay/analysis (careful with rosbag2 schema; often Python rosbags is convenient for complex introspection).
- **Perception:** `image`/`kornia-rs`/`opencv` bindings/`candle`/`ort`/`tract`; camera capture (`v4l` directly on Linux or `nokhwa`); depth/point clouds (RealSense/OAK SDKs may be C++/Python-first; bridge via subprocess/FFI/ROS 2 drivers); GPU via CUDA/onnxruntime bindings. Keep heavy perception on host; publish compact detections/obstacles/pointcloud summaries to planner/controller.
- **Planning:** A*/D*/RRT*/hybrid A* in Rust with `nalgebra`/`parry` collision checking; for arms, use MoveIt 2 (C++/Python) or custom IK/RRT in Rust; integrate through ROS 2 or shared protocols; validate paths in sim and with conservative collision margins.
- **Calibration & system ID:** host Rust/Python scripts over serial/CAN to collect sensor/motor data, fit encoder calibration/PID models/IMU biases, produce config tables/CSV/JSON embedded in firmware; repeatable automated test benches.
- **Fleet/backend:** Tokio + Axum web API (see [`../projects/web-api`](../projects/web-api/README.md)) for telemetry dashboards/task dispatch; MQTT/Zenoh/WebSocket; store logs/time series; OTA orchestration; auth/TLS/device identity; fleet safety (stop commands, geofences, firmware version gating).

---

## 5. Testing, CI, and reproducibility for robotics in Rust

### 5.1 Test layers
1. **Pure logic host tests (`cargo test`):** control, kinematics, filters, protocol parsing, state machines — fast, deterministic, runs in CI (like `embedded/sim`).
2. **Mocked HAL tests:** generic drivers against mock I2C/SPI; assert exact register sequences and error handling.
3. **Simulation tests:** seeded kinematic/dynamic sims for closed-loop behavior (reach target, track path, stop on timeout/obstacle); thresholds/metrics (overshoot, cross-track error, settling) with margins to avoid flaky CI; golden logs/replay tests.
4. **Target cross-compile:** `cargo check --target thumbv7em-none-eabihf` etc.; clippy with target features; binary size check (`cargo size --release -- -A`/`cargo bloat`); stack analysis (`cargo-call-stack` nightly) and `flip-link`; `cargo deny`/`cargo audit`; `#![deny(unsafe_code)]` in app crates unless audited.
5. **On-target/HIL:** flash via probe-rs, run integration tests (GPIO loopback, UART/CAN loopback, PWM measure via timer/ADC, watchdog reset), run motor bench with encoder checking step responses; record results and compare thresholds.
6. **Robot field tests:** scripted scenarios with logs, e-stop test, obstacle stop test, recovery after comms loss/power cycle, battery runtime/thermal; safety checklist sign-off.

### 5.2 Reproducible builds & supply chain
- Pin toolchain (`rust-toolchain.toml` with channel/targets/components) and `Cargo.lock`; document board/HAL crate versions and features; avoid feature unification surprises (build firmware as workspace with explicit features; check `cargo tree -e features`).
- Vendor/lock dependencies for offline/regulated builds (`cargo vendor`, private registry/mirror); `cargo deny` for licenses/advisories/bans; SBOM (`cargo cyclonedx`/`cargo sbom`), signed releases, provenance.
- CI matrix: host tests, target checks for each board, size budget, fmt/clippy, docs; nightly hardware bench (self-hosted runner) for HIL if possible; artifact firmware binaries + map files + release notes.
- OTA/recovery: signed firmware, version/build metadata readable over protocol, A/B slots + rollback, bootloader recovery mode, prevent downgrade to vulnerable versions if needed; test power loss during update.

### 5.3 Safety & security in Rust robotics
- Rust prevents memory-safety/thread-safety bugs in safe code, but you still must engineer: timing/WCET, stack/heap, DMA/cache, unsafe FFI, math/unit/sign/frame errors, NaN, sensor outliers, comms loss, mechanical/electrical hazards, power loss, thermal, environmental (dust/water/vibration/EMI), maintenance/operator errors.
- Layered safety: mechanical/electrical E-stop & limits → hardware comparators/watchdogs/fuses → MCU safe-state supervisor → control limits → host/planner constraints → monitoring/telemetry. Each layer independent; test each failure mode.
- Standards awareness: IEC 61508/ISO 13849/ISO 10218/TS 15066 (industrial/cobot), ISO 26262 (automotive), DO-178C (avionics), IEC 62304 (medical); qualified Rust toolchains (Ferrocene etc.) cover parts of the tool-qualification problem for specific targets/standards — check qualification scope, process/toolchain evidence, and coding standard requirements for your project; plan for traceability, code review, static analysis, coverage, and independent verification.
- Security: threat model network/radio/USB/OTA; disable debug interfaces/password-protect production SWD/JTAG (readout protection), secure boot, signed OTA, TLS/mTLS or PSK for telemetry, ROS 2 SROS2/isolated network, rate-limit/validate all commands, avoid parsing panics/DoS on hostile input, don't trust host commands for safety limits.

---

## 6. Example: end-to-end data flow for a ROS 2 rover

1. **Firmware @1 kHz:** read encoder counts (hardware timer/DMA) → compute wheel velocities (observer/filter) → wheel velocity PID (anti-windup, current/slew limit) → PWM duty; read IMU SPI burst @1 kHz → calibration/filter → attitude; integrate odometry; safety checks (current/temp/estop/cmd timeout); telemetry frames at 100 Hz.
2. **Firmware comms:** parse host `Setpoint(v, ω, seq)` frames @20–50 Hz; clamp `v, ω`, scale to wheel targets, apply acceleration/steering limits; if no valid command/heartbeat for `lease_ms` → ramp targets to zero; heartbeat + faults to host.
3. **Host Rust bridge:** parse telemetry → publish `/odom` (`nav_msgs/Odometry`, child `base_link`, frame `odom`) and `/imu` (`sensor_msgs/Imu` with orientation covariance/calibration), broadcast TF `odom→base_link`; subscribe `/cmd_vel` → frame → firmware; diagnostics (loop jitter, overruns, frame errors, battery, temperature, comms loss).
4. **ROS 2 Nav2/SLAM:** `slam_toolbox` builds map using `/scan` (lidar driver on host) + TF; Nav2 localizes (AMCL) and plans; controller produces `/cmd_vel`; behavior tree handles recovery; RViz shows map/robot/laser; rosbag2 records `/scan`, `/odom`, `/imu`, `/cmd_vel`; replay for debugging/regression.
5. **Testing:** sim mode replaces hardware link with simulated plant (`embedded/sim` or physics sim) to test host/ROS integration; HIL mode connects real MCU with wheels off ground; field test with scripted route + obstacles; measure localization drift, stop distance, latency/jitter, battery runtime; log faults and tune.

**Latency budget worked example (1 m/s rover):**
- Lidar scan 10 Hz (~100 ms per scan; some latency) + driver/ROS transit (~10–30 ms) + obstacle processing (~10–50 ms) + Nav2 controller period (~50–100 ms) + host→MCU transport (~5–20 ms) + MCU loop (1 ms) + braking deceleration time/distance (say 2 m/s² → 0.5 s, 0.25 m) ⇒ total reaction ~0.4–0.8 s → keep speed low in cluttered spaces, use faster local sensors (ToF/bumpers/emergency stop) for safety, inflate costmap/limit max speed; never rely solely on perception→Nav2 latency for personnel safety.

---

## 7. Resources & next steps

- Build the host simulation first ([`sim/`](sim/README.md)); then pick a starter board and complete projects 1–4 in [`06_projects_and_exercises.md`](06_projects_and_exercises.md).
- Read the actual crate docs/source for the HAL, Embassy, RTIC, `embedded-hal`, `rclrs`, Zenoh, `nalgebra`, and drivers you use; pin versions and write small examples.
- Practice ROS 2 basics on Linux (turtlesim/sim) alongside Rust, so you can integrate with Nav2/SLAM/RViz and reason about QoS/TF/executors.
- Review [`07_interview_review_resources.md`](07_interview_review_resources.md) and practice explaining architecture/safety/timing trade-offs aloud; ship a demo, README, architecture diagram, and measured logs — that's the portfolio evidence interviews look for.
