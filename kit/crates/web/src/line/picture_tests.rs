#![cfg(target_os = "linux")]
use std::fs::File;
use std::io::{Seek, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

use super::super::message::tests::Chance;
use super::*;

fn memory(bytes: &[u8]) -> File {
    // SAFETY: a new block of memory, taken over at once.
    let mut f = unsafe { File::from_raw_fd(libc::memfd_create(c"picture".as_ptr(), libc::MFD_CLOEXEC)) };
    f.write_all(bytes).unwrap();
    f
}

fn plain(width: u32, height: u32, stride: u32) -> Picture {
    Picture { page: 1, layer: Layer::Main, picture: 1, width, height, pixels: Pixels::Memory { stride } }
}

fn card(offset: u32, stride: u32, height: u32) -> Picture {
    Picture { page: 1, layer: Layer::Main, picture: 1, width: 4, height, pixels: Pixels::Card { fourcc: FORMATS[0], modifier: PLAIN, planes: vec![Plane { offset, stride }] } }
}

fn why(answer: Result<Opened<'_>, End>) -> &'static str {
    match answer {
        Err(End::Broken(why)) => why,
        Err(_) => "another end",
        Ok(_) => "taken",
    }
}

#[test]
fn memory_is_read_whole_or_not_at_all() {
    let rows: Vec<u8> = (0..32).collect();
    let mut room = Room::default();
    assert_eq!(why(plain(25, 1, 100).open(vec![memory(&[9; 100]).into()], &mut room)), "taken");
    let Ok(Opened::Memory(read)) = plain(4, 2, 16).open(vec![memory(&rows).into()], &mut room) else { panic!() };
    assert_eq!(read, rows, "and nothing of the picture before it");
    // Wherever the engine left the file's position.
    let mut f = memory(&rows);
    f.seek(std::io::SeekFrom::Start(20)).unwrap();
    assert!(matches!(plain(4, 2, 16).open(vec![f.into()], &mut room), Ok(Opened::Memory(r)) if r == rows));
    assert_eq!(why(plain(4, 3, 16).open(vec![memory(&rows).into()], &mut room)), "a picture larger than its file");
    // Cut short after it was sent: a mapping of it would end this test with a signal.
    let f = memory(&rows);
    let sent = f.try_clone().unwrap();
    f.set_len(16).unwrap();
    assert_eq!(why(plain(4, 2, 16).open(vec![sent.into()], &mut room)), "a picture larger than its file");
}

#[test]
fn a_picture_has_files_of_its_own_kind() {
    let mut room = Room::default();
    assert_eq!(why(card(0, 16, 2).open(vec![memory(&[0; 32]).into()], &mut room)), "a picture that is no graphics card's");
    assert_eq!(why(plain(4, 2, 16).open(vec![], &mut room)), "a picture without its files");
    assert_eq!(why(card(0, 16, 2).open(vec![memory(&[0; 32]).into(), memory(&[0; 32]).into()], &mut room)), "a picture without its files");
}

#[test]
fn room_for_a_large_picture_is_given_back() {
    let mut room = Room::default();
    let mut show = |width: u32| {
        assert_eq!(why(plain(width, 1, width * 4).open(vec![memory(&vec![7; width as usize * 4]).into()], &mut room)), "taken");
        room.capacity()
    };
    let large = show(1000);
    // A page and its list, in turns.
    for _ in 0..SMALLER * 2 {
        assert_eq!((show(10), show(1000)), (large, large));
    }
    // And again, once the pictures get smaller still.
    let mut before = large;
    for width in [100, 10] {
        let after: Vec<usize> = (0..SMALLER).map(|_| show(width)).collect();
        assert!(after[SMALLER as usize - 2] == before && after[SMALLER as usize - 1] < before / 4, "{after:?}");
        before = after[SMALLER as usize - 1];
    }
}

#[test]
fn a_size_is_one_that_a_picture_can_have() {
    let size = |width: f32, height: f32, scale: f32| SurfaceSize { width, height, scale };
    assert_eq!(within(size(640.0, 480.0, 2.0)), size(640.0, 480.0, 2.0), "as it is");
    assert_eq!(within(size(640.0, 480.0, 0.9)), size(640.0, 480.0, 1.0), "an engine draws no fewer");
    for unseen in [size(0.0, 480.0, 1.0), size(640.0, 0.0, 1.0), size(-1.0, 480.0, 1.0), size(f32::NAN, 480.0, 1.0)] {
        assert_eq!(within(unseen), UNSEEN);
    }
    let widest = size(SIDE as f32, (PIXELS / SIDE) as f32, 1.0);
    assert_eq!(within(widest), widest, "as large as a picture may be, and no smaller for it");
    let mut chance = Chance(20);
    let many = (0..10_000).map(|_| [32_768, 32_768, 170].map(|most| chance.below(most) as f32 + 0.5)).map(|[w, h, s]| size(w, h, s / 10.0));
    for asked in [size(6000.0, 4500.0, 2.0), size(20_000.0, 10.0, 1.0), size(1e9, 1e9, 1e9), size(3072.5, SIDE as f32, 1.0), size(3153.5, 15_941.5, 1.2)].into_iter().chain(many) {
        let told = within(asked);
        assert_eq!(within(told), told, "both sides ask it");
        // What an engine that rounds up asks for.
        let pixels = |scale: f32| ((told.width * scale).ceil() as u32, (told.height * scale).ceil() as u32);
        let fits = |(width, height): (u32, u32)| width.max(height) <= SIDE && width * height <= PIXELS;
        let own = asked.scale.clamp(1.0, 16.0);
        if fits(pixels(own)) {
            assert_eq!(told.scale, own, "{asked:?}");
        } else {
            assert!(fits(pixels(told.scale)) && !fits(pixels(told.scale * 1.01)), "{asked:?}: {told:?}");
        }
        assert!(asked.width > 32_768.0 || (told.width, told.height) == (asked.width, asked.height), "the view is where it was");
    }
}

/// A real buffer of a graphics driver's: the kernel's virtual card, which `tests/ci/box.sh start --card`
/// puts at this place. A machine without it says so, and the check is then told as not run. In CI it is
/// there, or this fails.
#[test]
fn a_card_picture_lies_in_its_file() {
    const LENGTH: u32 = 65_536;
    let Ok(device) = File::options().read(true).write(true).open("/dev/kit-card") else {
        assert!(std::env::var_os("CI").is_none(), "no card to try with: tests/ci/box.sh start --card");
        println!("NOT RUN: no /dev/kit-card here, so no picture of a card's to try");
        return;
    };
    // `struct drm_mode_create_dumb` (drm/drm_mode.h): height, width, bits a pixel, flags; the kernel
    // fills in handle, bytes a row, and the length in two halves.
    let mut make = [64u32, 256, 32, 0, 0, 0, 0, 0];
    // SAFETY: DRM_IOCTL_MODE_CREATE_DUMB, _IOWR('d', 0xb2, 32 bytes), reads and writes `make`.
    assert_eq!(unsafe { libc::ioctl(device.as_raw_fd(), 0xc020_64b2, make.as_mut_ptr()) }, 0, "{}", std::io::Error::last_os_error());
    assert_eq!(make[5..], [1024, LENGTH, 0]);
    // `struct drm_prime_handle` (drm/drm.h): handle, flags, and the descriptor that the kernel makes.
    let mut hand = [make[4], libc::O_CLOEXEC as u32, 0];
    // SAFETY: DRM_IOCTL_PRIME_HANDLE_TO_FD, _IOWR('d', 0x2d, 12 bytes), reads and writes `hand`.
    assert_eq!(unsafe { libc::ioctl(device.as_raw_fd(), 0xc00c_642d, hand.as_mut_ptr()) }, 0, "{}", std::io::Error::last_os_error());
    // SAFETY: just made.
    let buffer = unsafe { OwnedFd::from_raw_fd(hand[2] as i32) };
    assert!(is_a_pictures(&buffer));
    let mut room = Room::default();
    let mut open = |p: Picture| why(p.open(vec![buffer.try_clone().unwrap()], &mut room));
    let larger = "a picture larger than its file";
    assert_eq!(open(card(0, 1024, 64)), "taken", "all of it");
    assert_eq!(open(card(0, 1024, 65)), larger);
    assert_eq!(open(card(1, 1024, 64)), larger);
    assert_eq!(open(card(u32::MAX, 1024, 64)), larger);
    // Rows as a maker lays them: only where they begin is known here.
    let mut own = card(LENGTH - 1, 1024, 64);
    let Pixels::Card { modifier, .. } = &mut own.pixels else { unreachable!() };
    *modifier = 1;
    assert_eq!(open(own.clone()), "taken");
    let Pixels::Card { planes, .. } = &mut own.pixels else { unreachable!() };
    planes[0].offset = LENGTH;
    assert_eq!(open(own), larger);
    assert_eq!(why(plain(256, 64, 1024).open(vec![buffer.try_clone().unwrap()], &mut room)), "a picture that is not in memory");
    assert_eq!(room.capacity(), 0, "nothing of a card's picture is read");
}
