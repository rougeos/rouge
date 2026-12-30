fn main() {
    napi_build::setup();
    // The terminal engine's library has a member that says nothing of the stack, and GNU ld then
    // makes the whole module's executable: refuse it (T2721).
    let linux = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux");
    if linux && std::env::var_os("CARGO_FEATURE_TERMINAL_ENGINE").is_some() {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,noexecstack");
    }
}
