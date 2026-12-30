//! Every picture the app gets as a page opens, including what comes while a stylesheet is still away.
//! With a real engine as in profiles.rs, run with --test first_picture -- --ignored --nocapture.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Caret, Cursor, Frame, FrameHandle, Layer, Lent, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize};
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, Standing};

const LIMIT: Duration = Duration::from_secs(30);
const SIZE: SurfaceSize = SurfaceSize { width: 160.0, height: 100.0, scale: 1.0 };

struct Screen {
    pictures: Mutex<Vec<(Duration, [u8; 4])>>,
    news: Sender<()>,
    opened: Instant,
}

impl SurfaceHost for Screen {
    fn attach(self: Arc<Self>, _: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        self
    }
    fn size(&self) -> Option<SurfaceSize> {
        Some(SIZE)
    }
    fn leave(&self, _: &dyn SurfaceClient) {}
}

impl SurfaceHold for Screen {
    fn present(&self, layer: Layer, frame: Frame<'_>, _: Option<Lent>) {
        let at = self.opened.elapsed();
        assert_eq!(layer, Layer::Main);
        let pixel = |data: &[u8]| [data[2], data[1], data[0], data[3]];
        let color = match frame.handle {
            FrameHandle::Bgra { data, .. } => pixel(data),
            #[cfg(target_os = "macos")]
            // SAFETY: A live surface lent for this call.
            FrameHandle::IoSurface(surface) => unsafe { kit_web::line::Surface::hold(surface) }.rows(|rows| pixel(rows)).unwrap(),
            _ => panic!("run the check with software rendering on Linux"),
        };
        self.pictures.lock().unwrap().push((at, color));
        self.news.send(()).ok();
    }
    fn popup(&self, _: Option<[f32; 4]>) {}
    fn cursor(&self, _: Cursor) {}
    fn focus_next(&self, _: bool) {}
    fn caret(&self, _: Option<Caret>) {}
    fn clear(&self) {}
    fn stop(&self) {}
    fn end(&self) {}
}

/// The page cannot paint until its stylesheet arrives. Record when we send it, including for plain white
/// and black pages that can be the very same color as the empty canvas.
fn server() -> (String, std::sync::mpsc::Receiver<Instant>) {
    let (sent, when) = channel();
    let listen = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listen.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in listen.incoming().flatten() {
            let sent = sent.clone();
            std::thread::spawn(move || {
                let mut request = [0; 4096];
                let read = stream.read(&mut request).unwrap_or_default();
                let request = String::from_utf8_lossy(&request[..read]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let (kind, body) = if let Some(color) = path.strip_prefix("/style/") {
                    // Leave time for Chromium to send its initial empty canvas.
                    std::thread::sleep(Duration::from_millis(350));
                    sent.send(Instant::now()).ok();
                    ("text/css", format!("html{{background:#{color}}}"))
                } else {
                    ("text/html", format!("<!doctype html><title>waiting</title><link rel=stylesheet href=/style{path}><body>"))
                };
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    (url, when)
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn the_first_picture_is_the_pages() {
    #[cfg(target_os = "linux")]
    kit_core::surface::set_painter(kit_core::surface::Painter::Software);
    let program = std::env::var_os("KIT_WEB_ENGINE").unwrap().into();
    let engine = Engine::new(program, Box::new(|| None));
    let (base, when) = server();
    for (rgb, expected) in [("158379", [21, 131, 121, 255]), ("ffffff", [255; 4]), ("000000", [0, 0, 0, 255])] {
        let (news, told) = channel();
        let opened = Instant::now();
        let screen = Arc::new(Screen { pictures: Mutex::default(), news: news.clone(), opened });
        let view = engine.open(screen.clone(), ViewOptions { url: format!("{base}/{rgb}"), ..Default::default() }, Arc::new(move || _ = news.send(())));
        let sent = when.recv_timeout(LIMIT).expect("stylesheet requested") - opened;
        let mut first = None;
        let mut has_loaded = false;
        while first.is_none() || !has_loaded {
            told.recv_timeout(LIMIT.saturating_sub(opened.elapsed())).expect("the first picture and the end of loading");
            for event in view.hear() {
                match event {
                    Event::FirstPicture { ms } => assert!(first.replace(ms).is_none()),
                    Event::State(s) => {
                        assert!(s.standing != Standing::Stopped);
                        has_loaded = s.title == "waiting" && !s.is_loading;
                    }
                    Event::LoadFailed { reason, .. } => panic!("{reason}"),
                    _ => {}
                }
            }
        }
        let pictures = screen.pictures.lock().unwrap();
        eprintln!("{rgb}: stylesheet at {sent:?}, first event {first:?} ms, pictures {pictures:?}");
        let (at, color) = pictures[0];
        assert!(at >= sent && first.unwrap() >= sent.as_secs_f64() * 1000.0);
        assert_eq!(color, expected);
    }
    engine.quit();
}
