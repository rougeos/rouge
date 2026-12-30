//! The terminal control's own part (kit_core::terminal), over the scripted stand-in.

use kit_core::terminal::engine::{Row, Size};
use kit_core::terminal::engine::{Damage, Engine, Ink, Source, Underline};
use kit_core::terminal::stand_in::StandIn;

fn size(columns: u16, rows: u16) -> Size {
    Size { columns, rows }
}

fn text_of(row: &Row) -> String {
    let text: String = row.cells.iter().filter(|c| c.width > 0).map(|c| if c.text.is_empty() { " " } else { c.text.as_str() }).collect();
    text.trim_end().to_owned()
}

// 1. The engine's side and the stand-in.

#[test]
fn stand_in_prints_wide_letters_marks_and_styles() {
    let mut e = StandIn::new(size(8, 2));
    e.feed(
        "s bold fg=1 under=curly ul=#ff8000\np a世e\u{301}\n".as_bytes(),
        Source::Live,
    );
    let row = e.row(0);
    assert_eq!(
        row.cells.iter().map(|c| c.width).collect::<Vec<_>>(),
        [1, 2, 0, 1, 1, 1, 1, 1]
    );
    assert_eq!(row.cells[3].text, "e\u{301}");
    assert_eq!(text_of(&row), "a世e\u{301}");
    let s = row.cells[1].style;
    assert!(
        s.is_bold
            && s.fg == Ink::Indexed(1)
            && s.underline == Underline::Curly
            && s.underline_ink == Ink::Rgb(255, 128, 0)
    );
}

#[test]
fn stand_in_wraps_scrolls_into_history_and_keeps_half_lines() {
    let mut e = StandIn::new(size(4, 2));
    e.feed(b"p abc", Source::Live);
    assert_eq!(text_of(&e.row(0)), "");
    e.feed(b"def\nn\np g\n", Source::Live);
    assert_eq!(e.history_length(), 1);
    assert_eq!(
        (text_of(&e.row(0)), e.row(0).is_wrapped),
        ("abcd".into(), true)
    );
    assert_eq!(
        (text_of(&e.row(1)), text_of(&e.row(2))),
        ("ef".into(), "g".into())
    );
}

#[test]
fn stand_in_says_what_changed() {
    let mut e = StandIn::new(size(8, 3));
    assert_eq!(e.take_damage(), Damage::All);
    e.feed(b"m 0 1\np x\n", Source::Live);
    assert_eq!(e.take_damage(), Damage::Rows(vec![0, 1]));
    assert_eq!(e.take_damage(), Damage::Rows(vec![]));
}
