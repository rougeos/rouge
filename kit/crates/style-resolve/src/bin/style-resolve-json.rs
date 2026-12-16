//! The Rust side of the shared resolver conformance test (`tests/style-conformance`): resolves
//! each line of a class list and prints `{line: {style, rejected}}` as JSON.
//!
//!   style-resolve-json <lines.txt> > rust.json

fn main() {
    let path = std::env::args().nth(1).expect("usage: style-resolve-json <lines.txt>");
    let text = std::fs::read_to_string(&path).expect("read the class list");
    let r = kit_style_resolve::Resolver::new(None);
    let mut out = serde_json::Map::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let classes: Vec<&str> = line.split_whitespace().collect();
        let (style, issues) = r.resolve(&classes);
        let rejected: Vec<String> = issues.iter().map(|i| format!("{}: {}", i.cls, i.message)).collect();
        out.insert(line.to_string(), serde_json::json!({ "style": style, "rejected": rejected }));
    }
    println!("{}", serde_json::Value::Object(out));
}
