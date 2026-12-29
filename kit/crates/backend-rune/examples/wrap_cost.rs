// What balanced and pretty lines cost, and whether they hold what they promise on many texts.
use std::collections::HashMap;
use std::time::Instant;
use rune_text::{Alignment, BreakReason, BrokenParagraph, TextInput, TextSystem};
use rune_core::tok::TextStyle;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way { Greedy, Pretty, Balanced }

fn lay(ts: &mut TextSystem, text: &str, way: Way, scale: f32, width: f32) -> std::rc::Rc<BrokenParagraph> {
    let input = TextInput {
        pretty: way == Way::Pretty,
        balanced: way == Way::Balanced,
        wrap_anywhere: true,
        ..TextInput::plain(text, &[], TextStyle::new(13.0, 400.0).lh(18.0))
    };
    ts.layout_for_spec(&input, scale, Some(width * scale), Alignment::Start)
}
fn starts(l: &BrokenParagraph) -> Vec<usize> { l.lines().map(|l| l.text_range().start).collect() }
fn widest(l: &BrokenParagraph) -> f32 { l.lines().map(|l| l.metrics()).map(|m| m.advance - m.hanging_advance).fold(0.0, f32::max) }
fn counts(l: &BrokenParagraph) -> Vec<usize> {
    let mut out = vec![0];
    for line in l.lines() { *out.last_mut().unwrap() += 1; if line.break_reason() == BreakReason::Explicit { out.push(0) } }
    out
}
struct Rng(u64);
impl Rng { fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize } }

fn text(r: &mut Rng, kind: usize, words: usize) -> String {
    let latin = ["a", "of", "the", "file", "copied", "server", "started", "connection", "in", "rest", "you", "conversation", "list,", "new", "one."];
    let hebrew = ["אפשר", "לבחור", "שיחה", "או", "להתחיל", "חדשה", "של", "מהרשימה"];
    let marked = ["con\u{ad}nec\u{ad}tion", "Wieder\u{ad}her\u{ad}stel\u{ad}lungs\u{ad}punk\u{ad}te", "the", "of", "in\u{ad}ter\u{ad}rupt\u{ad}ed", "file"];
    let mut out = String::new();
    for i in 0..words {
        if i > 0 { out.push(if kind == 3 && r.below(9) == 0 { '\n' } else { ' ' }) }
        out.push_str(match kind { 1 => hebrew[r.below(hebrew.len())], 2 => marked[r.below(marked.len())], 4 if r.below(3) == 0 => hebrew[r.below(hebrew.len())], _ => latin[r.below(latin.len())] });
    }
    out
}

fn holds() -> (usize, usize) {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut faults, mut seen_widths, mut helped, mut balanced_moved) = (0, 0, 0, 0);
    let say = |what: &str, t: &str, w: f32, faults: &mut usize| { *faults += 1; if *faults < 20 { println!("FAULT {what} at {w}: {t:?}") } };
    for n in 0..500 {
        let words = 3 + r.below(18);
        let t = text(&mut r, n % 5, words);
        let scale = [1.0, 1.25, 2.0][n % 3];
        let mut ts = TextSystem::default();
        let mut stand: HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
        for step in 0..70 {
            let w = 60.0 + step as f32 * 6.3;
            let greedy = lay(&mut ts, &t, Way::Greedy, scale, w);
            let balanced = lay(&mut ts, &t, Way::Balanced, scale, w);
            let pretty = lay(&mut ts, &t, Way::Pretty, scale, w);
            seen_widths += 1;
            if balanced.len() != greedy.len() || pretty.len() != greedy.len() { say("another number of lines", &t, w, &mut faults) }
            if widest(&pretty) > w * scale + 0.51 || widest(&balanced) > widest(&greedy) { say("too wide", &t, w, &mut faults) }
            if starts(&pretty) != starts(&greedy) { helped += 1 }
            if starts(&balanced) != starts(&greedy) { balanced_moved += 1 }
            let broken = greedy.lines().any(|l| l.break_reason() == BreakReason::Emergency);
            if greedy.len() > 6 || broken {
                if starts(&balanced) != starts(&greedy) { say("should have been left", &t, w, &mut faults) }
                continue;
            }
            if greedy.len() > 1 && !t.contains('\n') {
                let room = widest(&balanced);
                let less = lay(&mut ts, &t, Way::Greedy, 1.0, room - 0.1);
                let at = lay(&mut ts, &t, Way::Greedy, 1.0, room + 0.1);
                if scale == 1.0 && less.len() <= greedy.len() && !less.lines().any(|l| l.break_reason() == BreakReason::Emergency) { say("not the narrowest", &t, w, &mut faults) }
                if scale == 1.0 && at.len() != greedy.len() { say("narrower than its lines", &t, w, &mut faults) }
            }
            let s = starts(&balanced);
            if *stand.entry(counts(&greedy)).or_insert_with(|| s.clone()) != s { say("moved with no line more or less", &t, w, &mut faults) }
        }
    }
    println!("held on 500 texts at {seen_widths} widths: {faults} faults; balanced moved {balanced_moved}, pretty moved {helped}");
    (faults, helped.min(balanced_moved))
}

fn main() {
    rune::text::add_font(include_bytes!("../../../fonts/files/InterVariable.ttf").as_slice());
    let (faults, moved) = holds();
    let mut r = Rng(77);
    let rows: Vec<String> = (0..2000).map(|_| text(&mut r, 0, 14)).collect();
    let long: String = text(&mut r, 0, 900);
    for round in 0..3 {
        for way in [Way::Greedy, Way::Pretty, Way::Balanced] {
            let mut ts = TextSystem::default();
            lay(&mut ts, "warm up", way, 2.0, 100.0);
            let t = Instant::now();
            let mut lines = 0;
            for row in &rows { lines += lay(&mut ts, row, way, 2.0, 300.0).len() }
            let first = t.elapsed();
            let t = Instant::now();
            for row in &rows { lines += lay(&mut ts, row, way, 2.0, 320.0).len() }
            let again = t.elapsed();
            let t = Instant::now();
            let l = lay(&mut ts, &long, way, 2.0, 500.0).len();
            let one = t.elapsed();
            let t = Instant::now();
            for i in 0..50 { lay(&mut ts, &long, way, 2.0, 510.0 + i as f32); }
            let resized = t.elapsed() / 50;
            println!("round {round} {way:?}: a row of {:.1} lines {:.2} us the first time, {:.2} us at another width; a text of {l} lines {:.0} us, {:.0} us at another width",
                lines as f64 / 4000.0, first.as_secs_f64() * 1e6 / 2000.0, again.as_secs_f64() * 1e6 / 2000.0, one.as_secs_f64() * 1e6, resized.as_secs_f64() * 1e6);
        }
    }
    println!("{}", if faults == 0 && moved > 0 { "PASS: 0 failed" } else { "FAIL: holds" });
    std::process::exit(i32::from(faults > 0 || moved == 0));
}
