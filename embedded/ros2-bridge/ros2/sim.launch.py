"""Launch Gazebo Classic with the rover URDF and robot_state_publisher.

Usage (after installing ROS 2 + gazebo_ros_pkgs):
  export ROS_DISTRO=humble   # or jazzy/iron with Gazebo packages
  ros2 launch embedded/ros2-bridge/ros2/sim.launch.py
  # In another terminal, bridge the web/WebSocket side:
  ros2 run rosbridge_server rosbridge_websocket
  ros2 run ros2-bridge rosbridge_node   # or cargo run --features rosbridge --example rosbridge_node
"""
from launch import LaunchDescription
from launch.actions import ExecuteProcess
from launch.substitutions import Command, LaunchConfiguration, PathJoinSubstitution
from launch_ros.actions import Node
from launch_ros.substitutions import FindPackageShare
import os


def generate_launch_description():
    urdf = os.path.abspath(os.path.join(os.path.dirname(__file__), "rover.urdf"))
    world = LaunchConfiguration("world", default="empty.world")

    return LaunchDescription([
        ExecuteProcess(
            cmd=["gazebo", "--verbose", world, "-s", "libgazebo_ros_factory.so"],
            output="screen",
        ),
        Node(
            package="robot_state_publisher",
            executable="robot_state_publisher",
            parameters=[{"robot_description": Command(["cat ", urdf])}],
            output="screen",
        ),
        Node(
            package="gazebo_ros",
            executable="spawn_entity.py",
            arguments=["-topic", "robot_description", "-entity", "rover", "-x", "0", "-y", "0", "-z", "0.1"],
            output="screen",
        ),
    ])
