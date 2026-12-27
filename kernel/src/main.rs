#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::{
    arch::asm,
    mem::MaybeUninit,
    panic::PanicInfo,
};
use bootloader_api::{entry_point, BootInfo};
use x86_64::{
    instructions::{
        segmentation::{set_cs, CS},
        tables::load_gdt,
    },
    registers::segmentation::SegmentSelector,
    structures::{
        gdt::{Descriptor, GlobalDescriptorTable},
        idt::{InterruptDescriptorTable, InterruptStackFrame},
    },
};

entry_point!(kernel_main);

static mut GDT: MaybeUninit<GlobalDescriptorTable> = MaybeUninit::uninit();
static mut IDT: MaybeUninit<InterruptDescriptorTable> = MaybeUninit::uninit();

fn kernel_main(_boot_info: &'static mut BootInfo) -> ! {
    debug_write("rustOS kernel: booted\r\n");
    debug_write("milestone 0: kernel entry point reached\r\n");

    unsafe {
        init_gdt();
        init_idt();
    }

    debug_write("milestone 2: GDT loaded\r\n");
    debug_write("milestone 2: IDT loaded\r\n");
    debug_write("rustOS: CPU foundations initialized\r\n");

    // Trigger a controlled breakpoint to verify that the IDT is active.
    unsafe { asm!("int3", options(nomem, nostack)); }

    debug_write("rustOS: breakpoint exception returned safely\r\n");
    debug_write("system halted; more subsystems are coming\r\n");
    halt_forever()
}

/// Install a minimal GDT with a kernel code segment.
unsafe fn init_gdt() {
    let gdt_ptr = core::ptr::addr_of_mut!(GDT);
    // SAFETY: This runs once during single-core early boot, before interrupts
    // or concurrency are enabled. The static storage remains valid forever.
    unsafe {
        (*gdt_ptr).write(GlobalDescriptorTable::new());
        let gdt = (*gdt_ptr).assume_init_mut();
        let code_selector = gdt.append(Descriptor::kernel_code_segment());
        load_gdt(gdt);
        set_cs(code_selector);
        CS::reload();
    }
}

/// Install an IDT with a breakpoint handler. Unhandled exceptions retain the
/// architecture crate's safe missing-handler behavior (CPU will fault).
unsafe fn init_idt() {
    let idt_ptr = core::ptr::addr_of_mut!(IDT);
    // SAFETY: Initialized exactly once before the first software interrupt.
    unsafe {
        (*idt_ptr).write(InterruptDescriptorTable::new());
        let idt = (*idt_ptr).assume_init_mut();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.load();
    }
}

extern "x86-interrupt" fn breakpoint_handler(_stack_frame: InterruptStackFrame) {
    debug_write("rustOS exception: breakpoint handled\r\n");
}

fn debug_write(message: &str) {
    for byte in message.bytes() {
        // SAFETY: Port 0xE9 is used only as an optional emulator diagnostic port.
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

fn halt_forever() -> ! {
    loop {
        // SAFETY: This is the intentional terminal state of the current kernel.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)); }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    debug_write("rustOS kernel: PANIC\r\n");
    halt_forever()
}
