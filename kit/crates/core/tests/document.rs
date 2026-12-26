//! A document's one string and the lists that typing starts (T791).

use kit_core::document::{Document, Line, Start, copied, marked_offset, starts, text_offset};

const TODO: Line = Line::Task { level: 0, done: false };

/// How a string is read, for the apps' own reading of it too (packages/components, readDocument).
fn shared() -> serde_json::Value {
    serde_json::from_str(include_str!("document-lines.json")).unwrap()
}

/// Every line of up to `longest` of the pieces that marks are made of, the shorter ones first.
fn short_lines(shared: &serde_json::Value) -> Vec<String> {
    let pieces: Vec<_> = shared["pieces"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    let mut lines = vec![String::new()];
    let mut from = 0;
    for _ in 0..shared["longest"].as_u64().unwrap() {
        let to = lines.len();
        for at in from..to {
            for piece in &pieces {
                lines.push(format!("{}{piece}", lines[at]));
            }
        }
        from = to;
    }
    lines
}

/// The lines under a document's title, as the shared cases write them.
fn written(document: &Document) -> Vec<String> {
    let lines = document.text.split('\n').zip(&document.lines).skip(1);
    lines
        .map(|(text, kind)| match kind {
            Line::Text => format!("text 0 {text}"),
            Line::Bullet(level) => format!("bullet {level} {text}"),
            Line::Number(level) => format!("number {level} {text}"),
            Line::Task { level, done } => format!("{} {level} {text}", if *done { "done" } else { "open" }),
        })
        .collect()
}

#[test]
fn a_string_is_read_as_the_apps_read_it() {
    let shared = shared();
    for case in shared["cases"].as_array().unwrap() {
        let document = Document::parse(case["value"].as_str().unwrap());
        assert_eq!(document.text.split('\n').next(), case["title"].as_str(), "{case}");
        assert_eq!(serde_json::json!(written(&document)), case["lines"], "{case}");
    }
    let lines = short_lines(&shared);
    let mut hash = 0x811c_9dc5_u32;
    for line in &lines {
        for byte in format!("{}\n", written(&Document::parse(&format!("Title\n{line}")))[0]).bytes() {
            hash = (hash ^ byte as u32).wrapping_mul(0x0100_0193);
        }
    }
    assert_eq!((lines.len() as u64, hash as u64), (shared["count"].as_u64().unwrap(), shared["hash"].as_u64().unwrap()));
}

#[test]
fn a_string_is_read_into_lines_and_written_back() {
    let marked = "- not an item: the title\nText\n- one\n  - under it\n1. first\n2. second\n  - [x] done\n3. third\n- [ ] to do\n\n1. again";
    let d = Document::parse(marked);
    assert_eq!(d.text, "- not an item: the title\nText\none\nunder it\nfirst\nsecond\ndone\nthird\nto do\n\nagain");
    let one = |level| Line::Task { level, done: true };
    assert_eq!(d.lines, [Line::Text, Line::Text, Line::Bullet(0), Line::Bullet(1), Line::Number(0), Line::Number(0), one(1), Line::Number(0), TODO, Line::Text, Line::Number(0)]);
    assert_eq!(Document::write(&d.text, &d.lines), marked);
}

#[test]
fn text_that_looks_like_an_item_stays_text() {
    for line in ["- a", "1. a", "- [ ] a", "  - a", "\\- a", "\\\\- a", "12. a"] {
        let text = format!("Title\n{line}");
        let marked = Document::write(&text, &[]);
        assert_eq!(marked, format!("Title\n\\{line}"));
        assert_eq!(Document::parse(&marked), Document { text, lines: vec![Line::Text; 2] });
    }
    for line in ["", "-", "-a", "\\a", "1.a", " - a", "2024 was", "1234567890. a"] {
        let text = format!("Title\n{line}");
        assert_eq!(Document::write(&text, &[]), text);
        assert_eq!(Document::parse(&text).text, text);
    }
}

#[test]
fn every_line_a_document_can_hold_is_read_back() {
    let texts = ["", "a", "- a", "\\- a", "1. a", "[ ] a", " ", "é"];
    let kinds = [Line::Text, Line::Bullet(0), Line::Bullet(3), Line::Number(0), Line::Number(2), TODO, Line::Task { level: 1, done: true }];
    for title in texts {
        for first in texts {
            for second in texts {
                for a in kinds {
                    for b in kinds {
                        let d = Document { text: format!("{title}\n{first}\n{second}"), lines: vec![Line::Text, a, b] };
                        assert_eq!(Document::parse(&Document::write(&d.text, &d.lines)), d);
                    }
                }
            }
        }
    }
}

/// Every short line of a mark's characters, as text of each kind, and as a line of a string that
/// comes from an app.
#[test]
fn no_character_of_a_mark_is_lost() {
    let kinds = [Line::Text, Line::Bullet(0), Line::Bullet(3), Line::Number(1), TODO, Line::Task { level: 2, done: true }];
    let lines = short_lines(&shared());
    for line in &lines {
        for kind in kinds {
            let d = Document { text: format!("{line}\n{line}\nend"), lines: vec![Line::Text, kind, Line::Text] };
            let marked = Document::write(&d.text, &d.lines);
            assert_eq!(Document::parse(&marked), d, "{line:?} as {kind:?}, written {marked:?}");
        }
        let given = Document::parse(&format!("Title\n{line}"));
        let marked = Document::write(&given.text, &given.lines);
        assert_eq!(Document::parse(&marked), given, "{line:?} from an app, written {marked:?}");
        assert_eq!(Document::write(&Document::parse(&marked).text, &given.lines), marked, "{line:?} written twice");
    }
}

#[test]
fn an_offset_goes_to_the_string_and_back() {
    let marked = "Tïtle\n- one\n  10. two\n\\- three\n";
    let text = Document::parse(marked).text;
    assert_eq!(text, "Tïtle\none\ntwo\n- three\n");
    for at in (0..=text.len()).filter(|&at| text.is_char_boundary(at)) {
        let there = marked_offset(marked, at);
        assert_eq!(text_offset(marked, there), at);
        assert_eq!(text[at..].chars().next(), marked[there..].chars().next(), "at {at}");
    }
    // Inside a mark: the line's start.
    assert_eq!([7, 8, 9].map(|at| text_offset(marked, at)), [7, 7, 7]);
    assert_eq!(text_offset(marked, 999), text.len());
}

/// What typing `typed` at the end of `before` starts, a character at a time.
fn typed(before: &str, lines: &[Line], typed: &str) -> Vec<Start> {
    let mut now = before.to_string();
    let mut found = Vec::new();
    for c in typed.chars() {
        let was = now.clone();
        now.push(c);
        found.extend(starts(&was, &now, lines));
    }
    found
}

#[test]
fn a_mark_starts_a_list_at_its_space() {
    let at = |kind, typed| vec![Start { line: 1, kind, typed }];
    for (keys, kind, len) in [
        ("- ", Line::Bullet(0), 2), ("* ", Line::Bullet(0), 2), ("• ", Line::Bullet(0), 4),
        ("1. ", Line::Number(0), 3), ("1) ", Line::Number(0), 3),
        ("[] ", TODO, 3), ("[ ] ", TODO, 4), ("[x] ", Line::Task { level: 0, done: true }, 4),
        ("  - ", Line::Bullet(1), 4), ("\t- ", Line::Bullet(1), 3),
    ] {
        assert_eq!(typed("Title\n", &[], keys), at(kind, len), "{keys:?}");
    }
    // A task after a bullet's mark, which has gone by then.
    assert_eq!(typed("Title\n", &[Line::Text, Line::Bullet(2)], "[ ] "), at(Line::Task { level: 2, done: false }, 4));
    // Before words that are there.
    assert_eq!(starts("Title\n-milk", "Title\n- milk", &[]), at(Line::Bullet(0), 2));
}

#[test]
fn what_is_no_mark_starts_nothing() {
    for keys in ["-", "-- ", "a - ", "2024. ", "0. ", "2. ", "1.5 ", "(1) ", "[a] ", "\u{2014} "] {
        assert_eq!(typed("Title\n", &[], keys), [], "{keys:?}");
    }
    assert_eq!(typed("", &[], "- 1. "), [], "the title");
    assert_eq!(typed("T\n", &[Line::Text, Line::Number(0)], "- "), [], "an item already");
}

#[test]
fn a_number_goes_on_from_the_line_above() {
    let above = [Line::Text, Line::Number(0), Line::Number(0)];
    let third = |keys| typed("T\na\nb\n", &above, keys);
    assert_eq!(third("3. "), [Start { line: 3, kind: Line::Number(0), typed: 3 }]);
    assert_eq!(third("4. "), []);
}

#[test]
fn a_mark_that_was_there_stays_text() {
    // The person took the list back and types on.
    assert_eq!(typed("T\n- ", &[], "milk and - "), []);
    assert_eq!(starts("T\n- a", "T\n-  a", &[]), []);
    // Taking away what was before it, or a line break, completes no mark.
    assert_eq!(starts("T\nx- a", "T\n- a", &[]), []);
    assert_eq!(starts("T\nx\n- a", "T\n- a", &[]), []);
}

#[test]
fn a_paste_starts_each_of_its_lines() {
    let pasted = "Shopping\n- milk\n  - oat\n1. one\n2. two\n4. four\n- [x] paid";
    let found = starts("Shopping\n", pasted, &[]);
    let kinds: Vec<_> = found.iter().map(|s| (s.line, s.kind)).collect();
    assert_eq!(kinds, [(1, Line::Bullet(0)), (2, Line::Bullet(1)), (3, Line::Number(0)), (4, Line::Number(0)), (6, Line::Task { level: 0, done: true })]);
    // Pasted over everything: its first line is the title.
    assert_eq!(starts("", "- a\n- b", &[]).iter().map(|s| s.line).collect::<Vec<_>>(), [1]);
}

#[test]
fn a_list_pasted_into_an_item_goes_on_from_it() {
    let lines = [Line::Text, Line::Bullet(1)];
    let found = starts("T\n", "T\n- a\n  - b\n- c", &lines);
    let kinds: Vec<_> = found.iter().map(|s| (s.line, s.kind, s.typed)).collect();
    assert_eq!(kinds, [(1, Line::Bullet(1), 2), (2, Line::Bullet(1), 4), (3, Line::Bullet(0), 2)]);
    // Into the middle of an item it is that item's text.
    assert_eq!(starts("T\nab", "T\na- b", &lines), []);
}

#[test]
fn what_is_copied_carries_its_marks() {
    let d = Document::parse("Title\n1. one\n2. two\n  - [x] done\n\\- text\nend");
    let find = |s: &str| d.text.find(s).unwrap();
    let copy = |from, to| copied(&d.text, &d.lines, from, to);
    assert_eq!(copy(0, d.text.len()), "Title\n1. one\n2. two\n  - [x] done\n- text\nend");
    // From inside a line, a list keeps its numbers; its first line gives what was taken.
    assert_eq!(copy(find("ne"), find("done") + 2), "ne\n2. two\n  - [x] do");
    assert_eq!(copy(find("two"), find("two") + 3), "two");
    // To the start of the next line, as a triple press takes it.
    assert_eq!(copy(find("two"), find("done")), "2. two\n  - [x] ");
    assert_eq!(copy(3, 3), "");
}
