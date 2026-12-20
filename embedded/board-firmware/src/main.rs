//! Flashable bare-metal STM32F411 "Black Pill" bring-up template.
//!
//! Blinks the onboard LED on PC13 (active-low on common Black Pill boards) using
//! only raw MMIO + `cortex-m-rt` — no vendor HAL — so the entire boot path is
//! visible in ~80 lines. The default reset clock is HSI 16 MHz; `delay` is an
//! approximate busy-wait calibrated for that clock (measure with a scope and use
//! a timer/hal for precise timing in real applications).
//!
//! To integrate robot logic, replace the loop with a timer/task that uses
//! `robot_firmware` (protocol/app/control) and `robot_drivers` + your HAL of
//! choice (Embassy/RTIC/stm32f4xx-hal). See README.md.

#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};
mod robot;

use cortex_m_rt::entry;
use panic_halt as _;

// STM32F411 register addresses (RM0383 reference manual).
const RCC_AHB1ENR: *mut u32 = 0x4002_3830 as *mut u32;
const GPIOC_MODER: *mut u32 = 0x4002_0800 as *mut u32;
const GPIOC_BSRR: *mut u32 = 0x4002_0818 as *mut u32;
const LED_PIN: u32 = 13;
const RCC_AHB1ENR_GPIOCEN: u32 = 1 << 2;
const DELAY_CYCLES: u32 = 8_000_000; // ~0.5 s at 16 MHz HSI reset clock

#[entry]
fn main() -> ! {
    // SAFETY: single-threaded bare-metal startup before any interrupts are enabled;
    // addresses are valid MMIO registers for STM32F411 and are accessed volatiley.
    unsafe {
        let rcc = read_volatile(RCC_AHB1ENR);
        write_volatile(RCC_AHB1ENR, rcc | RCC_AHB1ENR_GPIOCEN);
        // Read back to ensure the clock-enable write completes before GPIO access.
        let _ = read_volatile(RCC_AHB1ENR);

        // Configure PC13 as general-purpose output (MODER13 = 0b01).
        let moder = read_volatile(GPIOC_MODER);
        write_volatile(
            GPIOC_MODER,
            (moder & !(0b11 << (LED_PIN * 2))) | (0b01 << (LED_PIN * 2)),
        );
    }

    // Integrated rover core: real firmware loops would feed host bytes into
    // `core.handle_host_bytes`, read sensors/encoders, call `core.tick(...)`, and
    // write the returned duties to PWM (and telemetry frames back to the host).
    // Here we only tick it each blink so the integration is compiled/linked.
    let mut core = robot::RoverCore::new();
    let mut telemetry = [0u8; 48];

    loop {
        let _ = core.tick(0, 0.0, 0.0, 0.001);
        let _ = core.encode_heartbeat(0, &mut telemetry);
        // SAFETY: BSRR is write-only MMIO; writing bit 16+13 resets PC13 (LED on
        // for active-low boards), writing bit 13 sets PC13 (LED off).
        unsafe {
            write_volatile(GPIOC_BSRR, 1 << (LED_PIN + 16));
        }
        delay(DELAY_CYCLES);
        unsafe {
            write_volatile(GPIOC_BSRR, 1 << LED_PIN);
        }
        delay(DELAY_CYCLES);
    }
}

#[inline(never)]
fn delay(cycles: u32) {
    // Busy-wait helper for this minimal template. For precise timing use a
    // hardware timer / `fugit` / HAL delay; calibrate with a scope/logic analyzer.
    let mut remaining = cycles;
    while remaining > 0 {
        cortex_m::asm::nop();
        remaining -= 1;
    }
}
