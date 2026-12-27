//! The border between the common part and the formats: one file a format, and nothing in it but
//! turning what the player sent into what the kernel wants. No handle, no buffer and no unsafe
//! code crosses it, so a format is tested with bytes alone.
#![forbid(unsafe_code)]

use crate::border::kernel_abi::{H264_PROFILE, HEVC_PROFILE, PIX_H264_SLICE, PIX_HEVC_SLICE};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub mod h264;
pub mod hevc;

/// A format that we translate.
pub struct Kind {
    /// V4L2's name of the format's data.
    pub pixel_format: u32,
    /// libva's profiles of it, each with the depths its films may have.
    pub profiles: &'static [(i32, &'static [u8])],
    /// The kernel's menus, outside the controls for stateless decoders, that the format wants to
    /// ask with `Abilities::takes`: the one that lists the decoder's profiles.
    pub menus: &'static [u32],
    pub new: fn() -> Box<dyn Format>,
}

/// Every format, one line each.
pub static KINDS: &[Kind] = &[
    Kind {
        pixel_format: PIX_HEVC_SLICE,
        profiles: hevc::PROFILES,
        menus: &[HEVC_PROFILE],
        new: || Box::new(hevc::Hevc::default()),
    },
    Kind {
        pixel_format: PIX_H264_SLICE,
        profiles: h264::PROFILES,
        menus: &[H264_PROFILE],
        new: || Box::new(h264::H264::default()),
    },
];

/// One film's translator for one format. It may remember what earlier pictures told it.
pub trait Format: Send {
    /// Before the first picture: the settings that open the decoder, or a refusal. A player that
    /// is refused here goes on with the processor; one that is refused later may show nothing.
    ///
    /// Among the settings is a sequence made from the film's size and depth alone, as plain as the
    /// format allows. The decoder chooses its pictures' layout by it, and refuses it now if the
    /// film is beyond it. It is asked for surfaces too, before there is a film.
    fn start(&mut self, decoder: &Abilities, film: &Film) -> Result<Opening, Refusal>;

    /// The size that a picture's own parameters state, if they are whole. It may be a little larger
    /// than what the player opened: 1088 rows for a film that shows 1080.
    fn size(&self, _sent: &Sent) -> Option<(u32, u32)> {
        None
    }

    /// One picture as the player sent it, as one or more requests for the kernel.
    fn picture(&mut self, sent: &Sent, references: &References) -> Result<Vec<Request>, Fault>;
}

/// What the player said when it opened the decoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Film {
    /// libva's number of the profile (`VAProfile`).
    pub profile: i32,
    pub width: u32,
    pub height: u32,
    /// Bits a sample.
    pub depth: u8,
}

/// The most samples in a picture, by HEVC's level 6.2 (H.265, table A.8): 8192 x 4352, or a long strip,
/// whose side may be the root of eight times that (A.4.1).
pub const MOST_SAMPLES: u32 = 35_651_584;
pub const LONGEST_SIDE: u32 = 16_888;

impl Film {
    /// Holds the size against our own limits, before the kernel hears of it.
    pub fn check(&self) -> Result<(), Refusal> {
        let sides = 1..=LONGEST_SIDE;
        let is_sane = sides.contains(&self.width)
            && sides.contains(&self.height)
            && self.width * self.height <= MOST_SAMPLES;
        is_sane.then_some(()).ok_or(Refusal::Size)
    }
}

/// The decoder's controls, as the kernel listed them when the device was opened.
#[derive(Clone, Debug, Default)]
pub struct Abilities {
    pub controls: BTreeMap<u32, Ability>,
    /// The bytes of compressed data that one of its buffers holds. A format keeps it for `fits`.
    pub room: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Ability {
    pub minimum: i64,
    pub maximum: i64,
    /// For a control that is a choice: the values the decoder takes.
    pub choices: Vec<i64>,
    /// For an array: the most entries it takes. 1 for all others.
    pub entries: u32,
}

impl Abilities {
    pub fn has(&self, control: u32) -> bool {
        self.controls.contains_key(&control)
    }
    pub fn offers(&self, control: u32, choice: i64) -> bool {
        self.controls
            .get(&control)
            .is_some_and(|it| it.choices.contains(&choice))
    }
    /// Whether a menu that the format named in its `Kind` has this choice; `None` if the decoder
    /// has no such menu and so does not say.
    pub fn takes(&self, menu: u32, choice: i64) -> Option<bool> {
        self.has(menu).then(|| self.offers(menu, choice))
    }
    pub fn entries(&self, control: u32) -> usize {
        self.controls.get(&control).map_or(0, |it| it.entries as usize)
    }
}

/// What opens the decoder for a film.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// How data is handed over: the same for the whole film, and set on the decoder only.
    pub ways: Vec<Control>,
    /// A sequence made from the film's size and depth. Later each picture's request has one too.
    pub sequence: Control,
}

/// One of the kernel's controls and its bytes (`border::plain::bytes`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub id: u32,
    pub value: Vec<u8>,
}

/// One picture's bytes, all of them from the film or from the player: nothing in them is checked.
#[derive(Clone, Debug, Default)]
pub struct Sent {
    /// libva's picture parameters for the format.
    pub picture: Vec<u8>,
    /// libva's matrices, if the player sent any.
    pub matrix: Option<Vec<u8>>,
    pub slices: Vec<Slice>,
}

#[derive(Clone, Debug)]
pub struct Slice {
    /// libva's slice parameters for the format.
    pub parameters: Vec<u8>,
    /// The buffer they point into, which slices may share. Offsets and sizes in the parameters are
    /// not checked.
    pub data: Arc<[u8]>,
}

/// The timestamp by which the kernel knows each picture that was decoded.
#[derive(Clone, Debug, Default)]
pub struct References {
    decoded: BTreeMap<u32, u64>,
    asked: RefCell<BTreeSet<u32>>,
}

impl References {
    pub fn new(decoded: impl IntoIterator<Item = (u32, u64)>) -> Self {
        References {
            decoded: decoded.into_iter().collect(),
            asked: RefCell::default(),
        }
    }
    /// `None` for a surface that was never decoded: a broken film, or one entered in the middle.
    ///
    /// Ask for every picture that the player lists, also those that only a later one refers to:
    /// what was not asked for may lose its place in the decoder.
    pub fn timestamp(&self, surface: u32) -> Option<u64> {
        self.asked.borrow_mut().insert(surface);
        self.decoded.get(&surface).copied()
    }
    /// The surfaces that were asked for.
    pub fn asked(self) -> BTreeSet<u32> {
        self.asked.into_inner()
    }
}

/// Whether a picture's compressed data, in pieces of these sizes, has room in a buffer of the
/// decoder's. A format asks before it copies the first piece, for all of the picture's slices with
/// what it puts before each, also where they go one by one: the slices of a broken film may all name
/// the same bytes, and their copies would fill the computer's memory.
pub fn fits(sizes: impl IntoIterator<Item = usize>, room: usize) -> Result<(), Fault> {
    let all = sizes.into_iter().fold(0, usize::saturating_add);
    (all <= room)
        .then_some(())
        .ok_or(Fault::Broken("more data than a picture has room for"))
}

/// One request: the controls and the compressed data that go to the kernel together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub controls: Vec<Control>,
    pub data: Vec<u8>,
    /// Another request for the same picture follows.
    pub is_continued: bool,
}

/// Why a film is not taken. The player hears of it before the first picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Profile,
    Size,
    /// The decoder lacks a control, or a choice of one, that the format cannot do without.
    Decoder(&'static str),
}

/// Why one picture is not decoded. The film goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A structure or a header is cut short or says what cannot be.
    Broken(&'static str),
    /// A tool of the format that the decoder's controls cannot carry.
    NotOffered(&'static str),
    /// It needs a picture that was never decoded, and none can stand in.
    Reference,
}

impl From<crate::bits::Broken> for Fault {
    fn from(_: crate::bits::Broken) -> Self {
        Fault::Broken("a slice's header")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_over_the_same_bytes_count_each_time() {
        let mebibyte = 1 << 20;
        assert_eq!(fits([mebibyte], mebibyte), Ok(()));
        assert!(fits([mebibyte, 1], mebibyte).is_err());
        assert!(fits(vec![mebibyte; 1000], 107 * mebibyte).is_err());
        assert!(fits([usize::MAX, 2], usize::MAX - 1).is_err());
    }
}
