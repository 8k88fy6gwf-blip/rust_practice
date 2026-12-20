# ROS 2 / micro-ROS / Zenoh Bridge Tutorial Project

A runnable Rust host-bridge project that demonstrates the **real-robot architecture** from [`../05_robotics_in_rust.md`](../05_robotics_in_rust.md) without requiring ROS 2 installed or physical hardware:

```text
ROS-style /cmd_vel (linear_m_s, angular_rad_s)
        │  HostBridge::cmd_vel()  ── clamp, scale, COBS+CRC frame
        ▼
  byte stream (serial / CAN / UDP / Zenoh)  ◀── replace in-memory Vec in real deployment
        ▼
FakeFirmware [real `robot_firmware` protocol + safety app]  →  embedded_sim DiffDriveRobot
        │  App: arm/disarm, lease timeout, slew limit, e-stop, zero on fault
        └─ Odometry + Heartbeat + Fault frames ──► HostBridge::ingest()
                                                       │
                                                       ▼
                              /odom, /imu-like telemetry, diagnostics, link watchdog
```

## Commands

```bash
cd embedded/ros2-bridge
cargo test             # unit + fake-hardware + UDP/TCP transport integration tests
cargo run              # in-memory demo: arm, drive 2 s, lease timeout, safe stop
cargo run -- --udp     # same demo over real localhost UDP sockets
cargo run --example tcp_demo                         # length-prefixed TCP loopback demo
cargo test --features serial                         # optional serial transport compile/test
cargo check --features rosbridge --example rosbridge_node   # optional native ROS 2 example
cargo check --features can                           # optional Linux SocketCAN ISO-TP transport
```

### Real transports

| Transport | Module | Notes |
|---|---|---|
| In-memory | `FakeFirmware::step(&bytes, ...)` | Fast deterministic protocol/app integration tests |
| UDP | `transport::UdpLink` | Datagram-per-batch transport; integration test + `--udp` demo; works over Wi-Fi; add sequence/lease/watchdog |
| TCP | `transport::TcpLink` | Length-prefixed (`u16` BE + payload) reliable stream; loopback integration test + `tcp_demo` example; detects EOF/disconnect |
| Serial (optional) | `transport::SerialLink` (`--features serial`) | Length-prefixed framing over UART/USB-CDC/RS-485 adapter via `serialport` (`default-features=false`); e.g. `SerialLink::open("/dev/ttyUSB0", 115_200)` |
| ROS 2 (optional) | `examples/rosbridge_node.rs` (`--features rosbridge`) | Direct rosbridge WebSocket JSON client (`tokio-tungstenite`): subscribes `geometry_msgs/Twist` `/cmd_vel`, publishes `nav_msgs/Odometry` `/odom`, resends 20 Hz setpoints with lease, host watchdog zero-stop, UDP firmware link |
| CAN / ISO-TP (optional) | `isotp` (`--features can`) | Classic CAN ISO-TP SF/FF/CF fragmentation/reassembly (≤4095 bytes, sequence wrap, padding) plus Linux `SocketCAN` `isotp::can::CanLink::open("can0", id)`, `send_payload`, `recv_payload(timeout)` |

`rosbridge_node` run (requires a ROS 2 `rosbridge_server` on WebSocket port 9090 and firmware/UDP peer):

```bash
cargo run --example rosbridge_node --features rosbridge -- \
    --rosbridge ws://localhost:9090 --firmware 127.0.0.1:9001
```

It defines typed `Twist`/`Odometry` messages with `RosMessageType` descriptors manually (no ROS build/colcon required). For production add TF (`odom → base_link`), diagnostics/battery topics, and your preferred transport; keep hard real-time motor/safety loops on the MCU and the firmware lease/watchdog authoritative. HTTP/TCP to rosbridge is soft real-time — do not route raw motor PWM through it.

### CAN / ISO-TP transport (`src/isotp.rs`)

`isotp::encode_isotp` / `decode_isotp` implement Classic CAN (8-byte) ISO-TP framing (Single Frame ≤7 bytes, First Frame + Consecutive Frames up to 4095 bytes, sequence 1..15→0..15, `0xCC` padding) with tests for single/multi-frame, sequence wrap and error cases. With `--features can`, `isotp::can::CanLink` wraps a Linux SocketCAN socket (`can0`):

```bash
# bring up a virtual or physical interface first, e.g.:
#   sudo ip link add dev vcan0 type vcan && sudo ip link set up vcan0
cargo check --features can
```

```rust
use ros2_bridge::isotp;
let frames = isotp::encode_isotp(&payload)?;          // Vec<[u8; 8]>
let payload = isotp::decode_isotp(&frames)?;
#[cfg(feature = "can")]
let mut link = isotp::can::CanLink::open("can0", 0x123)?;
link.send_payload(&payload)?;
let received = link.recv_payload(std::time::Duration::from_millis(100))?;
```

### Gazebo / Webots / Rerun demo assets

- `ros2/rover.urdf` — differential-drive rover with Gazebo ROS diff-drive plugin (`/cmd_vel`, `/odom`) and 2-D lidar.
- `ros2/sim.launch.py` — launches Gazebo Classic + `robot_state_publisher` + `spawn_entity`.
- `ros2/README.md` — Gazebo/Webots run steps, rosbridge connection, and Rerun visualization guide.
- `examples/rerun_telemetry.py` — optional `rerun-sdk` script logging 3D pose, trajectory, wheel RPM and IMU acceleration (swap `simulate()` for live decoded frames).

### UDP transport (`src/transport.rs`)

`UdpLink` wraps a `std::net::UdpSocket` and sends/receives raw frame datagrams, so the exact same `HostBridge`/`FakeFirmware` code runs over a real network path (and the same byte-buffer pattern swaps cleanly to `serialport`/`tokio-serial`, `socketcan`, or Zenoh):

```rust
let host_sock = UdpSocket::bind("127.0.0.1:0")?;
let fw_sock = UdpSocket::bind("127.0.0.1:0")?;
let host_link = UdpLink::from_socket(host_sock, fw_sock.local_addr()?);
let fw_link = UdpLink::from_socket(fw_sock, host_sock.local_addr()?);
host_link.send(&arm_frame)?;                 // bytes from HostBridge
let cmd = fw_link.recv_timeout(Duration::from_millis(200))?;
fw.step(cmd.as_deref().unwrap_or(&[]), now_ms, &mut telemetry);
fw_link.send(&telemetry)?;                   // telemetry frames back to host
host.ingest(&host_link.recv_timeout(Duration::from_millis(200))?.unwrap_or_default(), now_ms);
```

Integration test `udp_transport_roundtrip_between_host_and_fake_firmware` drives the simulated robot over loopback UDP and verifies arming, odometry, zero decode errors, and link liveness. For a real robot, keep UDP/network moves out of the hard real-time loop and retain the firmware lease timeout + hardware e-stop.

## What the tests prove (fake hardware, real protocol/app/sim)

- **Arm → drive → telemetry roundtrip:** frames are encoded/decoded over COBS+CRC, firmware arms, setpoints are clamped/slew-limited, sim robot moves, host reconstructs odometry in SI units and sees liveness/heartbeat.
- **Command lease timeout:** stop sending setpoints → firmware latches `CommandTimeout`, zeros motor command, emits `Fault{code=1}`, robot decelerates; host link stays alive because MCU heartbeat continues.
- **Extreme/NaN `/cmd_vel`:** host clamps to configured limits and encodes zero for non-finite inputs; firmware/robot velocities stay bounded.
- **Corrupted/garbage frames:** parser rejects bad frames with errors (no panic), ignores garbage/resyncs, recovers on the next valid frame; host counts errors and updates link liveness.
- **Host watchdog:** no telemetry within `link_timeout_ms` → `HostWatchdogAction::StopAndAlert` (publish zero `/cmd_vel`, alert/reset).
- **E-stop safety:** `set_estop(true)` latches `Fault`, ignores commands; releasing the button does not re-arm — explicit `clear_fault` + `arm` required.

## Protocol summary (`robot_firmware::protocol`)

| Message | Direction | Fields (scaled ints) |
|---|---|---|
| `Setpoint` | host → MCU | `seq: u16, linear_mm_s: i16, angular_mrad_s: i16, lease_ms: u16` |
| `Arm` / `Disarm` | host → MCU | `seq: u16` |
| `Odometry` | MCU → host | `seq, x_mm: i32, y_mm: i32, theta_mrad: i16, v_mm_s: i16, omega_mrad_s: i16` |
| `Heartbeat` | MCU → host | `seq: u16, uptime_ms: u32` |
| `Fault` | MCU → host | `code: u8` (1 timeout, 2 e-stop, 3 overcurrent) |

Wire format: `COBS(type | payload | crc16_lo | crc16_hi) 0x00`, little-endian, CRC-16/CCITT-FALSE, fixed buffers (`MAX_FRAME_BYTES = 32`), streaming `FrameParser` with overflow/resync handling.

## Mapping to ROS 2 topics / TF / QoS

| ROS 2 interface | Direction | Bridge mapping | Recommended QoS |
|---|---|---|---|
| `/cmd_vel` (`geometry_msgs/Twist`) | subscribe | `linear.x` → `linear_m_s`, `angular.z` → `angular_rad_s` → `HostBridge::cmd_vel()`; publish watchdog zero if link stale | Reliable or best-effort depth 1–10 + velocity smoother + firmware lease |
| `/odom` (`nav_msgs/Odometry`) | publish | `HostBridge::telemetry().odometry` → pose `(x, y, theta)` + twist `(v, omega)`; frame `odom`, child `base_link` | Best-effort/reliable depth 10–50; timestamps at receive |
| `/diagnostics` / `/battery` / `/fault` | publish | `TelemetryState` fault code, errors, link liveness, heartbeat age | Reliable or best-effort low rate |
| TF `odom → base_link` | broadcast | From odometry pose, timestamped with receive time; static `base_link → laser/imu_link` from URDF/calibration | TF2 healthy rate; never duplicate parents |
| `/imu` (`sensor_msgs/Imu`) | publish | Extend protocol with IMU message if MCU reads IMU; keep calibration/frame conventions consistent | Best-effort depth 10–50 |

**Control-loop rule:** ROS 2 `/cmd_vel` is soft real-time (typically 20–50 Hz). The hard real-time wheel loop stays on the MCU at 500 Hz–1 kHz; firmware lease timeout (e.g., 150–300 ms) stops the robot if the host hangs, network stalls, or ROS crashes. Never put raw PWM/current on ROS topics.

### ROS 2 node skeleton (rosbridge WebSocket)

The example uses a small direct rosbridge JSON client (`tokio-tungstenite`) with no ROS build chain or C++ linkage; `roslibrust` remains a good typed alternative for larger ROS graphs. Exact crate APIs/versions change — check `roslibrust` docs if you prefer it, but the structure is:

```rust,ignore
// Cargo.toml: roslibrust = "0.11" (version may differ); serde_json; tokio
use roslibrust::ClientHandle;
use roslibrust::codegen::integral_types::{Odometry, Twist};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ros = ClientHandle::new("ws://localhost:9090").await?;
    let mut cmd_vel = ros.subscribe::<Twist>("/cmd_vel").await?;
    let odom_pub = ros.advertise::<Odometry>("/odom").await?;
    // Spawn serial/Zenoh transport task bridging frames <-> HostBridge.
    // On each Twist: host.cmd_vel(msg.linear.x, msg.angular.z, &mut frame) -> transport.send(frame)
    // On telemetry bytes: host.ingest(bytes, now_ms); publish odom/TF/diagnostics.
    // Watchdog timer (e.g., 50 ms): if host.host_watchdog(now) == StopAndAlert { publish zero cmd_vel; alert; }
    loop { tokio::select! { /* cmd_vel, telemetry, watchdog tick */ } }
}
```

### Native ROS 2 with `rclrs` (`ros2_rust`)

With ROS 2 + `ros2_rust` installed and built via `colcon`, create a package with `rclrs` and:
- a node `rover_bridge` declaring parameters `serial_port`/`zenoh_key`, `max_linear_m_s`, `max_angular_rad_s`, `lease_ms`, `odom_frame`, `base_frame`;
- subscription `geometry_msgs/msg/Twist` on `/cmd_vel` (QoS depth 10) → `HostBridge::cmd_vel`;
- publishers `nav_msgs/msg/Odometry` `/odom`, `sensor_msgs/msg/Imu` `/imu`, `diagnostic_msgs/msg/DiagnosticArray`; TF broadcaster for `odom → base_link`;
- a 50 ms timer for telemetry ingest/watchdog checks and clean shutdown (send zero setpoint + disarm on shutdown).

### Zenoh alternative

For low-overhead pub/sub / remote fleets, replace the byte transport with `zenoh` on the host and `zenoh-pico`/embedded Zenoh or a TCP/UDP bridge on the MCU:
- host subscriber `robot/command` receives JSON/postcard `Twist` → same `HostBridge` logic;
- host publisher `robot/telemetry` sends `Odometry`/`Status` (or raw protocol frames) → bridge to ROS 2 via `zenoh-plugin-ros2dds` if Nav2/RViz needed;
- Zenoh routers/peers handle discovery/reconnect; still keep firmware lease timeout, command clamping, and hardware e-stop.

### micro-ROS comparison

micro-ROS runs a ROS 2 node/executor directly on the MCU over serial/UDP; good for low-rate topics (`/odom`, `/range`) and configuration. This project's custom framed protocol + host bridge is typically simpler, deterministic, and lower-overhead for the **motor/safety loop**; micro-ROS can be added alongside for auxiliary topics if desired.

## Connecting real hardware

1. Replace `FakeFirmware` with a transport task (e.g., `serialport`/`tokio-serial`, UDP socket, Zenoh session, CAN via `socketcan`) that:
   - writes host→MCU frames from `HostBridge` to the port;
   - reads MCU→host bytes into `HostBridge::ingest`.
2. On the MCU, use [`../firmware-template/README.md`](../firmware-template/README.md) (`robot_firmware::protocol` + `app` + HAL PWM/encoders/IMU) as the starting point; wire `FrameParser` on UART/CAN/USB and feed `RoverApp`.
3. Keep hardware e-stop and motor power safe-state independent of the host; test command loss, host kill, cable disconnect, corrupted frames, and low battery.
4. Use `~/cmd_vel`/Nav2 only after open-loop/firmware safety tests pass with wheels off the ground.

See [`../06_projects_and_exercises.md`](../06_projects_and_exercises.md) (P8) for the full ROS 2 rover milestones and acceptance criteria.
