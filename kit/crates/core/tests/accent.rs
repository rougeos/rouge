//! The colors made from the accent a person chose (kit/design/accent.md): readable for any accent,
//! light and dark, over the grounds they are drawn on.

use kit_core::accent::{Accent, Part, choose, color, contrast, key, now, over, within};
use kit_core::style::Color;

/// Six over the whole circle of hues, and what a person may write in the file by hand.
const ACCENTS: [(&str, u32); 6] = [("yellow", 0xf0b100), ("green", 0x00c950), ("teal", 0x00bba7), ("blue", 0x2b7fff), ("purple", 0x8e51ff), ("red", 0xfb2c36)];
/// The content of a window, a card and the chrome, in light and in dark (design/theme.css).
const GROUNDS: [[u32; 3]; 2] = [[0xffffff, 0xffffff, 0xe5e5e5], [0x040404, 0x121212, 0x181818]];
/// How strong the design has the tint, the selection and the ring, and its first and second words
/// (90% and 58% of black, or of white in dark).
const TINT: [u8; 2] = [64, 77];
const SELECTION: u8 = 89;
const RING: u8 = 128;
const FIRST: u8 = 230;
const SECOND: u8 = 148;

fn at(a: u8) -> Color {
    Color { a, ..Color::BLACK }
}

/// The contrast of the design's words on a fill of the accent's over `ground`.
fn words_on(fill: Color, words: u8, side: usize, ground: u32) -> f64 {
    let under = over(fill, Color::rgb(ground));
    let words = Color { a: words, ..[Color::BLACK, Color::WHITE][side] };
    contrast(over(words, under), under)
}

#[test]
fn six_accents_read_in_light_and_dark() {
    for (name, rgb) in ACCENTS {
        let accent = Accent::of(Color::rgb(rgb));
        for side in [0, 1] {
            let of = |part, own| accent.color(part, side == 1, own);
            let least = |f: &dyn Fn(u32) -> f64| GROUNDS[side].into_iter().map(f).fold(f64::MAX, f64::min);
            let fill = of(Part::Accent, at(255));
            let ink = contrast(of(Part::AccentInk, at(255)), fill);
            let on_ink = contrast(of(Part::OnAccentInk, at(255)), of(Part::AccentInk, at(255)));
            let mark = contrast(of(Part::OnAccent, at(255)), fill);
            let second = least(&|g| words_on(of(Part::AccentTint, at(TINT[side])), SECOND, side, g));
            let selected = least(&|g| words_on(of(Part::Selection, at(SELECTION)), FIRST, side, g));
            let seen = least(&|g| contrast(fill, Color::rgb(g)));
            let ring = least(&|g| contrast(over(of(Part::FocusRing, at(RING)), Color::rgb(g)), Color::rgb(g)));
            println!(
                "{name} {}: #{:02x}{:02x}{:02x}, ink {ink:.1}, on the ink {on_ink:.1}, mark {mark:.1}, second words on the tint {second:.1}, selected text {selected:.1}, on its ground {seen:.1}, ring {ring:.1}",
                ["light", "dark"][side], fill.r, fill.g, fill.b
            );
            assert!(ink >= 4.5 && on_ink >= 4.5 && second >= 4.5 && selected >= 4.5, "{name}, side {side}");
            // Our own yellow has the faintest mark, and in light the faintest fill and ring.
            assert!(mark >= 1.9 && seen >= 1.5 && ring >= 1.25, "{name}, side {side}");
        }
    }
}

#[test]
fn any_color_at_all_reads() {
    for rgb in (0..=0xff_u32).step_by(15).flat_map(|r| (0..=0xff).step_by(15).flat_map(move |g| (0..=0xff).step_by(15).map(move |b| r << 16 | g << 8 | b))) {
        let accent = Accent::of(Color::rgb(rgb));
        for side in [0, 1] {
            let of = |part, own| accent.color(part, side == 1, own);
            let fill = of(Part::Accent, at(255));
            let ink = of(Part::AccentInk, at(255));
            assert!(contrast(ink, fill) >= 4.5, "ink on {rgb:06x}");
            assert!(contrast(of(Part::OnAccentInk, at(255)), ink) >= 4.5, "words on the ink of {rgb:06x}");
            assert!(contrast(of(Part::OnAccent, at(255)), fill) >= 1.9, "a mark on {rgb:06x}");
            for ground in GROUNDS[side] {
                assert!(words_on(of(Part::AccentTint, at(TINT[side])), SECOND, side, ground) >= 4.5, "second words on the tint of {rgb:06x} over {ground:06x}");
                assert!(words_on(of(Part::Selection, at(SELECTION)), FIRST, side, ground) >= 4.5, "selected text in {rgb:06x} over {ground:06x}");
            }
        }
    }
}

#[test]
fn an_accent_too_light_or_too_dark_is_held() {
    let fills = |rgb| [false, true].map(|dark| Accent::of(Color::rgb(rgb)).color(Part::Accent, dark, at(255)));
    for (rgb, ground) in [(0xffffff, 0xffffff), (0xffff00, 0xffffff)] {
        assert!(contrast(fills(rgb)[0], Color::rgb(ground)) >= 1.5, "{rgb:06x} in light");
    }
    assert!(contrast(fills(0x000000)[1], Color::rgb(0x040404)) >= 3.0, "black in dark");
    // One within the bounds is what was chosen, in both.
    assert_eq!(fills(0x2b7fff), [Color::rgb(0x2b7fff); 2]);
}

#[test]
fn how_see_through_it_is_stays_the_themes() {
    let blue = Accent::of(Color::rgb(0x2b7fff));
    assert_eq!(blue.color(Part::Accent, false, at(51)), Color { a: 51, ..Color::rgb(0x2b7fff) });
    assert_eq!(blue.color(Part::FocusRing, true, at(128)).a, 128);
}

/// The one test here that sets the person's accent, which is one for the process: the others make
/// their own.
#[test]
fn it_is_filled_in_once_chosen_and_a_picture_may_have_another() {
    let own = Color::rgb(0x123456);
    assert_eq!((key(), color(Part::Accent, false, own)), (0, own), "ours until someone chooses");
    assert!(choose(Some(Color::rgb(0x2b7fff))));
    assert!(!choose(Some(Color::rgb(0x2b7fff))), "the same again is no change");
    assert_eq!(color(Part::Accent, false, own), Color::rgb(0x2b7fff));
    let person = key();
    let red = within(Some(Color::rgb(0xfb2c36)), || {
        assert_ne!(key(), person);
        color(Part::Accent, false, own)
    });
    assert_eq!(red, Color::rgb(0xfb2c36));
    assert_eq!(color(Part::Accent, false, own), Color::rgb(0x2b7fff), "the person's again after it");
    assert_eq!(now(), Color::rgb(0x2b7fff));
    assert!(choose(Some(Color::rgb(0xf0b100))));
    assert_eq!((key(), color(Part::Accent, false, own)), (0, own), "ours, chosen, is the theme's as it is written");
    assert!(!choose(None));
}
