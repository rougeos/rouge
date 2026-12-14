fn main() {
    day_build::prebuild_project().expect("generate Day resources");
    // The layer-shell panel (step 7) calls gtk4-layer-shell directly through FFI.
    println!("cargo:rustc-link-lib=gtk4-layer-shell");
}
