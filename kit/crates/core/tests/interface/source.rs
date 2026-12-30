//! The names a piece of the core's source knows, read from its text, to hold the examples to.
//! It reads less than a compiler would; what it reads wrongly shows as a name no example has.

/// The lines from the one that begins with `start` to the `}` under it, without comments.
pub fn block(source: &str, start: &str) -> String {
    let from = source.find(&format!("\n{start}")).unwrap_or_else(|| panic!("no {start:?} in the source: the test's table names a block that moved")) + 1;
    let indent = &start[..start.len() - start.trim_start().len()];
    let end = source[from..].find(&format!("\n{indent}}}\n")).unwrap_or_else(|| panic!("{start:?} has no end"));
    // The attributes above it say whether an enum's own names are on the wire.
    let above: String = source[..from].lines().rev().take_while(|l| l.trim_start().starts_with("#[")).collect();
    let mut text = if above.contains("untagged") { "#[serde(untagged)]\n".to_string() } else { String::new() };
    for line in source[from..from + end].lines().filter(|l| !l.trim_start().starts_with("//")) {
        text.push_str(line.split(" // ").next().unwrap());
        text.push('\n');
    }
    text
}

fn is_word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The string literals that are words.
pub fn literals(block: &str) -> Vec<String> {
    block.replace("\\\"", "'").split('"').skip(1).step_by(2).filter(|s| is_word(s)).map(str::to_string).collect()
}

/// What follows each of `calls` (`v.get("`), up to the closing quote.
pub fn named_by(block: &str, calls: &[&str]) -> Vec<String> {
    calls.iter().flat_map(|c| block.split(c).skip(1).filter_map(|rest| rest.split('"').next()).map(str::to_string)).collect()
}

/// The names of a match's arms on texts, at one indentation: `            "view" => …`.
pub fn arms(block: &str) -> Vec<String> {
    block.lines().filter_map(|l| l.strip_prefix("            \"")).filter(|l| l.contains("\" =>")).filter_map(|l| l.split('"').next()).map(str::to_string).collect()
}

/// The names a declaration puts on the wire: its fields, and an enum's variants in lower case or as
/// they are renamed, unless it is untagged. A flattened field has no name there; what it holds has its own block.
pub fn declared(block: &str) -> Vec<String> {
    let Some(head) = block.lines().find(|l| !l.starts_with('#')) else { return vec![] };
    let mut names = Vec::new();
    if !head.contains("struct ") && !head.contains("enum ") {
        return names;
    }
    let inner = " ".repeat(head.len() - head.trim_start().len() + 4);
    let is_enum = head.contains("enum ") && !block.starts_with("#[serde(untagged)]");
    let mut is_flat = false;
    let mut renamed = None;
    for line in block.lines().skip_while(|l| *l != head).skip(1) {
        let t = line.trim();
        if t.starts_with('#') {
            is_flat = t.contains("flatten");
            renamed = t.strip_prefix("#[serde(rename = \"").and_then(|l| l.split('"').next()).map(str::to_string);
            continue;
        }
        if is_enum && line.strip_prefix(&inner).is_some_and(|l| l.starts_with(|c: char| c.is_ascii_uppercase())) {
            names.push(renamed.take().unwrap_or_else(|| t.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase()));
        }
        // `name:`, and not the `::` of a path.
        let mut rest = t.replace("::", ".");
        while let Some(at) = rest.find(':') {
            let name: String = rest[..at].chars().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if !std::mem::take(&mut is_flat) && !name.is_empty() {
                names.push(name.chars().rev().collect());
            }
            rest = rest[at + 1..].to_string();
        }
    }
    names
}
