# Gazebo / Webots / Rerun simulation demo assets

These assets are optional demo scaffolding for running the rover model in a simulator and visualizing telemetry. They require an external ROS 2 + Gazebo installation and are not exercised by CI.

## Gazebo Classic (ROS 2 `gazebo_ros_pkgs`)

1. Source a ROS 2 distribution that includes `gazebo_ros_pkgs` (Humble/Iron with Gazebo Classic; for Jazzy use `ros_gz_sim` instead and swap the spawn command).
2. Launch the World + rover + `robot_state_publisher`:
   ```bash
   ros2 launch embedded/ros2-bridge/ros2/sim.launch.py
   ```
3. Drive it from another terminal:
   ```bash
   ros2 topic pub --rate 20 /cmd_vel geometry_msgs/msg/Twist "{linear: {x: 0.2}, angular: {z: 0.4}}"
   ros2 topic echo /odom --once
   ros2 topic hz /scan
   ```
4. Start the WebSocket bridge side of this repo:
   ```bash
   ros2 run rosbridge_server rosbridge_websocket
   # terminal 2:
   cargo run --manifest-path embedded/ros2-bridge/Cargo.toml --features rosbridge --example rosbridge_node
   ```
   Map your firmware's `/cmd_vel`, `/odom`, `/imu`, `/scan` topics to the bridge's protocol as described in `../README.md`.

## Webots alternative

Import `rover.urdf` with Webots' **File → Import URDF Model…** (Webots ≥ 2023b supports ROS 2 via its `ros` controller). Attach a `DifferentialWheels`/`Robot` controller or use the Webots ROS 2 driver to publish `/cmd_vel`, `/odom`, `/imu`, and `/scan`; the rosbridge/Rerun steps below are unchanged.

## Rerun visualization

`../examples/rerun_telemetry.py` logs 3D transforms, a trajectory trail, wheel RPM, and IMU acceleration to Rerun:

```bash
pip install rerun-sdk
python3 embedded/ros2-bridge/examples/rerun_telemetry.py            # spawn viewer
python3 embedded/ros2-bridge/examples/rerun_telemetry.py --save rover.rrd
```

The script currently synthesizes a figure-8 trajectory; replace `simulate()` with decoded telemetry from your UDP/CAN/ROS 2 bridge for live hardware debugging.
