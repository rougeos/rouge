fn main() {
    // A player unloads its driver when it is done with it. A thread of ours may still be closing a
    // decoder that does not answer (`Queue::close`), and needs its code: the library stays.
    println!("cargo:rustc-cdylib-link-arg=-Wl,-z,nodelete");
    println!("cargo:rerun-if-changed=build.rs");
}
