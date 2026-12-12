// Three stylesheets for the cost measurement: the classes this app uses (on demand), the
// kit's complete set, and the complete set plus Tailwind's default palette.
use std::path::Path;

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed=build.rs");
    let out = std::env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);
    std::fs::write(out.join("used.css"), kit_style::generate_for_dir(&src)).unwrap();
    std::fs::write(out.join("full.css"), kit_style::generate_classes(&kit_style::full_set(false))).unwrap();
    std::fs::write(out.join("full-palette.css"), kit_style::generate_classes(&kit_style::full_set(true))).unwrap();
}
