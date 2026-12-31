//! Builds src/ffmpeg.c, the one file that knows FFmpeg's structures, against
//! our own FFmpeg (os/elements/services/media/ffmpeg.bst). `FFMPEG_PREFIX`
//! says where it is, for a build elsewhere than the element's sandbox; the
//! programs look for the libraries where the image has them, or there.
use std::path::PathBuf;
use std::process::Command;

fn run(command: &mut Command) {
    let status = command.status().unwrap_or_else(|e| panic!("{command:?}: {e}"));
    assert!(status.success(), "{command:?}: {status}");
}

fn main() {
    let prefix = std::env::var("FFMPEG_PREFIX").unwrap_or_else(|_| "/usr/libexec/rouge-media".into());
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let object = out.join("ffmpeg.o");
    run(Command::new(std::env::var("CC").unwrap_or_else(|_| "cc".into()))
        .args(["-c", "-fPIC", "-O2", "-Wall", "-Werror"])
        .arg(format!("-I{prefix}/include"))
        .args(["src/ffmpeg.c", "-o"])
        .arg(&object));
    let archive = out.join("libmediaffmpeg.a");
    let _ = std::fs::remove_file(&archive);
    run(Command::new("ar").arg("crs").arg(&archive).arg(&object));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=mediaffmpeg");
    println!("cargo:rustc-link-search=native={prefix}/lib");
    println!("cargo:rustc-link-lib=dylib=avcodec");
    println!("cargo:rustc-link-lib=dylib=avutil");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{prefix}/lib");
    println!("cargo:rerun-if-changed=src/ffmpeg.c");
    println!("cargo:rerun-if-env-changed=FFMPEG_PREFIX");
}
