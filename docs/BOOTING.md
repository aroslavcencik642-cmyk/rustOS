# Booting rustOS

## Current status

The first milestone kernel writes boot diagnostics to QEMU's debug console (I/O port
`0xE9`) and halts. It does not have a graphical interface yet.

The GitHub Actions workflow builds a UEFI disk image and attempts to boot it under
QEMU with OVMF firmware. A successful smoke test must find both of these lines in
the debug console output:

- `rustOS kernel: booted`
- `milestone 0: kernel entry point reached`

## Build locally

Install Rust nightly with the `llvm-tools-preview` component and the
`x86_64-unknown-none` target. Then run:

```powershell
cargo build --release
```

Cargo creates the UEFI disk image in a directory under
`target\release\build\rustos-*\out\uefi.img`.

## Emulator

Use QEMU with an OVMF UEFI firmware image and attach the generated `uefi.img`
as a raw disk. To see the kernel's early debug output, route I/O port `0xE9`
to QEMU's debug console.

Do not write the image to a physical disk yet. This is an experimental development
image and has not been validated on real hardware.
