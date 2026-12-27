# rustOS development roadmap

## Milestone 0 — first kernel entry

- [x] Use `#![no_std]` and `#![no_main]`.
- [x] Use the maintained `bootloader_api` 0.11 interface.
- [x] Register the entry point with `entry_point!`.
- [x] Add a panic handler.
- [x] Add optional QEMU debug-port output.
- [x] Build and boot-test with a generated UEFI image.

## Milestone 1 — reliable boot diagnostics

- [x] Build a bootable UEFI disk image using the matching bootloader crate.
- [x] Launch QEMU with OVMF in GitHub Actions.
- [x] Capture debug output and verify the kernel entry point.
- [ ] Record bootloader-provided framebuffer and memory-map information.

## Milestone 2 — CPU foundations

- [x] Rely on the bootloader-provided long-mode GDT.
- [x] Install and verify a kernel-owned Interrupt Descriptor Table.
- [x] Add and test a breakpoint exception handler.
- [x] Install a page-fault handler with CR2 and error-code diagnostics.
- [x] Install a double-fault fatal handler.
- [ ] Add a dedicated Interrupt Stack Table (IST) stack for double faults.
- [ ] Add a serial logger and structured panic diagnostics.

## Milestone 3 — memory

- [ ] Parse usable physical memory regions from BootInfo.
- [ ] Implement a physical frame allocator.
- [ ] Introduce page-table abstractions and virtual memory mapping.
- [ ] Add guard pages and kernel heap allocation only after the lower layers are tested.

## Milestone 4 — concurrency and devices

- [ ] Configure a hardware timer.
- [ ] Implement context switching and a basic scheduler.
- [ ] Add keyboard and mouse input.
- [ ] Define a small driver interface.

## Milestone 5 — user space and desktop

- [ ] Define executable loading and a system-call boundary.
- [ ] Add a virtual filesystem and initial storage driver.
- [ ] Build a 2D graphics layer, compositor, and original rustOS desktop.
