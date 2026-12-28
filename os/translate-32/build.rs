//! The program is one file that needs no library and no loader, and may lie at any address.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for argument in [
        "-nostartfiles",
        "-nostdlib",
        "-static-pie",
        "-Wl,--build-id=none",
        "-Wl,-z,noexecstack",
        "-Wl,-z,text",
    ] {
        println!("cargo:rustc-link-arg-bins={argument}");
    }
}
