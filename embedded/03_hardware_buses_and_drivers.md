# 03 — Hardware, Buses, and Drivers

Robotics is where software meets electrons, gears, and noisy sensors. This document is a practical map of the hardware and bus-level knowledge an embedded robotics engineer needs: electrical basics, timers/PWM/ADC, actuators, sensors, communication buses, and how to turn datasheets into safe Rust drivers.

> ⚠️ **Safety first:** motors, lithium batteries, and high-current wiring can injure people and start fires. Use fuses/current-limited supplies, correct wire gauges, secure mounts, and a physical emergency stop that removes motor power. Never leave a powered robot unattended while developing; test with wheels off the ground and current-limited power first.

---

## 1. Electrical essentials for software engineers

- **Logic levels:** 3.3 V is the norm for modern MCUs; 5 V sensors/Arduino modules need level shifting or 5V-tolerant pins (check datasheet!). Never feed 5 V into a 3.3 V-only pin. Common ground is required between devices unless using digital isolators.
- **Power vs signal:** motors/servos draw amps with inductive spikes; give them a separate power rail/battery/BEC, keep motor current paths away from sensor wiring/ground (star ground), add bulk + decoupling capacitors (e.g., 100–1000 µF near motor driver/battery input, 100 nF near MCU/sensors). Brownouts/resets when motors start usually mean power wiring/decoupling/regulator headroom.
- **GPIO drive limits:** pins drive ~mA and cannot power motors/relays/LED strips directly; use transistors/MOSFETs/driver ICs. LEDs need current-limiting resistors (or constant-current drivers).
- **Pull-up/pull-down:** buttons/switches often use `InputPin` + external or internal pull-up; I2C requires pull-ups (often built into modules; total bus capacitance limits speed/length).
- **Open-drain vs push-pull:** open-drain (with pull-up) allows wired-AND/shared lines/level shifting; push-pull for fast, driven signals.
- **Inductive loads:** motors/solenoids/relays need flyback diodes (often inside driver ICs; add if using raw MOSFETs). Relays/contactors create coil spikes and contact bounce.
- **Protection:** fuse battery positive, reverse-polarity protection (MOSFET/ideal diode), TVS/ESD on external connectors (USB, sensor cables), optoisolation/level shifters for industrial 24 V I/O, proper grounding/shielding for long cables, common-mode noise filtering. Keep high-power and logic grounds separated and joined at one point.
- **Battery basics:** LiPo/Li-ion cells (3.0–4.2 V, nominal 3.7 V), series packs need BMS/balance charging, never over-discharge (cutoff ~3.0–3.3 V/cell), avoid short circuits/mechanical damage, charge with proper charger in fire-safe place. Measure voltage under load and compute remaining capacity with a fuel gauge/current integration; account for voltage sag on motor peaks.
- **Thermal:** motor drivers/MCUs/batteries heat up; check datasheet thermal resistance/current derating, add heatsinks/thermal vias, monitor temperature, limit current/time.

---

## 2. GPIO, timers, PWM, ADC

### 2.1 Digital I/O
- Inputs: floating (avoid unless driven), pull-up, pull-down; Schmitt trigger/hysteresis options; alternate function (UART/SPI/I2C/PWM/timer); analog mode for ADC.
- Interrupts on edges (EXTI); debounce buttons in hardware (RC + Schmitt) or software (timer + state machine, ~10–30 ms stable). Never block in an EXTI ISR; timestamp edges and let a task/monotonic timer evaluate.
- **Quadrature encoders:** many MCUs have hardware encoder-interface timers (STM32 TIM in encoder mode, ESP32 PCNT, RP2040 PIO). Software EXTI decoding works at low speed but can miss edges at high RPM/vibration; prefer hardware timer/PIO or dedicated counter. Handle direction, index pulse (Z), overflow/rollover, and invalid transitions (glitch filter).
- **Debouncing/glitch filtering:** hardware timer-based sampling or shift register; buttons/limit switches mechanical bounce; inductive sensors noisy; check for stable state over N samples.

### 2.2 Timers and PWM
- Timers provide counts with prescaler/auto-reload (period), compare channels (PWM/output compare), input capture (timestamp edges), encoder mode, one-pulse mode, dead-time insertion (advanced timers for H-bridges), trigger/DMA.
- **PWM frequency choice:**
  - DC motors: 15–30 kHz (above human hearing, low current ripple, but switching losses rise) or 20–25 kHz; low-end drivers maybe 5–20 kHz. Brushless ESCs often expect 50–400 Hz PWM or DShot.
  - Hobby servos: 50 Hz period (20 ms) with 1.0–2.0 ms pulse (often 0.5–2.5 ms for extended range); avoid jitter by hardware PWM/timer output, not software bit-banging; common period 333 Hz for digital servos (check spec).
  - Piezo/audio/LEDs: kHz–MHz; WS2812/NeoPixel: tight 800 kHz-like timing (RP2040 PIO, SPI/DMA tricks, or timer+DMA).
- **Resolution:** duty resolution = log2(timer_clock / PWM_freq); check e.g., 20 kHz from 72 MHz timer → 3600 counts (~11.8 bits) — enough for motor control? Usually yes with dithering/current loop; for quiet motors/high-res use higher clock or 16-bit timer.
- **H-bridge PWM modes:** sign-magnitude (PWM on one input, dir on other) vs locked anti-phase (PWM on one, complement on other) — check driver truth table; **brake vs coast** when duty=0; avoid shoot-through (dead-time if using complementary outputs); PWM updates should be synchronized to timer period (preload/shadow registers) to avoid glitches.
- **Timer/DMA tricks:** stepper step pulses via timer output compare + DMA or hardware PWM + step counting; DShot via DMA; precise ultrasonic triggering/capture.

### 2.3 ADC/DAC and analog sensing
- ADC resolution (10/12/16-bit), reference voltage, input range, input impedance/sample time, noise; use oversampling/averaging/filtering, calibration (offset/gain), and proper grounding.
- Read motor current via shunt resistor + amplifier (INA240/INA219/ACS712/DRV driver current sense) into ADC; sample synchronized with PWM (center/valley) to avoid switching noise; add RC anti-alias filter; consider integrated PGA/op-amps/comparators on STM32G4.
- Battery voltage divider with capacitor; thermistor/NTC divider or digital temp sensor; potentiometer for position (noisy/limited life; prefer encoders).
- DAC for analog setpoints, servo test, or waveform; comparator for overcurrent hardware trip (fastest protection path).
- **Hardware overcurrent trip:** configure timer break input (BKIN) from comparator to disable PWM in hardware independent of software — critical for motor drivers.

---

## 3. Actuators

### 3.1 Brushed DC motors + H-bridges
- Common drivers: **TB6612FNG** (1.2 A/ch, 2 channels, 3.3V logic, good starter), **DRV8833/DRV8871/DRV8874**, **L298N** (old, high drop, to-220, okay only for learning), **BTS7960** (high current, half-bridge pair), **VNH5019/Pololu**, **ODrive** (BLDC/FOC, servo mode). Check voltage/current/peak, logic thresholds, protection (overcurrent/thermal), and PWM behavior.
- Control interfaces: PWM + direction pins (2 pins per motor or 1 PWM + 1 dir), sometimes `IN1/IN2` with PWM on one or both, enable/sleep pin, current sense/FAULT outputs. Set PWM frequency per driver; implement coast/brake; ramp duty to avoid current spikes.
- Closed-loop cascade:
  - **Current/torque loop** (fastest, e.g., 10–20 kHz): current measurement → PI → voltage/duty (or FOC currents).
  - **Velocity loop** (e.g., 500 Hz–5 kHz): encoder velocity estimate → PID → current/torque command.
  - **Position loop** (e.g., 100–1 kHz): position error → P/PD/PID with velocity feedforward → velocity command.
  - Add **feedforward** (friction, gravity, inertia) and **slew/acceleration limits**; anti-windup in PID; derivative-on-measurement.
- Practical issues: motor polarity (swap wires or invert direction in code), encoder polarity (swap A/B), gear backlash (direction reversal deadband), static friction/stiction, cogging, stall detection (current high + no encoder movement), thermal limit, current spikes during direction change (brake/ramp).
- Encoder velocity estimation: at low speed, pulses are sparse — use time-between-pulses (M/T method) or a state observer/filtered derivative instead of raw delta/dt (which quantizes badly); filter with low-pass/PLL; watch integer tick overflow.

### 3.2 Brushless motors (BLDC/PMSM) and ESCs
- Hobby drones/rover ESCs accept PWM (50–400 Hz), OneShot/DShot, or CAN (ODrive/UAVCAN); ESC handles commutation, current limiting, braking. Calibrate throttle range, arm sequence, direction; never spin props indoors/without guards.
- **FOC (field-oriented control)** for precise/quiet torque: measure phase currents (shunt/op-amps or inline sensors), rotor angle (encoder/Hall/sensorless BEMF/observer), transform currents into dq frame (Clarke/Park), run PI current loops (d/q), inverse Park/SVM to inverter, high-frequency PWM. Crates/ecosystems: ODrive (Rust-ish? ODrive firmware has Rust tooling; ODrive Micro/Pro firmware; check current), SimpleFOC (C++), custom Rust on STM32G4/H7, `embedded` FOC projects. Rust is growing here thanks to real-time safety and math crates; advanced project tier.
- Sensorless startup (open-loop ramp/align), observer convergence, dead-time/ADC timing, overcurrent protection via comparator/timer break, thermal.

### 3.3 Stepper motors
- Drivers: **A4988/DRV8825** (step/dir, microstepping pins), **TMC2208/2209/2130/5160** (step/dir UART configuration; StealthChop/SpreadCycle; StallGuard sensorless stall/load; UART single-wire PDN); integrated controllers (TMC5160 SPI motion controller).
- Step/dir pulses must meet minimum high/low widths (µs–ns; check datasheet); generate with timer PWM/DMA or dedicated hardware, not software delays in a busy loop. Microstepping reduces resonance/noise, changes steps-per-mm/rev; keep a clean `steps_per_rev`/gear/lead-screw calibration.
- **Motion profiles:** trapezoidal/triangular velocity profile (see `embedded/sim/src/profile.rs`) or S-curve (jerk-limited) to avoid missed steps and mechanical shock; count steps, homing with limit switch/stall detection, soft limits, hold current reduction.
- Current setting via Vref (A4988/DRV8825) or UART/SPI registers; thermal derating; motor inductance limits high-speed torque (higher supply voltage helps); resonance/vibration at certain speeds (microstepping/damping).
- Use cases: 3D printers, CNC, robot arms, camera sliders, lab automation; 6-DOF arms often use steppers + harmonic/planetary gearboxes with limit switches/absolute encoders.

### 3.4 Servos and bus servos
- **Hobby PWM servos:** 50 Hz frame, pulse width maps to angle; jitter/power draw spikes; power separately from logic; use hardware PWM; center/limits calibration; avoid forcing against mechanical stops (stall current). Continuous rotation variants are speed-controlled (no position feedback).
- **Serial bus servos** (Dynamixel X/MX, Feetech STS/SCS, LewanSoul): half-duplex UART/RS485 with protocol packets including checksum/CRC, broadcast IDs, position/speed/torque/current/temperature registers, sync read/write; great for arms (daisy-chain, position+current feedback, PID in servo). Use a proper half-duplex transceiver (direction control / one-wire TTL with resistor), match baud, timeouts/resync on malformed packets; control loop rate limited by bus bandwidth (e.g., 30–100 Hz for many joints).
- Servo safety: torque limits, temperature/current monitoring, smooth trajectories (profile.rs), e-stop/disable torque, limit positions in both firmware and mechanical design.

### 3.5 Solenoids, relays, valves, pumps, pneumatics
- On/off actuators need transistor/MOSFET/relay drivers, flyback diodes, sometimes H-bridge for bidirectional valves; pneumatic solenoids/pumps need pressure regulation and safety relief; debounce/bounce handling; PWM proportional valves need current loops; add fuses/overcurrent and watchdog safe-off. Keep high-voltage mains completely out of hobby scope unless qualified.

---

## 4. Sensors

### 4.1 Encoders and position sensors
- **Incremental quadrature:** A/B channels 90° out of phase + optional index Z; `CPR` counts per revolution (×4 decoding if counting both edges). Decode via timer encoder mode/PIO or fast ISR; handle Z reset, jumps, direction changes; compute velocity with filtering/observer (see above).
- **Absolute magnetic encoders:** AS5048 (SPI/PWM/ABI), AS5600 (I2C/PWM/analog, 12-bit angle, easy I2C; watch out for magnet placement/airgap, I2C clock stretching quirks), MA732/TLE5012; read angle + status (magnet too weak/strong, CRC), unwrap multi-turn with turn counter, calibrate zero offset and direction. Great for arm joints/steering/closed-loop motor bench.
- **Linear:** magnetic tape, optical scales, string potentiometers, LVDT (special electronics), laser distance; limit switches/endstops with debounce.
- **Calibration:** zero offset, direction sign, gear ratio/ticks-per-meter, backlash hysteresis, nonlinearity mapping table; store in flash with version/CRC.

### 4.2 Inertial measurement units (IMU)
- **6-axis accelerometer + gyroscope:** MPU6050/MPU6500 (I2C, cheap, clones/common register quirks), ICM-42688-P/ICM-40609 (SPI/I2C high-performance, low noise, FIFO), BMI088/BMI270 (Bosch, SPI, vibration robustness), ISM330; **9-axis** adds magnetometer: BNO055 (on-chip fusion, I2C/UART, easy but limited/quirky), BNO085/BNO080 (SH-2 fusion over SPI/UART, good but protocol complex), ICM-20948, LSM9DS1, RM3100 magnetometer.
- Key concepts: full-scale ranges (e.g., ±16 g, ±2000 °/s), sensitivity/LSB per unit, sample rate/bandwidth, anti-alias low-pass, FIFO/DMA bursts, SPI speed (up to 10–24 MHz), interrupt data-ready pin, temperature drift, bias calibration (stationary averaging/6-face calibration for accel, gyro bias at startup, magnetometer hard/soft iron), axis alignment to robot frame.
- **Sampling & integration:** gyro measures angular rate → integrate to angle (drifts/bias); accel measures gravity + linear acceleration → tilt estimate noisy/vibration-sensitive; fusion (complementary, Mahony/Madgwick, EKF/UKF) gives attitude. Never integrate raw gyro for long without correction. Account for sampling timestamp/jitter; use FIFO timestamps if available.
- **Calibration basics:** gyro bias (average at rest, ideally temperature-dependent), accel offset/scale, magnetometer ellipsoid fit; verify with 6-position static test; mounting orientation documented (rotation matrix from sensor frame to body frame + time offset if multiple IMUs).
- Vibration: mount near center, soft-mount/damping, low-pass/notch, higher sample rate, gyro is usually more reliable for short-term attitude; accelerometer for gravity/tilt after filtering.

### 4.3 Distance, lidar, and vision
- **Ultrasonic (HC-SR04 etc.):** trigger pulse + measure echo width (input capture timer, not blocking); speed-of-sound temperature compensation; min/max range, cone width, cross-talk between sensors (stagger triggers), soft surfaces absorb; good for simple obstacle detection.
- **ToF laser (VL53L0X/L1X/L5):** I2C, millimeter accuracy, fast; crosstalk/cover glass calibration, ambient light limits, multiple sensors need address change/disable pins or I2C mux (TCA9548A); streaming mode/GPIO interrupt; scan multiple zones (L5 multi-zone) for simple obstacle/wall detection.
- **2D lidar:** LD19/LD06 (cheap 360° dToF, UART packet protocol, ~12 m), RPLIDAR A1/A2/A3/C1/S-series (UART, motor PWM/tach, scan packets, ~10–16 Hz), YDLIDAR; parse packet header/CRC/angle/distance/quality; timestamp points with receive time; motor speed control/current; mount height/geometry for obstacle detection; scan matching/SLAM on host (not MCU unless RT).
- **Cameras:** USB/MIPI CSI (Pi/Jetson), depth cameras (Intel RealSense, Luxonis OAK-D, Orbbec), global shutter vs rolling shutter (motion), lens/FOV/calibration (intrinsics/distortion), exposure/trigger synchronization with IMU (hardware timestamping). On host: V4L2/GStreamer/OpenCV/Kornia-rs/candle; on MCU: simple SPI/I2C cameras (HM01B0/OV7670) low-res, or capture boards; camera bandwidth is high — keep on Linux host for robotics.
- **Other:** IR reflectance arrays (line following: 3–8 sensors, calibration/thresholds, PID steering), bumpers/limit switches, capacitive/proximity, GPS/GNSS (NMEA/UBX UART, RTK corrections, accuracy/multipath), UWB (ranging), AprilTag/ArUco fiducials (pose estimation), optical flow (indoor drone), thermopile/MLX90614, environment (BME280/BMP390 I2C/SPI for pressure/altitude/temp/humidity).
- **Current/force/battery:** shunt + INA219/INA226/INA240 (I2C/analog), ACS712/ACS758 Hall current (analog), motor driver integrated current sense, load cell + HX711/NAU7802 (SPI/I2C), FSR/tactile arrays, torque sensors; battery voltage divider + fuel gauge (MAX17048), BMS telemetry; use for safety limits/stall detection/remaining capacity.

---

## 5. Communication buses and protocols

### 5.1 UART / serial
- Asynchronous, point-to-point; TX/RX/cross-over, baud rate/parity/stop bits both sides, common ground, 3.3V/5V levels; RS-232/RS-485 transceivers for longer/noisy runs (RS-485 half-duplex needs DE/RE direction control, termination resistors, bias/fail-safe).
- MCU UART features: RX interrupt/idle-line interrupt, DMA circular RX/TX, hardware flow control (RTS/CTS), framing/overrun/noise error flags, FIFO. **Never** poll every byte in a busy loop for high rates; use DMA+IDLE or interrupt ring buffer.
- Framing for binary protocols: COBS (Consistent Overhead Byte Stuffing, zero delimiter) or SLIP/HDLC; length-prefixed with header magic/version/sequence; CRC-16/CRC-32; resync method; escaping; timeout for partial frames; sequence numbers/acks/retries for reliability.
- Serialization crates: `postcard` (embedded-friendly serde), `bincode`, custom packed structs with `#[repr(C)]` + explicit endian conversion; use `serde` + `heapless` on host/MCU if footprint allows. Always validate lengths/IDs before indexing.
- Typical uses: debug console, bootloader, motor controller commands (Dynamixel/Feetech), GPS, lidar, radio telemetry (XBee/CRSF/SBUS), host MCU↔Pi link.

### 5.2 I2C
- Two-wire open-drain (SDA/SCL) with pull-ups; 100 kHz standard / 400 kHz fast / 1 MHz+ fast-plus (short wires/low capacitance); 7-bit addresses (some devices 10-bit), collisions/arbitration, clock stretching (some MCUs struggle), repeated start (`write_read`), NACK errors, bus lockup recovery (toggle SCL 9 pulses and STOP).
- Speed/latency: at 400 kHz, a 6-byte read ~150–250 µs + overhead; keep I2C off hard real-time control loops or budget carefully; high-rate IMUs prefer SPI; use bus muxes (TCA9548A) or address pins for same-address sensors.
- Transactions: combine register write+read with repeated start (`write_read`), handle device-specific delays after reset/ADC conversion, check WHO_AM_I/chip ID at init, verify CRC if sensor provides it.
- Rust: `embedded-hal::i2c::I2c`; shared bus wrappers; drivers like `as5600`, `vl53l0x`, `mpu6050`, `bno055`; implement timeouts (HAL-dependent) and re-init/recovery state machine after bus errors.
- Pull-ups: check total bus capacitance and pull-up resistance (too weak → slow edges; too strong → high current); modules often include 4.7–10 kΩ; multiple devices in parallel lower effective pull-up.

### 5.3 SPI
- Synchronous 4-wire (SCLK/MOSI/MISO/CS, sometimes 3-wire half-duplex for sensors); modes 0–3 = CPOL/CPHA (match datasheet!), MSB/LSB first, word size 8/16-bit, maximum clock (e.g., ICM-42688 up to 24 MHz, displays 40–80 MHz, flash 50–100+ MHz), CS setup/hold timing.
- `embedded-hal` splits `SpiBus` (raw transfer; you control CS if using `ExclusiveDevice`? Actually `SpiDevice` manages CS) vs `SpiDevice` (`transaction` asserts CS, performs operations, deasserts). Multiple devices on one bus: separate CS pins, each via `ExclusiveDevice`; `transaction` locks bus during a multi-op transaction (`Operation::Read/Write/Transfer/TransferInPlace`), avoiding interleaving.
- DMA for large transfers (displays, flash, camera/ADC streams); mind cache coherency on H7/ESP32; keep CS asserted across multi-operation transactions (some sensors require CS held for command+data).
- Common devices: IMUs (ICM-42688/BMI088), displays (ST7789/ILI9341/SSD1306), flash (W25Q), ADCs (MCP3008), motor drivers (TMC5160), SD cards (SDMMC/SPI), radio modules; 3-wire half-duplex needs direction switching/dummy bytes (e.g., some magnetic encoders).

### 5.4 CAN and CAN-FD
- Differential two-wire (CANH/CANL) with 120 Ω termination at both ends, common ground/reference, transceiver (MCP2551/SN65HVD230/230, TJA1050/1051, ISO1042 for isolated). Robust in noisy environments, multi-drop, message IDs + arbitration (lower ID wins; non-destructive bitwise arbitration), 11-bit standard/29-bit extended IDs, DLC 0–8 bytes (CAN-FD up to 64 bytes + higher bitrate data phase), error frames/ACK/counters, bus-off recovery.
- Bit timing (prescaler/segments/sample point) must match network; keep buses short/stubbed (<~40 m at 1 Mbit/s, stub length ~0.3 m); termination matters for signal integrity.
- **Embedded:** STM32 FDCAN/bxCAN, ESP32 TWAI, RP2040 needs external MCP2515 (SPI) or RP2350 CAN; Rust `embedded-can` traits, HAL-specific drivers (`fdcan`, `bxcan`, `esp-hal` TWAI).
- **Linux:** SocketCAN (`socketcan` crate or raw sockets) with `can0` interfaces; `candump`/`cansend`, `ip link set can0 up type can bitrate 1000000`, monitor bus errors (`ip -details -statistics link show can0`).
- **Higher-level protocols:**
  - **CANopen** (CiA 301/402): index/subindex object dictionary, SDO/PDO/NMT/heartbeat, EDS files; CiA 402 drives (velocity/position modes) common in industrial robotics; Rust crates exist (`canopen` ecosystem) but check maturity.
  - **DroneCAN/UAVCAN** and **Cyphal**: pub/sub over CAN/FD with DSDL types, node IDs, firmware update; used in drones/robotics; Rust support evolving.
  - **CANSimple** (ODrive): fixed frame IDs for heartbeat, setpoint, encoder, etc.
  - Custom protocols: keep frames short, include sequence/command/CRC or rely on CAN CRC, heartbeat/timeout, actuator enable/watchdog, fault codes; define DBC/DSDL and test with `can-utils`/socketcan simulator.
- Design practice: one bus for low-rate commands/telemetry, separate for high-rate motor data if bandwidth limited; calculate bus load (`bits/frame * rate`; >70–80% utilization causes latency spikes/missed deadlines); use CAN-FD for firmware updates/high-rate sensor streams; prioritize safety/E-stop frames with low IDs; heartbeat + fail-safe timeout at every actuator.

### 5.5 USB, Ethernet, and wireless
- **USB device:** `usb-device`/`embassy-usb` for CDC-ACM serial, HID, DFU, vendor bulk; USB host on Linux (`nusb`, `serialport` crate, `rusb`); USB is not ideal for hard real-time (host scheduling/OS latency) — use UART/CAN/Ethernet for deterministic links; USB-C 5 V power + data, ESD protection.
- **Ethernet/IP:** `embassy-net` + `smoltcp` on MCU (UDP/TCP/DHCP), Linux sockets/Tokio; protocols: Zenoh, DDS/RTPS (ROS 2), MQTT, gRPC/Custom TCP/UDP, EtherCAT (real-time industrial fieldbus, complex, requires specialized stack/hardware), PROFINET/EtherNet/IP (industrial; gateways/software stacks), PTP/IEEE 1588 for time sync; TCP/UART framing considerations; keep real-time control local and use Ethernet for telemetry/planning.
- **Wi-Fi (ESP32/ESP8266/Pico W):** high bandwidth/power, variable latency; good for telemetry/dashboard/ROS 2 over DDS/Zenoh, not for hard real-time motor control; manage reconnection/power save (modem sleep increases latency).
- **BLE:** nRF52/ESP32, `trouble`/`bt-hci`/vendor stacks; GATT services for config/telemetry/teleop; connection interval latency/power; good for wearables/config/phone control, not high-rate control.
- **LoRa/LoRaWAN, Zigbee/Thread, sub-GHz:** long range/low power/limited bandwidth; telemetry/remote sensors; radio regulatory duty-cycle limits; check link budget/antenna.
- **RC/Drone protocols:** PWM (50–400 Hz), PPM, SBUS (100 kbaud inverted UART, failsafe flags), CRSF (420 kbaud full-duplex telemetry+RC), DShot (digital bidirectional, DMA/timer), ExpressLRS; RC receivers output channels to flight controller; failsafe behavior mandatory (signal loss → safe throttle/motor stop).
- **Debug/industrial:** SWD/JTAG (probe-rs), SWO/RTT, I2C/SPI/UART bridges, RS-485/Modbus RTU (industrial sensors/PLCs; CRC16, timing, 3.5 char silence), IO-Link, 4–20 mA current loops (analog noise-immune industrial signaling), DMX/Art-Net (lighting), MIDI, 1-Wire (DS18B20 temp, timing-sensitive).

---

## 6. Turning a datasheet into a safe Rust driver

### 6.1 Process
1. **Electrical/interface:** voltage, pins, bus, addressing, max clock, timing diagrams, power-up/reset delay, CS polarity, pull-ups, interrupt/data-ready pins.
2. **Register map:** list registers/fields/reset values; define `#[repr(u8)]` register enums/consts and bitfield helpers; document datasheet section/bit meaning.
3. **Init sequence:** verify chip ID/WHO_AM_I; soft reset; wait ready; configure ranges/rates/bandwidth/filters/FIFO/interrupts; enable; verify readback where possible.
4. **Measurement types:** convert raw bytes respecting endianness/sign extension/alignment/status bits; expose physical units via types or documented fields (e.g., `accel_g: [f32; 3]`, `angle_rad: f32`), plus calibration struct.
5. **Errors and recovery:** `Error` enum (`Bus`, `BadChipId`, `Timeout`, `InvalidData`, `NotCalibrated`); retries for transient NACK/CRC; re-init/bus recovery on persistent errors; never silently return stale/default values for safety-critical data — use `Option`/status/timestamp/stale flag.
6. **Generic + testable:** bound on `embedded-hal`/async/spi/i2c traits; avoid owning `Delay` if not needed or accept delays in init; generic over `DelayNs`; add mock-based unit tests and hardware smoke test.
7. **Timing:** respect conversion times (datasheet), use data-ready interrupt/FIFO/DMA instead of busy-wait; expose `sample()` that reads coherent bursts; document max sample rate and bus occupancy.
8. **Safety:** clamp/validate ranges, sanity-check values (NaN, impossible jump), mark data stale after timeout, calibrate zero/mounting, handle device reset/CRC errors, limit write rates to flash/config registers.

### 6.2 Example: SPI register read/write shape

```rust
use embedded_hal::spi::{SpiDevice, Operation};

pub struct SpiRegDevice<SPI> {
    spi: SPI,
}

impl<SPI, E> SpiRegDevice<SPI>
where
    SPI: SpiDevice<u8, Error = E>,
{
    pub fn new(spi: SPI) -> Self {
        Self { spi }
    }

    pub fn read_reg(&mut self, addr: u8) -> Result<u8, E> {
        let mut buf = [0u8; 1];
        // Many SPI sensors: bit7=1 for read, bit6..0 = address; then dummy byte
        self.spi
            .transaction(&mut [Operation::Write(&[addr | 0x80]), Operation::Read(&mut buf)])?;
        Ok(buf[0])
    }

    pub fn write_reg(&mut self, addr: u8, value: u8) -> Result<(), E> {
        self.spi
            .transaction(&mut [Operation::Write(&[addr & 0x7F, value])])
    }
}
```

(Exact protocol depends on the chip: some send address+write bit on byte 0 and data on byte 1, some need dummy bytes, burst reads auto-increment address with MSB set. Follow the timing diagram.)

### 6.3 Driver crate checklist
- `#![no_std]`, `#![forbid(unsafe_code)]` for pure drivers.
- Feature flags: `async` (or separate async impl), `defmt` for log support, optional `embedded-hal` versions (1.0).
- Clear public API + docs with units, ranges, calibration, and timing caveats.
- `embedded-hal` traits not vendor HAL types; generic `DelayNs`/bus bounds.
- Unit tests with mocks for every register path/error; optional `defmt-test`/hardware example.
- Examples for a real board + wiring table (VCC/GND/SCL/SDA or SCK/MOSI/MISO/CS/INT, pull-ups, address straps).
- Changelog/semver discipline if publishing; check license compatibility.

---

## 7. Exercises

1. **H-bridge + encoder bring-up:** spin a DC motor at 20% duty, read quadrature encoder via timer/PIO, verify direction/ticks/rev with wheel-off-ground test; add current limit and emergency stop; scope PWM at period boundary.
2. **Datasheet driver:** implement an AS5600 (I2C) or ICM-42688 (SPI) or VL53L0X driver with chip-ID check, configuration, burst read, calibration, error enum, mock tests, and a hardware example; document register choices in comments.
3. **COBS+CRC UART protocol:** design frames `[sync, seq, len, payload, crc16]` with COBS; implement encoder/decoder without allocation, with resync/overflow/CRC-error handling; fuzz decoder on host; test at 921600 baud between MCU and PC.
4. **CAN bus lab:** two nodes (MCU + Linux SocketCAN or two MCUs) at 1 Mbit/s exchanging 100 Hz actuator command + 200 Hz sensor telemetry + heartbeat; measure latency/jitter and bus load; implement timeout-safe actuator stop; capture with `candump`/`candump -L` and analyze.
5. **IMU calibration/streaming:** read FIFO bursts at 1 kHz over SPI; calibrate gyro bias and accel; compare raw integrated gyro vs complementary vs Kalman filter using `embedded/sim/src/filters.rs` on logged data; plot drift.
6. **Stepper motion:** generate step pulses via timer/DMA with trapezoidal profile; move N steps, verify position with encoder or marker; test missed-step at too-high acceleration; implement homing with limit switch + StallGuard if TMC2209.
7. **Bus fault injection:** stuck I2C SDA, CRC-corrupted UART frames, CAN bus-off (short bus/disconnect), sensor disconnect; verify firmware detects, safe-states, recovers/logs within deadlines.
8. **Bus load budget:** calculate CAN-FD/UART/I2C bus utilization for a 6-joint arm (position commands 100 Hz, telemetry 50 Hz, current telemetry 200 Hz, firmware update) and choose bus(s)/protocol; verify with a bench test.

Next: [`04_robotics_foundations.md`](04_robotics_foundations.md) — math, kinematics, control, estimation, planning, and ROS 2.
