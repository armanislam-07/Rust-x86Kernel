use std::process::Command;

fn main() {
    let status = Command::new("qemu-system-x86_64")
        .args(["-accel", "tcg"])
        .args([
            "-drive",
            &format!("format=raw,file={}", env!("KERNEL_IMAGE")),
        ])
        .args(["-serial", "stdio"])
        .args(["-no-reboot"])
        .status()
        .expect("Failed to launch QEMU");

    assert!(status.success());
}

