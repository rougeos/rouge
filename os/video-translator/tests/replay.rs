//! Plays recordings of films again, without a decoder: each picture must be translated, whole and slice
//! by slice. A recording holds a film's own data, so none is in the repository. The build with the
//! feature `record` makes them (README.md).
use video_translator::formats::KINDS;
use video_translator::recording::{decoder, Recording};

#[test]
#[ignore = "needs recordings: the folder in RECORDINGS"]
fn every_recorded_picture_is_translated() {
    let folder = std::env::var("RECORDINGS").expect("the folder with the recordings");
    // Every control that the kernel has for these decoders.
    let controls: Vec<u32> = (0x00a4_0900..0x00a4_0b00).collect();
    let mut count = 0;
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let film = Recording::read(&std::fs::read(&path).unwrap()).expect("a recording");
        let is_its = |profiles: &[(i32, &[u8])]| profiles.iter().any(|(it, _)| *it == film.film.profile);
        let kind = KINDS.iter().find(|it| is_its(it.profiles)).expect("a format");
        for entries in [600, 1] {
            let played = film
                .play(&mut *(kind.new)(), &decoder(&controls, entries))
                .unwrap();
            for (at, requests) in played.iter().enumerate() {
                assert!(
                    requests.is_ok(),
                    "{path:?}, picture {at}: {:?}",
                    requests.as_ref().err()
                );
            }
            count += played.len();
        }
    }
    assert!(count > 0, "no picture was recorded");
    println!("{count} pictures are translated");
}
