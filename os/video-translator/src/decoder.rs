//! Finds the computer's decoder, opens it for a film, and has it make the pictures' memory.
#![forbid(unsafe_code)]

use crate::border::calls::{sync, Layout, Mapped, Media, Memory, Side, Video};
use crate::border::kernel_abi::{PIX_NV12, PIX_P010};
use crate::border::plain::Shared;
use crate::formats::{Abilities, Film, Format, Kind, Refusal, KINDS};
use crate::say::say;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Room for one picture's data. A film that packs a picture worse than this is not one we met.
const LEAST_DATA: u32 = 1 << 20;

/// The decoder's two files, and what of our formats it takes.
pub struct Decoder {
    video: PathBuf,
    media: PathBuf,
    /// The profiles that it opened with, each with its depth.
    pub profiles: Vec<(i32, u8)>,
}

/// A decoder that is open for one film, with no buffers yet.
pub struct Opened {
    pub video: Video,
    pub format: Box<dyn Format>,
    /// How its pictures lie in memory.
    pub layout: Layout,
}

fn failed(error: std::io::Error) -> Refusal {
    say(format_args!("the decoder refuses: {error}"));
    Refusal::Decoder("this film")
}

fn kind_of(profile: i32) -> Option<&'static Kind> {
    KINDS
        .iter()
        .find(|kind| kind.profiles.iter().any(|(it, _)| *it == profile))
}

fn open(video: &Path, media: Option<&Media>, film: &Film) -> Result<Opened, Refusal> {
    film.check()?;
    let kind = kind_of(film.profile).ok_or(Refusal::Profile)?;
    let video = Video::open(video).map_err(failed)?;
    if !video.formats(Side::Film).contains(&kind.pixel_format) {
        return Err(Refusal::Profile);
    }
    let (width, height) = (film.width, film.height);
    // As many bytes as the picture has when it is not compressed.
    let size = (width * height / 2 * 3 * film.depth as u32 / 8).max(LEAST_DATA);
    let data = Layout {
        width,
        height,
        pixel_format: kind.pixel_format,
        pitch: 0,
        size,
        is_whole: true,
    };
    let data = video.set_layout(Side::Film, &data).map_err(failed)?;
    if data.pixel_format != kind.pixel_format {
        return Err(Refusal::Profile);
    }

    let abilities = Abilities {
        controls: video.abilities(kind.menus),
        room: data.size as usize,
    };
    for menu in kind.menus.iter().filter(|_| media.is_some()) {
        let choices = abilities.controls.get(menu).map(|it| &it.choices);
        say(format_args!(
            "the decoder's profiles, by the menu {menu:#x}: {choices:?}"
        ));
    }
    let mut format = (kind.new)();
    let opening = format.start(&abilities, film)?;
    let sequence = std::slice::from_ref(&opening.sequence);
    video.set(&opening.ways, None).map_err(failed)?;
    video.set(sequence, None).map_err(failed)?;
    if let Some(media) = media {
        // A request of another device's media file is refused here ("Request API"). The sequence
        // alone: a decoder need not take the others in a request.
        let request = media.request().map_err(failed)?;
        video.set(sequence, Some(&request)).map_err(failed)?;
    }

    let pixel_format = if film.depth > 8 { PIX_P010 } else { PIX_NV12 };
    let mut layout = video.layout(Side::Pictures).map_err(failed)?;
    if layout.pixel_format != pixel_format {
        let wanted = Layout {
            pixel_format,
            pitch: 0,
            size: 0,
            ..layout
        };
        layout = video.set_layout(Side::Pictures, &wanted).map_err(failed)?;
    }
    (layout.pixel_format == pixel_format && holds(&layout, film))
        .then_some(Opened {
            video,
            format,
            layout,
        })
        .ok_or(Refusal::Decoder("its pictures' layout"))
}

/// Whether a film's pictures fit into a layout. What we tell the player of the memory rests on the
/// decoder's answer, so it must hold together.
fn holds(layout: &Layout, film: &Film) -> bool {
    let row = layout.width as u64 * if film.depth > 8 { 2 } else { 1 };
    // Colour has half the rows, and each row has as many bytes: a pair of them for two columns.
    let rows = layout.height as u64 + layout.height.div_ceil(2) as u64;
    let bytes = (layout.pitch as u64).checked_mul(rows);
    layout.is_whole
        && layout.width >= film.width.next_multiple_of(2)
        && layout.width.is_multiple_of(2)
        && layout.height >= film.height
        && layout.pitch as u64 >= row
        && bytes.is_some_and(|it| it <= layout.size as u64)
}

/// Leaves out a profile that did not open with each of its depths. A player asks for a profile and
/// learns the film's depth with the first picture, when it is too late to refuse.
fn whole(opened: impl Iterator<Item = (i32, u8)>) -> Vec<(i32, u8)> {
    let opened: Vec<_> = opened.collect();
    let is_whole = |profile: i32| {
        let mut all = KINDS.iter().flat_map(|kind| kind.profiles);
        all.any(|(it, depths)| *it == profile && depths.iter().all(|it| opened.contains(&(profile, *it))))
    };
    opened
        .iter()
        .copied()
        .filter(|(profile, _)| is_whole(*profile))
        .collect()
}

/// The kernel's files of one kind that are there.
fn all(name: &str) -> Vec<PathBuf> {
    let files = (0..64).map(|at| PathBuf::from(format!("/dev/{name}{at}")));
    files.filter(|it| it.exists()).collect()
}

/// The two files in `VIDEO:MEDIA`. Anything else is nothing: a slip must not open other files.
fn pair(named: &str) -> Option<(PathBuf, PathBuf)> {
    let (video, media) = named.split_once(':')?;
    let is_file = |it: &str| it.starts_with('/') && !it.contains(':');
    (is_file(video) && is_file(media)).then(|| (video.into(), media.into()))
}

impl Decoder {
    /// A pretend decoder, for the tests. With /dev/null it is one that is not there.
    #[cfg(test)]
    pub fn at(path: &Path, profiles: &[(i32, u8)]) -> Decoder {
        Decoder {
            video: path.into(),
            media: path.into(),
            profiles: profiles.to_vec(),
        }
    }

    /// The first decoder that takes one of our formats, among the files this process may open.
    /// `VIDEO_TRANSLATOR_FILES` is for tests on a computer that also has a camera: it names the
    /// one pair to look at, and nothing else is opened then, not even to ask what it is.
    pub fn find() -> Option<Decoder> {
        let (videos, medias) = match std::env::var_os("VIDEO_TRANSLATOR_FILES") {
            Some(named) => {
                let Some((video, media)) = named.to_str().and_then(pair) else {
                    say(format_args!(
                        "VIDEO_TRANSLATOR_FILES is not VIDEO:MEDIA: {named:?}"
                    ));
                    return None;
                };
                (vec![video], vec![media])
            }
            None => (all("video"), all("media")),
        };
        Decoder::first(videos, medias)
    }

    fn first(videos: Vec<PathBuf>, medias: Vec<PathBuf>) -> Option<Decoder> {
        videos.into_iter().find_map(|video| {
            let offered = Video::open(&video).ok()?.formats(Side::Film);
            let tried: Vec<Film> = KINDS
                .iter()
                .filter(|kind| offered.contains(&kind.pixel_format))
                .flat_map(|kind| kind.profiles)
                .flat_map(|(profile, depths)| depths.iter().map(|depth| (*profile, *depth)))
                .map(|(profile, depth)| Film {
                    profile,
                    width: 1280,
                    height: 720,
                    depth,
                })
                .collect();
            if tried.is_empty() {
                return None;
            }
            medias.iter().find_map(|path| {
                let media = Media::open(path).ok()?;
                let opens = |film: &&Film| open(&video, Some(&media), film).is_ok();
                let profiles = whole(tried.iter().filter(opens).map(|it| (it.profile, it.depth)));
                let found = || Decoder {
                    video: video.clone(),
                    media: path.clone(),
                    profiles: profiles.clone(),
                };
                say(format_args!(
                    "{} with {}: profiles and depths {profiles:?}",
                    video.display(),
                    path.display()
                ));
                (!profiles.is_empty()).then(found)
            })
        })
    }

    pub fn open(&self, film: &Film) -> Result<Opened, Refusal> {
        open(&self.video, None, film)
            .inspect_err(|refusal| say(format_args!("{film:?} is refused: {refusal:?}")))
    }

    pub fn media(&self) -> std::io::Result<Media> {
        Media::open(&self.media)
    }

    /// Memory for one picture before anyone knows which film will fill it: as large as the most that
    /// the decoder wants for it, over the profiles we offer. The film itself is held against its own
    /// layout later, so one that fits is enough.
    pub fn any_picture(&self, width: u32, height: u32, depth: u8) -> Result<Picture, Refusal> {
        let profiles = self.profiles.iter().filter(|(_, it)| *it == depth);
        let opened = profiles.map(|(profile, _)| {
            self.open(&Film {
                profile: *profile,
                width,
                height,
                depth,
            })
        });
        let largest = opened.filter_map(Result::ok).max_by_key(|it| it.layout.size);
        Picture::made_by(largest.ok_or(Refusal::Size)?, depth)
    }

    /// Memory for one picture of a film.
    pub fn picture(&self, film: &Film) -> Result<Picture, Refusal> {
        Picture::made_by(self.open(film)?, film.depth)
    }
}

/// One picture's memory. The player, the graphics chip and the decoder share it by its file.
pub struct Picture {
    file: OwnedFd,
    pub layout: Layout,
    pub depth: u8,
    seen: Mutex<Option<Arc<Mapped>>>,
}

impl Picture {
    /// The decoder makes the memory and is closed again. The memory stays for as long as somebody
    /// holds its file.
    fn made_by(decoder: Opened, depth: u8) -> Result<Picture, Refusal> {
        let Opened { video, layout, .. } = decoder;
        if video.reserve(Side::Pictures, Memory::Own, 1).map_err(failed)? == 0 {
            return Err(Refusal::Decoder("memory for a picture"));
        }
        Ok(Picture {
            file: video.export(0).map_err(failed)?,
            layout,
            depth,
            seen: Mutex::new(None),
        })
    }

    pub fn file(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }

    /// Where the colour starts: after all rows of brightness, the decoder's padding too.
    pub fn colour_at(&self) -> u32 {
        self.layout.pitch * self.layout.height
    }

    /// The memory for the processor to look at.
    pub fn map(&self) -> std::io::Result<Arc<Mapped>> {
        let mut seen = self.seen.lock().unwrap_or_else(|it| it.into_inner());
        if let Some(map) = &*seen {
            return Ok(map.clone());
        }
        let map = Arc::new(Mapped::picture(self.file(), self.layout.size as usize)?);
        *seen = Some(map.clone());
        Ok(map)
    }

    /// Copies the rows of a part of the picture, brightness first, then colour, without padding
    /// but for what `pitch` asks. False if the part is not inside the picture or `to` is too small.
    pub fn copy_out(&self, part: Part, to: &Shared, pitch: usize, colour_at: usize) -> std::io::Result<bool> {
        let sample = if self.depth > 8 { 2 } else { 1 };
        let Part { x, y, width, height } = part;
        let is_inside = x.checked_add(width).is_some_and(|it| it <= self.layout.width)
            && y.checked_add(height).is_some_and(|it| it <= self.layout.height);
        // Colour is shared by pairs of columns and rows.
        if !is_inside || x % 2 != 0 || y % 2 != 0 {
            return Ok(false);
        }
        let row = width.next_multiple_of(2) as usize * sample;
        let from = self.layout.pitch as usize;
        let map = self.map()?;
        sync(self.file(), true)?;
        let planes = [
            (0, y as usize, height as usize, 0),
            (
                self.colour_at() as usize,
                y as usize / 2,
                height.div_ceil(2) as usize,
                colour_at,
            ),
        ];
        let is_copied = planes.iter().all(|(plane, first, rows, out)| {
            (0..*rows).all(|at| {
                map.copy_to(
                    plane + (first + at) * from + x as usize * sample,
                    to,
                    out + at * pitch,
                    row,
                )
            })
        });
        sync(self.file(), false)?;
        Ok(is_copied)
    }
}

/// A part of a picture, in samples.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::border::pretend::Pretend;
    use crate::border::va_abi::{PROFILE_HEVC_MAIN, PROFILE_HEVC_MAIN10};

    #[test]
    fn a_profile_is_offered_with_all_its_depths_or_not_at_all() {
        let all = [
            (PROFILE_HEVC_MAIN, 8),
            (PROFILE_HEVC_MAIN10, 8),
            (PROFILE_HEVC_MAIN10, 10),
        ];
        assert_eq!(whole(all.into_iter()), all);
        assert_eq!(whole(all[..2].iter().copied()), all[..1]);
        assert_eq!(whole(all[1..].iter().copied()), all[1..]);
    }

    #[test]
    fn a_device_without_our_formats_is_asked_for_nothing_else() {
        let camera = Pretend::new(Default::default());
        camera.plan().pixel_formats.clear();
        let path = || vec![camera.path.clone()];
        assert!(Decoder::first(path(), path()).is_none());
        assert_eq!(camera.plan().media, 0);
    }

    #[test]
    fn ten_bits_get_more_room_than_eight() {
        let pretend = Pretend::new(Default::default());
        let decoder = Decoder::at(&pretend.path, &[]);
        let room = |profile, width, height, depth| {
            let film = Film {
                profile,
                width,
                height,
                depth,
            };
            // Refused for its controls, after it was asked for the room.
            assert!(decoder.open(&film).is_err());
            pretend.plan().asked_room
        };
        assert_eq!(room(PROFILE_HEVC_MAIN, 1920, 1080, 8), 1920 * 1080 * 3 / 2);
        assert_eq!(room(PROFILE_HEVC_MAIN10, 1920, 1080, 10), 1920 * 1080 * 15 / 8);
        assert_eq!(room(PROFILE_HEVC_MAIN10, 128, 128, 10), LEAST_DATA);
    }

    #[test]
    fn a_layout_has_room_for_every_row() {
        let film = |depth| Film {
            profile: PROFILE_HEVC_MAIN,
            width: 1919,
            height: 1081,
            depth,
        };
        let layout = Layout {
            width: 1920,
            height: 1081,
            pitch: 1920,
            // 1,081 rows of brightness and 541 of colour.
            size: 1920 * 1622,
            is_whole: true,
            ..Default::default()
        };
        assert!(holds(&layout, &film(8)));
        assert!(!holds(&layout, &film(10)));
        let most = u32::MAX;
        for wrong in [
            Layout {
                size: layout.size - 1,
                ..layout
            },
            Layout {
                width: 1919,
                ..layout
            },
            Layout {
                height: 1080,
                ..layout
            },
            Layout {
                is_whole: false,
                ..layout
            },
            Layout {
                height: most,
                pitch: most,
                size: most,
                ..layout
            },
        ] {
            assert!(!holds(&wrong, &film(8)), "{wrong:?}");
        }
    }

    #[test]
    fn a_named_pair_is_two_files_or_nothing() {
        let both = ("/dev/video3".into(), "/dev/media1".into());
        assert_eq!(pair("/dev/video3:/dev/media1"), Some(both));
        for slip in [
            "",
            ":",
            "/dev/video3",
            "/dev/video3:",
            ":/dev/media1",
            "video3:media1",
            "/a:/b:/c",
        ] {
            assert_eq!(pair(slip), None, "{slip}");
        }
    }
}
