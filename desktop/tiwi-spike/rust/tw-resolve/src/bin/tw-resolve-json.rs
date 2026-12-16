//! The Rust side of the conformance test: resolves each line of a class list and prints
//! {line: {style, rejected, notes}} as JSON, the shape `dev/conformance-ts.mjs` prints.
//!
//!   tw-resolve-json <app.css> <classes.txt>
use serde_json::{Map, Value, json};
use tw_resolve::Resolver;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let app_css = std::fs::read_to_string(&args[1]).expect("app css");
    let list = std::fs::read_to_string(&args[2]).expect("class list");
    let r = Resolver::new(Some(&app_css));
    let mut out = Map::new();
    for line in list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let classes: Vec<&str> = line.split_whitespace().collect();
        let (style, issues) = r.resolve(&classes);
        let msgs = |info: bool| -> Vec<Value> {
            issues.iter().filter(|i| (i.level == "info") == info).map(|i| json!(format!("{}: {}", i.cls, i.message))).collect()
        };
        out.insert(line.to_string(), json!({"style": style, "rejected": msgs(false), "notes": msgs(true)}));
    }
    println!("{}", serde_json::to_string_pretty(&Value::Object(out)).unwrap());
}
