//! The web engine's program: `kit_web_cef::program` has what it does.

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    kit_web_cef::program::main()
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {}
