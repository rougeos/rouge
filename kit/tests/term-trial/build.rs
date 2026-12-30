fn main() {
    println!("cargo:rerun-if-env-changed=GHOSTTY_PREFIX");
    println!("cargo:rerun-if-changed=csrc/shim.c");
    #[cfg(feature = "ghostty")]
    {
        let prefix = std::env::var("GHOSTTY_PREFIX").expect("GHOSTTY_PREFIX");
        cc::Build::new()
            .file("csrc/shim.c")
            .include(format!("{prefix}/include"))
            .define("GHOSTTY_STATIC", None)
            .opt_level(3)
            .compile("gtshim");
        println!("cargo:rustc-link-search=native={prefix}/lib");
        println!("cargo:rustc-link-lib=static=ghostty-vt");
    }
}
