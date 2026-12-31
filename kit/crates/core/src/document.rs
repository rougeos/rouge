//! A document as one string (T791): its first line is the title, and a list item is a line that
//! starts with its mark, as in Markdown: `- `, `1. `, `- [ ] ` and `- [x] `, two spaces before it
//! for each level. A number is the one that the item shows. The editor shows the lines without
//! their marks and draws them.
//!
//! What reads and writes that string is here, with what makes a line a list while it is typed. A
//! line that is text and looks like an item (the person took the list back) is written with a
//! backslash before it, and so is a bullet's text that looks like a task's box: reading gives back
//! what was written.

/// How deep a list goes: levels 0 to 3.
pub const MAX_LEVEL: u8 = 3;

/// The last number an item can have: a mark has nine digits at most.
const MAX_NUMBER: u32 = 999_999_999;

/// What a line of a document is. Its first line is the title, always `Text` here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Line {
    #[default]
    Text,
    Bullet(u8),
    /// Its number goes on from the item above it, or is 1.
    Number(u8),
    /// An item with a number of its own, which the ones under it go on from.
    NumberFrom { level: u8, number: u32 },
    Task { level: u8, done: bool },
}

impl Line {
    /// How deep an item is in its list.
    fn level(self) -> Option<u8> {
        match self {
            Line::Text => None,
            Line::Bullet(level) | Line::Number(level) | Line::NumberFrom { level, .. } | Line::Task { level, .. } => Some(level),
        }
    }

    fn below(self, by: u8) -> Self {
        let deeper = |level: u8| (level + by).min(MAX_LEVEL);
        match self {
            Line::Text => Line::Text,
            Line::Bullet(level) => Line::Bullet(deeper(level)),
            Line::Number(level) => Line::Number(deeper(level)),
            Line::NumberFrom { level, number } => Line::NumberFrom { level: deeper(level), number },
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
    let number = rest[..digits].parse().ok().filter(|_| digits <= 9 && rest[digits..].starts_with(". "))?;
    Some((Line::NumberFrom { level, number }, spaces + digits + 2))
}

/// Whether text of this kind would be read as something else without a backslash before it, any
/// backslashes it starts with aside.
fn is_misread(kind: Line, text: &str) -> bool {
    let bare = text.trim_start_matches('\\');
    match kind {
        Line::Text => mark(bare).is_some(),
        Line::Bullet(_) => ["[ ] ", "[x] "].iter().any(|m| bare.starts_with(m)),
        Line::Number(_) | Line::NumberFrom { .. } | Line::Task { .. } => false,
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
        let mut counts = Counts::default();
        for (at, line) in marked.split('\n').enumerate() {
            let (kind, skip) = read(at, line);
            let kind = if goes_on(kind, &counts) { Line::Number(kind.level().unwrap_or(0)) } else { kind };
            count(&mut counts, kind);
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
        let mut counts = Counts::default();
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
        Line::Number(_) | Line::NumberFrom { .. } => out.push_str(&format!("{number}. ")),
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
    let mut counts = Counts::default();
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

/// The number of the item above in the list that is open at each level, 0 where none is.
type Counts = [u32; MAX_LEVEL as usize + 1];

/// The number a line has in its list, after `counts`, which has it from then on. As the editor
/// draws them: a line that is no item ends every list, and an item ends the ones below its level.
fn count(counts: &mut Counts, kind: Line) -> u32 {
    let Some(level) = kind.level().map(|level| level.min(MAX_LEVEL) as usize) else {
        *counts = Default::default();
        return 0;
    };
    counts[level + 1..].fill(0);
    counts[level] = match kind {
        Line::Number(_) => next(counts[level]),
        Line::NumberFrom { number, .. } => number,
        _ => 0,
    };
    counts[level]
}

fn next(number: u32) -> u32 {
    (number + 1).min(MAX_NUMBER)
}

/// Whether an item's own number is the one that it has without it, after `counts`.
fn goes_on(kind: Line, counts: &Counts) -> bool {
    matches!(kind, Line::NumberFrom { level, number } if number == next(counts[level.min(MAX_LEVEL) as usize]))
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
/// after a bullet's mark too. A list starts at the number typed, up to 999: a line that opens with
/// a year stays text. Typed in an item a mark is text, but a list pasted into one goes on from it.
///
/// A pasted list keeps its numbers. One written with the same number on each line, as Markdown may
/// be, goes on from its first.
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
    // The numbers above a line, as they are and as the edit wrote them.
    let (mut counts, mut written) = (Counts::default(), Counts::default());
    let mut from = 0;
    for (at, line) in after.split('\n').enumerate() {
        if from >= edited.end {
            break;
        }
        let was = lines.get(at).copied().unwrap_or_default();
        let is_edited = at > 0 && from + line.len() > edited.start;
        let is_pasted = edited.start <= from;
        let (mut kind, mut wrote) = (was, was.level().map_or(Line::Text, Line::Bullet));
        if is_edited
            && let Some((item, typed)) = asked_mark(line, was, is_pasted)
            && edited.contains(&(from + typed - 1))
        {
            (kind, wrote) = (numbered(item, was, &counts, &written), item);
            found.push(Start { line: at, kind, typed });
        } else if is_edited && !is_pasted && let Line::Number(level) | Line::NumberFrom { level, .. } = was {
            wrote = Line::NumberFrom { level, number: ANY };
        }
        count(&mut counts, kind);
        count(&mut written, wrote);
        from += line.len() + 1;
    }
    found
}

/// What the rest of a paste that began inside an item goes on from, whatever its numbers.
const ANY: u32 = u32::MAX;

/// The item that a mark makes of a line that was `was`, its number settled: in a numbered item it
/// has that item's, and it goes on where the lines above it lead there.
fn numbered(item: Line, was: Line, counts: &Counts, written: &Counts) -> Line {
    let Line::NumberFrom { level, number } = item else { return item };
    if matches!(was, Line::Number(l) | Line::NumberFrom { level: l, .. } if l == level) {
        return was;
    }
    let above = written[level as usize];
    let is_next = above == ANY || above > 0 && (number == above || number == next(above));
    if is_next || goes_on(item, counts) { Line::Number(level) } else { item }
}

/// The item that a line of this kind becomes by the mark at its start. `is_pasted`: the edit put the
/// mark there whole.
fn asked_mark(line: &str, kind: Line, is_pasted: bool) -> Option<(Line, usize)> {
    if let Some(level) = kind.level().filter(|_| is_pasted) {
        let (item, typed) = typed_mark(line, Line::Text)?;
        return Some((item.below(level), typed));
    }
    typed_mark(line, kind)
}

/// The item that what is typed at the start of a line of this kind asks for.
fn typed_mark(line: &str, kind: Line) -> Option<(Line, usize)> {
    const TASKS: [(&str, bool); 4] = [("[] ", false), ("[ ] ", false), ("[x] ", true), ("[X] ", true)];
    let task = |rest: &str| TASKS.iter().find(|(m, _)| rest.starts_with(m)).map(|&(m, done)| (m.len(), done));
    match kind {
        Line::Text => {}
        Line::Bullet(level) => return task(line).map(|(typed, done)| (Line::Task { level, done }, typed)),
        Line::Number(_) | Line::NumberFrom { .. } | Line::Task { .. } => return None,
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
    let is_mark = [". ", ") "].iter().any(|m| rest[digits..].starts_with(m));
    // `007. ` is not how an item is written.
    let is_number = (1..=3).contains(&digits) && (digits == 1 || !rest.starts_with('0'));
    let number = rest[..digits].parse().ok().filter(|_| is_mark && is_number)?;
    Some((Line::NumberFrom { level, number }, indent + digits + 2))
}
