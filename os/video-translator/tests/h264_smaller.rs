//! A film that goes on in a smaller size, in the surfaces it had: the decoder stays open in their size
//! (README.md, "H.264: what is refused"). Needs a decoder; tests/formats/h264 runs it on the virtual one.
use std::time::Duration;
use video_translator::border::va_abi::*;
use video_translator::driver::Driver;
use video_translator::formats::Sent;

// libva's VABufferType.
const PICTURE_PARAMETERS: u32 = 0;
const MATRIX: u32 = 1;
const SLICE_PARAMETERS: u32 = 4;
const SLICE_DATA: u32 = 5;

mod start {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/start/h264.rs"));
}

/// Hands one picture over as a player does, and waits for it.
fn play(driver: &Driver, context: u32, surface: u32, sent: &Sent) {
    let buffer = |kind, bytes: &[u8]| {
        let fill = |to: &video_translator::border::plain::Shared| {
            // SAFETY: the buffer was made for this many bytes, and nobody else has it yet.
            assert!(unsafe { to.copy_in(0, bytes.as_ptr(), bytes.len()) });
        };
        driver.create_buffer(kind, bytes.len(), 1, fill).unwrap()
    };
    let mut buffers = vec![buffer(PICTURE_PARAMETERS, &sent.picture)];
    buffers.extend(sent.matrix.iter().map(|it| buffer(MATRIX, it)));
    for slice in &sent.slices {
        buffers.push(buffer(SLICE_PARAMETERS, &slice.parameters));
        buffers.push(buffer(SLICE_DATA, &slice.data));
    }
    driver.begin(context, surface).unwrap();
    driver.render(context, &buffers).unwrap();
    driver.end(context).unwrap();
    driver.wait(surface, Duration::from_secs(10)).unwrap();
}

#[test]
#[ignore = "needs a decoder"]
fn a_film_that_goes_on_smaller_in_its_surfaces_is_taken() {
    let film = start::FILM;
    let large = start::recording().pictures.remove(0).1;
    // The same first picture at half the sides: 4 by 3 macroblocks, so only its first slice.
    let mut small = large.clone();
    let width = std::mem::offset_of!(PictureParametersH264, picture_width_in_mbs_minus1);
    let height = std::mem::offset_of!(PictureParametersH264, picture_height_in_mbs_minus1);
    small.picture[width..width + 2].copy_from_slice(&3u16.to_le_bytes());
    small.picture[height..height + 2].copy_from_slice(&2u16.to_le_bytes());
    small.slices.truncate(1);

    let driver = Driver::new().expect("a decoder");
    let config = driver.create_config(film.profile, &[film.depth]).unwrap();
    let surfaces = driver
        .create_surfaces(film.width, film.height, film.depth, 3)
        .unwrap();
    let context = driver
        .create_context(config, film.width, film.height, &surfaces)
        .unwrap();
    for (surface, sent) in surfaces.iter().zip([&large, &small, &large]) {
        play(&driver, context, *surface, sent);
    }
    driver.destroy_context(context).unwrap();
}
