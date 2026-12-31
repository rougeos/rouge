//! With the feature `linked`: compiles csrc/vt.c against libghostty-vt and links it. The library
//! is built outside Cargo (tests/ci/terminal-engine.sh, or the image's element);
//! `KIT_VT_PREFIX` holds its `include` and `lib`, `KIT_VT_LIBDIR` another place for the archive.

fn main() {
    println!("cargo:rerun-if-env-changed=KIT_VT_PREFIX");
    println!("cargo:rerun-if-env-changed=KIT_VT_LIBDIR");
    // Files by name, never the folder: a Mac module's stamp hashes each one (apps/canvas/dev).
    println!("cargo:rerun-if-changed=csrc/vt.c");
    println!("cargo:rerun-if-changed=csrc/vt.h");
    #[cfg(feature = "linked")]
    {
        let prefix = std::env::var("KIT_VT_PREFIX").expect("KIT_VT_PREFIX: where libghostty-vt is (kit/docs/terminal.md)");
        let libraries = std::env::var("KIT_VT_LIBDIR").unwrap_or_else(|_| format!("{prefix}/lib"));
        cc::Build::new()
            .file("csrc/vt.c")
            .include("csrc")
            .include(format!("{prefix}/include"))
            .define("GHOSTTY_STATIC", None)
            .warnings_into_errors(true)
            .compile("kitvt");
        println!("cargo:rustc-link-search=native={libraries}");
        println!("cargo:rustc-link-lib=static=ghostty-vt");
        println!("cargo:rerun-if-changed={libraries}/libghostty-vt.a");
    }
}
