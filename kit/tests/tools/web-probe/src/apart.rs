//! The engine in a program of its own, behind the interface of the one in this process: the same
//! measurements drive both.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use kit_core::surface::SurfaceHost;
use kit_web::engine::{Engine, Event, Standing, View};
use kit_web::{Events, ViewOptions, WebEngine, WebEvent, WebView};

pub struct Apart(Engine);

struct ApartView(Arc<OnceLock<View>>);

impl Apart {
    pub fn new(program: PathBuf, folder: String) -> Apart {
        Apart(Engine::new(program, Box::new(move || Some(folder.clone()))))
    }
}

impl WebEngine for Apart {
    fn create(&self, host: Arc<dyn SurfaceHost>, options: ViewOptions, events: Events) -> Result<Arc<dyn WebView>, String> {
        let view: Arc<OnceLock<View>> = Arc::default();
        // Weak: the engine keeps this for as long as the view is there.
        let weak = Arc::downgrade(&view);
        let last = Mutex::new((String::new(), String::new(), (false, false, false)));
        let tell = Arc::new(move || {
            let Some(view) = weak.upgrade() else { return };
            let Some(view) = view.get() else { return };
            let mut last = last.lock().unwrap();
            for event in view.hear() {
                match event {
                    Event::State(s) => {
                        if s.standing != Standing::Live {
                            println!("the page does not live: {}", ["silent", "stopped", "closed"][s.standing as usize - 1]);
                        }
                        let loading = (s.is_loading, s.can_go_back, s.can_go_forward);
                        if s.address != last.0 {
                            events(WebEvent::Url(s.address.clone()));
                        }
                        if s.title != last.1 {
                            events(WebEvent::Title(s.title.clone()));
                        }
                        if loading != last.2 {
                            events(WebEvent::Loading { loading: loading.0, can_back: loading.1, can_forward: loading.2 });
                        }
                        *last = (s.address, s.title, loading);
                    }
                    Event::FirstPicture { ms } => events(WebEvent::FirstFrame { ms }),
                    Event::LoadFailed { address, reason } => events(WebEvent::LoadError { url: address, message: reason }),
                    _ => {}
                }
            }
        });
        let opened = self.0.open(host, options, tell.clone());
        let _ = view.set(opened);
        // What came before there was a view to ask.
        tell();
        Ok(Arc::new(ApartView(view)))
    }

    fn shutdown(&self) {
        self.0.quit();
    }
}

impl ApartView {
    fn with(&self, f: impl FnOnce(&View)) {
        if let Some(view) = self.0.get() {
            f(view)
        }
    }
}

impl WebView for ApartView {
    fn navigate(&self, url: &str) {
        self.with(|v| v.go(url));
    }
    fn back(&self) {
        self.with(View::back);
    }
    fn forward(&self) {
        self.with(View::forward);
    }
    fn reload(&self) {
        self.with(View::reload);
    }
    fn stop(&self) {
        self.with(View::stop);
    }
    fn eval(&self, script: &str) -> bool {
        self.0.get().is_some_and(|v| v.script(script))
    }
    fn close(&self) {
        self.with(View::close);
    }
}

/// What a picture of so many bytes costs the line when there is no graphics card: written into shared
/// memory by the engine, and read out of it by the app. Milliseconds, 200 times.
#[cfg(target_os = "linux")]
pub fn copies(bytes: usize) -> Vec<f64> {
    use std::os::fd::FromRawFd;
    use std::os::unix::fs::FileExt;
    // SAFETY: a new block of memory, taken over at once.
    let block = unsafe { std::fs::File::from_raw_fd(libc::memfd_create(c"picture".as_ptr(), libc::MFD_CLOEXEC)) };
    let (from, mut to) = (vec![7u8; bytes], vec![0u8; bytes]);
    (0..200)
        .map(|_| {
            let t = std::time::Instant::now();
            block.write_all_at(&from, 0).expect("memory");
            block.read_exact_at(&mut to, 0).expect("memory");
            t.elapsed().as_secs_f64() * 1000.0
        })
        .collect()
}
