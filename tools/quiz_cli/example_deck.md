# Example Study-Group Deck

Copy this file, add your own questions (Q&A blocks, table cards, or both), and share it with your group:

```bash
cargo run -- --deck example_deck.md --pair --export our_session.md
```

## Team Q&A cards

<details><summary>Explain the difference between a HAL and a PAC in embedded Rust.</summary>
A PAC exposes raw SVD-generated peripheral registers (low-level register access). A HAL wraps the PAC in safe typed APIs (clocks, pins, buses, timers, DMA). Drivers are generic over embedded-hal traits so they work on any HAL.
</details>

<details><summary>What should happen when a robot loses its host command stream?</summary>
Firmware enforces a command lease timeout: it latches a fault, commands zero/brake, and requires explicit clear + re-arm. Hardware e-stop and motor enable pull-downs remain an independent safety layer.
</details>

## Quick flashcards

| Front | Back |
|---|---|
| Differential drive forward kinematics | `v = (v_r + v_l) / 2`, `omega = (v_r - v_l) / L`; inverse: `v_r = v + omega*L/2`, `v_l = v - omega*L/2`. |
| Why does a gyro-only heading drift? | Gyro bias/noise integrates over time; fuse with accelerometer (tilt), magnetometer/GPS/odometry/vision (yaw), and calibrate bias at rest. |
| PID derivative kick fix | Differentiate the measurement (`-dy/dt`) instead of error, and low-pass filter the derivative. |
| COBS framing purpose | Encodes away zero bytes so `0x00` can delimit frames on byte streams, enabling resynchronization; pair with a CRC. |
