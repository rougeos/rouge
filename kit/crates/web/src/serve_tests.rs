#![cfg(target_os = "linux")]
use std::os::fd::{FromRawFd, OwnedFd};

use super::*;

fn short(address: &str) -> String {
    let mut address = address.to_string();
    shorten(&mut address);
    address
}

#[test]
fn an_address_is_told_whole_or_as_whose_it_is() {
    let x = |n: usize| "x".repeat(n);
    let whole = format!("https://a.example/{}", x(ADDRESS - 18));
    assert_eq!(short(&whole), whole);
    // Quotes take two bytes on the line, so half as many are too many for a message.
    assert_eq!(short(&format!("data:,{}", "\"".repeat(ADDRESS / 2))), "data:");
    let long = x(ADDRESS + 1);
    for (address, whose) in [
        (format!("https://a.example/{long}"), "https://a.example/"),
        (format!("https://a.example?{long}"), "https://a.example/"),
        (format!("https://a.example:8443#{long}"), "https://a.example:8443/"),
        (format!("https://bank.example@a.example/{long}"), "https://a.example/"),
        (format!("https://{long}@a.example/"), "https://a.example/"),
        (format!("https://{long}/"), "https:"),
        (format!("file:///{long}"), "file:"),
        (format!("data:text/html,//b.example/{long}"), "data:"),
        (format!("blob:https://a.example/{long}"), "blob:https://a.example/"),
        (format!("blob:https://b.example@a.example:8443/{long}"), "blob:https://a.example:8443/"),
        (format!("blob:{long}"), "blob:"),
        (format!("{long}:"), ""),
        (long.clone(), ""),
    ] {
        assert_eq!(short(&address), whose);
    }
}

#[test]
fn what_does_not_fit_is_made_to_or_left_out() {
    let name = |name: &str| match fit(ToApp::Download { page: 1, download: 1, address: String::new(), name: name.into() }) {
        Some(ToApp::Download { name, .. }) => name,
        _ => panic!("{name:?} was left out"),
    };
    for (asked, told) in [("a.txt", "a.txt"), ("/etc/a", "_etc_a"), ("a\0b\n", "a_b_"), ("..", "_"), (".", "_"), ("", "_"), ("/", "_"), ("...", "..."), ("a\u{202e}gpj.exe", "agpj.exe"), ("a.jp\u{200b}g", "a.jpg"), ("a.jpg\u{2028}.exe", "a.jpg_.exe"), (".\u{200b}.", "_")] {
        assert_eq!(name(asked), told);
    }
    // Two bytes each: no half of one is left. And the ending is.
    assert_eq!(name(&format!("a{}", "é".repeat(NAME))), format!("a{}", "é".repeat(NAME / 2)));
    assert_eq!(name(&format!("{}.tar.gz", "é".repeat(NAME))), format!("{}.gz", "é".repeat(NAME / 2 - 1)));
    assert_eq!(name(&format!("a.{}", "x".repeat(NAME))), format!("a.{}", "x".repeat(NAME - 2)), "that is no ending");
    // As the line counts them.
    let title = |title: &str| match fit(ToApp::State { page: 1, life: crate::line::message::Life::Live, address: None, title: title.into(), loading: false, can_back: false, can_forward: false, ended: None, shows_error: false }) {
        Some(ToApp::State { title, .. }) => title,
        _ => panic!("left out"),
    };
    assert_eq!(title(&"\"".repeat(WORDS)), "\"".repeat(WORDS / 2));
    assert_eq!(title(&"\u{1}".repeat(WORDS)), "\u{1}".repeat(WORDS / 6));
    let caret = |place: [f32; 4]| fit(ToApp::Caret { page: 1, place: Some(place), is_secret: false });
    assert!(caret([1.0, 1.0, 0.0, 9.0]).is_some() && caret([0.0, 0.0, -1.0, 0.0]).is_none() && caret([f32::INFINITY, 0.0, 0.0, 0.0]).is_none());
    let asks = |origin: String| ToApp::Question { page: 1, question: 1, asks: crate::line::message::Asks::Permission { wants: vec![], origin, top: String::new() } };
    assert!(fit(asks("https://a.example".into())).is_some());
    assert!(fit(asks(format!("https://{}.a.example", "x".repeat(WORDS)))).is_none(), "a part of who asks is somebody else");
}

#[test]
fn downloads_have_room_across_pages_until_canceled_or_finished() {
    let (ours, _theirs) = crate::line::pair().unwrap();
    let line = Line::new(Way::new(ours).unwrap());
    let mut pages = Pages::default();
    let size = kit_core::surface::SurfaceSize { width: 1.0, height: 1.0, scale: 1.0 };
    let download = |page, download| ToApp::Download { page, download, address: "a:file".into(), name: "sample".into() };
    for page in [1, 3] {
        assert!(pages.hear(&ToEngine::NewPage { page, address: "a:b".into(), transparent: false, rate: 0, size, profile: Profile::default() }, &line));
    }
    for n in 1..=DOWNLOADS as u64 {
        assert!(pages.say(download(1, n), vec![], &line));
        pages.hear(&ToEngine::Heard { page: 1, count: 1 }, &line);
    }
    pages.say(ToApp::Closed { page: 1 }, vec![], &line);
    let next = DOWNLOADS as u64 + 1;
    assert!(!pages.say(download(3, next), vec![], &line));
    assert!(pages.hear(&ToEngine::Cancel { download: 1 }, &line));
    assert!(pages.say(download(3, next), vec![], &line));
    assert!(pages.say(ToApp::Downloaded { download: 2, saved: true }, vec![], &line));
    assert!(pages.say(download(3, next + 1), vec![], &line));
}

#[test]
fn a_page_lends_no_more_than_is_taken() {
    let mut lender = Lender::default();
    assert_eq!(lender.lend(Layer::Popup, (POPUP + 1, 1)), None, "a list larger than the app takes is not shown");
    assert_eq!(lender.lend(Layer::Popup, (1, POPUP)), Some(1));
    for n in 2..2 + LENT as u64 {
        assert_eq!(lender.lend(Layer::Main, (9000, 9000)), Some(n), "a page is as large as the app made it");
    }
    assert_eq!(lender.lend(Layer::Main, (1, 1)), None);
    assert_eq!(lender.done(2), Some(Layer::Main), "it changed meanwhile");
    assert_eq!((lender.done(2), lender.done(3)), (None, None));
}

/// An engine may draw on more than one thread, and the app takes pictures in the order of their numbers only.
#[test]
fn pictures_go_in_the_order_of_their_numbers() {
    let (ours, theirs) = crate::line::pair().unwrap();
    let app: Line<ToEngine, ToApp> = Line::new(Way::new(ours).unwrap());
    let served = Arc::new(Served::new(Line::new(Way::new(theirs).unwrap())));
    let size = kit_core::surface::SurfaceSize { width: 1.0, height: 1.0, scale: 1.0 };
    assert!(served.keep(ToEngine::NewPage { page: 1, address: String::new(), transparent: false, rate: 0, size, profile: Profile::default() }));
    served.hear();
    let small = || {
        // SAFETY: a new block of memory, taken over at once.
        let file = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"small".as_ptr(), libc::MFD_CLOEXEC)) };
        (Pixels::Memory { stride: 4 }, vec![file])
    };
    let lender = Arc::new(Mutex::new(Lender::default()));
    let draws = [Layer::Main, Layer::Popup].map(|layer| {
        let (served, lender) = (served.clone(), lender.clone());
        std::thread::spawn(move || {
            for _ in 0..2000 {
                while !lock(&lender).send(&served, 1, layer, (1, 1), |_| Some(small())) {
                    std::thread::yield_now();
                }
            }
        })
    });
    let mut buffer = Vec::new();
    for number in 1..=4000 {
        let Ok((ToApp::Picture(p), _)) = app.next(&mut buffer) else { panic!("the line ended") };
        assert_eq!(p.picture, number);
        lock(&lender).done(number);
    }
    draws.into_iter().for_each(|d| d.join().unwrap());
}

/// The long addresses of some pages keep those of another waiting. It has nothing on its way that the app
/// could hear, so it gets its turn when one of the others was heard.
#[test]
fn a_page_that_waits_for_anothers_room_gets_it() {
    let (ours, _theirs) = crate::line::pair().unwrap();
    let line = Line::new(Way::new(ours).unwrap());
    let mut pages = Pages::default();
    let far = |page: u32| ToApp::Visit { page, address: format!("x:{}", "x".repeat(32_000)) };
    let size = kit_core::surface::SurfaceSize { width: 1.0, height: 1.0, scale: 1.0 };
    for page in [1, 3, 5, 7, 9, 11] {
        pages.hear(&ToEngine::NewPage { page, address: String::new(), transparent: false, rate: 0, size, profile: Profile::default() }, &line);
    }
    for page in [1, 3, 5, 7, 9] {
        (0..UNHEARD).for_each(|_| assert!(pages.say(far(page), vec![], &line)));
    }
    assert!(pages.say(far(11), vec![], &line));
    let of = |pages: &Pages| (pages.known[&11].sizes.len(), pages.known[&11].later.len());
    assert_eq!(of(&pages), (0, 1), "it waits");
    pages.hear(&ToEngine::Heard { page: 1, count: UNHEARD as u32 }, &line);
    assert_eq!(of(&pages), (1, 0), "it is on its way");
    // The same when one of them goes unheard: the app counts nothing of it any more.
    (0..UNHEARD).for_each(|_| assert!(pages.say(far(1), vec![], &line)));
    assert!(pages.say(far(11), vec![], &line));
    assert_eq!(of(&pages), (1, 1), "it waits again");
    assert!(pages.say(ToApp::Closed { page: 3 }, vec![], &line));
    assert_eq!(of(&pages), (2, 0));
}

/// An app in order has pages of half as many, at most ([`PROFILES`]).
#[test]
fn an_app_with_too_many_profiles_ends_the_line() {
    let (ours, theirs) = crate::line::pair().unwrap();
    let line = Line::new(Way::new(ours).unwrap());
    let app: Line<ToEngine, ToApp> = Line::new(Way::new(theirs).unwrap());
    let mut pages = Pages::default();
    let size = kit_core::surface::SurfaceSize { width: 1.0, height: 1.0, scale: 1.0 };
    let open = |page: u32, profile: u32| ToEngine::NewPage { page, address: String::new(), transparent: false, rate: 0, size, profile: Profile::parse(&format!(":{profile}")).unwrap() };
    let most = 2 * PROFILES as u32;
    for n in 0..most {
        assert!(pages.hear(&open(2 * n + 1, n), &line));
    }
    // A second page of one of them, and one in place of a page that was closed, whether or not the engine has
    // said so yet.
    assert!(pages.hear(&open(1001, 0), &line));
    assert!(pages.hear(&ToEngine::Close { page: 3 }, &line) && pages.hear(&open(1003, most), &line));
    // A page that is offered has its opener's, which is counted until both are closed.
    assert!(pages.say(ToApp::Offered { page: 2, opener: 5, address: String::new(), from_press: true }, vec![], &line));
    assert!(pages.hear(&ToEngine::Close { page: 5 }, &line));
    assert_eq!(line.ended(), None);
    assert!(!pages.hear(&open(1005, most + 1), &line), "the offered page's profile is still open");
    assert_eq!(line.ended(), Some(End::Broken("too many profiles")));
    drop(app);
}

/// What the engine cannot take in ends the line at once: the app has to know, and not when the program goes.
#[test]
fn an_engine_too_far_behind_says_so() {
    let (ours, theirs) = crate::line::pair().unwrap();
    let app: Line<ToEngine, ToApp> = Line::new(Way::new(ours).unwrap());
    let served = Arc::new(Served::new(Line::new(Way::new(theirs).unwrap())));
    let reads = std::thread::spawn({
        let served = served.clone();
        move || served.read(&|| {})
    });
    for page in 0..=WAITING as u32 {
        // Until the end comes, which may be before the last one.
        let _ = app.send(ToEngine::Close { page }, vec![]);
    }
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || tell.send(app.next(&mut Vec::new()).err()));
    assert_eq!(told.recv_timeout(GRACE * 3), Ok(Some(End::Closed)));
    reads.join().unwrap();
    assert_eq!(served.hear().len(), WAITING);
}

#[test]
fn a_size_is_done_where_the_older_one_stood() {
    let served = Served::new(Line::new(Way::new(crate::line::pair().unwrap().0).unwrap()));
    let size = |width: f32| ToEngine::Resize { page: 1, size: kit_core::surface::SurfaceSize { width, height: 1.0, scale: 1.0 } };
    for m in [size(1.0), ToEngine::Close { page: 3 }, size(2.0)] {
        assert!(served.keep(m));
    }
    assert_eq!(served.hear(), [size(2.0), ToEngine::Close { page: 3 }]);
}
