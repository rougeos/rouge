//! Plays a raw stream through the service and measures, as the study of T2628
//! did:
//!
//!     cargo run --release --example play -- FILE FPS [SOCKET]
//!
//! FILE: H.264 (`.h264`) or H.265 (`.h265`) in Annex B with a delimiter before
//! each picture, or AAC in ADTS (`.aac`). FPS: packets a second, 0 for as fast
//! as taken (AAC at 48 kHz: 46.875). Without SOCKET the service runs in a child
//! process, so that its processor time and memory are counted apart; with it
//! the stream goes to that socket, and only the client's time is counted.

#[path = "common/client.rs"]
mod client;

use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use client::{access_units, adts_frames, Client};
use rouge_media_protocol::{Reply, Request, PACKETS_AHEAD};

fn processor(who: libc::c_int) -> (f64, i64) {
    // SAFETY: getrusage fills the struct it is given.
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: as above.
    unsafe { libc::getrusage(who, &mut u) };
    let seconds = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
    (seconds(u.ru_utime) + seconds(u.ru_stime), u.ru_maxrss as i64)
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, fps, rest @ ..] = &arguments[..] else {
        eprintln!("usage: play FILE FPS [SOCKET]");
        std::process::exit(2);
    };
    let fps: f64 = fps.parse().expect("FPS");
    let stream = std::fs::read(file).expect("FILE");
    let (codec, packets) = if file.ends_with(".aac") {
        ("aac", adts_frames(&stream))
    } else if file.ends_with(".h265") {
        ("hevc", access_units(&stream, true))
    } else {
        ("h264", access_units(&stream, false))
    };
    let (socket, child) = match rest.first() {
        Some(path) => (UnixStream::connect(path).expect("SOCKET"), None),
        None => {
            let (mine, theirs) = UnixStream::pair().unwrap();
            // SAFETY: no thread of ours exists yet; the child only serves.
            match unsafe { libc::fork() } {
                0 => {
                    drop(mine);
                    rouge_media::serve(theirs, "play", None);
                    std::process::exit(0);
                }
                pid => (mine, Some(pid)),
            }
        }
    };
    let mut c = Client::new(socket);
    let answer = c.open(codec, &[], 0, 0);
    assert!(answer.contains("version"), "{answer}");

    let (start, busy) = (Instant::now(), processor(libc::RUSAGE_SELF).0);
    let mut sent_at = vec![start; packets.len()];
    let (mut sent, mut taken, mut got) = (0, 0, 0usize);
    let mut delays = Vec::new();
    let mut eaten = 0u64;
    let mut drained = false;
    loop {
        let due = |n: usize| if fps > 0.0 { start + Duration::from_secs_f64(n as f64 / fps) } else { start };
        while sent < packets.len() && sent - taken < PACKETS_AHEAD && Instant::now() >= due(sent) {
            sent_at[sent] = Instant::now();
            assert!(c.send(&Request::Packet { pts: sent as i64, data: packets[sent].clone() }), "the service went");
            sent += 1;
        }
        if sent == packets.len() && !drained {
            c.send(&Request::Drain);
            drained = true;
        }
        let wait = if sent < packets.len() && sent - taken < PACKETS_AHEAD {
            due(sent).saturating_duration_since(Instant::now()).as_millis().min(1000) as i32
        } else {
            1000
        };
        if !c.ready(wait) {
            continue;
        }
        match c.next().expect("an answer").expect("the service") {
            Reply::Taken => taken += 1,
            Reply::Picture(p) => {
                // What a player does with it: read all of it once.
                eaten += c.pixels(&p).iter().step_by(4096).map(|&b| u64::from(b)).sum::<u64>();
                c.send(&Request::Release { pool: p.pool, slot: p.slot });
                delays.push(sent_at[p.pts as usize].elapsed().as_secs_f64() * 1000.0);
                got += 1;
            }
            Reply::Sound { pts, samples, .. } => {
                eaten += samples.iter().step_by(512).map(|&b| u64::from(b)).sum::<u64>();
                delays.push(sent_at[pts as usize].elapsed().as_secs_f64() * 1000.0);
                got += 1;
            }
            Reply::Drained => break,
            Reply::Pool { .. } => {}
            other => panic!("{other:?}"),
        }
    }
    let wall = start.elapsed().as_secs_f64();
    let mut mine = processor(libc::RUSAGE_SELF).0 - busy;
    drop(c);
    let mut memory = 0;
    if let Some(pid) = child {
        let mut status = 0;
        // SAFETY: waits for our own child.
        unsafe { libc::waitpid(pid, &mut status, 0) };
        let (theirs, rss) = processor(libc::RUSAGE_CHILDREN);
        mine += theirs;
        memory = rss / 1024;
    }
    delays.sort_by(f64::total_cmp);
    println!(
        "{file}: {got} out of {} packets, {:.1} a second, {:.3} ms of processor each ({}), packet to output {:.1} ms median, the service's peak {memory} MB (sum {eaten})",
        packets.len(),
        got as f64 / wall,
        mine * 1000.0 / got.max(1) as f64,
        if child.is_some() { "both processes" } else { "client only" },
        delays.get(delays.len() / 2).copied().unwrap_or(0.0),
    );
}
