use std::path::Path;
use std::process::Command;
use std::{env, fs};

fn main() {
    // A player unloads its driver when it is done with it. A thread of ours may still be closing a
    // decoder that does not answer (`Queue::close`), and needs its code: the library stays.
    println!("cargo:rustc-cdylib-link-arg=-Wl,-z,nodelete");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CC");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        ask_for_old_versions();
    }
}

/// The library is loaded next to the glibc of an app's runtime, which may be older than the one it
/// was built with. In 2.34 the functions of libpthread and libdl moved into libc and got a new
/// version there, so what is linked today asks for 2.34, for functions that are much older. The old
/// versions still work everywhere. Linked against these two empty stand-ins, which have the old
/// names, the library asks for those. tests/needs holds the result.
fn ask_for_old_versions() {
    let (first, setname) = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => ("GLIBC_2.2.5", "GLIBC_2.12"),
        Ok("aarch64") => ("GLIBC_2.17", "GLIBC_2.17"),
        _ => return,
    };
    let out = env::var("OUT_DIR").unwrap();
    let stand_in = |name: &str, soname: &str, functions: &[(&str, &str)]| {
        let mut versions: Vec<&str> = functions.iter().map(|(_, version)| *version).collect();
        versions.dedup();
        let of = |version: &str| {
            let names = functions.iter().filter(|(_, it)| *it == version);
            names.map(|(name, _)| format!("{name};")).collect::<String>()
        };
        let map: String = versions
            .iter()
            .map(|it| format!("{it} {{ global: {} }};\n", of(it)))
            .collect();
        let code: String = functions
            .iter()
            .map(|(name, _)| format!("void {name}(void) {{}}\n"))
            .collect();
        let at = |ending: &str| Path::new(&out).join(format!("{name}.{ending}"));
        fs::write(at("c"), code).unwrap();
        fs::write(at("map"), map).unwrap();
        let done = Command::new(env::var("CC").unwrap_or("cc".into()))
            .args(["-shared", "-nostdlib", "-fno-builtin"])
            .arg(format!("-Wl,-soname,{soname}"))
            .arg(format!("-Wl,--version-script={}", at("map").display()))
            .arg("-o")
            .args([at("so"), at("c")])
            .status();
        assert!(done.is_ok_and(|it| it.success()), "no stand-in for {soname}");
    };
    stand_in(
        "libpthread",
        "libpthread.so.0",
        &[
            // All that Rust's own library asks of it.
            ("pthread_attr_getguardsize", first),
            ("pthread_attr_getstack", first),
            ("pthread_attr_setstacksize", first),
            ("pthread_create", first),
            ("pthread_detach", first),
            ("pthread_join", first),
            ("pthread_key_create", first),
            ("pthread_key_delete", first),
            ("pthread_setspecific", first),
            ("pthread_setname_np", setname),
        ],
    );
    stand_in("libdl", "libdl.so.2", &[("dlsym", first)]);
    println!("cargo:rustc-link-search=native={out}");
}
