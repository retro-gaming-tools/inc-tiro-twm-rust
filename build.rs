use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    // macOS runs the game on the main thread, whose stack the linker sets.
    for argument in recomp_host::platform::link_arguments(&target) {
        println!("cargo:rustc-link-arg={argument}");
    }
    if target != "windows" {
        return;
    }
    let object = format!("{}/icon.o", std::env::var("OUT_DIR").unwrap());
    let status = Command::new("x86_64-w64-mingw32-windres")
        .args(["icon.rc", "-O", "coff", "-o", &object])
        .status()
        .expect("windres isn't available");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg={object}");
}
