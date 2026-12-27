# rustOS

**An independent x86_64 operating system written in Rust.**

rustOS is being built from the ground up. It does not use the Linux or Windows kernel. The long-term goal is a small, understandable kernel that grows into a complete operating system with its own graphics stack and desktop environment.

> Status: early development. The current milestone is a minimal freestanding kernel entry point. This is not yet a daily-usable operating system.

## Project principles

- **Rust first:** kernel code uses `no_std`; unsafe code is kept small and documented.
- **Own design:** rustOS will have its own visual identity and desktop, rather than copying another OS.
- **Incremental engineering:** each milestone should be buildable and testable before the next subsystem is added.
- **No host OS kernel:** Linux may be used as a development environment, but it is not the rustOS kernel.

## Architecture

| Layer | Planned responsibility |
| --- | --- |
| Boot | UEFI/BIOS boot path and kernel handoff |
| Kernel | CPU setup, interrupts, memory management, scheduling |
| Drivers | framebuffer, keyboard, mouse, storage |
| Core services | processes, IPC, filesystem, device model |
| User space | shell, system utilities, applications |
| Desktop | compositor, window manager, settings and file manager |

## Repository layout

```
kernel/       Freestanding Rust kernel
docs/         Architecture notes and development milestones
```

## Build the kernel

The kernel targets Rust's built-in `x86_64-unknown-none` target.

1. Install Rust and the target:

   ```powershell
   rustup toolchain install stable
   rustup target add x86_64-unknown-none
   ```

2. Build:

   ```powershell
   cargo build --manifest-path kernel/Cargo.toml --target x86_64-unknown-none
   ```

The output is an ELF kernel binary under `kernel/target/x86_64-unknown-none/debug/`.

A bootable disk image and QEMU launch workflow will be added in a later milestone. A successful compile alone does not mean the kernel has been boot-tested.

## Development roadmap

- [x] Create repository and initial project structure
- [x] Add a freestanding kernel entry point
- [ ] Boot the kernel in QEMU (UEFI)
- [ ] Add serial/debug logging and panic diagnostics
- [ ] Set up GDT, IDT and CPU exception handlers
- [ ] Parse the bootloader memory map
- [ ] Physical and virtual memory managers
- [ ] Timer interrupts and task scheduler
- [ ] Framebuffer graphics and input drivers
- [ ] Filesystem and user-space process model
- [ ] Original rustOS desktop environment

## Contributing

Early-stage development is intentionally conservative: keep changes small, document hardware assumptions, and test each kernel milestone in an emulator before relying on real hardware.

## License

MIT. See [LICENSE](LICENSE).
