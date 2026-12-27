fn main() {
    println!("rustOS UEFI image builder");
    println!("Image: {}", env!("RUSTOS_UEFI_IMAGE"));
    println!();
    println!("The image was created during this build.");
    println!("Boot it with QEMU using an OVMF UEFI firmware image.");
}
