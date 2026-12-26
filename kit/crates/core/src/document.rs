//! A document as one string (T791): its first line is the title, and a list item is a line that
//! starts with its mark, as in Markdown: `- `, `1. `, `- [ ] ` and `- [x] `, two spaces before it
//! for each level. The editor shows the lines without their marks and draws them.
//!
//! What reads and writes that string is here, with what makes a line a list while it is typed. A
//! line that is text and looks like an item (the person took the list back) is written with a
//! backslash before it, and so is a bullet's text that looks like a task's box: reading gives back
//! what was written.

/// How deep a list goes: levels 0 to 3.
pub const MAX_LEVEL: u8 = 3;

/// What a line of a document is. Its first line is the title, always `Text` here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Line {
    #[default]
    Text,
    Bullet(u8),
    Number(u8),
    Task { level: u8, done: bool },
}

impl Line {
    /// How deep an item is in its list.
    fn level(self) -> Option<u8> {
        match self {
            Line::Text => None,
            Line::Bullet(level) | Line::Number(level) | Line::Task { level, .. } => Some(level),
        }
    }

    fn below(self, by: u8) -> Self {
        let deeper = |level: u8| (level + by).min(MAX_LEVEL);
        match self {
            Line::Text => Line::Text,
            Line::Bullet(level) => Line::Bullet(deeper(level)),
            Line::Number(level) => Line::Number(deeper(level)),
            Line::Task { level, done } => Line::Task { level: deeper(level), done },
        }
    }
}

/// What a string holds: the text as the editor shows it, and what each of its lines is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub text: String,
    pub lines: Vec<Line>,
}

/// The item a line starts, by the marks a document is written with, and how long its mark is.
fn mark(line: &str) -> Option<(Line, usize)> {
    let spaces = line.len() - line.trim_start_matches(' ').len();
    if !spaces.is_multiple_of(2) || spaces / 2 > MAX_LEVEL as usize {
        return None;
    }
    let level = (spaces / 2) as u8;
    let rest = &line[spaces..];
    for (written, done) in [("- [ ] ", false), ("- [x] ", true)] {
        if rest.starts_with(written) {
            return Some((Line::Task { level, done }, spaces + written.len()));
        }
    }
    if rest.starts_with("- ") {
        return Some((Line::Bullet(level), spaces + 2));
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    ((1..=9).contains(&digits) && rest[digits..].starts_with(". ")).then_some((Line::Number(level), spaces + digits + 2))
}

/// Whether text of this kind would be read as something else without a backslash before it, any
/// backslashes it starts with aside.
fn is_misread(kind: Line, text: &str) -> bool {
    let bare = text.trim_start_matches('\\');
    match kind {
        Line::Text => mark(bare).is_some(),
        Line::Bullet(_) => ["[ ] ", "[x] "].iter().any(|m| bare.starts_with(m)),
        Line::Number(_) | Line::Task { .. } => false,
    }
}

/// What line `at` of a document is, and how many of its bytes are not its text: its mark, and its
/// backslash.
fn read(at: usize, line: &str) -> (Line, usize) {
    if at == 0 {
        return (Line::Text, 0);
    }
    let (kind, skip) = mark(line).unwrap_or_default();
    let is_escaped = line[skip..].starts_with('\\') && is_misread(kind, &line[skip..]);
    (kind, skip + is_escaped as usize)
}

impl Document {
    pub fn parse(marked: &str) -> Self {
        let mut document = Self::default();
        for (at, line) in marked.split('\n').enumerate() {
            let (kind, skip) = read(at, line);
            if at > 0 {
                document.text.push('\n');
            }
            document.text.push_str(&line[skip..]);
            document.lines.push(kind);
        }
        document
    }

    /// The string of a text whose lines are `lines` (`Text` past its end).
    pub fn write(text: &str, lines: &[Line]) -> String {
        let mut out = String::with_capacity(text.len() + 2 * lines.len());
        let mut counts = [0u32; MAX_LEVEL as usize + 1];
        for (at, line) in text.split('\n').enumerate() {
            if at > 0 {
                out.push('\n');
            }
            let kind = lines.get(at).copied().filter(|_| at > 0).unwrap_or_default();
            write_mark(&mut out, kind, count(&mut counts, kind));
            if at > 0 && is_misread(kind, line) {
                out.push('\\');
            }
            out.push_str(line);
        }
        out
    }
}

/// The mark of a line of this kind, `number` its number in its list.
fn write_mark(out: &mut String, kind: Line, number: u32) {
    (0..kind.level().unwrap_or(0)).for_each(|_| out.push_str("  "));
    match kind {
        Line::Text => {}
        Line::Bullet(_) => out.push_str("- "),
        Line::Number(_) => out.push_str(&format!("{number}. ")),
        Line::Task { done, .. } => out.push_str(if done { "- [x] " } else { "- [ ] " }),
    }
}

/// Bytes `from..to` of a text as they are copied, for any app: a list's lines with their marks. A
/// part of one line is that text alone, and so is what is taken of a first line that is not whole.
pub fn copied(text: &str, lines: &[Line], from: usize, to: usize) -> String {
    if !text[from..to].contains('\n') {
        return text[from..to].to_string();
    }
    let mut out = String::with_capacity(to - from);
    let mut counts = [0u32; MAX_LEVEL as usize + 1];
    let mut start = 0;
    for (at, line) in text.split('\n').enumerate() {
        let end = start + line.len();
        let kind = lines.get(at).copied().unwrap_or_default();
        let number = count(&mut counts, kind);
        if end >= from && start <= to {
            if start > from {
                out.push('\n');
            }
            if start >= from {
                write_mark(&mut out, kind, number);
            }
            out.push_str(&text[start.max(from)..end.min(to)]);
        }
        start = end + 1;
    }
    out
}

/// The number a line has in its list, after `counts`, each level's last one. As the editor draws
/// them: a line that is no item ends every list, and an item ends the ones below its level.
fn count(counts: &mut [u32; MAX_LEVEL as usize + 1], kind: Line) -> u32 {
    let Some(level) = kind.level().map(|level| level.min(MAX_LEVEL) as usize) else {
        *counts = Default::default();
        return 0;
    };
    counts[level + 1..].fill(0);
    counts[level] = if matches!(kind, Line::Number(_)) { counts[level] + 1 } else { 0 };
    counts[level]
}

/// Byte `at` of a document's text as a byte of its string `marked`: at a line's start, after its
/// mark.
pub fn marked_offset(marked: &str, at: usize) -> usize {
    let (mut shown, mut from) = (0, 0);
    for (i, line) in marked.split('\n').enumerate() {
        let skip = read(i, line).1;
        let len = line.len() - skip;
        if at <= shown + len {
            return from + skip + (at - shown);
        }
        shown += len + 1;
        from += line.len() + 1;
    }
    marked.len()
}

/// The other way: byte `at` of `marked` in the text, one inside a mark at its line's start.
pub fn text_offset(marked: &str, at: usize) -> usize {
    let (mut shown, mut from) = (0, 0);
    for (i, line) in marked.split('\n').enumerate() {
        let skip = read(i, line).1;
        if at <= from + line.len() {
            return shown + at.saturating_sub(from + skip);
        }
        shown += line.len() - skip + 1;
        from += line.len() + 1;
    }
    shown.saturating_sub(1)
}

/// A line that has just become an item: what it becomes, and the typed mark at its start, in
/// bytes, which goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    pub line: usize,
    pub kind: Line,
    pub typed: usize,
}

/// The lines an edit made into items, `before` and `after` being the text around it and `lines`
/// what the lines of `after` are. A mark counts when this edit completed it (its last space was
/// typed or pasted now): one that was there already is text the person wants, a list they took
/// back. The title is never an item.
///
/// `- `, `* ` and `• ` start bullets, `1. ` and `1) ` numbers, `[] `, `[ ] ` and `[x] ` tasks,
/// after a bullet's mark too. Another number does only where it goes on from the line above, so
/// that a line that opens with a year stays text. Typed in an item a mark is text, but a list
/// pasted into one goes on from it.
pub fn starts(before: &str, after: &str, lines: &[Line]) -> Vec<Start> {
    let (a, b) = (before.as_bytes(), after.as_bytes());
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let most = a.len().min(b.len()) - head;
    let tail = a.iter().rev().zip(b.iter().rev()).take(most).take_while(|(x, y)| x == y).count();
    let edited = head..b.len() - tail;
    if edited.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut counts = [0u32; MAX_LEVEL as usize + 1];
    let mut from = 0;
    for (at, line) in after.split('\n').enumerate() {
        if from >= edited.end {
            break;
        }
        let mut kind = lines.get(at).copied().unwrap_or_default();
        let is_edited = at > 0 && from + line.len() > edited.start;
        if is_edited
            && let Some((item, typed)) = asked_mark(line, kind, &counts, edited.start <= from)
            && edited.contains(&(from + typed - 1))
        {
            kind = item;
            found.push(Start { line: at, kind, typed });
        }
        count(&mut counts, kind);
        from += line.len() + 1;
    }
    found
}

/// The item that a line of this kind becomes by the mark at its start. `is_pasted`: the edit put the
/// mark there whole.
fn asked_mark(line: &str, kind: Line, counts: &[u32; MAX_LEVEL as usize + 1], is_pasted: bool) -> Option<(Line, usize)> {
    if let Some(level) = kind.level().filter(|_| is_pasted) {
        let above = [counts[level as usize], 0, 0, 0];
        let (item, typed) = typed_mark(line, Line::Text, &above)?;
        return Some((item.below(level), typed));
    }
    typed_mark(line, kind, counts)
}

/// The item that what is typed at the start of a line of this kind asks for.
fn typed_mark(line: &str, kind: Line, counts: &[u32; MAX_LEVEL as usize + 1]) -> Option<(Line, usize)> {
    const TASKS: [(&str, bool); 4] = [("[] ", false), ("[ ] ", false), ("[x] ", true), ("[X] ", true)];
    let task = |rest: &str| TASKS.iter().find(|(m, _)| rest.starts_with(m)).map(|&(m, done)| (m.len(), done));
    match kind {
        Line::Text => {}
        Line::Bullet(level) => return task(line).map(|(typed, done)| (Line::Task { level, done }, typed)),
        Line::Number(_) | Line::Task { .. } => return None,
    }
    let rest = line.trim_start_matches([' ', '\t']);
    let indent = line.len() - rest.len();
    let columns: usize = line[..indent].bytes().map(|c| if c == b'\t' { 2 } else { 1 }).sum();
    let level = (columns / 2).min(MAX_LEVEL as usize) as u8;
    if let Some((typed, done)) = task(rest) {
        return Some((Line::Task { level, done }, indent + typed));
    }
    if let Some(m) = ["- ", "* ", "• "].iter().find(|m| rest.starts_with(**m)) {
        return Some(match task(&rest[m.len()..]) {
            Some((typed, done)) => (Line::Task { level, done }, indent + m.len() + typed),
            None => (Line::Bullet(level), indent + m.len()),
        });
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let is_mark = (1..=9).contains(&digits) && [". ", ") "].iter().any(|m| rest[digits..].starts_with(m));
    let number: u32 = is_mark.then(|| rest[..digits].parse().ok())??;
    let goes_on = counts[level as usize] > 0 && number == counts[level as usize] + 1;
    (number == 1 || goes_on).then_some((Line::Number(level), indent + digits + 2))
}
