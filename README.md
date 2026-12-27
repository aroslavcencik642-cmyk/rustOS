# rustOS

**An independent x86_64 operating system written in Rust.**

rustOS is being built from the ground up. It does not use the Linux or Windows kernel. The long-term goal is a small, understandable kernel that grows into a complete operating system with its own graphics stack and desktop environment.

> Status: early development. The project now has a freestanding kernel entry point and a UEFI image build pipeline. QEMU boot verification is in progress; this is not a daily-usable operating system.

## Project principles

- **Rust first:** kernel code uses `no_std`; unsafe code is kept small and documented.
- **Own design:** rustOS will have its own visual identity and desktop, rather than copying another OS.
- **Incremental engineering:** each milestone should be buildable and testable before the next subsystem is added.
- **No host OS kernel:** Linux may be used as a development environment, but it is not the rustOS kernel.

## Architecture

| Layer | Planned responsibility |
| --- | --- |
| Boot | UEFI boot path and kernel handoff |
| Kernel | CPU setup, interrupts, memory management, scheduling |
| Drivers | framebuffer, keyboard, mouse, storage |
| Core services | processes, IPC, filesystem, device model |
| User space | shell, system utilities, applications |
| Desktop | compositor, window manager, settings and file manager |

## Repository layout

```
kernel/       Freestanding Rust kernel
docs/         Architecture notes and development milestones
src/          Host-side image builder utility
build.rs      UEFI disk image generation
```

## Build

The project uses the Rust nightly toolchain because Cargo artifact dependencies are still an unstable feature. The repository's `rust-toolchain.toml` selects the required toolchain, targets, and components.

From the repository root:

```powershell
cargo build --release
```

The build script creates a bootable UEFI disk image at:

```
target/release/build/rustos-*/out/uefi.img
```

See [docs/BOOTING.md](docs/BOOTING.md) for emulator instructions. The GitHub Actions workflow builds the image, attempts to boot it in QEMU with OVMF, checks the kernel's debug output, and uploads the image as a workflow artifact.

Do not write this experimental image to a physical disk or use it on a daily-use machine.

## Development roadmap

- [x] Create repository and initial project structure
- [x] Add a freestanding kernel entry point
- [x] Add UEFI disk image generation
- [ ] Verify UEFI boot in QEMU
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
