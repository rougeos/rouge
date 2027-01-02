//! What balanced and pretty lines promise (T1602; patches/rune/README.md), held over many texts at
//! many widths. How they look is behaviour `wrap-style`.

use std::collections::HashMap;
use std::rc::Rc;

use rune_core::tok::TextStyle;
use rune_text::{Alignment, BreakReason, BrokenParagraph, TextInput, TextSystem};

/// The most lines a text is balanced in.
const MOST: usize = 6;
const LATIN: &[&str] = &["a", "of", "the", "in", "file", "you", "rest", "copied", "server", "started", "connection", "conversation", "list,", "new", "one."];
const HEBREW: &[&str] = &["או", "של", "אפשר", "שיחה", "חדשה", "לבחור", "להתחיל", "מהרשימה"];
const MARKED: &[&str] = &["the", "of", "file", "con\u{ad}nec\u{ad}tion", "in\u{ad}ter\u{ad}rupt\u{ad}ed", "Wieder\u{ad}her\u{ad}stel\u{ad}lungs\u{ad}punk\u{ad}te"];

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Greedy,
    Pretty,
    Balanced,
}

/// Numbers that look random and are the same in every run.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    /// Up to twenty words: Latin, Hebrew, with soft hyphens, in several paragraphs, or in both directions.
    fn text(&mut self, kind: usize) -> String {
        let mut out = String::new();
        for i in 0..3 + self.below(18) {
            if i > 0 {
                out.push(if kind == 3 && self.below(9) == 0 { '\n' } else { ' ' });
            }
            let words = match kind {
                1 => HEBREW,
                2 => MARKED,
                4 if self.below(3) == 0 => HEBREW,
                _ => LATIN,
            };
            out.push_str(words[self.below(words.len())]);
        }
        out
    }
}

fn lay(ts: &mut TextSystem, text: &str, way: Way, scale: f32, width: f32) -> Rc<BrokenParagraph> {
    let style = TextStyle::new(13.0, 400.0).lh(18.0);
    let input = TextInput { pretty: way == Way::Pretty, balance: way == Way::Balanced, wrap_anywhere: true, ..TextInput::plain(text, &[], style) };
    ts.layout_for_spec(&input, scale, Some(width * scale), Alignment::Start)
}

fn starts(l: &BrokenParagraph) -> Vec<usize> {
    l.lines().map(|l| l.text_range().start).collect()
}

fn widest(l: &BrokenParagraph) -> f32 {
    l.lines().map(|l| l.metrics().advance - l.metrics().hanging_advance).fold(0.0, f32::max)
}

fn has_cut_word(l: &BrokenParagraph) -> bool {
    l.lines().any(|l| l.break_reason() == BreakReason::Emergency)
}

/// How many lines each paragraph takes.
fn counts(l: &BrokenParagraph) -> Vec<usize> {
    let mut out = vec![0];
    for line in l.lines() {
        *out.last_mut().unwrap() += 1;
        if line.break_reason() == BreakReason::Explicit {
            out.push(0);
        }
    }
    out
}

#[test]
fn many_texts_at_many_widths() {
    let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
    let (mut balanced_moved, mut pretty_moved) = (0, 0);
    for n in 0..100 {
        let text = numbers.text(n % 5);
        let scale = [1.0, 1.25, 2.0][n % 3];
        let mut ts = TextSystem::default();
        let mut stood = HashMap::new();
        for step in 0..70 {
            let width = 60.0 + step as f32 * 6.3;
            let at = format!("{text:?}, {width} pt wide at {scale}");
            let [greedy, balanced, pretty] = [Way::Greedy, Way::Balanced, Way::Pretty].map(|way| lay(&mut ts, &text, way, scale, width));
            assert_eq!((balanced.len(), pretty.len()), (greedy.len(), greedy.len()), "another number of lines: {at}");
            assert!(widest(&balanced) <= widest(&greedy), "a balanced line longer than any before: {at}");
            assert!(widest(&pretty) <= width * scale + 0.5, "a pretty line past the box: {at}");
            balanced_moved += usize::from(starts(&balanced) != starts(&greedy));
            pretty_moved += usize::from(starts(&pretty) != starts(&greedy));
            if greedy.len() > MOST {
                assert_eq!(starts(&balanced), starts(&greedy), "it should have been left: {at}");
                continue;
            }
            // The renderer's balance evens a text with a word cut inside too, cutting no more of them.
            if has_cut_word(&greedy) {
                continue;
            }
            if greedy.len() > 1 && !text.contains('\n') {
                // The renderer looks for the narrowest width to within half a pixel.
                let narrower = lay(&mut ts, &text, Way::Greedy, scale, (widest(&balanced) - 0.6) / scale);
                assert!(narrower.len() > greedy.len() || has_cut_word(&narrower), "a narrower width has room too: {at}");
            }
            let lines = starts(&balanced);
            assert_eq!(*stood.entry(counts(&greedy)).or_insert_with(|| lines.clone()), lines, "its lines moved with the width: {at}");
        }
    }
    assert!(balanced_moved > 500 && pretty_moved > 50, "nothing was asked: {balanced_moved}, {pretty_moved}");
}
