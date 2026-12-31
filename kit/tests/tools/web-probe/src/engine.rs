//! A page of the web engine, whose program is the one that KIT_WEB_ENGINE names. What it says of itself as a
//! whole is told here as the single things that changed, each once.

use std::ops::Deref;
use std::sync::{Arc, Mutex, OnceLock};

use kit_core::surface::SurfaceHost;
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, Standing, View};

/// What a page said.
#[derive(Debug)]
pub enum Said {
    Address(String),
    Title(String),
    Loading(bool),
    FirstPicture { ms: f64 },
}

pub struct Page(Arc<OnceLock<View>>);

impl Deref for Page {
    type Target = View;
    fn deref(&self) -> &View {
        self.0.get().expect("an open page")
    }
}

pub fn open(engine: &Engine, host: Arc<dyn SurfaceHost>, options: ViewOptions, tell: impl Fn(Said) + Send + Sync + 'static) -> Page {
    let view: Arc<OnceLock<View>> = Arc::default();
    // Weak: the engine keeps this for as long as the view is there.
    let weak = Arc::downgrade(&view);
    let last = Mutex::new((String::new(), String::new(), false));
    let hear = Arc::new(move || {
        let Some(view) = weak.upgrade() else { return };
        let Some(view) = view.get() else { return };
        let mut last = last.lock().unwrap();
        for event in view.hear() {
            match event {
                Event::State(s) => {
                    if s.standing != Standing::Live {
                        println!("the page does not live: {}", ["silent", "stopped", "closed"][s.standing as usize - 1]);
                    }
                    if s.address != last.0 {
                        tell(Said::Address(s.address.clone()));
                    }
                    if s.title != last.1 {
                        tell(Said::Title(s.title.clone()));
                    }
                    if s.is_loading != last.2 {
                        tell(Said::Loading(s.is_loading));
                    }
                    *last = (s.address, s.title, s.is_loading);
                }
                Event::FirstPicture { ms } => tell(Said::FirstPicture { ms }),
                _ => {}
            }
        }
    });
    let opened = engine.open(host, options, hear.clone());
    let _ = view.set(opened);
    // What came before there was a view to ask.
    hear();
    Page(view)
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
