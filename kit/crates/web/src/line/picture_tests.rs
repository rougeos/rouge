#![cfg(target_os = "linux")]
use std::fs::File;
use std::io::{Seek, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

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
    let mut room = vec![9; 100];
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
fn only_the_right_kind_of_file_is_read() {
    let mut room = Vec::new();
    let other = |what: &str| -> OwnedFd {
        match what {
            "a file" => File::open("/proc/self/exe").unwrap().into(),
            "a device without end" => File::open("/dev/zero").unwrap().into(),
            _ => {
                // The reading end of a pipe that nobody writes to: reading it would wait forever.
                let mut ends = [0; 2];
                // SAFETY: room for two descriptors, both taken over at once; the other one stays open.
                unsafe {
                    assert_eq!(libc::pipe(ends.as_mut_ptr()), 0);
                    std::mem::forget(OwnedFd::from_raw_fd(ends[1]));
                    OwnedFd::from_raw_fd(ends[0])
                }
            }
        }
    };
    for what in ["a file", "a device without end", "a pipe"] {
        assert_eq!(why(plain(4, 2, 16).open(vec![other(what)], &mut room)), "a picture that is not in memory", "{what}");
        assert_eq!(why(card(0, 16, 2).open(vec![other(what)], &mut room)), "a picture that is no graphics card's", "{what}");
    }
    assert_eq!(why(card(0, 16, 2).open(vec![memory(&[0; 32]).into()], &mut room)), "a picture that is no graphics card's", "memory");
    assert_eq!(why(plain(4, 2, 16).open(vec![], &mut room)), "a picture without its files");
    assert_eq!(why(card(0, 16, 2).open(vec![memory(&[0; 32]).into(), memory(&[0; 32]).into()], &mut room)), "a picture without its files");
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
    let mut room = Vec::new();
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
    assert!(room.is_empty(), "nothing of a card's picture is read");
}
