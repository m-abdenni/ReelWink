fn main() {
    println!("cargo:rerun-if-changed=assets/frameharbor.ico");
    println!("cargo:rerun-if-changed=assets/icon.rc");
    let obj = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.o");
    let status = std::process::Command::new("windres")
        .args(["-i", "assets/icon.rc", "-O", "coff", "-o"])
        .arg(&obj)
        .status()
        .expect("MinGW windres is required");
    assert!(status.success());
    println!("cargo:rustc-link-arg={}", obj.display());
}
