//! A look at how this machine decodes a video, for one with a video chip (docs/video.md): it plays a file
//! for twenty seconds, or to its end, into nothing, and says which decoder it was, what the pictures were
//! and how much of a processor the whole took. No window, so it says nothing of the graphics card taking
//! the dmabufs: that is the app's to say.
//!
//!     cargo run --release -p kit-video --example chip -- FILE
#![cfg_attr(not(target_os = "linux"), allow(unused))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    use std::sync::{Arc, Mutex};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use kit_core::surface::{Caret, Cursor, Frame, FrameHandle, Layer, Lent, SurfaceHold};
    use kit_video::{Player, State};

    /// The pictures' count, and what the last one was.
    #[derive(Clone, Default)]
    struct Screen(Arc<Mutex<(usize, String)>>);

    impl SurfaceHold for Screen {
        fn present(&self, _layer: Layer, frame: Frame<'_>, _lent: Option<Lent>) {
            let what = match frame.handle {
                FrameHandle::Dmabuf { fourcc, modifier, planes } => {
                    let name = String::from_utf8_lossy(&fourcc.to_le_bytes()).into_owned();
                    format!("dmabuf {name} modifier {modifier:#018x}, {} planes", planes.len())
                }
                FrameHandle::Nv12 { .. } => "NV12 in memory".to_string(),
                _ => "of another kind".to_string(),
            };
            let mut seen = self.0.lock().unwrap();
            seen.0 += 1;
            seen.1 = format!("{what}, {}x{}, {:?}", frame.width, frame.height, frame.form);
        }
        fn popup(&self, _rect: Option<[f32; 4]>) {}
        fn cursor(&self, _cursor: Cursor) {}
        fn focus_next(&self, _forward: bool) {}
        fn caret(&self, _caret: Option<Caret>) {}
        fn clear(&self) {}
        fn stop(&self) {}
        fn end(&self) {}
    }

    /// The process's processor time, its own and the system's, in seconds.
    fn processor() -> f64 {
        let stat = std::fs::read_to_string("/proc/self/stat").expect("stat");
        let fields: Vec<&str> = stat.rsplit(')').next().unwrap_or("").split_whitespace().collect();
        let ticks: f64 = fields[11].parse::<f64>().unwrap_or(0.0) + fields[12].parse::<f64>().unwrap_or(0.0);
        // SAFETY: asks for a number.
        ticks / unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64
    }

    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: chip FILE");
        std::process::exit(2);
    };
    let file = std::fs::File::open(path).expect("the file");
    let screen = Screen::default();
    let state = Arc::new(Mutex::new(State::Opening));
    let told = state.clone();
    let player = Player::open(file, Arc::new(screen.clone()), move |now| *told.lock().unwrap() = now).expect("GStreamer");
    let opened = Instant::now();
    while *state.lock().unwrap() == State::Opening && opened.elapsed() < Duration::from_secs(20) {
        sleep(Duration::from_millis(10));
    }
    let (start, used, before) = (Instant::now(), processor(), screen.0.lock().unwrap().0);
    player.play();
    while *state.lock().unwrap() == State::Ready && start.elapsed() < Duration::from_secs(20) {
        sleep(Duration::from_millis(50));
    }
    let (took, used) = (start.elapsed().as_secs_f64(), processor() - used);
    let seen = screen.0.lock().unwrap().clone();
    let way = player.way();
    println!("state:     {:?}", *state.lock().unwrap());
    println!("decoder:   {}{}", way.decoder, if way.is_dmabuf { ", its dmabufs as they are" } else { ", through memory" });
    println!("pictures:  {} in {took:.1} s, the last {}", seen.0 - before, seen.1);
    println!("processor: {:.0}% of one", 100.0 * used / took);
}
