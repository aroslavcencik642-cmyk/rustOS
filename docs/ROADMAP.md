# rustOS development roadmap

## Milestone 0 — first kernel entry

**Goal:** produce a freestanding x86_64 ELF and define a checked bootloader handoff.

- [x] Use `#![no_std]` and `#![no_main]`.
- [x] Use the maintained `bootloader_api` 0.11 interface.
- [x] Register the entry point with `entry_point!`.
- [x] Add a panic handler.
- [x] Add optional QEMU debug-port output.
- [ ] Build and boot-test with a generated UEFI image.

## Milestone 1 — reliable boot diagnostics

- Add a bootable UEFI disk image workflow using the matching bootloader crate.
- Launch QEMU with OVMF firmware.
- Capture debug output and distinguish a successful handoff from a reset or triple fault.
- Record bootloader-provided framebuffer and memory-map information.

## Milestone 2 — CPU foundations

- Define a Global Descriptor Table where required.
- Install an Interrupt Descriptor Table.
- Add handlers for CPU exceptions.
- Add a serial logger and structured panic diagnostics.

## Milestone 3 — memory

- Parse usable physical memory regions from BootInfo.
- Implement a physical frame allocator.
- Introduce page-table abstractions and virtual memory mapping.
- Add guard pages and kernel heap allocation only after the lower layers are tested.

## Milestone 4 — concurrency and devices

- Configure a hardware timer.
- Implement context switching and a basic scheduler.
- Add keyboard and mouse input.
- Define a small driver interface.

## Milestone 5 — user space and desktop

- Define executable loading and a system-call boundary.
- Add a virtual filesystem and initial storage driver.
- Build a 2D graphics layer, compositor, and original rustOS desktop.
