//! rouge-gfx-client: a Wayland test client for the TEST image (task T069).
//!
//! It opens one window of a fixed logical size and fills it with one known
//! colour, frame after frame, through one of four paths:
//!
//!   shm     shared memory only, no GPU
//!   still   fills the screen with the colour, draws it once and stays (task
//!           T2512: the stand-in for the installer's screens)
//!   egl     OpenGL ES through EGL (wayland-egl)
//!   vulkan  Vulkan, presenting to the Wayland surface
//!   wgpu    wgpu (the app framework's renderer library); WGPU_BACKEND and
//!           WGPU_ADAPTER_NAME are honoured; a small white square moves
//!           across the window, drawn with a shader
//!
//! The colour is exact in the compositor's output (a test compares pixels),
//! so each path writes the colour's bytes as given, whatever the buffer
//! format. With the fractional-scale and viewporter protocols, the buffer
//! has the output's scale and the window keeps its logical size.
//!
//! It prints what it runs on (EGL and GL strings, the Vulkan device and
//! driver, wgpu's adapter and backend, the buffer format and present mode),
//! one line per second with the frame rate, and at the end one line:
//!
//!   result mode=M frames=N seconds=S fps=F
//!
//! Started with XDG_ACTIVATION_TOKEN, it presents the token with its window
//! (xdg_activation_v1), unless told `--activation no`.
//!
//! Usage: rouge-gfx-client MODE [--color RRGGBB] [--size WxH] [--seconds S]
//!                              [--present-mode fifo|default|mailbox|immediate]
//!                              [--activation yes|no]

mod egl;
mod shm;
mod vk;
mod wg;
mod window;

use std::time::{Duration, Instant};

pub type Result<T> = std::result::Result<T, String>;

pub struct Args {
    pub mode: String,
    pub color: [u8; 3],
    pub width: u32,
    pub height: u32,
    pub seconds: f64,
    pub present_mode: String,
    /// Whether it presents the activation token it was started with.
    pub activates: bool,
}

fn parse_args() -> Result<Args> {
    let mut it = std::env::args().skip(1);
    let mode = it.next().ok_or("usage: rouge-gfx-client shm|still|egl|vulkan|wgpu [--color RRGGBB] [--size WxH] [--seconds S] [--present-mode M]")?;
    let mut a = Args { mode, color: [0x20, 0x80, 0xe0], width: 480, height: 300, seconds: 10.0, present_mode: "fifo".into(), activates: true };
    while let Some(k) = it.next() {
        let v = it.next().ok_or(format!("{k} needs a value"))?;
        match k.as_str() {
            "--color" => {
                let n = u32::from_str_radix(v.trim_start_matches('#'), 16).map_err(|e| format!("--color {v}: {e}"))?;
                a.color = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
            }
            "--size" => {
                let (w, h) = v.split_once('x').ok_or("--size WxH")?;
                a.width = w.parse().map_err(|_| "--size WxH")?;
                a.height = h.parse().map_err(|_| "--size WxH")?;
            }
            "--seconds" => a.seconds = v.parse().map_err(|_| "--seconds S")?,
            "--present-mode" => a.present_mode = v,
            "--activation" => a.activates = match v.as_str() { "yes" => true, "no" => false, _ => return Err("--activation yes|no".into()) },
            _ => return Err(format!("unknown option {k}")),
        }
    }
    Ok(a)
}

/// Frame counting, one line per second and a result line at the end.
pub struct Stats {
    mode: String,
    start: Instant,
    end: Instant,
    last: Instant,
    frames: u64,
    since: u64,
    first: bool,
}

impl Stats {
    pub fn new(mode: &str, seconds: f64) -> Stats {
        let now = Instant::now();
        Stats { mode: mode.into(), start: now, end: now + Duration::from_secs_f64(seconds), last: now, frames: 0, since: 0, first: true }
    }
    pub fn frame(&mut self) {
        if self.first {
            self.first = false;
            println!("{}: first frame after {:.3} s", self.mode, self.start.elapsed().as_secs_f64());
        }
        self.frames += 1;
        self.since += 1;
        let dt = self.last.elapsed().as_secs_f64();
        if dt >= 1.0 {
            println!("{}: fps {:.1} frames {}", self.mode, self.since as f64 / dt, self.frames);
            self.last = Instant::now();
            self.since = 0;
        }
    }
    pub fn done(&self) -> bool {
        Instant::now() >= self.end
    }
    pub fn finish(&self) {
        let s = self.start.elapsed().as_secs_f64();
        println!("result mode={} frames={} seconds={:.2} fps={:.1}", self.mode, self.frames, s, self.frames as f64 / s);
    }
}

/// sRGB-encoded byte to the linear value that a format with sRGB encoding
/// stores back as the same byte.
pub fn srgb_to_linear(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    println!(
        "{}: colour #{:02x}{:02x}{:02x}, logical size {}x{}, {} s",
        args.mode, args.color[0], args.color[1], args.color[2], args.width, args.height, args.seconds
    );
    let r = window::Window::new(&args).and_then(|mut win| match args.mode.as_str() {
        "shm" | "still" => shm::run(&mut win, &args),
        "egl" => egl::run(&mut win, &args),
        "vulkan" => vk::run(&mut win, &args),
        "wgpu" => wg::run(&mut win, &args),
        m => Err(format!("unknown mode {m}")),
    });
    if let Err(e) = r {
        println!("{}: error: {e}", args.mode);
        std::process::exit(1);
    }
}
