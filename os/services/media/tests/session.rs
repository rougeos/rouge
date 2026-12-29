//! Streams against the service itself, over a socket pair, with the built
//! FFmpeg. The pictures come from our own I_PCM encoder (common/pcm.rs), whose
//! decode is the pattern itself, and from small clips of a moving test pattern
//! made by us (clips.sh).

#[path = "common/client.rs"]
mod client;
#[path = "common/pcm.rs"]
mod pcm;

use std::os::unix::net::UnixStream;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use client::{access_units, adts_frames, open_call, Client};
use rouge_media::{shut, Shares, OPENINGS, SOUND_STREAMS, VIDEO_STREAMS};
use rouge_media_protocol::{Format, Picture, Reason, Refusal, Reply, Request, NO_PTS, PACKETS_AHEAD, POOL_SLOTS};

/// What the VUI of common/pcm.rs says.
const PCM_PRIMARIES: u8 = 1;

/// The service in a thread of its own, closed as the program closes itself:
/// every stream of these tests runs under Landlock and the filter.
fn serving(theirs: UnixStream) -> JoinHandle<()> {
    serving_with(theirs, None)
}

fn serving_with(theirs: UnixStream, shares: Option<Shares>) -> JoinHandle<()> {
    std::thread::spawn(move || {
        if shut::kernel_can() {
            shut::shut_in_this_thread().expect("closing");
        }
        rouge_media::serve(theirs, "test", shares)
    })
}

fn start() -> (Client, JoinHandle<()>) {
    let (mine, theirs) = UnixStream::pair().unwrap();
    (Client::new(mine), serving(theirs))
}

fn opened(codec: &str, config: &[u8], width: u32, height: u32) -> (Client, JoinHandle<()>) {
    let (mut c, service) = start();
    assert_eq!(c.open(codec, config, width, height), r#"{"parameters":{"version":1}}"#);
    (c, service)
}

fn clip(text: &str) -> Vec<u8> {
    let text: String = text.lines().filter(|l| !l.starts_with('#')).collect();
    rouge_media::base64(&text, 1 << 20).expect("the clip's text")
}

/// FNV-1a, to hold a picture to the reference decode.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
}

#[derive(Default)]
struct Out {
    pictures: Vec<(Picture, Vec<u8>)>,
    sound: Vec<(i64, u32, u32, Vec<u8>)>,
    layouts: Vec<u64>,
    damaged: Vec<i64>,
    taken: usize,
    pools: Vec<u32>,
}

/// Sends the packets, never more than allowed ahead, releases every picture,
/// drains, and reads to `Drained`.
fn play(c: &mut Client, packets: &[Vec<u8>]) -> Out {
    let mut out = Out::default();
    let mut sent = 0;
    let mut drained = false;
    loop {
        while sent < packets.len() && sent - out.taken < PACKETS_AHEAD {
            assert!(c.send(&Request::Packet { pts: sent as i64, data: packets[sent].clone() }));
            sent += 1;
        }
        if sent == packets.len() && !drained {
            assert!(c.send(&Request::Drain));
            drained = true;
        }
        match c.next().expect("an answer in time").expect("the service is there") {
            Reply::Taken => out.taken += 1,
            Reply::Pool { pool, .. } => out.pools.push(pool),
            Reply::Picture(p) => {
                out.pictures.push((p, c.pixels(&p)));
                assert!(c.send(&Request::Release { pool: p.pool, slot: p.slot }));
            }
            Reply::Sound { pts, rate, channels, layout, samples } => {
                out.sound.push((pts, rate, channels, samples));
                out.layouts.push(layout);
            }
            Reply::Damaged { pts } => out.damaged.push(pts),
            Reply::Drained => return out,
            other => panic!("{other:?}"),
        }
    }
}

fn pcm_packets(width: u32, height: u32, count: u32) -> Vec<Vec<u8>> {
    (0..count).map(|n| pcm::packet(width, height, n)).collect()
}

#[test]
fn h264_pictures_are_the_pattern_bit_for_bit() {
    // A size that is no multiple of a block, so that cropping counts.
    let (mut c, _service) = opened("h264", &[], 100, 52);
    let out = play(&mut c, &pcm_packets(100, 52, 7));
    assert_eq!(out.taken, 7);
    assert_eq!(out.pictures.len(), 7);
    for (n, (p, pixels)) in out.pictures.iter().enumerate() {
        assert_eq!((p.width, p.height, p.format), (100, 52, Format::I420));
        assert_eq!(p.pts, n as i64);
        assert_eq!(pixels, &pcm::picture(100, 52, n as u32), "picture {n}");
        assert_eq!(p.crop, [0, 0, 100, 52]);
        assert_eq!((p.matrix, p.range, p.transfer, p.primaries, p.interlaced), (6, 1, 13, PCM_PRIMARIES, 0));
    }
    assert_eq!(out.pools.len(), 1);
    let pool = &c.pools[&out.pools[0]];
    assert!(pool.refuses_writers(), "a writable map of the pool was given");
    // SAFETY: reads the seals of our copy of the descriptor.
    let seals = unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(&pool.file), libc::F_GET_SEALS) };
    assert_eq!(seals & libc::F_SEAL_EXEC, libc::F_SEAL_EXEC, "the pool could be made a program: {seals:#x}");
    // SAFETY: asks to shrink our copy of the descriptor, which the seals refuse.
    let shrunk = unsafe { libc::ftruncate(std::os::fd::AsRawFd::as_raw_fd(&pool.file), 0) };
    assert_eq!(shrunk, -1, "the pool shrank");
}

#[test]
fn h264_with_an_avcc_and_lengths() {
    let (mut c, _service) = opened("h264", &pcm::avcc(64, 48), 64, 48);
    let packets: Vec<_> = (0..3).map(|n| pcm::avcc_packet(64, 48, n)).collect();
    let out = play(&mut c, &packets);
    let pixels: Vec<_> = out.pictures.iter().map(|p| p.1.clone()).collect();
    assert_eq!(pixels, (0..3).map(|n| pcm::picture(64, 48, n)).collect::<Vec<_>>());
}

fn reference(codec: &str, stream: &[u8], format: Format, want: &[u64]) {
    let (mut c, _service) = opened(codec, &[], 64, 48);
    let out = play(&mut c, &access_units(stream, codec == "hevc"));
    assert!(out.damaged.is_empty());
    assert!(out.pictures.iter().all(|(p, _)| (p.width, p.height, p.format) == (64, 48, format)));
    let got: Vec<u64> = out.pictures.iter().map(|p| hash(&p.1)).collect();
    assert_eq!(got, want);
}

#[test]
fn h264_b_pictures_in_order() {
    reference("h264", &clip(include_str!("clips/h264-b.h264.b64")), Format::I420, &[
        0xa12212acd7ecf9d4, 0x53556bfac0e9ca5b, 0xa3e2fefad5fca798, 0x00c7d0805da77822, 0x6b1f781a6695c601, 0x6b1f781a6695c601,
        0x6b1f781a6695c601, 0x6b1f781a6695c601, 0x6b1f781a6695c601,
    ]);
}

#[test]
fn h264_ten_bits() {
    reference("h264", &clip(include_str!("clips/h264-10.h264.b64")), Format::I420x10, &[
        0x8c736c90d1285250, 0x74180ac665ab1b60, 0x74180ac665ab1b60, 0x1694fe8acfab5d18, 0xc5298d2b73490e48, 0xaf561b8856f1e4a9,
    ]);
}

#[test]
fn hevc_pictures() {
    reference("hevc", &clip(include_str!("clips/hevc.h265.b64")), Format::I420, &[
        0x8d0389cafea29ae6, 0x0611aabf1055f1e2, 0x7e94591002f9271d, 0x97368ab7d9b0a1cc, 0xd3dc68a4f61ebefd, 0xd3dc68a4f61ebefd,
        0xd3dc68a4f61ebefd, 0xd3dc68a4f61ebefd, 0xd3dc68a4f61ebefd,
    ]);
}

#[test]
fn hevc_ten_bits() {
    reference("hevc", &clip(include_str!("clips/hevc-10.h265.b64")), Format::I420x10, &[
        0x5e92ba487ea7e644, 0x3f7ddbb4211575ad, 0x3f7ddbb4211575ad, 0x86e740d3c41bc008, 0x9db5a7451333922c, 0x74d69f9c61aaa601,
    ]);
}

/// The frequency of one channel, by its zero crossings.
fn frequency(samples: &[f32], rate: u32) -> f64 {
    let crossings = samples.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
    crossings as f64 * f64::from(rate) / (2.0 * samples.len() as f64)
}

#[test]
fn aac_in_adts_and_with_its_config() {
    let frames = adts_frames(&clip(include_str!("clips/aac.aac.b64")));
    // AudioSpecificConfig: AAC-LC, 48 kHz, two channels.
    let bare: Vec<Vec<u8>> = frames.iter().map(|f| f[7..].to_vec()).collect();
    for (config, packets) in [(&[][..], &frames), (&[0x11, 0x90][..], &bare)] {
        let (mut c, _service) = opened("aac", config, 0, 0);
        let out = play(&mut c, packets);
        assert_eq!(out.pictures.len(), 0);
        assert!(out.damaged.is_empty());
        assert_eq!(out.sound.len(), frames.len());
        let mut left = Vec::new();
        for (n, (pts, rate, channels, data)) in out.sound.iter().enumerate() {
            assert_eq!((*pts, *rate, *channels, data.len()), (n as i64, 48000, 2, 1024 * 2 * 4));
            left.extend(data.chunks_exact(8).map(|s| f32::from_le_bytes(s[..4].try_into().unwrap())));
        }
        // The first frames are the encoder's lead-in, the last its padding.
        let left = &left[4096..10240];
        let peak = left.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!((0.05..0.5).contains(&peak), "peak {peak}");
        let hz = frequency(left, 48000);
        assert!((990.0..1010.0).contains(&hz), "{hz} Hz");
    }
}

#[test]
fn a_change_of_size_keeps_the_old_pool_until_its_last_slot() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    let mut packets = pcm_packets(64, 48, 3);
    packets.extend((3..6).map(|n| pcm::packet(128, 96, n)));
    for (n, p) in packets.iter().enumerate() {
        assert!(c.send(&Request::Packet { pts: n as i64, data: p.clone() }));
    }
    assert!(c.send(&Request::Drain));
    let mut held: Vec<Picture> = Vec::new();
    let mut pools = Vec::new();
    loop {
        match c.next().unwrap().unwrap() {
            Reply::Pool { pool, slots, .. } => {
                assert_eq!(slots, POOL_SLOTS);
                pools.push(pool);
            }
            Reply::Picture(p) => held.push(p),
            Reply::Taken => {}
            Reply::Drained => break,
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(pools.len(), 2);
    assert_eq!(held.len(), 6);
    // Nothing was released: the old pool's pictures are still what they were.
    for (n, p) in held.iter().enumerate() {
        let (w, h) = if n < 3 { (64, 48) } else { (128, 96) };
        assert_eq!(c.pixels(p), pcm::picture(w, h, n as u32), "picture {n}");
    }
    // Releases of what is not held are refused and the stream goes on.
    for (pool, slot) in [(999, 0), (pools[0], 77), (held[0].pool, held[0].slot), (held[0].pool, held[0].slot)] {
        assert!(c.send(&Request::Release { pool, slot }));
    }
    for _ in 0..3 {
        assert_eq!(c.next().unwrap().unwrap(), Reply::Refused { code: Refusal::UnknownSlot });
    }
    for p in &held[1..] {
        assert!(c.send(&Request::Release { pool: p.pool, slot: p.slot }));
    }
    // The first pool went with its last slot: a release into it is unknown now.
    assert!(c.send(&Request::Release { pool: pools[0], slot: 0 }));
    assert_eq!(c.next().unwrap().unwrap(), Reply::Refused { code: Refusal::UnknownSlot });
    let again = play(&mut c, &[pcm::packet(128, 96, 9)]);
    assert_eq!(again.pictures.len(), 1);
}

/// Reads until nothing comes for half a second.
fn settle(c: &mut Client) -> Vec<Reply> {
    c.socket.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
    let mut all = Vec::new();
    while let Ok(Some(r)) = c.next() {
        all.push(r);
    }
    c.socket.set_read_timeout(Some(client::TIMEOUT)).unwrap();
    all
}

/// Reads until `is_enough` holds, then what still comes. A slow machine waits
/// longer; what must not come is what comes in the quiet after.
fn until(c: &mut Client, is_enough: impl Fn(&[Reply]) -> bool) -> Vec<Reply> {
    let mut all = Vec::new();
    while !is_enough(&all) {
        all.push(c.next().expect("an answer in time").expect("the service is there"));
    }
    all.extend(settle(c));
    all
}

fn has_pictures(count: usize) -> impl Fn(&[Reply]) -> bool {
    move |all| pictures(all).len() >= count
}

fn pictures(replies: &[Reply]) -> Vec<Picture> {
    replies.iter().filter_map(|r| if let Reply::Picture(p) = r { Some(*p) } else { None }).collect()
}

#[test]
fn a_client_that_never_releases_is_held_back() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    for (n, p) in pcm_packets(64, 48, PACKETS_AHEAD as u32).into_iter().enumerate() {
        assert!(c.send(&Request::Packet { pts: n as i64, data: p }));
    }
    let first = until(&mut c, has_pictures(POOL_SLOTS as usize));
    let held = pictures(&first);
    assert_eq!(held.len(), POOL_SLOTS as usize, "{first:?}");
    let taken = first.iter().filter(|r| **r == Reply::Taken).count();
    assert!(taken < PACKETS_AHEAD, "all packets taken with no slot free");
    // One release, one picture more.
    assert!(c.send(&Request::Release { pool: held[2].pool, slot: held[2].slot }));
    let more = until(&mut c, has_pictures(1));
    assert_eq!(pictures(&more).len(), 1);
    assert_eq!(pictures(&more)[0].slot, held[2].slot);
    assert_eq!(pictures(&more)[0].pts, POOL_SLOTS as i64);
}

#[test]
fn no_more_than_the_pools_allowed_are_held() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    let sizes = [(64, 48), (80, 48), (96, 48), (112, 48), (128, 48)];
    for (n, (w, h)) in sizes.iter().enumerate() {
        assert!(c.send(&Request::Packet { pts: n as i64, data: pcm::packet(*w, *h, n as u32) }));
    }
    assert!(c.send(&Request::Drain));
    let first = until(&mut c, has_pictures(3));
    let pools: Vec<u32> = first.iter().filter_map(|r| if let Reply::Pool { pool, .. } = r { Some(*pool) } else { None }).collect();
    assert_eq!(pools.len(), 3, "{first:?}");
    assert_eq!(pictures(&first).len(), 3);
    let p = pictures(&first)[0];
    assert!(c.send(&Request::Release { pool: p.pool, slot: p.slot }));
    let more = until(&mut c, has_pictures(1));
    assert_eq!(pictures(&more).len(), 1, "{more:?}");
    assert_eq!(c.pixels(&pictures(&more)[0]), pcm::picture(112, 48, 3));
}

#[test]
fn nothing_from_before_a_flush_follows_flushed() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    // Past what the slots hold, so that packets and a picture wait inside.
    for n in 0..14 {
        assert!(c.send(&Request::Packet { pts: n, data: pcm::packet(64, 48, n as u32) }));
    }
    let before = until(&mut c, has_pictures(6));
    assert_eq!(pictures(&before).len(), 6);
    assert!(c.send(&Request::Flush { number: 7 }));
    for p in pictures(&before) {
        assert!(c.send(&Request::Release { pool: p.pool, slot: p.slot }));
    }
    for n in 1000..1003 {
        assert!(c.send(&Request::Packet { pts: n, data: pcm::packet(64, 48, n as u32) }));
    }
    assert!(c.send(&Request::Drain));
    let (mut taken, mut flushed, mut after) = (before.iter().filter(|r| **r == Reply::Taken).count(), false, Vec::new());
    loop {
        match c.next().unwrap().unwrap() {
            Reply::Taken => taken += 1,
            Reply::Flushed { number } => {
                assert_eq!(number, 7);
                flushed = true;
            }
            Reply::Picture(p) => {
                if flushed {
                    after.push(p.pts);
                    assert_eq!(c.pixels(&p), pcm::picture(64, 48, p.pts as u32));
                }
                c.send(&Request::Release { pool: p.pool, slot: p.slot });
            }
            Reply::Drained => break,
            other => panic!("{other:?}"),
        }
    }
    assert!(flushed);
    assert_eq!(after, [1000, 1001, 1002]);
    assert_eq!(taken, 17, "one Taken for every packet, the dropped ones too");
}

#[test]
fn a_flush_drops_a_drain_that_waits() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    for n in 0..10 {
        c.send(&Request::Packet { pts: n, data: pcm::packet(64, 48, n as u32) });
    }
    c.send(&Request::Drain);
    let before = until(&mut c, has_pictures(6));
    c.send(&Request::Flush { number: 1 });
    for p in pictures(&before) {
        c.send(&Request::Release { pool: p.pool, slot: p.slot });
    }
    let after = until(&mut c, |all| all.contains(&Reply::Flushed { number: 1 }));
    assert!(!after.contains(&Reply::Drained), "{after:?}");
    assert!(after.contains(&Reply::Flushed { number: 1 }), "before {before:?}; after {after:?}");
    assert!(pictures(&after).is_empty(), "{after:?}");
}

/// Reads to the end of the connection; the service's thread must end too.
fn ends(mut c: Client, service: JoinHandle<()>) -> Vec<Reply> {
    let mut all = Vec::new();
    while let Some(r) = c.next().expect("the connection closes") {
        all.push(r);
    }
    let until = Instant::now() + client::TIMEOUT;
    while !service.is_finished() {
        assert!(Instant::now() < until, "the service did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
    service.join().expect("no panic");
    all
}

#[test]
fn packets_past_the_limit_end_the_stream() {
    let (mut c, service) = opened("h264", &[], 64, 48);
    // No release: the pictures fill the slots and the packets pile up.
    for n in 0..60 {
        if !c.send(&Request::Packet { pts: n, data: pcm::packet(64, 48, n as u32) }) {
            break;
        }
    }
    let all = ends(c, service);
    assert_eq!(all.last(), Some(&Reply::Refused { code: Refusal::TooManyPackets }), "{all:?}");
}

#[test]
fn a_client_that_leaves_in_the_middle() {
    for holds in [false, true] {
        let (mut c, service) = opened("h264", &[], 64, 48);
        for n in 0..8 {
            c.send(&Request::Packet { pts: n, data: pcm::packet(64, 48, n as u32) });
        }
        if holds {
            settle(&mut c);
        }
        // And half a message.
        std::io::Write::write_all(&mut c.socket, &[200, 0, 0, 0, 1, 2]).unwrap();
        drop(c);
        let until = Instant::now() + client::TIMEOUT;
        while !service.is_finished() {
            assert!(Instant::now() < until, "the service did not end");
            std::thread::sleep(Duration::from_millis(5));
        }
        service.join().expect("no panic");
    }
}

#[test]
fn bad_lengths_and_messages_are_refused() {
    let release_short = [3u8, 0, 0, 0, 2, 0, 0];
    let cases: [&[u8]; 6] = [
        &[0, 0, 0, 0],
        &[0xff, 0xff, 0xff, 0xff, 1],
        &[10, 0, 128, 0],             // past the longest packet
        &[1, 0, 0, 0, 99],            // no such type
        &release_short,
        &[9, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0], // a packet with no bytes
    ];
    for bytes in cases {
        let (mut c, service) = opened("h264", &[], 64, 48);
        std::io::Write::write_all(&mut c.socket, bytes).unwrap();
        let all = ends(c, service);
        assert_eq!(all, [Reply::Refused { code: Refusal::BadMessage }], "{bytes:?}");
    }
}

#[test]
fn a_damaged_packet_is_told_and_the_stream_goes_on() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    let mut broken = pcm::packet(64, 48, 1);
    let keep = broken.len() / 3;
    broken.truncate(keep);
    let packets = [pcm::packet(64, 48, 0), broken, pcm::packet(64, 48, 2)];
    let out = play(&mut c, &packets);
    assert!(!out.damaged.is_empty(), "nothing was told");
    assert_eq!(out.pictures.last().map(|p| p.1.clone()), Some(pcm::picture(64, 48, 2)));
    assert_eq!(out.taken, 3);
}

fn refused(codec: &str, stream: Vec<Vec<u8>>, reason: Reason) {
    let (mut c, service) = opened(codec, &[], 64, 48);
    for (n, data) in stream.into_iter().enumerate() {
        c.send(&Request::Packet { pts: n as i64, data });
    }
    c.send(&Request::Drain);
    let all = ends(c, service);
    assert!(all.contains(&Reply::Unsupported { reason }), "{all:?}");
    assert!(pictures(&all).is_empty() || reason == Reason::Size, "{all:?}");
}

#[test]
fn a_size_is_judged_from_the_stream_at_each_change() {
    refused("h264", vec![pcm::packet(4112, 64, 0)], Reason::Size);
    refused("h264", vec![pcm::packet(64, 4112, 0)], Reason::Size);
    refused("h264", vec![pcm::packet(2320, 2320, 0)], Reason::Size);
    // In the middle of a stream that began well.
    refused("h264", vec![pcm::packet(64, 48, 0), pcm::packet(4112, 64, 1)], Reason::Size);
    // The largest sides, both ways up, are decoded.
    for (w, h) in [(4096, 64), (64, 4096)] {
        let (mut c, _service) = opened("h264", &[], w, h);
        let out = play(&mut c, &[pcm::packet(w, h, 0)]);
        assert_eq!(out.pictures.len(), 1, "{w}x{h}");
        assert_eq!(out.pictures[0].1, pcm::picture(w, h, 0));
    }
}

#[test]
fn a_profile_is_judged_from_the_stream() {
    refused("h264", access_units(&clip(include_str!("clips/h264-444.h264.b64")), false), Reason::Profile);
}

fn answer(call: &str) -> String {
    let (mut c, service) = start();
    let answer = c.call(call).expect("an answer");
    ends(c, service);
    answer
}

#[test]
fn the_opening() {
    let unsupported = |reason: &str| format!(r#"{{"error":"com.rougeos.Media.Unsupported","parameters":{{"reason":"{reason}"}}}}"#);
    let invalid = |p: &str| format!(r#"{{"error":"org.varlink.service.InvalidParameter","parameters":{{"parameter":"{p}"}}}}"#);
    assert_eq!(answer(&open_call(1, "vp9", &[], 64, 48)), unsupported("codec"));
    assert_eq!(answer(&open_call(0, "h264", &[], 64, 48)), unsupported("version"));
    assert_eq!(answer(&open_call(1, "h264", &[], 4097, 48)), unsupported("size"));
    assert_eq!(answer(&open_call(1, "h264", &[], 2400, 2400)), unsupported("size"));
    let good = open_call(1, "h264", &[], 64, 48);
    assert_eq!(answer(&good.replace(r#""config":"""#, r#""config":"abc""#)), invalid("parameters"));
    assert_eq!(answer(&good.replace(r#","upgrade":true"#, "")), invalid("upgrade"));
    assert_eq!(answer(&good.replace(r#""width":64"#, r#""wide":64"#)), invalid("parameters"));
    assert_eq!(answer("[1]"), invalid("call"));
    assert_eq!(
        answer(r#"{"method":"com.rougeos.Media.Secret"}"#),
        r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#
    );
    // Formats, then Open, on one connection; a newer caller gets our version.
    let (mut c, _service) = start();
    assert_eq!(
        c.call(r#"{"method":"com.rougeos.Media.Formats"}"#).unwrap(),
        r#"{"parameters":{"formats":["h264","hevc","aac"],"maxHeight":2304,"maxWidth":4096,"version":1}}"#
    );
    assert_eq!(c.call(&open_call(9, "h264", &[], 64, 48)).unwrap(), r#"{"parameters":{"version":1}}"#);
    // Messages sent with the call, before its answer, are not lost.
    let (mut c, _service) = start();
    let mut both = open_call(1, "h264", &[], 64, 48).into_bytes();
    both.push(0);
    Request::Packet { pts: 5, data: pcm::packet(64, 48, 0) }.encode(&mut both);
    Request::Drain.encode(&mut both);
    std::io::Write::write_all(&mut c.socket, &both).unwrap();
    assert!(c.answer().is_some());
    let all = settle(&mut c);
    assert_eq!(pictures(&all).first().map(|p| p.pts), Some(5), "{all:?}");
}

#[test]
fn a_call_that_is_too_long_closes() {
    let (mut c, service) = start();
    let long = "x".repeat(200_000);
    let _ = std::io::Write::write_all(&mut c.socket, long.as_bytes());
    assert!(ends(c, service).is_empty());
}

#[test]
fn a_config_that_is_not_one() {
    for config in [vec![1u8, 2, 3], vec![1; 40_000], vec![0; 8]] {
        for codec in ["h264", "hevc", "aac"] {
            let (mut c, service) = start();
            let answer = c.open(codec, &config, 0, 0);
            assert!(answer.contains("version") || answer.contains("Failed"), "{answer}");
            if answer.contains("Failed") {
                ends(c, service);
                continue;
            }
            c.send(&Request::Packet { pts: 0, data: vec![0x41; 200] });
            c.send(&Request::Drain);
            // Whatever it says, it does not fall over.
            settle(&mut c);
            drop(c);
            service.join().expect("no panic");
        }
    }
}

/// Some minutes of broken streams; `FUZZ_SECONDS=300 cargo test -- --ignored`.
#[test]
#[ignore]
fn fuzz_streams() {
    let seconds: u64 = std::env::var("FUZZ_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let mut seed = std::env::var("FUZZ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9e3779b97f4a7c15u64);
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below.max(1) as u64) as usize
    };
    let clips = [
        ("h264", access_units(&clip(include_str!("clips/h264-b.h264.b64")), false)),
        ("h264", pcm_packets(64, 48, 6)),
        ("h264", pcm_packets(96, 80, 4)),
        ("hevc", access_units(&clip(include_str!("clips/hevc.h265.b64")), true)),
        ("hevc", access_units(&clip(include_str!("clips/hevc-10.h265.b64")), true)),
        ("aac", adts_frames(&clip(include_str!("clips/aac.aac.b64")))),
    ];
    let until = Instant::now() + Duration::from_secs(seconds);
    let (mut streams, mut replies) = (0u64, 0u64);
    while Instant::now() < until {
        let (codec, packets) = &clips[random(clips.len())];
        let (mut c, service) = start();
        c.open(codec, &[], 0, 0);
        c.socket.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut bytes = Vec::new();
        for _ in 0..random(30) + 1 {
            let mut data = packets[random(packets.len())].clone();
            for _ in 0..random(8) {
                match random(4) {
                    0 => {
                        let at = random(data.len());
                        data[at] ^= 1 << random(8);
                    }
                    1 => data.truncate(random(data.len()) + 1),
                    2 => {
                        let other = &clips[random(clips.len())].1;
                        let other = &other[random(other.len())];
                        let at = random(data.len());
                        data.truncate(at);
                        data.extend_from_slice(&other[random(other.len())..]);
                    }
                    _ => {
                        let at = random(data.len());
                        data.insert(at, random(256) as u8);
                    }
                }
            }
            if data.is_empty() {
                data.push(0);
            }
            match random(12) {
                0 => Request::Drain.encode(&mut bytes),
                1 => Request::Flush { number: random(9) as u32 }.encode(&mut bytes),
                2 | 3 => Request::Release { pool: random(4) as u32, slot: random(8) as u32 }.encode(&mut bytes),
                _ => Request::Packet { pts: random(1000) as i64, data }.encode(&mut bytes),
            }
        }
        // Some streams have their framing broken too.
        if random(5) == 0 {
            for _ in 0..random(4) + 1 {
                let at = random(bytes.len());
                if at < bytes.len() {
                    bytes[at] ^= 1 << random(8);
                }
            }
        }
        let _ = std::io::Write::write_all(&mut c.socket, &bytes);
        c.socket.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        while let Ok(Some(r)) = c.next() {
            replies += 1;
            if let Reply::Picture(p) = r {
                c.pixels(&p);
                c.send(&Request::Release { pool: p.pool, slot: p.slot });
            }
        }
        drop(c);
        service.join().expect("the service panicked");
        streams += 1;
    }
    println!("fuzz: {streams} streams, {replies} replies, {seconds} s");
}

#[test]
fn a_quiet_stream_has_no_time_limit_and_a_begun_message_has_one() {
    let (mine, theirs) = UnixStream::pair().unwrap();
    // The socket's limits are seen from a second handle of the service's end.
    let watch = theirs.try_clone().unwrap();
    let _service = serving(theirs);
    let mut c = Client::new(mine);
    assert!(c.open("h264", &[], 64, 48).contains("version"));
    let limits = || (watch.read_timeout().unwrap(), watch.write_timeout().unwrap());
    let comes_to = |want: (Option<Duration>, Option<Duration>)| {
        let until = Instant::now() + client::TIMEOUT;
        while limits() != want {
            assert!(Instant::now() < until, "{:?}, wanted {want:?}", limits());
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    // No packet and no picture held: nothing that ends a paused video.
    comes_to((None, None));
    let mut message = Vec::new();
    Request::Flush { number: 3 }.encode(&mut message);
    std::io::Write::write_all(&mut c.socket, &message[..3]).unwrap();
    comes_to((Some(Duration::from_secs(60)), None));
    std::io::Write::write_all(&mut c.socket, &message[3..]).unwrap();
    assert_eq!(c.next().unwrap(), Some(Reply::Flushed { number: 3 }));
    comes_to((None, None));
}

#[test]
fn the_times_are_the_callers_own_numbers() {
    for (codec, packets) in [
        ("h264", access_units(&clip(include_str!("clips/h264-b.h264.b64")), false)),
        ("hevc", access_units(&clip(include_str!("clips/hevc.h265.b64")), true)),
        ("aac", adts_frames(&clip(include_str!("clips/aac.aac.b64")))),
    ] {
        // Which packet each output is of, told by plain numbers.
        let run = |times: &[i64]| {
            let (mut c, _service) = opened(codec, &[], 0, 0);
            for (data, pts) in packets.iter().zip(times) {
                assert!(c.send(&Request::Packet { pts: *pts, data: data.clone() }));
            }
            assert!(c.send(&Request::Drain));
            let mut got = Vec::new();
            loop {
                match c.next().unwrap().unwrap() {
                    Reply::Picture(p) => {
                        got.push(p.pts);
                        assert!(c.send(&Request::Release { pool: p.pool, slot: p.slot }));
                    }
                    Reply::Sound { pts, .. } => got.push(pts),
                    Reply::Drained => return got,
                    Reply::Damaged { pts } => panic!("damaged {pts}"),
                    _ => {}
                }
            }
        };
        let count = packets.len().min(PACKETS_AHEAD);
        let packets_of: Vec<i64> = run(&(0..count as i64).collect::<Vec<_>>());
        // Backwards, twice the same, the ends of the range, and none.
        let odd = [i64::MAX, -5, NO_PTS, 7, 7, 3, 1_000_000_000_000_000_000, -1, 0, NO_PTS + 1, 2, 1];
        let times: Vec<i64> = (0..count).map(|n| odd[n % odd.len()]).collect();
        let want: Vec<i64> = packets_of.iter().map(|&n| times[n as usize]).collect();
        assert_eq!(run(&times), want, "{codec}");
    }
}

#[test]
fn interlaced_pictures_come_woven_and_say_which_field_is_first() {
    let cases: [(&str, u8, [u64; 6]); 2] = [
        (include_str!("clips/h264-tff.h264.b64"), 1, [
            0x31457015971ddc14, 0x8019b0d52b1fb534, 0x5290ffbae924a288, 0x79a9aca773434f7e, 0x1f7eef62ab458839, 0x0c78d21af35ac945,
        ]),
        (include_str!("clips/h264-bff.h264.b64"), 2, [
            0x6fbcd78a7ef19afa, 0xb39457ed3e6356b3, 0x7e29854d2c51653b, 0xea786c73c9695675, 0x1316457a256a4aef, 0xf1ea5353158f15c7,
        ]),
    ];
    for (text, field, want) in cases {
        let (mut c, _service) = opened("h264", &[], 64, 64);
        let out = play(&mut c, &access_units(&clip(text), false));
        assert!(out.pictures.iter().all(|(p, _)| (p.width, p.height) == (64, 64)));
        assert_eq!(out.pictures.iter().map(|p| p.0.interlaced).collect::<Vec<_>>(), [field; 6]);
        assert_eq!(out.pictures.iter().map(|p| hash(&p.1)).collect::<Vec<_>>(), want);
    }
}

/// The channels in the order they came, by their tone.
fn tones(out: &Out, channels: usize) -> Vec<f64> {
    let mut all = vec![Vec::new(); channels];
    for (_, _, n, data) in &out.sound {
        assert_eq!(*n as usize, channels);
        for sample in data.chunks_exact(4 * channels) {
            for (channel, s) in sample.chunks_exact(4).enumerate() {
                all[channel].push(f32::from_le_bytes(s.try_into().unwrap()));
            }
        }
    }
    all.iter().map(|c| frequency(&c[4096..8192], 48000)).collect()
}

#[test]
fn surround_comes_in_the_order_of_its_mask() {
    // The tone given to each of WAVE's positions when the clips were made.
    let tone = |bit: u32| match bit {
        0x1 => 400.0,
        0x2 => 700.0,
        0x4 => 1000.0,
        0x8 => 60.0,
        0x10 => 1600.0,
        0x20 => 2200.0,
        0x40 | 0x200 => 2800.0,
        0x80 | 0x400 => 3400.0,
        _ => panic!("no tone for {bit:#x}"),
    };
    for (text, mask) in [
        (include_str!("clips/s51.aac.b64"), 0x3fu64),
        (include_str!("clips/s71.aac.b64"), 0x63f),
        (include_str!("clips/s71w.aac.b64"), 0xff),
    ] {
        let (mut c, _service) = opened("aac", &[], 0, 0);
        let out = play(&mut c, &adts_frames(&clip(text)));
        assert!(!out.sound.is_empty() && out.layouts.iter().all(|&l| l == mask), "{:x?} for {mask:#x}", out.layouts);
        let bits: Vec<u32> = (0..18).map(|b| 1 << b).filter(|b| mask & u64::from(*b) != 0).collect();
        for (got, bit) in tones(&out, bits.len()).iter().zip(&bits) {
            assert!((got - tone(*bit)).abs() < 25.0, "{got} Hz at {bit:#x} of {mask:#x}");
        }
    }
}

/// A silent AAC-LC frame of channel configuration 7: a centre, three pairs and
/// the low frequency channel.
fn silence_of_configuration_7() -> Vec<u8> {
    let mut bits: Vec<bool> = Vec::new();
    let mut put = |value: u32, count: u32| (0..count).rev().for_each(|i| bits.push(value >> i & 1 == 1));
    // One channel's stream with no band: its gain, and all else zero.
    let channel = |put: &mut dyn FnMut(u32, u32)| {
        put(100, 8);
        put(0, 11);
        put(0, 3);
    };
    for (element, tag) in [(0, 0), (1, 0), (1, 1), (1, 2), (3, 0)] {
        put(element, 3);
        put(tag, 4);
        if element == 1 {
            put(0, 1);
            channel(&mut put);
        }
        channel(&mut put);
    }
    put(7, 3);
    bits.chunks(8).map(|c| c.iter().enumerate().fold(0, |byte, (i, &b)| byte | u8::from(b) << (7 - i))).collect()
}

#[test]
fn a_layout_is_what_the_stream_says_and_not_a_guess() {
    // AudioSpecificConfig: AAC-LC, 48 kHz, configuration 7, which the standard
    // gives as centre, front pair, outer front pair, back pair and LFE.
    let (mut c, _service) = opened("aac", &[0x11, 0xb8], 0, 0);
    let out = play(&mut c, &vec![silence_of_configuration_7(); 3]);
    assert!(out.damaged.is_empty());
    assert_eq!((out.sound[0].2, out.layouts[0]), (8, 0xff), "{:x?}", out.layouts);
}

#[test]
fn after_drained_a_flush_and_new_packets_go_on() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    let packets = access_units(&clip(include_str!("clips/h264-b.h264.b64")), false);
    let first = play(&mut c, &packets);
    for number in [1, 2] {
        assert!(c.send(&Request::Flush { number }));
        assert_eq!(c.next().unwrap().unwrap(), Reply::Flushed { number });
        // From the start again: a seek back from the end.
        let again = play(&mut c, &packets);
        assert_eq!(again.pictures.len(), first.pictures.len());
        assert!(again.pictures.iter().zip(&first.pictures).all(|(a, b)| a.1 == b.1));
    }
}

/// A folder of places of its own, removed at the end.
struct Places(std::path::PathBuf);

impl Places {
    fn new(name: &str) -> Places {
        let folder = std::env::temp_dir().join(format!("rouge-media-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        Places(folder)
    }

    /// A stream of `app` that asks for `codec`: its client, its thread and the
    /// answer to `Open`.
    fn open(&self, app: &str, codec: &str) -> (Client, JoinHandle<()>, String) {
        let (mine, theirs) = UnixStream::pair().unwrap();
        let service = serving_with(theirs, Some(Shares::open(&self.0, app).expect("the places")));
        let mut c = Client::new(mine);
        let answer = c.open(codec, &[], 0, 0);
        (c, service, answer)
    }
}

impl Drop for Places {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const BUSY: &str = r#"{"error":"com.rougeos.Media.Busy","parameters":{}}"#;
const GRANTED: &str = r#"{"parameters":{"version":1}}"#;

#[test]
fn an_app_has_its_share_and_no_more() {
    let places = Places::new("share");
    let mut held = Vec::new();
    for _ in 0..VIDEO_STREAMS {
        let (c, service, answer) = places.open("org.rouge.One", "h264");
        assert_eq!(answer, GRANTED);
        held.push((c, service));
    }
    let (c, service, answer) = places.open("org.rouge.One", "hevc");
    assert_eq!(answer, BUSY);
    ends(c, service);
    // Sound has places of its own, and another app has all of its own.
    for _ in 0..SOUND_STREAMS {
        let (c, service, answer) = places.open("org.rouge.One", "aac");
        assert_eq!(answer, GRANTED);
        held.push((c, service));
    }
    let (c, service, answer) = places.open("org.rouge.One", "aac");
    assert_eq!(answer, BUSY);
    ends(c, service);
    let (c, service, answer) = places.open("org.rouge.Two", "h264");
    assert_eq!(answer, GRANTED);
    held.push((c, service));
    for (c, service) in held {
        drop(c);
        service.join().expect("no panic");
    }
}

#[test]
fn a_stream_gives_its_place_back_however_it_ends() {
    let places = Places::new("back");
    let mut held: Vec<_> = (0..VIDEO_STREAMS - 1).map(|_| places.open("org.rouge.One", "h264")).collect();
    // Every way of ending, several times over the one place that is left.
    for round in 0..3 {
        // The client goes.
        let (c, service, answer) = places.open("org.rouge.One", "h264");
        assert_eq!(answer, GRANTED, "round {round}");
        drop(c);
        service.join().expect("no panic");
        // The client breaks the protocol.
        let (mut c, service, answer) = places.open("org.rouge.One", "h264");
        assert_eq!(answer, GRANTED, "round {round}");
        std::io::Write::write_all(&mut c.socket, &[0, 0, 0, 0]).unwrap();
        ends(c, service);
        // The stream is not one that is decoded.
        let (mut c, service, answer) = places.open("org.rouge.One", "h264");
        assert_eq!(answer, GRANTED, "round {round}");
        c.send(&Request::Packet { pts: 0, data: pcm::packet(4112, 64, 0) });
        c.send(&Request::Drain);
        ends(c, service);
        // The opening fails after the place was taken.
        let (mine, theirs) = UnixStream::pair().unwrap();
        let service = serving_with(theirs, Some(Shares::open(&places.0, "org.rouge.One").unwrap()));
        let mut c = Client::new(mine);
        let answer = c.open("hevc", &[1; 40_000], 0, 0);
        assert!(answer.contains("Failed"), "{answer}");
        ends(c, service);
    }
    let last = places.open("org.rouge.One", "h264");
    assert_eq!(last.2, GRANTED);
    held.push(last);
    for (c, service, _) in held {
        drop(c);
        service.join().expect("no panic");
    }
}

impl Places {
    /// A connection of `app` that has sent nothing.
    fn connect(&self, app: &str) -> (Client, JoinHandle<()>) {
        let (mine, theirs) = UnixStream::pair().unwrap();
        let service = serving_with(theirs, Some(Shares::open(&self.0, app).expect("the places")));
        (Client::new(mine), service)
    }

    /// `count` connections that say nothing, once each has its place.
    fn silent(&self, app: &str, count: usize) -> Vec<(Client, JoinHandle<()>)> {
        let all = (0..count).map(|_| self.connect(app)).collect();
        let until = Instant::now() + client::TIMEOUT;
        while self.openings_taken(app) != count {
            assert!(Instant::now() < until, "{} places taken", self.openings_taken(app));
            std::thread::sleep(Duration::from_millis(5));
        }
        all
    }

    fn openings_taken(&self, app: &str) -> usize {
        (0..OPENINGS)
            .filter(|n| {
                let file = std::fs::File::open(self.0.join(app).join(format!("opening.{n}")));
                file.is_ok_and(|f| f.try_lock_shared().is_err())
            })
            .count()
    }
}

#[test]
fn an_app_that_says_nothing_holds_four_places_and_no_more() {
    let places = Places::new("silent");
    let held = places.silent("org.rouge.One", OPENINGS);
    // The fifth is told without having said anything either.
    let (mut fifth, service) = places.connect("org.rouge.One");
    assert_eq!(fifth.answer().as_deref(), Some(BUSY));
    ends(fifth, service);
    // One that sends its call at once is told the same.
    let (mut sixth, service) = places.connect("org.rouge.One");
    let call = open_call(1, "h264", &[], 0, 0) + "\0";
    let _ = std::io::Write::write_all(&mut sixth.socket, call.as_bytes());
    assert_eq!(sixth.answer().as_deref(), Some(BUSY));
    ends(sixth, service);
    // Another app opens a stream meanwhile.
    let (c, service, answer) = places.open("org.rouge.Two", "h264");
    assert_eq!(answer, GRANTED);
    drop(c);
    service.join().expect("no panic");
    // A caller that goes without a word gives its place back.
    let mut held = held;
    let (c, service) = held.pop().unwrap();
    drop(c);
    service.join().expect("no panic");
    let (c, service, answer) = places.open("org.rouge.One", "h264");
    assert_eq!(answer, GRANTED);
    held.push((c, service));
    for (c, service) in held {
        drop(c);
        service.join().expect("no panic");
    }
}

#[test]
fn an_open_stream_holds_no_place_for_openings() {
    let places = Places::new("opened");
    // All the places for video and sound, one after another.
    let mut held: Vec<_> = (0..VIDEO_STREAMS).map(|_| places.open("org.rouge.One", "h264")).collect();
    held.extend((0..SOUND_STREAMS).map(|_| places.open("org.rouge.One", "aac")));
    assert!(held.iter().all(|h| h.2 == GRANTED));
    assert_eq!(places.openings_taken("org.rouge.One"), 0);
    // And four openings beside them: sixteen connections at the most.
    let silent = places.silent("org.rouge.One", OPENINGS);
    for (c, service, _) in held {
        drop(c);
        service.join().expect("no panic");
    }
    for (c, service) in silent {
        drop(c);
        service.join().expect("no panic");
    }
}

#[test]
fn a_second_drain_behind_packets_is_answered_too() {
    let (mut c, _service) = opened("h264", &[], 64, 48);
    let mut bytes = Vec::new();
    for n in 0..6 {
        Request::Packet { pts: n, data: pcm::packet(64, 48, n as u32) }.encode(&mut bytes);
        if n % 3 == 2 {
            Request::Drain.encode(&mut bytes);
        }
    }
    std::io::Write::write_all(&mut c.socket, &bytes).unwrap();
    let (mut drained, mut got) = (0, Vec::new());
    while drained < 2 {
        match c.next().expect("an answer in time").expect("the service is there") {
            Reply::Drained => drained += 1,
            Reply::Picture(p) => {
                got.push((drained, p.pts));
                assert!(c.send(&Request::Release { pool: p.pool, slot: p.slot }));
            }
            _ => {}
        }
    }
    assert_eq!(got, [(0, 0), (0, 1), (0, 2), (1, 3), (1, 4), (1, 5)]);
}

/// A seek away from a part that is not decoded here, before the service has
/// told of it: what follows is judged by itself.
#[test]
fn a_flush_forgets_a_refusal_not_yet_told() {
    for _ in 0..8 {
        let (mut c, _service) = opened("h264", &[], 64, 48);
        assert!(c.send(&Request::Packet { pts: 0, data: pcm::packet(4112, 64, 0) }));
        std::thread::sleep(Duration::from_millis(50));
        let mut told = settle(&mut c);
        if told.iter().any(|r| matches!(r, Reply::Unsupported { .. })) {
            continue;
        }
        assert!(c.send(&Request::Flush { number: 1 }));
        told = until(&mut c, |all| all.contains(&Reply::Flushed { number: 1 }));
        let out = play(&mut c, &[pcm::packet(64, 48, 1)]);
        assert_eq!(out.pictures.len(), 1, "{told:?}");
    }
}
