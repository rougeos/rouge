//! `kit-style`: the kit's stylesheet tool, for use outside a cargo build.
//!
//!   kit-style gen DIR [-o OUT]        stylesheet for the classes used under DIR (on demand)
//!   kit-style full [--palette] [-o OUT]   the fixed complete set
//!   kit-style check CLASSES...        print the classes the generator does not know
//!   kit-style classes [--palette]     print the complete set's class names, one per line
//!   kit-style watch DIR OUT           regenerate OUT whenever a source under DIR changes

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

fn write_out(css: &str, out: Option<&str>) {
    match out {
        Some(p) => {
            std::fs::write(p, css).expect("write output");
            eprintln!("{p}: {} bytes, {} rules", css.len(), kit_style::rule_count(css));
        }
        None => print!("{css}"),
    }
}

fn newest_mtime(dir: &Path) -> SystemTime {
    kit_style::read_sources(dir)
        .iter()
        .filter_map(|(p, _)| std::fs::metadata(p).and_then(|m| m.modified()).ok())
        .max()
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.iter().position(|a| a == "-o").map(|i| args[i + 1].as_str());
    let palette = args.iter().any(|a| a == "--palette");
    match args.first().map(String::as_str) {
        Some("gen") => write_out(&kit_style::generate_for_dir(Path::new(&args[1])), out),
        Some("full") => {
            let classes = kit_style::full_set(palette);
            let t = Instant::now();
            let css = kit_style::generate_classes(&classes);
            eprintln!("{} classes generated in {:?}", classes.len(), t.elapsed());
            write_out(&css, out)
        }
        Some("classes") => {
            for c in kit_style::full_set(palette) {
                println!("{c}");
            }
        }
        Some("check") => {
            let mut input: Vec<String> = args[1..].to_vec();
            if input.is_empty() {
                // No arguments: read class names from stdin.
                input.push(std::io::read_to_string(std::io::stdin()).expect("read stdin"));
            }
            let unknown: Vec<String> = input.iter().flat_map(|s| kit_style::unknown_classes(s)).collect();
            for u in &unknown {
                println!("{u}");
            }
            std::process::exit(if unknown.is_empty() { 0 } else { 1 });
        }
        Some("watch") => {
            let dir = PathBuf::from(&args[1]);
            let outp = &args[2];
            let mut last = SystemTime::UNIX_EPOCH;
            loop {
                let m = newest_mtime(&dir);
                if m > last {
                    last = m;
                    let t = Instant::now();
                    let css = kit_style::generate_for_dir(&dir);
                    // Write then rename, so a reader never sees half a file.
                    let tmp = format!("{outp}.tmp");
                    std::fs::write(&tmp, &css).unwrap();
                    std::fs::rename(&tmp, outp).unwrap();
                    eprintln!("regenerated {outp} in {:?} ({} bytes)", t.elapsed(), css.len());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        _ => {
            eprintln!("usage: kit-style gen DIR [-o OUT] | full [--palette] [-o OUT] | check CLASSES | classes | watch DIR OUT");
            std::process::exit(2);
        }
    }
}
