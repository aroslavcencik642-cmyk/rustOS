use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
    let kernel = PathBuf::from(
        std::env::var_os("CARGO_BIN_FILE_KERNEL_kernel")
            .expect("Cargo did not provide the kernel artifact path"),
    );

    let uefi_image = out_dir.join("uefi.img");
    bootloader::UefiBoot::new(&kernel)
        .create_disk_image(&uefi_image)
        .expect("failed to create rustOS UEFI disk image");

    println!("cargo:rustc-env=RUSTOS_UEFI_IMAGE={}", uefi_image.display());
    println!("cargo:rerun-if-changed=kernel/src");
}
