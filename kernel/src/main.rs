#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::{arch::asm, mem::MaybeUninit, panic::PanicInfo};
use bootloader_api::{entry_point, info::MemoryRegionKind, BootInfo};
use x86_64::{
    registers::control::Cr2,
    structures::idt::{
        InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode,
    },
};

entry_point!(kernel_main);

static mut IDT: MaybeUninit<InterruptDescriptorTable> = MaybeUninit::uninit();

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    debug_write("rustOS kernel: booted\r\n");
    debug_write("milestone 0: kernel entry point reached\r\n");
    debug_write("rustOS: bootloader-provided GDT active\r\n");
    log_boot_info(boot_info);

    // SAFETY: The IDT is initialized exactly once, before software interrupts.
    unsafe { init_idt(); }
    debug_write("milestone 2: IDT loaded\r\n");
    debug_write("rustOS: breakpoint, page fault and double fault handlers installed\r\n");

    // Verify that the breakpoint gate is active and returns correctly.
    unsafe { asm!("int3", options(nomem, nostack)); }

    debug_write("rustOS: breakpoint exception returned safely\r\n");
    debug_write("system halted; more subsystems are coming\r\n");
    halt_forever()
}

/// Print a safe summary of the bootloader-provided memory map and framebuffer.
fn log_boot_info(boot_info: &BootInfo) {
    let regions = &boot_info.memory_regions;
    let mut usable_count = 0u64;
    let mut usable_bytes = 0u64;

    for region in regions.iter() {
        if matches!(region.kind, MemoryRegionKind::Usable) {
            usable_count += 1;
            usable_bytes = usable_bytes.saturating_add(region.end.saturating_sub(region.start));
        }
    }

    debug_write("rustOS boot info: memory regions = ");
    debug_hex(regions.len() as u64);
    debug_write("\r\n  usable regions = ");
    debug_hex(usable_count);
    debug_write("\r\n  usable bytes = ");
    debug_hex(usable_bytes);
    debug_write("\r\n");

    if let Some(framebuffer) = boot_info.framebuffer.as_ref() {
        let info = framebuffer.info();
        debug_write("rustOS boot info: framebuffer available, width = ");
        debug_hex(info.width as u64);
        debug_write(", height = ");
        debug_hex(info.height as u64);
        debug_write(", bytes = ");
        debug_hex(info.byte_len as u64);
        debug_write("\r\n");
    } else {
        debug_write("rustOS boot info: framebuffer unavailable\r\n");
    }
}

/// Install handlers for the CPU exceptions needed during early kernel work.
unsafe fn init_idt() {
    let idt_ptr = core::ptr::addr_of_mut!(IDT);
    // SAFETY: Initialized once during single-core early boot.
    unsafe {
        (*idt_ptr).write(InterruptDescriptorTable::new());
        let idt = (*idt_ptr).assume_init_mut();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt.double_fault.set_handler_fn(double_fault_handler);
        idt.load();
    }
}

extern "x86-interrupt" fn breakpoint_handler(_stack_frame: InterruptStackFrame) {
    debug_write("rustOS exception: breakpoint handled\r\n");
}

extern "x86-interrupt" fn page_fault_handler(
    _stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    debug_write("rustOS exception: PAGE FAULT\r\n");
    debug_write("  faulting address: ");
    match Cr2::read() {
        Ok(address) => debug_hex(address.as_u64()),
        Err(_) => debug_write("<invalid virtual address>"),
    }
    debug_write("\r\n  error code: ");
    debug_hex(error_code.bits());
    debug_write("\r\n");
    halt_forever()
}

extern "x86-interrupt" fn double_fault_handler(
    _stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    debug_write("rustOS exception: DOUBLE FAULT (fatal)\r\n");
    halt_forever()
}

fn debug_hex(mut value: u64) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut buffer = [b'0'; 16];
    for index in (0..16).rev() {
        buffer[index] = HEX[(value & 0xF) as usize];
        value >>= 4;
    }
    debug_write("0x");
    for byte in buffer {
        debug_write_byte(byte);
    }
}

fn debug_write(message: &str) {
    for byte in message.bytes() {
        debug_write_byte(byte);
    }
}

fn debug_write_byte(byte: u8) {
    // SAFETY: Port 0xE9 is an optional emulator diagnostic port.
    unsafe {
        asm!(
            "out dx, al",
            in("dx") 0xE9u16,
            in("al") byte,
            options(nomem, nostack, preserves_flags)
        );
    }
}

fn halt_forever() -> ! {
    loop {
        // SAFETY: This is the intentional terminal state of the kernel.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)); }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    debug_write("rustOS kernel: PANIC\r\n");
    halt_forever()
}
