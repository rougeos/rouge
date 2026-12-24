// A text input's initial selection (`initial_selection`, T639): the wire's UTF-16 offsets and the
// Rust interface's byte offsets become a byte range of the text, clamped and snapped outward to
// whole graphemes.

use kit_core::props::{InitialSelection, Props, utf16_range};

fn bytes(sel: InitialSelection, text: &str) -> (usize, usize) {
    sel.byte_range(text)
}

#[test]
fn the_wire_carries_utf16_offsets() {
    let p: Props = serde_json::from_str(r#"{"initial_selection":[0,9]}"#).unwrap();
    assert_eq!(p.initial_selection, Some(InitialSelection::utf16(0, 9)));
    let p: Props = serde_json::from_str("{}").unwrap();
    assert_eq!(p.initial_selection, None);
}

// What an app computes can be out of the text: `lastIndexOf(".")` is -1 for a name with no dot, and
// `Infinity`, a natural "to the end", is `null` in JSON. Neither may refuse the element's props,
// which would lose the whole batch.
#[test]
fn an_end_outside_the_text_is_read_and_clamped() {
    let wire = |s: &str| serde_json::from_str::<Props>(s).unwrap().initial_selection.unwrap();
    assert_eq!(bytes(wire(r#"{"initial_selection":[0,-1]}"#), "Makefile"), (0, 0));
    assert_eq!(bytes(wire(r#"{"initial_selection":[-3,4]}"#), "Makefile"), (0, 4));
    assert_eq!(bytes(wire(r#"{"initial_selection":[0,null]}"#), "Makefile"), (0, 8));
}

#[test]
fn a_name_before_its_extension() {
    let text = "Book list.txt";
    assert_eq!(bytes(InitialSelection::utf16(0, 9), text), (0, 9));
    assert_eq!(bytes(InitialSelection::bytes(0..9), text), (0, 9));
}

#[test]
fn utf16_offsets_after_wide_characters() {
    // "é" is one UTF-16 unit and two bytes; "🙂" two units and four bytes.
    let text = "é🙂 list.txt";
    // JavaScript: "é🙂 list.txt".lastIndexOf(".") is 8.
    assert_eq!(bytes(InitialSelection::utf16(0, 8), text), (0, "é🙂 list".len()));
    assert_eq!(bytes(InitialSelection::bytes(0.."é🙂 list".len()), text), (0, "é🙂 list".len()));
}

#[test]
fn an_end_inside_an_emoji_sequence_takes_the_whole_sequence() {
    // A family: woman, ZWJ, woman, ZWJ, girl: 8 UTF-16 units, one grapheme.
    let family = "👩\u{200d}👩\u{200d}👧";
    let text = format!("{family} trip.txt");
    // 3 units: the first woman and the joiner, inside the grapheme.
    assert_eq!(bytes(InitialSelection::utf16(0, 3), &text), (0, family.len()));
    // 1 unit: inside the first woman's surrogate pair.
    assert_eq!(bytes(InitialSelection::utf16(0, 1), &text), (0, family.len()));
    // A start inside the sequence moves back to its start.
    assert_eq!(bytes(InitialSelection::utf16(5, 13), &text), (0, family.len() + " trip".len()));
}

#[test]
fn an_end_before_a_combining_mark_takes_the_mark() {
    // "Cafe" and a combining acute accent: "é" as two code points, one grapheme.
    let text = "Cafe\u{301}.txt";
    assert_eq!(bytes(InitialSelection::utf16(0, 4), text), (0, "Cafe\u{301}".len()));
    assert_eq!(bytes(InitialSelection::utf16(0, 5), text), (0, "Cafe\u{301}".len()));
}

#[test]
fn an_empty_range_is_a_caret() {
    let text = "Book list.txt";
    assert_eq!(bytes(InitialSelection::utf16(4, 4), text), (4, 4));
    // Inside a grapheme: at its start.
    let text = "a👩\u{200d}👧b";
    assert_eq!(bytes(InitialSelection::utf16(2, 2), text), (1, 1));
    // At the end.
    assert_eq!(bytes(InitialSelection::utf16(13, 13), "Book list.txt"), (13, 13));
}

#[test]
fn a_range_past_the_end_is_clamped() {
    let text = "Book list.txt";
    assert_eq!(bytes(InitialSelection::utf16(5, 999), text), (5, 13));
    assert_eq!(bytes(InitialSelection::utf16(500, 999), text), (13, 13));
    assert_eq!(bytes(InitialSelection::utf16(0, 9), ""), (0, 0));
}

#[test]
fn ends_given_backwards_are_put_in_order() {
    assert_eq!(bytes(InitialSelection::utf16(9, 0), "Book list.txt"), (0, 9));
}

// What a field tells of its caret is what it takes back (T791).
#[test]
fn a_caret_told_to_the_app_and_given_back_is_the_same() {
    // One, two, three and four bytes a character; one and two UTF-16 units.
    let text = "aé✓👍 end";
    let at = |c: char| text.find(c).unwrap();
    assert_eq!(utf16_range(text, 0, 0), (0, 0));
    assert_eq!(utf16_range(text, at('👍'), at('👍')), (3, 3));
    assert_eq!(utf16_range(text, at(' '), at(' ')), (5, 5));
    // A selection made backwards has its focus before its anchor.
    assert_eq!(utf16_range(text, at('e'), at('é')), (1, 6));
    assert_eq!(utf16_range(text, text.len(), text.len()), (9, 9));
    for (a, _) in text.char_indices() {
        for (b, _) in text.char_indices().filter(|&(b, _)| b >= a) {
            let (start, end) = utf16_range(text, a, b);
            assert_eq!(bytes(InitialSelection::utf16(start, end), text), (a, b));
        }
    }
}
