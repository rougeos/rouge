//! The accent that follows the wallpaper (T2949): `accentFollowsWallpaper` in `appearance.json`.
//! While it is true, the wallpaper family gives the accent its color with each picture chosen, and
//! turning it on matches the picture there is. A choice of `accentColor` turns it off.
//!
//! A picture's color is the one that a file beside it names, as the built-in pictures' does
//! (`beside`); else the nearest of our accents to the picture's main color (`Sampler`), and none
//! where no color is clear. It is kept in `wallpaper.json` with the copy's name:
//! `"accent":{"of":NAME,"color":"#rrggbb"}`, the color null where none is clear. So the file beside
//! the picture is not needed again, and a picture is drawn again only if it was chosen before this.
//!
//! The wallpaper and the accent are in two files, which other programs read. Both are written under
//! one hold of the folder's lock, each new file whole on the disk before either takes its place.
//! `accentMatchedTo` in `appearance.json` says which copy the accent was matched to: where a writer
//! was ended between the two, the next helper of either family puts the accent right (`settle`).
use std::f64::consts::{PI, TAU};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use kit_artwork::decode::decode;
use rustix::fs::{Mode, OFlags, open};
use serde_json::{Map, Value as Json, json};

use crate::settings_file::{self, APPEARANCE, Failure, Found, Staged, WALLPAPER, unavailable};
use crate::wallpaper;

const FOLLOWS: &str = "accentFollowsWallpaper";
const COLOR: &str = "accentColor";
const MATCHED: &str = "accentMatchedTo";
/// The wallpaper file's key for the picture's color.
const KEPT: &str = "accent";

/// Our own accents, around the circle (kit/design/accent.md).
const OURS: [u32; 6] = [0xf0b100, 0x00c950, 0x00bba7, 0x2b7fff, 0x8e51ff, 0xfb2c36];
/// The size a copy chosen before this version is drawn at, to read its color.
const SMALL: (usize, usize) = (480, 270);
/// The largest file beside a picture that is read.
const BESIDE_MOST: u64 = 4096;

/// The appearance family: as the other settings files, but for what turns on and off with a write.
pub fn run(decoder: PathBuf) -> ExitCode {
    if let Some(folder) = settings_file::folder() {
        settle(&folder);
    }
    settings_file::run_with(
        &APPEARANCE,
        move |folder, line| {
            let Some((id, change)) = settings_file::asked(&APPEARANCE, &line) else { return };
            let change = change.filter(|(key, value)| settings_file::fits(&APPEARANCE, key, value));
            let end = change.map(|(key, value)| match key.as_str() {
                FOLLOWS if value == Json::Bool(true) => follow(folder, &decoder),
                // A choice by hand, also of the color there is, and of the default.
                COLOR => settings_file::write(&APPEARANCE, folder, &[(COLOR, value), (FOLLOWS, false.into())]),
                _ => settings_file::write(&APPEARANCE, folder, &[(&key, value)]),
            });
            settings_file::answer(&APPEARANCE, id, end);
        },
        || std::process::exit(0),
    )
}

/// The wallpaper as its file has it.
struct Chosen {
    /// The copy's name.
    name: String,
    /// The color kept for this copy. None: none was read for it; Some(None): it has no clear one.
    color: Option<Option<String>>,
}

fn chosen(folder: &Path) -> Option<Chosen> {
    let Found::File(file) = WALLPAPER.read(folder) else { return None };
    let name = file.get(wallpaper::KEY)?.as_str().filter(|name| wallpaper::is_name(name))?.to_string();
    let kept = file.get(KEPT).filter(|kept| kept["of"] == name.as_str());
    let color = kept.map(|kept| kept["color"].as_str().filter(|color| is_color(color)).map(Into::into));
    Some(Chosen { name, color })
}

fn is_color(color: &str) -> bool {
    settings_file::fits(&APPEARANCE, COLOR, &color.into())
}

fn kept(name: &str, color: &Option<String>) -> Json {
    json!({ "of": name, "color": color })
}

/// The appearance file, where it is one that can be taken as it is.
fn appearance(folder: &Path) -> Option<Map<String, Json>> {
    match APPEARANCE.read(folder) {
        Found::File(file) => Some(file),
        _ => None,
    }
}

fn matched<'a>(color: &str, name: &str) -> [(&'a str, Json); 2] {
    [(COLOR, color.into()), (MATCHED, name.into())]
}

/// Makes the copy `name`, with its color, the wallpaper, or the gradient with none; and where the
/// accent follows, gives it that color. Both, or on a full disk neither.
pub fn take_wallpaper(folder: &Path, picture: Option<(&str, Option<String>)>) -> Result<(), Failure> {
    // A refusal is a word about the picture (README.md), which this is not: a file could not be written.
    let not_written = |(_, detail): Failure| unavailable(detail);
    settings_file::make_folder(folder)?;
    let held = settings_file::lock(folder)?;
    let changes = match &picture {
        Some((name, color)) => [(wallpaper::KEY, Json::from(*name)), (KEPT, kept(name, color))],
        None => [(wallpaper::KEY, Json::Null), (KEPT, Json::Null)],
    };
    let wallpaper = settings_file::stage(&WALLPAPER, folder, &changes, true).map_err(not_written)?;
    // The gradient has no clear color, so the accent stays with it.
    let follows = appearance(folder).is_some_and(|file| file.get(FOLLOWS) == Some(&Json::Bool(true)));
    let accent = match &picture {
        Some((name, Some(color))) if follows => settings_file::stage(&APPEARANCE, folder, &matched(color, name), false).map_err(not_written)?,
        _ => None,
    };
    commit_choice(wallpaper, accent).map_err(not_written)?;
    settings_file::sync(&WALLPAPER, folder, &held);
    Ok(())
}

/// Puts the choice in its file's place, and then the accent in its own. Once the first is there the
/// choice is made, and names its copy: an accent that does not follow is only said, and the next
/// helper puts it right (`settle`).
fn commit_choice(choice: Option<Staged>, accent: Option<Staged>) -> Result<(), Failure> {
    if let Some(choice) = choice {
        choice.commit()?;
    }
    if let Some(Err((_, e))) = accent.map(Staged::commit) {
        eprintln!("kit-system: wallpaper: the accent does not follow yet: {e}");
    }
    Ok(())
}

/// Turns following on, and matches the wallpaper there is, where it has a clear color.
fn follow(folder: &Path, decoder: &Path) -> Result<(), Failure> {
    // A picture chosen before its color was kept is drawn for it, before the lock is taken.
    let drawn = chosen(folder).filter(|chosen| chosen.color.is_none()).and_then(|chosen| {
        let color = read_copy(&wallpaper::copy_at(folder, &chosen.name), decoder);
        color.map_err(|e| eprintln!("kit-system: appearance: the wallpaper's color is not read: {e}")).ok().map(|color| (chosen.name, color))
    });
    settings_file::make_folder(folder)?;
    let held = settings_file::lock(folder)?;
    let mut changes = vec![(FOLLOWS, Json::Bool(true))];
    let mut keep = None;
    // Read again: another may have been chosen meanwhile.
    if let Some(Chosen { name, color }) = chosen(folder) {
        let color = match (color, drawn) {
            (Some(color), _) => color,
            (None, Some((of, color))) if of == name => {
                keep = settings_file::stage(&WALLPAPER, folder, &[(KEPT, kept(&name, &color))], false)?;
                color
            }
            _ => None,
        };
        if let Some(color) = color {
            changes.extend(matched(&color, &name));
        }
    }
    let accent = settings_file::stage(&APPEARANCE, folder, &changes, false)?;
    for staged in keep.into_iter().chain(accent) {
        staged.commit()?;
    }
    settings_file::sync(&APPEARANCE, folder, &held);
    Ok(())
}

/// Gives the accent the wallpaper's color where it follows it and was matched to another picture:
/// what a writer that was ended between the two files left. A color that another program set for
/// the same picture is left.
pub fn settle(folder: &Path) {
    // Looked at first with no lock, which every start would else wait for while another writes.
    if unmatched(folder).is_none() {
        return;
    }
    let Ok(held) = settings_file::lock(folder) else { return };
    let Some((color, name)) = unmatched(folder) else { return };
    let end = settings_file::stage(&APPEARANCE, folder, &matched(&color, &name), false).and_then(|staged| staged.map_or(Ok(()), |s| s.commit()));
    match end {
        Ok(()) => settings_file::sync(&APPEARANCE, folder, &held),
        Err((_, e)) => eprintln!("kit-system: appearance: the accent is not put right: {e}"),
    }
}

/// The color and the copy's name that the accent is to be given, where it is to be put right.
fn unmatched(folder: &Path) -> Option<(String, String)> {
    let file = appearance(folder)?;
    let Chosen { name, color: Some(Some(color)) } = chosen(folder)? else { return None };
    let is_so = file.get(FOLLOWS) != Some(&Json::Bool(true)) || file.get(MATCHED).and_then(Json::as_str) == Some(&name);
    (!is_so).then_some((color, name))
}

/// The color of the desktop's copy at `path`, drawn small.
fn read_copy(path: &Path, decoder: &Path) -> Result<Option<String>, String> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let copy = File::from(open(path, flags, Mode::empty()).map_err(|e| e.to_string())?);
    let mut sampler = Sampler::new(SMALL.0, 1);
    decode(decoder, copy, SMALL, &wallpaper::KINDS, &|| false, &mut sampler)?;
    Ok(sampler.accent())
}

/// The color that the file beside a picture names: the picture's whole name with `.json` behind it,
/// `{"version":1,"accent":"#rrggbb"}`. Any program can write it, so anything else is no color: a
/// link, what is not a plain file, a large one, another version.
pub fn beside(picture: &Path) -> Option<String> {
    let mut path = OsString::from(picture);
    path.push(".json");
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = File::from(open(Path::new(&path), flags, Mode::empty()).ok()?);
    if !file.metadata().is_ok_and(|data| data.is_file()) {
        return None;
    }
    let mut text = Vec::new();
    file.take(BESIDE_MOST + 1).read_to_end(&mut text).ok()?;
    if text.len() as u64 > BESIDE_MOST {
        return None;
    }
    let says: Map<String, Json> = serde_json::from_slice(&text).ok()?;
    if says.get("version")?.as_u64()? != 1 {
        return None;
    }
    says.get("accent")?.as_str().filter(|color| is_color(color)).map(Into::into)
}

/// Looks at a part of a picture's pixels as they come from the picture helper (RGBA, row by row),
/// and keeps counts only: its memory does not grow with the picture.
///
/// A color is clear where the pixels within 60 degrees of hue of each other are at least 15% of the
/// picture and 60% of its colored pixels. A pixel is colored at an OKLab chroma of 0.04 or more and a
/// lightness over 0.2: grays, near black and the tint of a warm gray are not. Of our accents the
/// one nearest in hue is taken: lightness says how a photograph was taken more than what it is of.
pub struct Sampler {
    width: usize,
    /// Each pixel so many along, of each row so many down.
    step: usize,
    /// How many bytes have come.
    at: usize,
    pixel: [u8; 4],
    seen: u32,
    /// By hue, ten degrees each: how many, and the sum of their OKLab a and b.
    hues: [(u32, f64, f64); 36],
}

impl Sampler {
    pub fn new(width: usize, step: usize) -> Sampler {
        Sampler { width, step, at: 0, pixel: [0; 4], seen: 0, hues: [(0, 0.0, 0.0); 36] }
    }

    fn look(&mut self) {
        let [r, g, b, alpha] = self.pixel;
        // What is mostly seen through shows the gradient, not the picture.
        if alpha < 128 {
            return;
        }
        self.seen += 1;
        let [light, a, b] = oklab([r, g, b]);
        if light > 0.2 && a.hypot(b) >= 0.04 {
            let hue = &mut self.hues[(b.atan2(a).rem_euclid(TAU) / TAU * 36.0) as usize % 36];
            *hue = (hue.0 + 1, hue.1 + a, hue.2 + b);
        }
    }

    /// The nearest of our accents to the main color; None where none is clear.
    pub fn accent(&self) -> Option<String> {
        let window = |from: usize| (0..6).map(|n| self.hues[(from + n) % 36]).fold((0, 0.0, 0.0), |s, h| (s.0 + h.0, s.1 + h.1, s.2 + h.2));
        let (most, a, b) = (0..36).map(window).max_by_key(|window| window.0)?;
        let colored: u32 = self.hues.iter().map(|hue| hue.0).sum();
        let is_clear = most > 0 && u64::from(most) * 100 >= u64::from(self.seen) * 15 && u64::from(most) * 100 >= u64::from(colored) * 60;
        if !is_clear {
            return None;
        }
        let hue = b.atan2(a);
        let away = |ours: &u32| {
            let [_, a, b] = oklab([(ours >> 16) as u8, (ours >> 8) as u8, *ours as u8]);
            ((b.atan2(a) - hue + PI).rem_euclid(TAU) - PI).abs()
        };
        OURS.iter().min_by(|x, y| away(x).total_cmp(&away(y))).map(|ours| format!("#{ours:06x}"))
    }
}

impl Write for Sampler {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let (row, step) = (self.width * 4, self.step);
        let mut i = 0;
        while i < bytes.len() {
            let at = self.at + i;
            let (y, along) = (at / row, at % row);
            let (x, part) = (along / 4, along % 4);
            if y % step == 0 && x % step == 0 {
                self.pixel[part] = bytes[i];
                if part == 3 {
                    self.look();
                }
                i += 1;
            } else if y % step == 0 {
                i += ((x / step + 1) * step * 4).min(row) - along;
            } else {
                i += row - along;
            }
        }
        self.at += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An sRGB color in OKLab (Björn Ottosson's).
fn oklab(rgb: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = rgb.map(|level| {
        let v = f64::from(level) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture 64 pixels wide, in bands of these colors with these shares, read in pieces of `piece` bytes.
    fn of(bands: &[(u32, u32)], step: usize, piece: usize) -> Option<String> {
        let mut pixels = Vec::new();
        let all: u32 = bands.iter().map(|b| b.1).sum();
        for (color, share) in bands {
            let [_, r, g, b] = color.to_be_bytes();
            pixels.extend([r, g, b, 255].repeat((64 * 400 * share / all) as usize));
        }
        let mut sampler = Sampler::new(64, step);
        for part in pixels.chunks(piece) {
            sampler.write_all(part).unwrap();
        }
        sampler.accent()
    }

    /// Bands of colors with their shares, and the accent wanted of them.
    type Case<'a> = (&'a [(u32, u32)], Option<u32>);

    #[test]
    fn the_nearest_of_our_accents_to_the_main_color_or_none() {
        let (yellow, green, teal, blue, purple, red) = (Some(0xf0b100), Some(0x00c950), Some(0x00bba7), Some(0x2b7fff), Some(0x8e51ff), Some(0xfb2c36));
        let mixed = [(0xc8102e, 1), (0xe0a800, 1), (0x3cb043, 1), (0x1aa99a, 1), (0x3a8ee6, 1), (0x8b5cf6, 1)];
        let table: &[Case] = &[
            (&[(0x3a8ee6, 1)], blue),
            (&[(0x3cb043, 1)], green),
            (&[(0x1aa99a, 1)], teal),
            (&[(0x8b5cf6, 1)], purple),
            (&[(0xc8102e, 1)], red),
            (&[(0xe0a800, 1)], yellow),
            (&[(0x10245c, 1)], blue),
            (&[(0xa8c8f0, 1)], blue),
            (&[(0x808080, 60), (0x2060c0, 40)], blue),
            (&[(0x808080, 84), (0x2060c0, 16)], blue),
            (&[(0x808080, 86), (0x2060c0, 14)], None),
            (&[(0x2060c0, 40), (0x3a8ee6, 35), (0xc8102e, 25)], blue),
            (&[(0x3a8ee6, 61), (0xc8102e, 39)], blue),
            (&[(0x3a8ee6, 1), (0xc8102e, 1)], None),
            (&[(0x808080, 1)], None),
            (&[(0x000000, 1), (0xffffff, 1)], None),
            (&[(0x8a8580, 1)], None),
            (&[(0x0a0014, 1)], None),
            (&mixed, None),
        ];
        for (bands, wanted) in table {
            let wanted = wanted.map(|color| format!("#{color:06x}"));
            for (step, piece) in [(1, 4096), (8, 4096), (8, 7), (1, 1 << 20)] {
                assert_eq!(of(bands, step, piece), wanted, "{bands:x?} step {step} piece {piece}");
            }
        }
    }

    #[test]
    fn once_the_choice_is_in_place_an_accent_that_is_not_is_no_failure() {
        let folder = std::env::temp_dir().join(format!("t2949-pair-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let name = "18a5b0c2d3e4f501";
        let choice = settings_file::stage(&WALLPAPER, &folder, &[(wallpaper::KEY, name.into())], true).unwrap();
        let accent = settings_file::stage(&APPEARANCE, &folder, &matched("#111111", name), false).unwrap();
        // Its place is taken meanwhile: the rename fails, as one can on a disk that has gone read-only.
        std::fs::create_dir(folder.join("appearance.json")).unwrap();
        let end = commit_choice(choice, accent);
        let named = chosen(&folder).map(|chosen| chosen.name);
        let left: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".new")).collect();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(end, Ok(()));
        assert_eq!(named.as_deref(), Some(name));
        assert!(left.is_empty());
    }

    #[test]
    fn what_is_seen_through_is_not_looked_at() {
        let mut sampler = Sampler::new(2, 1);
        sampler.write_all(&[0, 0, 255, 0, 0, 0, 255, 127]).unwrap();
        assert_eq!(sampler.accent(), None);
    }

    /// `cargo test --release -- --ignored --nocapture`: what reading the color adds to the draw of
    /// a picture that is tried, 3840 by 2160.
    #[test]
    #[ignore]
    fn measure() {
        let pixels: Vec<u8> = (0..3840 * 2160u32).flat_map(|i| [(i % 251) as u8, (i % 241) as u8, (i % 239) as u8, 255]).collect();
        let took = std::time::Instant::now();
        let mut sampler = Sampler::new(3840, 8);
        for part in pixels.chunks(8192) {
            sampler.write_all(part).unwrap();
        }
        let color = sampler.accent();
        println!("color of 3840x2160: {:?} in {:?}, {} bytes of counts, {color:?}", "every 8th", took.elapsed(), std::mem::size_of::<Sampler>());
    }
}
