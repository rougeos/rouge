//! Plays generated clips through the player: play, pause, seek, seek while paused, the end, what is
//! refused, and closing. It needs GStreamer and `gst-launch-1.0` (tests/ci/setup-fedora.sh), and no
//! window or sound device: pictures go to a surface of its own, the sound to the player's `heard`.
//! One line a check, `ok` or `FAIL`.
#![cfg_attr(not(target_os = "linux"), allow(unused))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use kit_core::surface::{Caret, Cursor, Form, Frame, FrameHandle, Layer, Lent, Matrix, PixelShape, SurfaceHold, Turn};
    use kit_video::{Player, State};

    const FPS: usize = 25;
    const RATE: usize = 48000;
    const FRAMES: usize = 250;
    const EVERY: usize = 10;
    const WIDTH: usize = 320;
    const HEIGHT: usize = 64;

    static FAILED: AtomicUsize = AtomicUsize::new(0);
    static PASSED: AtomicUsize = AtomicUsize::new(0);

    fn check(is_ok: bool, what: impl AsRef<str>) {
        if is_ok { &PASSED } else { &FAILED }.fetch_add(1, Ordering::SeqCst);
        println!("{}{}", if is_ok { "ok    video: " } else { "FAIL  video: " }, what.as_ref());
    }

    /// A picture's own size and its form.
    type Shown = ((u32, u32), Form);

    /// What the player was seen to do.
    #[derive(Default)]
    struct Seen {
        /// When each picture was handed over, and its number.
        pictures: Vec<(Instant, usize)>,
        /// When each click in the sound fell due.
        clicks: Vec<Instant>,
        states: Vec<State>,
        /// The last picture's size and form.
        form: Option<Shown>,
    }

    #[derive(Clone, Default)]
    struct Screen(Arc<Mutex<Seen>>);

    impl SurfaceHold for Screen {
        fn present(&self, _layer: Layer, frame: Frame<'_>, _lent: Option<Lent>) {
            let now = Instant::now();
            let FrameHandle::Nv12 { luma, luma_stride, .. } = frame.handle else { return };
            // The number in eight blocks of black and white.
            let row = &luma[luma_stride as usize * (frame.height as usize / 2)..];
            let width = frame.width as usize;
            let number = (0..8).filter(|bit| row[bit * width / 8 + width / 16] > 128).map(|bit| 1 << bit).sum();
            let mut seen = self.0.lock().unwrap();
            seen.form = Some(((frame.width, frame.height), frame.form));
            seen.pictures.push((now, number));
        }
        fn popup(&self, _rect: Option<[f32; 4]>) {}
        fn cursor(&self, _cursor: Cursor) {}
        fn focus_next(&self, _forward: bool) {}
        fn caret(&self, _caret: Option<Caret>) {}
        fn clear(&self) {}
        fn stop(&self) {}
        fn end(&self) {}
    }

    impl Screen {
        fn open(&self, file: File) -> Player {
            let (states, sounds) = (self.0.clone(), self.0.clone());
            let last = Mutex::new(None::<Instant>);
            let heard = move |samples: &[f32], rate: u32| {
                let now = Instant::now();
                let mut last = last.lock().unwrap();
                for (i, sample) in samples.iter().enumerate() {
                    let at = now + Duration::from_secs_f64(i as f64 / f64::from(rate));
                    if sample.abs() > 0.3 && last.is_none_or(|last| at.saturating_duration_since(last) > Duration::from_millis(100)) {
                        *last = Some(at);
                        sounds.lock().unwrap().clicks.push(at);
                    }
                }
            };
            Player::open_heard(file, Arc::new(self.clone()), move |state| states.lock().unwrap().states.push(state), Box::new(heard)).expect("GStreamer")
        }

        fn count(&self) -> usize {
            self.0.lock().unwrap().pictures.len()
        }

        /// The numbers of the pictures since the first `from`, one for those handed over twice.
        fn since(&self, from: usize) -> Vec<usize> {
            let mut numbers: Vec<usize> = self.0.lock().unwrap().pictures[from..].iter().map(|p| p.1).collect();
            numbers.dedup();
            numbers
        }

        fn state(&self) -> State {
            self.0.lock().unwrap().states.last().copied().unwrap_or(State::Opening)
        }

        fn wait(&self, state: State) -> bool {
            let start = Instant::now();
            while self.state() != state && start.elapsed() < Duration::from_secs(20) {
                sleep(Duration::from_millis(5));
            }
            self.state() == state
        }

        /// Each click that fell due since `from` against the clicked picture nearest to it.
        fn sync(&self, from: Instant, to: Instant, what: &str) {
            let seen = self.0.lock().unwrap();
            let clicked = |at: &Instant| {
                let pictures = seen.pictures.iter().filter(|p| p.1 % EVERY == 0 && p.0 >= from && p.0 <= to);
                pictures.map(|p| millis(*at, p.0)).min_by(|a, b| a.abs().total_cmp(&b.abs()))
            };
            // Not at the stretch's edges, where the other of the two may lie outside it.
            let margin = Duration::from_millis(250);
            let apart: Vec<f64> = seen.clicks.iter().filter(|at| **at >= from + margin && **at + margin <= to).filter_map(clicked).collect();
            let low = apart.iter().copied().fold(0.0, f64::min);
            let high = apart.iter().copied().fold(0.0, f64::max);
            let half = 500.0 / FPS as f64;
            check(apart.len() >= 3 && low >= -half && high <= half, format!("{what}: {} clicks within half a picture of theirs ({low:.1} to {high:.1} ms)", apart.len()));
        }
    }

    fn millis(a: Instant, b: Instant) -> f64 {
        if a >= b { (a - b).as_secs_f64() * 1e3 } else { -(b - a).as_secs_f64() * 1e3 }
    }

    /// The libraries of the process whose names hold `part`.
    fn loaded(part: &str) -> bool {
        std::fs::read_to_string("/proc/self/maps").expect("maps").lines().any(|line| line.contains(part))
    }

    fn is_open(path: &Path) -> bool {
        let links = std::fs::read_dir("/proc/self/fd").expect("descriptors");
        links.flatten().any(|entry| std::fs::read_link(entry.path()).is_ok_and(|to| to == path))
    }

    /// In a process of its own: what makes the clips loads encoders that the player must not.
    fn launch(dir: &Path, pipeline: &str) -> bool {
        let words = pipeline.split_whitespace();
        let run = Command::new("gst-launch-1.0").arg("-q").args(words).current_dir(dir).env("GST_REGISTRY", dir.join("tools.bin")).output();
        match run {
            Ok(out) if out.status.success() => true,
            Ok(out) => {
                println!("{}", String::from_utf8_lossy(&out.stderr));
                false
            }
            Err(e) => {
                println!("gst-launch-1.0: {e}");
                false
            }
        }
    }

    /// Ten seconds of numbered pictures, with a click at every tenth.
    fn make(dir: &Path) {
        let mut pictures = File::create(dir.join("pictures")).unwrap();
        let mut sound = File::create(dir.join("sound")).unwrap();
        for n in 0..FRAMES {
            let row: Vec<u8> = (0..8).flat_map(|bit| [if n >> bit & 1 == 1 { 0xeb } else { 0x10 }; WIDTH / 8]).collect();
            pictures.write_all(&row.repeat(HEIGHT)).unwrap();
            let samples: Vec<u8> = (0..RATE / FPS)
                // 2 ms of click, at the picture's own start.
                .map(|i| if n % EVERY == 0 && i < 96 { if i / 12 % 2 == 0 { 0.9f32 } else { -0.9 } } else { 0.0 })
                .flat_map(f32::to_le_bytes)
                .collect();
            sound.write_all(&samples).unwrap();
        }
        let video = format!("filesrc location=pictures ! rawvideoparse width={WIDTH} height={HEIGHT} format=gray8 framerate={FPS}/1 ! videoconvert");
        let audio = format!("filesrc location=sound ! rawaudioparse pcm-format=f32le sample-rate={RATE} num-channels=1 ! audioconvert");
        let vp8 = "vp8enc deadline=1 keyframe-max-dist=50";
        let both = |encode: &str, hear: &str, mux: &str, name: &str| {
            assert!(launch(dir, &format!("{video} ! {encode} ! queue ! m. {audio} ! {hear} ! queue ! m. {mux} name=m ! filesink location={name}")), "BROKEN: {name} was not made");
        };
        both(vp8, "opusenc", "webmmux", "clip.webm");
        // Clips of a few pictures, each with something to say of them: after the encoder the caps say
        // what the container is to write.
        let said = |name: &str, size: &str, mux: &str, after: &str| {
            let line = format!("videotestsrc num-buffers=5 ! video/x-raw,format=I420,{size},framerate={FPS}/1 ! {after} ! {mux} ! filesink location={name}");
            assert!(launch(dir, &line), "BROKEN: {name} was not made");
        };
        let plain = |size: &str| format!("{vp8} ! capssetter replace=true caps=video/x-vp8,{size},framerate={FPS}/1");
        let named = |colorimetry: &str| format!("{vp8} ! capssetter join=true caps=video/x-vp8,colorimetry=(string){colorimetry}");
        let (small, large) = ("width=320,height=240", "width=1280,height=720");
        said("small.webm", small, "webmmux", &plain(small));
        said("large.webm", large, "webmmux", &plain(large));
        said("full709.mkv", small, "matroskamux", &named("1:3:5:1"));
        said("limited601.mkv", large, "matroskamux", &named("bt601"));
        said("wide-pixels.mkv", small, "matroskamux", &format!("{vp8} ! capssetter join=true caps=video/x-vp8,pixel-aspect-ratio=(fraction)2/1"));
        for turn in ["90", "180", "270"] {
            said(&format!("turned{turn}.mp4"), small, "mp4mux", &format!("vp9enc deadline=1 ! taginject tags=image-orientation=rotate-{turn} ! vp9parse"));
        }
        // Streams that this machine decodes and the list leaves out.
        both("jpegenc", "opusenc", "matroskamux", "jpeg.mkv");
        both(vp8, "avenc_aac", "matroskamux", "aac.mkv");
    }

    pub fn main() {
        std::thread::spawn(|| {
            sleep(Duration::from_secs(120));
            println!("FAIL  video: the check did not end in 120 s");
            std::process::exit(1);
        });
        let dir: PathBuf = std::env::temp_dir().join(format!("kit-video-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = std::fs::canonicalize(dir).unwrap();
        // The player's own start finds a machine whose plugins nobody has listed yet. And it has no sound
        // server to reach, as an app that may not play sound has none.
        // SAFETY: no other thread reads the environment yet.
        unsafe {
            std::env::set_var("GST_REGISTRY", dir.join("player.bin"));
            std::env::set_var("PULSE_SERVER", format!("unix:{}", dir.join("no-server").display()));
        }
        check(!loaded("libgst"), "no GStreamer is loaded before a video is opened");
        make(&dir);
        for name in ["jpeg.mkv", "aac.mkv"] {
            let decodes = launch(&dir, &format!("filesrc location={name} ! decodebin name=d d. ! fakesink d. ! fakesink"));
            check(decodes, format!("this GStreamer decodes {name} when nothing restricts it"));
        }
        plays(&dir);
        silent(&dir);
        formed(&dir);
        chips(&dir);
        refused(&dir);
        check(!loaded("libgstlibav") && !loaded("libavcodec"), "FFmpeg was never loaded");
        let _ = std::fs::remove_dir_all(&dir);
        let failed = FAILED.load(Ordering::SeqCst);
        println!("{} video: {failed} failed, {} passed", if failed == 0 { "PASS " } else { "FAIL " }, PASSED.load(Ordering::SeqCst));
        std::process::exit(i32::from(failed != 0));
    }

    fn plays(dir: &Path) {
        let path = dir.join("clip.webm");
        let screen = Screen::default();
        let start = Instant::now();
        let player = screen.open(File::open(&path).unwrap());
        check(screen.wait(State::Ready), format!("ready {:.0} ms after the first open of the process", start.elapsed().as_secs_f64() * 1e3));
        check(loaded("libgstreamer"), "GStreamer is loaded once a video is open");
        sleep(Duration::from_millis(300));
        check(screen.since(0) == [0], format!("opened paused on the first picture ({:?})", screen.since(0)));
        let duration = player.duration().unwrap_or(0.0);
        check((duration - 10.0).abs() < 0.1, format!("duration: {duration:.2} s"));
        check(player.size() == Some((WIDTH as u32, HEIGHT as u32)), format!("size: {:?}", player.size()));

        let playing = Instant::now();
        player.play();
        sleep(Duration::from_millis(2500));
        player.pause();
        let paused = Instant::now();
        sleep(Duration::from_millis(300));
        let (held, at) = (screen.count(), player.position().unwrap_or(-1.0));
        sleep(Duration::from_millis(800));
        let moved = player.position().unwrap_or(-1.0) - at;
        check(screen.count() == held && moved.abs() < 0.001, format!("paused: no picture and the position stays at {at:.2} s"));
        let again = Instant::now();
        player.play();
        sleep(Duration::from_millis(2000));
        let sought = Instant::now();

        // Back, while playing: an old picture is told from a new one by its number.
        let mark = screen.count();
        player.seek(1.2);
        sleep(Duration::from_millis(2000));
        let after = screen.since(mark);
        // One that was on its way when the seek was asked for may still come.
        let new = &after[after.iter().take(2).position(|n| *n == 30).unwrap_or(0)..];
        check(new.first() == Some(&30), format!("seek while playing: picture 30 comes next (got {:?})", &after[..after.len().min(4)]));
        check(new.len() > 20 && new.windows(2).all(|w| w[1] == w[0] + 1), format!("seek while playing: none of the old place follows ({} pictures)", new.len()));
        player.pause();
        let stopped = Instant::now();
        sleep(Duration::from_millis(300));

        let mark = screen.count();
        player.seek(6.0);
        sleep(Duration::from_millis(1000));
        check(screen.since(mark) == [150], format!("seek while paused: the new picture is shown, and no other ({:?})", screen.since(mark)));
        let position = player.position().unwrap_or(-1.0);
        check((position - 6.0).abs() < 0.05, format!("seek while paused: the position is {position:.2} s"));
        let mark = screen.count();
        player.play();
        sleep(Duration::from_millis(1000));
        let on = screen.since(mark);
        check(on.len() > 15 && on[0] >= 150 && on[0] <= 151 && on.windows(2).all(|w| w[1] == w[0] + 1), format!("play goes on from there ({:?})", &on[..on.len().min(3)]));

        player.seek(8.5);
        check(screen.wait(State::Ended), "the end is told");
        let last = screen.since(0).last().copied();
        check(last == Some(FRAMES - 1), format!("the last picture is number {last:?}"));
        let mark = screen.count();
        sleep(Duration::from_millis(300));
        check(screen.count() == mark, "nothing comes after the end");
        player.seek(2.0);
        check(screen.wait(State::Ready), "a seek from the end makes it ready");
        sleep(Duration::from_millis(500));
        check(screen.since(mark) == [50], format!("and shows that picture, paused ({:?})", screen.since(mark)));

        screen.sync(playing, paused, "playing");
        screen.sync(again, sought, "after the pause");
        screen.sync(sought + Duration::from_millis(100), stopped, "after the seek");

        player.play();
        sleep(Duration::from_millis(500));
        check(is_open(&path), "the file is open while the player is");
        drop(player);
        let (pictures, clicks) = (screen.count(), screen.0.lock().unwrap().clicks.len());
        sleep(Duration::from_millis(800));
        check(screen.count() == pictures && screen.0.lock().unwrap().clicks.len() == clicks, "closed while playing: no picture and no sound follows");
        check(!is_open(&path), "closed: the file is let go");
    }

    /// With the speakers asked for and no sound server there.
    fn silent(dir: &Path) {
        let screen = Screen::default();
        let states = screen.0.clone();
        let file = File::open(dir.join("clip.webm")).unwrap();
        let player = Player::open(file, Arc::new(screen.clone()), move |state| states.lock().unwrap().states.push(state)).expect("GStreamer");
        check(screen.wait(State::Ready), format!("no sound server: ready, not {:?}", screen.state()));
        let mark = screen.count();
        player.play();
        sleep(Duration::from_millis(2000));
        let (at, numbers) = (player.position().unwrap_or(-1.0), screen.since(mark));
        check((1.6..2.3).contains(&at) && (40..=56).contains(&numbers.len()), format!("no sound server: plays at its own pace ({at:.2} s, {} pictures after 2 s)", numbers.len()));
        player.seek(9.5);
        check(screen.wait(State::Ended), "no sound server: the end is told");
    }

    /// One picture of a file, and what the player says of it.
    fn first(dir: &Path, name: &str) -> (Option<(u32, u32)>, Option<Shown>) {
        let screen = Screen::default();
        let player = screen.open(File::open(dir.join(name)).unwrap());
        if !screen.wait(State::Ready) {
            println!("      {name}: {:?}", screen.state());
        }
        let form = screen.0.lock().unwrap().form;
        (player.size(), form)
    }

    fn formed(dir: &Path) {
        for (name, what, matrix, is_full) in [
            ("small.webm", "a file that names no colours, below 720 lines: BT.601, limited", Matrix::Bt601, false),
            ("large.webm", "a file that names no colours, from 720 lines: BT.709, limited", Matrix::Bt709, false),
            ("full709.mkv", "a file that names BT.709, full range", Matrix::Bt709, true),
            ("limited601.mkv", "a file that names BT.601 at 720 lines", Matrix::Bt601, false),
        ] {
            let (_, form) = first(dir, name);
            let color = form.map(|f| (f.1.color.matrix, f.1.color.is_full_range));
            check(color == Some((matrix, is_full)), format!("{what} ({color:?})"));
        }
        for (turn, seen) in [(1, (240, 320)), (2, (320, 240)), (3, (240, 320))] {
            let (size, form) = first(dir, &format!("turned{}.mp4", u32::from(turn) * 90));
            let said = form.map(|f| (f.0, f.1.turn));
            check(said == Some(((320, 240), Turn { quarters: turn, is_mirrored: false })) && size == Some(seen), format!("turned by {} degrees: said with its pictures, seen as {seen:?} ({said:?}, {size:?})", u32::from(turn) * 90));
        }
        let (size, form) = first(dir, "wide-pixels.mkv");
        let said = form.map(|f| f.1.pixel);
        check(said == Some(PixelShape { wide: 2, high: 1 }) && size == Some((640, 240)), format!("pixels twice as wide as high: seen as 640 by 240 ({said:?}, {size:?})"));
    }

    /// The chip's way where there is no chip: a decoder of the processor's is sent down it.
    fn chips(dir: &Path) {
        for (what, caps) in [
            ("a decoder that cannot be linked to the chip's sink", c"video/x-raw(memory:DMABuf),format=DMA_DRM"),
            ("pictures that turn out to be no dmabufs", c"video/x-raw"),
        ] {
            kit_video::take_chip_way(Some(caps));
            let screen = Screen::default();
            let player = screen.open(File::open(dir.join("clip.webm")).unwrap());
            let ready = screen.wait(State::Ready);
            player.play();
            sleep(Duration::from_millis(1500));
            let way = player.way();
            let numbers = screen.since(0);
            check(ready && screen.state() == State::Ready && numbers.len() > 20 && !way.is_dmabuf && way.decoder == "vp8dec", format!("{what}: plays through memory ({way:?}, {:?}, {} pictures)", screen.state(), numbers.len()));
            kit_video::take_chip_way(None);
        }
    }

    fn refused(dir: &Path) {
        std::fs::write(dir.join("noise.webm"), (0..65536u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8).collect::<Vec<u8>>()).unwrap();
        let read = |name: &str| File::open(dir.join(name)).unwrap();
        // A descriptor that cannot be read from.
        let shut = OpenOptions::new().write(true).open(dir.join("clip.webm")).unwrap();
        for (what, file, expected) in [
            ("a picture format that the list leaves out (JPEG)", read("jpeg.mkv"), State::Unsupported),
            ("a sound format that the list leaves out (AAC)", read("aac.mkv"), State::Unsupported),
            ("bytes of no kind", read("noise.webm"), State::Unsupported),
            ("a file that cannot be read", shut, State::Unreadable),
        ] {
            let screen = Screen::default();
            let player = screen.open(file);
            screen.wait(expected);
            player.play();
            sleep(Duration::from_millis(600));
            let seen = screen.0.lock().unwrap();
            let is_silent = seen.pictures.is_empty() && seen.clicks.is_empty();
            check(seen.states == [expected] && is_silent, format!("{what}: {expected:?}, nothing shown or heard ({:?}, {} pictures)", seen.states, seen.pictures.len()));
        }
    }
}
