// Compiles the C glue over JavaScriptCore's GObject API and links Fedora's javascriptcoregtk-6.0
// (after the glue archive, so the linker keeps the libraries it needs).
fn main() {
    let flags = std::process::Command::new("pkg-config").args(["--cflags", "--libs", "javascriptcoregtk-6.0"]).output().expect("pkg-config");
    let flags = String::from_utf8(flags.stdout).unwrap();
    let mut b = cc::Build::new();
    b.file("src/glue.c").opt_level(2);
    for f in flags.split_whitespace() {
        if let Some(inc) = f.strip_prefix("-I") { b.include(inc); }
    }
    b.compile("jscglue");
    for f in flags.split_whitespace() {
        if let Some(lib) = f.strip_prefix("-l") { println!("cargo:rustc-link-lib=dylib={lib}"); }
    }
    println!("cargo:rerun-if-changed=src/glue.c");
}
