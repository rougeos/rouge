//! The web engine's program: `kit_web_cef::program` has what it does.

#[cfg(target_os = "linux")]
fn main() {
    kit_web_cef::program::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {}
