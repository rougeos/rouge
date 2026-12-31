//! What a volume's position means: the one code of it, for this helper (sound.rs) and for the
//! compositor's keys (desktop/compositor/src/volume.rs, which includes this file by its path; so it
//! needs the standard library and nothing else). A **position** is what a slider shows, 0 to 1 (above 1
//! amplifies, on the cube). A **gain** is what the sound server keeps, linear.
//!
//! **The curve is macOS's** (T2922), on every output: with `range` the dB that the output's volume
//! reaches over, dB = -range × (1 - position^e), where e is a half (the square root) for a range over
//! 30 dB and 1 (a straight line in dB) up to 30. Position 0 is silent: gain 0, not the range's lowest.
//! One case keeps the cube, gain = position³: Bluetooth with the headset's own volume, where the
//! server sends the cube root of the gain as the headset's step, so that the step is the position, as
//! on a Mac.
//!
//! The range is the card's own control's, read from ALSA's control device (questions answered from the
//! kernel's memory, read only): the sound server does not say it. Where it is not known (software
//! volume, several controls, anything odd) it is `UNKNOWN_DB`. A USB device is not trusted.

use std::{sync::mpsc, thread, time::Duration};

/// The range taken where none can be read: what the built-in speakers of a Mac report (measured on
/// an Apple Silicon laptop, T2922: -63.5 to 0 dB, with the square root). Also the widest taken from a
/// control: wider, the curve gets quieter and quieter at a quarter, which is our choice to stop and not
/// macOS's.
const UNKNOWN_DB: f64 = 63.5;
/// A narrower range than this is not believed.
const NARROWEST_DB: f64 = 10.0;
/// Up to this range the curve is a straight line in dB, above it the square root.
const STRAIGHT_UP_TO_DB: f64 = 30.0;
/// The square root's exponent.
const ROOT: f64 = 0.5;

/// The position of a gain that is below the curve's lowest: not silent, so not 0.
const FAINT: f64 = 0.001;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// macOS's, over this many dB.
    Mac(f64),
    /// The server's own scale, which is the headset's step over Bluetooth.
    Cube,
}

impl Default for Curve {
    fn default() -> Self {
        Self::Mac(UNKNOWN_DB)
    }
}

impl Curve {
    /// The curve of a control that reaches over `db`, or of one that says nothing.
    pub fn of_range(db: Option<f64>) -> Self {
        match db {
            Some(db) if (NARROWEST_DB..=UNKNOWN_DB).contains(&db) => Self::Mac(db),
            _ => Self::default(),
        }
    }

    fn exponent(range: f64) -> f64 {
        if range > STRAIGHT_UP_TO_DB { ROOT } else { 1.0 }
    }

    /// 0 is silent and 1 is 0 dB on every curve; above 1 is the cube's on every curve.
    pub fn gain(self, position: f64) -> f64 {
        match self {
            Self::Mac(range) if position > 0.0 && position < 1.0 => 10f64.powf(-range * (1.0 - position.powf(Self::exponent(range))) / 20.0),
            _ => position.max(0.0).powi(3),
        }
    }

    pub fn position(self, gain: f64) -> f64 {
        match self {
            Self::Mac(range) if gain > 0.0 && gain < 1.0 => {
                let left = 1.0 + 20.0 * gain.log10() / range;
                left.max(0.0).powf(1.0 / Self::exponent(range)).max(FAINT)
            }
            _ => gain.max(0.0).cbrt(),
        }
    }
}

/// The longest wait for a card's answer. The kernel answers from memory; a card that is going away
/// may hold its lock, and nobody waits on it.
const ANSWER_LIMIT: Duration = Duration::from_millis(200);
/// The most cards Linux has (`SNDRV_CARDS`).
const MOST_CARDS: u32 = 32;
/// The most controls a card is read with; one with more is not a plain case.
const MOST_CONTROLS: u32 = 256;
/// The `TLV` of a control that says its lowest and highest dB (`SNDRV_CTL_TLVT_DB_MINMAX`), which the
/// kernel's USB sound driver gives.
const DB_MINMAX: u32 = 4;

/// What is read of a card: its mixer's controls (number and name), and a control's `TLV` words.
pub trait Controls {
    fn list(&self) -> Option<Vec<(u32, String)>>;
    fn tlv(&self, control: u32) -> Option<Vec<u32>>;
}

/// The range, in dB, of the card's one volume of playing. None where there is not exactly one (a
/// microphone's own loudness in the speakers does not count), or it does not say a plain range.
pub fn range_of(card: &impl Controls) -> Option<f64> {
    let controls = card.list()?;
    let mut volumes = controls.iter().filter(|(_, name)| {
        name.ends_with(" Playback Volume") && !["Mic", "Sidetone"].iter().any(|other| name.starts_with(other))
    });
    let (control, _) = volumes.next()?;
    if volumes.next().is_some() {
        return None;
    }
    let tlv = card.tlv(*control)?;
    let &[DB_MINMAX, 8, lowest, highest, ..] = tlv.as_slice() else { return None };
    // Hundredths of a dB, signed.
    let range = i64::from(highest as i32) - i64::from(lowest as i32);
    (range > 0).then(|| range as f64 / 100.0)
}

/// The curve of the sound card of this number.
pub fn curve_of_card(card: u32) -> Curve {
    if card >= MOST_CARDS {
        return Curve::default();
    }
    let (tell, told) = mpsc::channel();
    let asked = thread::Builder::new().name("card-range".into()).spawn(move || {
        let _ = tell.send(device::Card::open(card).and_then(|c| range_of(&c)));
    });
    Curve::of_range(asked.ok().and_then(|_| told.recv_timeout(ANSWER_LIMIT).ok()).flatten())
}

#[cfg(target_os = "linux")]
mod device {
    use std::{ffi::c_void, fs::File, os::fd::AsRawFd};

    use super::{Controls, MOST_CONTROLS};

    /// `struct snd_ctl_elem_id` (sound/asound.h).
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Id {
        numid: u32,
        iface: i32,
        device: u32,
        subdevice: u32,
        name: [u8; 44],
        index: u32,
    }

    /// `struct snd_ctl_elem_list`.
    #[repr(C)]
    struct List {
        offset: u32,
        space: u32,
        used: u32,
        count: u32,
        ids: *mut Id,
        reserved: [u8; 50],
    }

    /// `struct snd_ctl_tlv` with room for its words.
    #[repr(C)]
    struct Tlv {
        numid: u32,
        length: u32,
        words: [u32; 32],
    }

    /// `_IOWR('U', number, size)`; the size of a `snd_ctl_tlv` is its two words before the room.
    const fn question(number: u32, size: usize) -> u64 {
        (3 << 30) | ((size as u64) << 16) | ((b'U' as u64) << 8) | number as u64
    }
    const LIST: u64 = question(0x10, size_of::<List>());
    const TLV_READ: u64 = question(0x1a, 8);
    /// `SNDRV_CTL_ELEM_IFACE_MIXER`.
    const MIXER: i32 = 2;

    #[cfg(target_env = "musl")]
    type Request = std::ffi::c_int;
    #[cfg(not(target_env = "musl"))]
    type Request = std::ffi::c_ulong;

    unsafe extern "C" {
        fn ioctl(fd: std::ffi::c_int, request: Request, ...) -> std::ffi::c_int;
    }

    pub struct Card(File);

    impl Card {
        pub fn open(card: u32) -> Option<Self> {
            File::open(format!("/dev/snd/controlC{card}")).ok().map(Self)
        }

        fn ask(&self, request: u64, data: *mut c_void) -> bool {
            // SAFETY: each caller gives the struct that its request is made for, alive for the call.
            unsafe { ioctl(self.0.as_raw_fd(), request as Request, data) == 0 }
        }
    }

    impl Controls for Card {
        fn list(&self) -> Option<Vec<(u32, String)>> {
            let empty = Id { numid: 0, iface: 0, device: 0, subdevice: 0, name: [0; 44], index: 0 };
            let mut ids = vec![empty; MOST_CONTROLS as usize];
            let mut list = List { offset: 0, space: MOST_CONTROLS, used: 0, count: 0, ids: ids.as_mut_ptr(), reserved: [0; 50] };
            // (The kernel writes `space` ids at most.)
            if !self.ask(LIST, (&raw mut list).cast()) || list.count > MOST_CONTROLS {
                return None;
            }
            ids.truncate(list.used as usize);
            Some(ids.iter().filter(|id| id.iface == MIXER).map(|id| {
                let end = id.name.iter().position(|&b| b == 0).unwrap_or(id.name.len());
                (id.numid, String::from_utf8_lossy(&id.name[..end]).into_owned())
            }).collect())
        }

        fn tlv(&self, control: u32) -> Option<Vec<u32>> {
            let mut tlv = Tlv { numid: control, length: size_of::<[u32; 32]>() as u32, words: [0; 32] };
            // (The kernel writes `length` bytes at most, and fails where they do not fit.)
            self.ask(TLV_READ, (&raw mut tlv).cast()).then(|| tlv.words.to_vec())
        }
    }

    #[cfg(test)]
    mod tests {
        /// The numbers and the sizes of `sound/asound.h` on a 64-bit computer.
        #[test]
        fn the_questions_are_the_kernels() {
            assert_eq!((size_of::<super::Id>(), size_of::<super::List>()), (64, 80));
            assert_eq!((super::LIST, super::TLV_READ), (0xc050_5510, 0xc008_551a));
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod device {
    pub struct Card;

    impl Card {
        pub fn open(_: u32) -> Option<Self> {
            None
        }
    }

    impl super::Controls for Card {
        fn list(&self) -> Option<Vec<(u32, String)>> {
            None
        }
        fn tlv(&self, _: u32) -> Option<Vec<u32>> {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(gain: f64) -> f64 {
        20.0 * gain.log10()
    }

    const CURVES: [Curve; 6] = [Curve::Cube, Curve::Mac(10.0), Curve::Mac(25.0), Curve::Mac(30.0), Curve::Mac(45.0), Curve::Mac(63.5)];

    #[test]
    fn a_position_is_these_decibels() {
        // position, the cube, 25 (straight), 45, 63.5
        for (position, cube, short, usb, mac) in [
            (0.01, -120.0, -24.75, -40.5, -57.15),
            (0.05, -78.06, -23.75, -34.94, -49.30),
            (0.10, -60.0, -22.5, -30.77, -43.42),
            (0.25, -36.12, -18.75, -22.5, -31.75),
            (0.50, -18.06, -12.5, -13.18, -18.60),
            (1.0, 0.0, 0.0, 0.0, 0.0),
        ] {
            for (curve, want) in [(Curve::Cube, cube), (Curve::Mac(25.0), short), (Curve::Mac(45.0), usb), (Curve::Mac(63.5), mac)] {
                assert!((db(curve.gain(position)) - want).abs() < 0.01, "{curve:?} at {position}: {}", db(curve.gain(position)));
            }
        }
        // What the Mac's own speakers said of themselves (dB to position).
        for (said, position) in [(-47.625, 0.0625), (-31.75, 0.25), (-18.599, 0.5), (-12.5, 0.645), (-6.0, 0.82)] {
            let got = Curve::default().position(10f64.powf(said / 20.0));
            assert!((got - position).abs() < 0.0005, "{said}: {got}");
        }
    }

    #[test]
    fn what_is_shown_is_what_was_set() {
        for curve in CURVES {
            assert_eq!((curve.gain(0.0), curve.position(0.0)), (0.0, 0.0), "0 is silent");
            assert_eq!((curve.gain(1.0), curve.position(1.0)), (1.0, 1.0));
            assert!(curve.gain(1.0 / 16.0) > 0.0, "a step up from silence is the lowest step");
            for step in 1..=1500 {
                let position = f64::from(step) / 1000.0;
                // The server keeps a float of 32 bits, and its monitor writes six decimals.
                let kept = (f64::from(curve.gain(position) as f32) * 1e6).round() / 1e6;
                if curve != Curve::Cube || position >= 0.1 {
                    assert!((curve.position(kept) - position).abs() < 0.0005, "{curve:?} at {position}: {}", curve.position(kept));
                }
                assert!(curve.gain(position) <= 1.0 || position > 1.0, "nothing is louder than the whole");
            }
        }
        // Set lower than the curve goes by another program: faint, and not silent.
        assert_eq!(Curve::Mac(45.0).position(0.001), 0.001);
        assert!((Curve::Mac(45.0).position(1.728) - 1.2).abs() < 1e-9, "above the whole, as ever");
    }

    #[test]
    fn an_unknown_or_odd_range_is_the_macs() {
        for range in [None, Some(-45.0), Some(0.0), Some(9.9), Some(63.6), Some(96.0), Some(1e7), Some(f64::NAN), Some(f64::INFINITY)] {
            assert_eq!(Curve::of_range(range), Curve::Mac(63.5), "{range:?}");
        }
        for range in [10.0, 25.0, 45.0, 63.5] {
            assert_eq!(Curve::of_range(Some(range)), Curve::Mac(range));
        }
    }

    struct Recorded(Vec<(u32, &'static str)>, Option<Vec<u32>>);

    impl Controls for Recorded {
        fn list(&self) -> Option<Vec<(u32, String)>> {
            Some(self.0.iter().map(|(n, name)| (*n, (*name).to_owned())).collect())
        }
        fn tlv(&self, control: u32) -> Option<Vec<u32>> {
            assert_eq!(control, 3);
            self.1.clone()
        }
    }

    #[test]
    fn the_range_is_read_of_the_one_volume_of_playing() {
        // The words of the measured speakers: -45.00 to 0.00 dB.
        let words = vec![4, 8, -4500i32 as u32, 0, 0, 0];
        let one = vec![(2, "PCM Playback Switch"), (3, "PCM Playback Volume")];
        assert_eq!(range_of(&Recorded(one.clone(), Some(words.clone()))), Some(45.0));
        let headset = vec![(3, "Headset Playback Volume"), (5, "Mic Playback Volume"), (6, "Mic Capture Volume")];
        assert_eq!(range_of(&Recorded(headset, Some(words.clone()))), Some(45.0));
        for several in [vec![(3, "PCM Playback Volume"), (4, "Speaker Playback Volume")], vec![(3, "PCM Playback Volume"), (4, "PCM Playback Volume")], vec![], vec![(5, "Mic Playback Volume")]] {
            assert_eq!(range_of(&Recorded(several, Some(words.clone()))), None);
        }
        for wrong in [
            None,
            Some(vec![]),
            Some(vec![4, 8, 0]),
            Some(vec![1, 8, -4500i32 as u32, 30]),
            Some(vec![5, 8, -4500i32 as u32, 0]),
            Some(vec![4, 0xffff_ffff, -4500i32 as u32, 0]),
            Some(vec![4, 8, 0, -4500i32 as u32]),
            Some(vec![4, 8, 100, 100]),
        ] {
            assert_eq!(range_of(&Recorded(one.clone(), wrong.clone())), None, "{wrong:?}");
        }
        // Absurd but well formed: a range, which no curve is for.
        let all = vec![4, 8, i32::MIN as u32, i32::MAX as u32];
        assert_eq!(Curve::of_range(range_of(&Recorded(one, Some(all)))), Curve::default());
        assert_eq!(curve_of_card(u32::MAX), Curve::default());
    }
}
