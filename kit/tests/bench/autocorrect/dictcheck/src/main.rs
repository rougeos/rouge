//! Reads words, one a line, and prints each with 1 when the dictionary accepts it and 0 when it
//! does not, tab-separated. The dictionary must be in UTF-8 (README.md says how to convert one).
//!
//!     dictcheck <aff> <dic> < words > verdicts
use std::io::{BufRead, BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: dictcheck <aff> <dic> < words");
        std::process::exit(2);
    }
    let aff = std::fs::read_to_string(&args[1]).expect("read the .aff file");
    let dic = std::fs::read_to_string(&args[2]).expect("read the .dic file");
    let dictionary = spellbook::Dictionary::new(&aff, &dic).expect("parse the dictionary");
    let stdout = std::io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    for line in std::io::stdin().lock().lines() {
        let word = line.expect("read a word");
        let verdict = if dictionary.check(&word) { 1 } else { 0 };
        writeln!(out, "{word}\t{verdict}").expect("write a verdict");
    }
}
