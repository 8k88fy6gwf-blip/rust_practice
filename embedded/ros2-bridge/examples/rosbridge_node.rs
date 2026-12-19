//! Optional native ROS 2 example via `roslibrust`'s rosbridge (WebSocket) backend.
//!
//! Requires a running `rosbridge_server` (e.g., `ros2 launch rosbridge_server rosbridge_websocket_launch.xml`)
//! and a firmware transport peer speaking the `robot_firmware` protocol over UDP.
//!
//! Build/run:
//! ```bash
//! cargo run --example rosbridge_node --features rosbridge -- \
//!     --rosbridge ws://localhost:9090 --firmware 127.0.0.1:9001
//! ```
//!
//! What it demonstrates:
//! - subscribe `/cmd_vel` (`geometry_msgs/Twist`) -> clamped `Setpoint` frames with sequence/lease
//! - resend the latest command at 20 Hz so the firmware lease stays alive; watchdog zero-stop
//! - parse firmware telemetry -> publish `/odom` (`nav_msgs/Odometry`)
//! - host link watchdog: if telemetry is stale, publish zero `/cmd_vel` and alert.
//!
//! For production, add TF (`odom -> base_link`), diagnostics, and your real transport
//! (UDP/TCP/serial/CAN); keep hard real-time motor/safety loops on the MCU.

#[cfg(feature = "rosbridge")]
mod app {
    use ros2_bridge::bridge::{BridgeConfig, HostBridge, HostWatchdogAction};
    use roslibrust::rosbridge::ClientHandle;
    use roslibrust::{MessageDescriptor, RosMessageType};
    use serde::{Deserialize, Serialize};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::net::UdpSocket;

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Vector3 {
        pub x: f64,
        pub y: f64,
        pub z: f64,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Twist {
        pub linear: Vector3,
        pub angular: Vector3,
    }

    impl RosMessageType for Twist {
        const DESCRIPTION: MessageDescriptor = MessageDescriptor::new::<Self>(
            "geometry_msgs/Twist",
            "*",
            "",
            "geometry_msgs/msg/Twist",
            &[0; 32],
        );
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Time {
        pub sec: i32,
        pub nanosec: u32,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Header {
        pub stamp: Time,
        pub frame_id: String,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Point {
        pub x: f64,
        pub y: f64,
        pub z: f64,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Quaternion {
        pub x: f64,
        pub y: f64,
        pub z: f64,
        pub w: f64,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Pose {
        pub position: Point,
        pub orientation: Quaternion,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct PoseWithCovariance {
        pub pose: Pose,
        pub covariance: Vec<f64>,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct TwistWithCovariance {
        pub twist: Twist,
        pub covariance: Vec<f64>,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Odometry {
        pub header: Header,
        pub child_frame_id: String,
        pub pose: PoseWithCovariance,
        pub twist: TwistWithCovariance,
    }

    impl RosMessageType for Odometry {
        const DESCRIPTION: MessageDescriptor = MessageDescriptor::new::<Self>(
            "nav_msgs/Odometry",
            "*",
            "",
            "nav_msgs/msg/Odometry",
            &[0; 32],
        );
    }

    fn now_parts() -> (i32, u32, u32) {
        let d = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        (
            d.as_secs() as i32,
            d.subsec_nanos(),
            (d.as_secs() % 86_400) as u32,
        )
    }

    fn build_odometry(host: &HostBridge) -> Odometry {
        let (sec, nanosec, _) = now_parts();
        let mut msg = Odometry {
            header: Header {
                stamp: Time { sec, nanosec },
                frame_id: "odom".to_string(),
            },
            child_frame_id: "base_link".to_string(),
            ..Odometry::default()
        };
        if let Some(o) = host.telemetry().odometry {
            let half = o.theta_rad * 0.5;
            msg.pose.pose.position = Point {
                x: f64::from(o.x_m),
                y: f64::from(o.y_m),
                z: 0.0,
            };
            msg.pose.pose.orientation = Quaternion {
                x: 0.0,
                y: 0.0,
                z: f64::from(half.sin()),
                w: f64::from(half.cos()),
            };
            msg.twist.twist.linear.x = f64::from(o.v_m_s);
            msg.twist.twist.angular.z = f64::from(o.omega_rad_s);
            let mut pose_cov = vec![0.0f64; 36];
            for (i, v) in [0.02_f64, 0.02, 0.0, 0.0, 0.0, 0.05]
                .into_iter()
                .enumerate()
            {
                pose_cov[i * 7] = v;
            }
            msg.pose.covariance = pose_cov;
            let mut twist_cov = vec![0.0f64; 36];
            for (i, v) in [0.05_f64, 0.0, 0.0, 0.0, 0.0, 0.1].into_iter().enumerate() {
                twist_cov[i * 7] = v;
            }
            msg.twist.covariance = twist_cov;
        }
        msg
    }

    pub async fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        let mut url = "ws://localhost:9090".to_string();
        let mut firmware_peer = "127.0.0.1:9001".to_string();
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--rosbridge" if i + 1 < args.len() => {
                    url = args[i + 1].clone();
                    i += 1;
                }
                "--firmware" if i + 1 < args.len() => {
                    firmware_peer = args[i + 1].clone();
                    i += 1;
                }
                _ => {}
            }
            i += 1;
        }

        let client = ClientHandle::new(url.as_str()).await?;
        let cmd_sub = client.subscribe::<Twist>("/cmd_vel").await?;
        let odom_pub = client.advertise::<Odometry>("/odom").await?;

        let sock = UdpSocket::bind("0.0.0.0:0").await?;
        sock.connect(&firmware_peer).await?;
        let mut host = HostBridge::new(BridgeConfig::default());
        let mut frame = [0u8; 48];
        let mut telemetry = [0u8; 2048];
        let mut last_cmd = (0.0f32, 0.0f32);
        let mut tick = tokio::time::interval(Duration::from_millis(50));
        let mut odom_tick = tokio::time::interval(Duration::from_millis(50));
        let start = std::time::Instant::now();

        loop {
            tokio::select! {
                msg = cmd_sub.next() => {
                    last_cmd = (msg.linear.x as f32, msg.angular.z as f32);
                }
                _ = tick.tick() => {
                    let now_ms = start.elapsed().as_millis() as u32;
                    let watchdog_stale = host.host_watchdog(now_ms) == HostWatchdogAction::StopAndAlert;
                    let (v, w) = if watchdog_stale { (0.0, 0.0) } else { last_cmd };
                    if let Ok(n) = host.cmd_vel(v, w, &mut frame) {
                        let _ = sock.send(&frame[..n]).await;
                    }
                }
                recv = sock.recv(&mut telemetry) => {
                    if let Ok(n) = recv {
                        let now_ms = start.elapsed().as_millis() as u32;
                        host.ingest(&telemetry[..n], now_ms);
                    }
                }
                _ = odom_tick.tick() => {
                    let msg = build_odometry(&host);
                    let _ = odom_pub.publish(&msg).await;
                }
            }
        }
    }
}

#[cfg(feature = "rosbridge")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    app::run(&args).await
}

#[cfg(not(feature = "rosbridge"))]
fn main() {
    eprintln!("Compile with `--features rosbridge` to run this ROS 2 example.");
}
