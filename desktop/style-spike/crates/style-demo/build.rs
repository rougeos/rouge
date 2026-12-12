// Generates the app's stylesheet from the class names used in src/: on demand, in Rust,
// at build time. The app embeds OUT_DIR/kit.css with include_str!.
use std::path::Path;

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    println!("cargo:rerun-if-changed={}", src.display());
    let css = kit_style::generate_for_dir(&src);
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("kit.css");
    std::fs::write(out, css).unwrap();
}
