//! A page at every screen scale: the engine's pictures have the screen's pixels, and what a person presses
//! and types into is where the picture shows it. The scale is the compositor's (KIT_PROBE_COMPOSITOR), changed
//! as for a window that moves to another screen. Each check is a PASS or a FAIL line.

use std::time::{Duration, Instant};

use kit_core::surface::{Button, Input, Key, Layer, Mods};
use serde_json::json;

use super::{Probe, sys, url};

const LIMIT: Duration = Duration::from_secs(20);
/// An odd size in points, so that a side times 1.25 or 1.75 is no whole number of pixels.
const SIZE: (u32, u32) = (381, 835);
/// BGRA.
const CYAN: [u8; 3] = [255, 255, 0];
const YELLOW: [u8; 3] = [0, 255, 255];
const MAGENTA: [u8; 3] = [255, 0, 255];
const WHITE: [u8; 3] = [255, 255, 255];

fn check(name: &str, ok: bool, seen: impl std::fmt::Debug) {
    println!("{} {name}: {seen:?}", if ok { "PASS" } else { "FAIL" });
}

fn pixels(points: (f32, f32), scale: f32) -> (u32, u32) {
    ((points.0 * scale).ceil() as u32, (points.1 * scale).ceil() as u32)
}

/// Puts the surface element of the view `name` into the window: the element's id.
fn show(p: &mut Probe, name: &str, left: u32) -> u32 {
    let id = p.id();
    p.submit(json!([["c", id, "surface", {"id": name, "source": name, "tw": {"abs": [left, 4], "w": SIZE.0, "h": SIZE.1}}], ["a", 1, id, 0]]));
    id
}

/// The size of the page's newest picture once it has the wanted one, or what it has after the limit.
fn size(p: &Probe, v: usize, layer: Layer, want: (u32, u32)) -> Option<(u32, u32)> {
    let has = |l: &super::Log| l.presents.iter().rev().find(|(_, ly, ..)| *ly == layer).map(|x| (x.2, x.3));
    p.wait(v, LIMIT, |l| has(l) == Some(want));
    has(&p.log(v).0.lock().unwrap())
}

/// Whether the pixel at (x, y) points of the newest picture from memory has this colour.
fn is(p: &Probe, v: usize, scale: f32, x: f32, y: f32, colour: [u8; 3]) -> bool {
    let log = p.log(v).0.lock().unwrap();
    let Some((w, h, data)) = &log.pixels[0] else { return false };
    let (x, y) = ((x * scale) as u32, (y * scale) as u32);
    x < *w && y < *h && data[((y * *w + x) * 4) as usize..][..3] == colour
}

/// The pixel column after the last dark one in the field, in the newest picture from memory.
fn ink_ends(p: &Probe, v: usize) -> Option<f32> {
    let log = p.log(v).0.lock().unwrap();
    let (w, h, data) = log.pixels[0].as_ref()?;
    // Inside the field, which is 300 by 32 points at 20, 20. A picture at another scale is scanned by its own.
    let scale = *w as f32 / SIZE.0 as f32;
    let (from, to) = ((20.0 * scale) as u32, ((320.0 * scale) as u32).min(*w));
    let rows = (22.0 * scale) as u32..((50.0 * scale) as u32).min(*h);
    let is_dark = |x: u32| rows.clone().any(|y| data[((y * *w + x) * 4) as usize..][..2].iter().all(|c| *c < 100));
    (from..to).rev().find(|x| is_dark(*x)).map(|x| (x + 1) as f32)
}

/// A block's own pixels are its colour right up to its edges, and the pixels beyond them are white.
fn is_block_at(p: &Probe, v: usize, scale: f32, [left, top, width, height]: [f32; 4], colour: [u8; 3]) -> bool {
    let inside = 1.0 / scale;
    let (right, bottom) = (left + width, top + height);
    [(left, top), (right - inside, bottom - inside)].iter().all(|(x, y)| is(p, v, scale, *x, *y, colour))
        && [(left - inside, top), (left, top - inside), (right, bottom - inside), (right - inside, bottom)].iter().all(|(x, y)| is(p, v, scale, *x, *y, WHITE))
}

fn press(p: &Probe, v: usize, x: f32, y: f32) {
    for down in [true, false] {
        p.inject(v, Input::Button { x, y, button: Button::Primary, down, clicks: 1, mods: Mods::default() });
    }
}

fn key(p: &Probe, v: usize, key: Key) {
    for down in [true, false] {
        p.inject(v, Input::Key { key: key.clone(), down, repeat: false, mods: Mods::default(), native: 0, text: None });
    }
}

/// The open view at the scale the screen has now.
fn looks(p: &Probe, v: usize, scale: f32, step: &str) {
    let want = pixels((SIZE.0 as f32, SIZE.1 as f32), scale);
    let got = size(p, v, Layer::Main, want);
    check(&format!("scales.{step}.the-picture-has-the-screens-pixels"), got == Some(want), (got, want));
    // The page may hear of its scale a moment after the picture. Its width and height are the picture's, which
    // the engine rounds up to whole pixels: a point more than the view's, at some scales.
    let side = |v: u32| (v as f32 / scale).round() as u32;
    let says = format!("is:{scale}:{}x{}", side(want.0), side(want.1));
    let since = Instant::now();
    let end = since + LIMIT;
    let is_said = loop {
        p.views[v].1.eval("document.title = says()");
        if p.title_since(v, since, &says, Duration::from_millis(500)).is_some() || Instant::now() > end {
            break p.title_since(v, since, &says, Duration::ZERO).is_some();
        }
    };
    let last = p.title_since(v, since, "is:", Duration::ZERO).map(|t| t.1);
    check(&format!("scales.{step}.the-page-knows-its-scale"), is_said, last);
    std::thread::sleep(Duration::from_millis(500));
    let drawn = (is_block_at(p, v, scale, [40.0, 200.0, 120.0, 40.0], MAGENTA), is_block_at(p, v, scale, [20.0, 100.0, 200.0, 32.0], YELLOW));
    check(&format!("scales.{step}.things-are-drawn-in-their-places"), drawn == (true, true), drawn);
}

fn presses(p: &Probe, v: usize, scale: f32, step: &str) {
    // The last point inside the block, by its lower right corner.
    let since = Instant::now();
    press(p, v, 159.0, 239.0);
    let click = p.title_since(v, since, "click:", LIMIT).map(|t| t.1);
    let is_there = is_block_at(p, v, scale, [40.0, 200.0, 120.0, 40.0], MAGENTA);
    check(&format!("scales.{step}.a-press-lands-where-it-is-drawn"), click.as_deref() == Some("click:block:159,239") && is_there, (click, is_there));

    // Text in the field: its ink ends where the page says its letters do, and a press between two of them puts
    // the caret there.
    p.inject(v, Input::Focus { on: true });
    let since = Instant::now();
    p.views[v].1.eval("field.value = 'm'.repeat(10); document.title = 'letter:' + letter()");
    let letter: f32 = p.title_since(v, since, "letter:", LIMIT).and_then(|t| t.1[7..].parse().ok()).unwrap_or(0.0);
    std::thread::sleep(Duration::from_millis(500));
    let ends = ink_ends(p, v).map(|x| x / scale);
    let since = Instant::now();
    press(p, v, 20.0 + 5.0 * letter, 36.0);
    // A script can reach the page before a press that was sent ahead of it, and would read where the caret was
    // before: so not until the page says it has had the press.
    p.title_since(v, since, "click:field:", LIMIT);
    let since = Instant::now();
    p.views[v].1.eval("document.title = 'caret:' + field.selectionStart + '-' + field.selectionEnd");
    let caret = p.title_since(v, since, "caret:", LIMIT).map(|t| t.1);
    let is_there = letter > 0.0 && ends.is_some_and(|x| (x - (20.0 + 10.0 * letter)).abs() < letter / 2.0);
    check(&format!("scales.{step}.the-caret-goes-where-the-letters-are-drawn"), caret.as_deref() == Some("caret:5-5") && is_there, (caret, ends, letter));
    p.views[v].1.eval("field.value = ''");

    // The list has a picture of its own, under the closed one.
    p.log(v).0.lock().unwrap().popup = None;
    press(p, v, 120.0, 116.0);
    p.wait(v, LIMIT, |l| l.popup.is_some());
    let place = p.log(v).0.lock().unwrap().popup;
    let want = place.map(|[_, _, w, h]| pixels((w, h), scale));
    let got = want.and_then(|want| size(p, v, Layer::Popup, want));
    let is_under = place.is_some_and(|[x, y, ..]| (x - 20.0).abs() <= 2.0 && (y - 132.0).abs() <= 2.0);
    check(&format!("scales.{step}.a-list-is-as-sharp-and-in-its-place"), want.is_some() && got == want && is_under, (place, got, want));
    key(p, v, Key::Escape);
    std::thread::sleep(Duration::from_millis(300));
}

pub fn scales(p: &mut Probe) {
    let sock = std::env::var("KIT_PROBE_COMPOSITOR").expect("KIT_PROBE_COMPOSITOR");
    let set = |scale: f32| sys::set_scale(&sock, scale).expect("the scale");
    p.submit(json!([["c", 1, "view", {"tw": {"w": "full", "h": "full"}}], ["a", 0, 1, 0]]));
    set(1.0);
    let element = show(p, "page", 4);
    let v = p.open("page", &url(p, "scales"), false);
    let is_ready = p.title_since(v, p.started, "ready", LIMIT).is_some() && p.first_frame_ms(v, LIMIT).is_some();
    check("scales.loads", is_ready, is_ready);

    for (step, scale) in [("at-1", 1.0), ("at-1.25", 1.25), ("at-1.5", 1.5), ("at-1.75", 1.75), ("at-2", 2.0), ("back-at-1", 1.0)] {
        set(scale);
        looks(p, v, scale, step);
        if [1.25, 1.75, 2.0].contains(&scale) {
            presses(p, v, scale, step);
        }
    }

    // Taken out of the window, as a tab's page is while another tab shows, while the scale changes.
    set(2.0);
    p.submit(json!([["d", 1, element]]));
    std::thread::sleep(Duration::from_millis(500));
    set(1.5);
    std::thread::sleep(Duration::from_millis(500));
    show(p, "page", 4);
    looks(p, v, 1.5, "hidden-while-it-changed");

    set(2.0);
    show(p, "page2", 4);
    let new = p.open("page2", &url(p, "scales"), false);
    p.title_since(new, p.started, "ready", LIMIT);
    looks(p, new, 2.0, "a-new-view-at-2");
    set(1.0);
}
