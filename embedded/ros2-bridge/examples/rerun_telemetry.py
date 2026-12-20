#!/usr/bin/env python3
"""Stream rover odometry/IMU telemetry into Rerun for visual debugging.

Optional dependency: `pip install rerun-sdk` (tested with rerun-sdk >= 0.18).
This demo generates a figure-8 trajectory and logs 3D transforms, a trajectory
point cloud, wheel RPM and IMU acceleration. Replace `simulate()` with decoded
frames from the UDP/CAN/ROS 2 bridge to visualize live hardware.

Run:
    pip install rerun-sdk
    python3 embedded/ros2-bridge/examples/rerun_telemetry.py
    # or save to a file: ... --save rover.rrd
"""
import argparse
import math
import time


def simulate(t: float):
    """Synthetic figure-8 differential-drive telemetry (replace with live data)."""
    x = 1.5 * math.sin(t * 0.6)
    y = 0.9 * math.sin(t * 1.2)
    yaw = math.atan2(0.9 * 1.2 * math.cos(t * 1.2), 1.5 * 0.6 * math.cos(t * 0.6))
    v_left = 0.15 + 0.08 * math.cos(t)
    v_right = 0.15 - 0.08 * math.cos(t)
    accel_x = 0.4 * math.sin(t * 2.0)
    return x, y, yaw, v_left, v_right, accel_x


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--save", help="write a .rrd recording instead of spawning viewer")
    parser.add_argument("--steps", type=int, default=600)
    parser.add_argument("--dt", type=float, default=0.02)
    args = parser.parse_args()

    try:
        import rerun as rr
    except ImportError:
        raise SystemExit("Install Rerun first: pip install rerun-sdk")

    if args.save:
        rr.init("rover_telemetry_demo", save=args.save)
    else:
        rr.init("rover_telemetry_demo", spawn=True)

    rr.log("world", rr.ViewCoordinates.RIGHT_HAND_Z_UP, static=True)
    trail = []
    for step in range(args.steps):
        t = step * args.dt
        x, y, yaw, v_left, v_right, accel_x = simulate(t)
        trail.append([x, y, 0.08])
        rr.set_time_seconds("sim_time", t)
        rr.log(
            "world/robot",
            rr.Transform3D(
                translation=[x, y, 0.08],
                rotation=rr.RotationAxisAngle(axis=[0.0, 0.0, 1.0], angle=yaw),
            ),
        )
        rr.log("world/robot/chassis", rr.Boxes3D(half_sizes=[[0.15, 0.10, 0.05]]))
        rr.log("world/trajectory", rr.Points3D([trail], radii=0.015))
        rr.log("telemetry/wheels/left_rpm", rr.Scalars([v_left * 60.0 / (2 * math.pi * 0.06)]))
        rr.log("telemetry/wheels/right_rpm", rr.Scalars([v_right * 60.0 / (2 * math.pi * 0.06)]))
        rr.log("telemetry/imu/accel_x", rr.Scalars([accel_x]))
        time.sleep(0.001)
    print(f"logged {args.steps} samples" + (f" to {args.save}" if args.save else ""))


if __name__ == "__main__":
    main()
