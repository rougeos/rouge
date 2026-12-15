//! What `dx fmt` does to one file, without installing the Dioxus CLI: the same two
//! library calls the CLI makes (dioxus-cli 0.8.0-alpha.4, src/cli/autoformat.rs),
//! `dioxus_autofmt::try_fmt_file` then `apply_formats`, with 4-space indents.
//! `dx fmt --all-code` runs rustfmt on the file first; run rustfmt yourself for that.
//!
//!     dxfmt FILE   # formatted file on stdout, block count on stderr

fn main() {
    let path = std::env::args().nth(1).expect("dxfmt FILE");
    let src = std::fs::read_to_string(&path).expect("read");
    let parsed = syn::parse_file(&src).expect("parse");
    let indent = dioxus_autofmt::IndentOptions::new(dioxus_autofmt::IndentType::Spaces, 4, false);
    match dioxus_autofmt::try_fmt_file(&src, &parsed, indent) {
        Ok(edits) => {
            eprintln!("{} rsx blocks reformatted", edits.len());
            print!("{}", dioxus_autofmt::apply_formats(&src, edits));
        }
        Err(e) => {
            eprintln!("dioxus-autofmt error: {e}");
            std::process::exit(1);
        }
    }
}
