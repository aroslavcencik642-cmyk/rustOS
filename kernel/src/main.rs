#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;
use bootloader_api::{entry_point, BootInfo};

entry_point!(kernel_main);

/// First Rust function executed after the bootloader transfers control.
///
/// The initial milestone deliberately avoids dynamic allocation and hardware
/// discovery. It writes a short message to QEMU's debug console (I/O port 0xE9)
/// and then halts the CPU. This gives us a tiny, deterministic boot target
/// before adding interrupts, memory management, and drivers.
fn kernel_main(_boot_info: &'static mut BootInfo) -> ! {
    debug_write("rustOS kernel: booted\r\n");
    debug_write("milestone 0: kernel entry point reached\r\n");
    debug_write("system halted; more subsystems are coming\r\n");

    halt_forever();
}

/// Write bytes to the Bochs/QEMU debug console at port 0xE9.
///
/// This output is intended for emulator diagnostics. It is not a user-facing
/// console and may be ignored by physical machines.
fn debug_write(message: &str) {
    for byte in message.bytes() {
        // SAFETY: Writing a byte to the conventional debug-console port is
        // only used as an optional diagnostic side effect. It does not access
        // memory and does not affect normal device state on supported emulators.
        unsafe {
            asm!(
                "out dx, al",
                in("dx") 0xE9u16,
                in("al") byte,
                options(nomem, nostack, preserves_flags)
            );
        }
    }
}

/// Stop executing until the next interrupt. Interrupts are not enabled yet,
/// so the CPU remains halted.
fn halt_forever() -> ! {
    loop {
        // SAFETY: HLT is valid at kernel privilege level. With interrupts
        // disabled, this is the intentional terminal state for this milestone.
        unsafe {
            asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    debug_write("rustOS kernel: PANIC\r\n");
    halt_forever()
}
