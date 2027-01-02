use super::*;
use std::io::Write;
use std::os::unix::net::UnixListener;

fn temp(name: &str) -> PathBuf {
    let top = std::env::temp_dir().join(format!("rouge-env-watch-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    std::fs::create_dir_all(&top).unwrap();
    top
}

/// A `Watch` answered on one end of a pair, its bell, and its thread.
fn watch() -> (UnixStream, Arc<Bell>, std::thread::JoinHandle<()>) {
    let (theirs, ours) = UnixStream::pair().unwrap();
    theirs.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let bell = Arc::new(Bell::new().unwrap());
    let heard = Heard(Arc::clone(&bell));
    let made = std::thread::spawn(move || answers(&ours, &heard));
    (theirs, bell, made)
}

/// The number of the next answer, `None` where none comes within `within`.
fn next(caller: &mut UnixStream, within: Duration) -> Option<u64> {
    caller.set_read_timeout(Some(within)).unwrap();
    let mut said = Vec::new();
    let mut byte = [0];
    loop {
        match caller.read(&mut byte) {
            Ok(1) if byte[0] == 0 => break,
            Ok(1) => said.push(byte[0]),
            _ => {
                assert!(said.is_empty(), "half an answer: {:?}", String::from_utf8_lossy(&said));
                return None;
            }
        }
    }
    let said: serde_json::Value = serde_json::from_slice(&said).unwrap();
    assert_eq!(said["continues"], true, "{said}");
    said["parameters"]["change"].as_u64()
}

const SOON: Duration = Duration::from_millis(400);

#[test]
fn an_answer_at_once_and_one_for_changes_close_together_and_the_last_is_not_lost() {
    let (mut caller, bell, made) = watch();
    let first = next(&mut caller, SOON).expect("at once");
    assert_eq!(next(&mut caller, SOON), None, "one with nothing changed");
    for _ in 0..20 {
        bell.ring();
    }
    let second = next(&mut caller, SOON).expect("after a burst");
    assert_ne!(second, first);
    assert_eq!(next(&mut caller, SOON), None, "a burst at once is one answer");
    // One that comes after the answer was made gets one of its own.
    bell.ring();
    let third = next(&mut caller, SOON).expect("after the next change");
    assert_ne!(third, second);
    // Changes that never pause do not hold the answer back.
    let rings = Arc::clone(&bell);
    let ringing = std::thread::spawn(move || {
        for _ in 0..60 {
            rings.ring();
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let began = Instant::now();
    assert!(next(&mut caller, SOON).is_some() && began.elapsed() < Duration::from_millis(300), "{:?}", began.elapsed());
    ringing.join().unwrap();
    drop(caller);
    made.join().unwrap();
}

#[test]
fn a_caller_that_does_not_read_costs_one_answer_and_hears_of_what_came_meanwhile() {
    let (theirs, ours) = UnixStream::pair().unwrap();
    // The least room there is.
    let least: libc::c_int = 1;
    // SAFETY: a number that lives through the call.
    unsafe {
        libc::setsockopt(ours.as_raw_fd(), libc::SOL_SOCKET, libc::SO_SNDBUF, (&raw const least).cast(), 4);
    }
    let bell = Arc::new(Bell::new().unwrap());
    let heard = Heard(Arc::clone(&bell));
    let made = std::thread::spawn(move || answers(&ours, &heard));
    let mut caller = theirs;
    // Until long after the room is full: a thread that blocked in a send, or
    // kept an answer for each, is seen below.
    for _ in 0..200 {
        bell.ring();
        std::thread::sleep(TOGETHER + Duration::from_millis(5));
    }
    let mut numbers = Vec::new();
    while let Some(number) = next(&mut caller, SOON) {
        numbers.push(number);
    }
    assert!(numbers.len() < 100, "{} answers were kept", numbers.len());
    assert!(numbers.windows(2).all(|w| w[0] < w[1]));
    // It goes on as before.
    bell.ring();
    assert!(next(&mut caller, SOON).is_some());
    drop(caller);
    made.join().unwrap();
}

#[test]
fn a_caller_that_goes_or_says_more_ends_its_watch_at_once() {
    for goes in [true, false] {
        let (mut caller, _bell, made) = watch();
        next(&mut caller, SOON).unwrap();
        let began = Instant::now();
        if goes {
            drop(caller);
            made.join().unwrap();
        } else {
            caller.write_all(b"{}\0").unwrap();
            made.join().unwrap();
        }
        assert!(began.elapsed() < SOON);
    }
}

#[test]
fn the_teller_wakes_for_the_file_and_replaces_it_for_what_only_it_sees() {
    let top = temp("teller");
    let places = Places { runtime: top.join("run"), computer: top.join("rouge"), apps: Some(top.join("flatpak")) };
    for folder in ["rouge/accounts-list", "rouge/network", "flatpak", "run/run-0123456789ab/sessions"] {
        std::fs::create_dir_all(top.join(folder)).unwrap();
    }
    let teller = Teller::new(places).unwrap();
    let bell = Arc::new(Bell::new().unwrap());
    let woken = Arc::new(Bell::new().unwrap());
    let stands = Arc::new(Mutex::new((Some(true), false)));
    let downloads: Arc<Mutex<Downloads>> = Default::default();
    let replaced: Arc<Mutex<Vec<Instant>>> = Default::default();
    {
        let (bell, woken, stands, downloads, replaced) =
            (Arc::clone(&bell), Arc::clone(&woken), Arc::clone(&stands), Arc::clone(&downloads), Arc::clone(&replaced));
        std::thread::spawn(move || {
            tell(
                teller,
                &bell,
                move || *stands.lock().unwrap(),
                move || downloads.lock().unwrap().clone(),
                move || woken.ring(),
                move || replaced.lock().unwrap().push(Instant::now()),
            )
        });
    }
    let count = || replaced.lock().unwrap().len();
    // How often the file is replaced after what is done.
    let after = |what: &dyn Fn()| {
        std::thread::sleep(PROGRESS + Duration::from_millis(100));
        let before = count();
        what();
        std::thread::sleep(Duration::from_millis(300));
        count() - before
    };
    let write = |path: &str| {
        std::fs::write(top.join("new"), "x").unwrap();
        std::fs::rename(top.join("new"), top.join(path)).unwrap();
    };
    let is_woken = || {
        let mut polled = [libc::pollfd { fd: woken.0.as_raw_fd(), events: libc::POLLIN, revents: 0 }];
        poll(&mut polled, Some(Instant::now() + SOON));
        let is = polled[0].revents != 0;
        woken.hear();
        is
    };
    assert!(!is_woken());
    write("run/requests");
    assert!(is_woken(), "the file");
    write("run/fetch-0123456789ab");
    assert!(!is_woken(), "another file of the folder");

    assert_eq!(after(&|| write("rouge/accounts-list/1000.json")), 0, "the same mode");
    assert_eq!(
        after(&|| {
            *stands.lock().unwrap() = (Some(false), false);
            write("rouge/accounts-list/1000.json");
        }),
        1,
        "dev mode"
    );
    assert_eq!(
        after(&|| {
            *stands.lock().unwrap() = (Some(false), true);
            write("rouge/network/state.json");
        }),
        1,
        "a metered line"
    );
    assert_eq!(after(&|| write("flatpak/.changed")), 1, "an app");
    let socket = top.join("run/run-0123456789ab/sessions/aaaaaaaaaaaa");
    assert_eq!(after(&|| drop(UnixListener::bind(top.join("new.sock")).unwrap())), 0);
    assert_eq!(after(&|| std::fs::rename(top.join("new.sock"), &socket).unwrap()), 1, "a session");
    assert_eq!(after(&|| std::fs::remove_file(&socket).unwrap()), 1, "a session's end");
    assert_eq!(after(&|| write("run/run-0123456789ab/sessions/other")), 0, "no session's name");
    // An environment that came later.
    std::fs::create_dir_all(top.join("run/run-ba9876543210/sessions")).unwrap();
    write("run/requests");
    assert_eq!(after(&|| write("run/run-ba9876543210/sessions/cccccccccccc")), 1, "a later folder");

    // How far a download is, without end: at most one a second, and the last is
    // told. Everything else meanwhile, and a download that waits for the
    // network, at once.
    let began = Instant::now();
    let before = count();
    let mut last = began;
    let mut turn = 0;
    let mut go = |for_: Duration| {
        let from = Instant::now();
        while from.elapsed() < for_ {
            turn += 1;
            downloads.lock().unwrap().bytes = turn.to_string();
            bell.ring();
            last = Instant::now();
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let at_once = |what: &dyn Fn()| {
        let before = count();
        what();
        std::thread::sleep(Duration::from_millis(150));
        count() - before
    };
    go(Duration::from_millis(2400));
    let told = replaced.lock().unwrap()[before..].to_vec();
    assert_eq!(told.len(), 3, "{told:?}");
    assert!(told.windows(2).all(|w| w[1] - w[0] >= PROGRESS), "{told:?}");
    assert_eq!(
        at_once(&|| {
            *stands.lock().unwrap() = (Some(true), true);
            write("rouge/network/state.json");
        }),
        1,
        "the line, while a download goes"
    );
    assert_eq!(at_once(&|| write("flatpak/.changed")), 1, "an app, while a download goes");
    assert_eq!(
        at_once(&|| {
            downloads.lock().unwrap().silent = "a".into();
            bell.ring();
        }),
        1,
        "waiting for the network"
    );
    assert_eq!(
        at_once(&|| {
            downloads.lock().unwrap().silent.clear();
            bell.ring();
        }),
        1,
        "and no more"
    );
    go(Duration::from_millis(300));
    std::thread::sleep(PROGRESS + Duration::from_millis(200));
    assert!(*replaced.lock().unwrap().last().unwrap() >= last, "the last was lost");
    // Nothing new: nothing said.
    assert_eq!(after(&|| bell.ring()), 0);
    // Silent with nothing happening: told when that is due.
    *downloads.lock().unwrap() = Downloads { bytes: "going".into(), next: Some(Duration::from_millis(900)), ..Default::default() };
    bell.ring();
    std::thread::sleep(Duration::from_millis(300));
    let before = count();
    *downloads.lock().unwrap() = Downloads { bytes: "going".into(), silent: "a".into(), next: None };
    std::thread::sleep(Duration::from_millis(1200));
    assert_eq!(count() - before, 1, "no answer for a silence");
    // One that has ended is not told of again.
    *downloads.lock().unwrap() = Downloads::default();
    bell.ring();
    std::thread::sleep(PROGRESS);
    assert_eq!(after(&|| bell.ring()), 0);
    std::fs::remove_dir_all(top).unwrap();
}

#[test]
fn a_sessions_folder_written_without_end_keeps_nobody_from_hearing() {
    let top = temp("flood");
    let sessions = top.join("run/run-0123456789ab/sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let places = Places { runtime: top.join("run"), computer: top.join("rouge"), apps: None };
    let teller = Teller::new(places).unwrap();
    let bell = Bell::new().unwrap();
    let woken = Arc::new(Bell::new().unwrap());
    let rung = Arc::clone(&woken);
    std::thread::spawn(move || {
        tell(teller, &bell, || (Some(true), false), Downloads::default, move || rung.ring(), || {})
    });
    let is_over = Arc::new(std::sync::atomic::AtomicBool::new(false));
    // Names that a session's holder could have, made and taken away.
    let flood: Vec<_> = (0..16)
        .map(|n| {
            let (sessions, is_over) = (sessions.clone(), Arc::clone(&is_over));
            std::thread::spawn(move || {
                let mut turn = 0u32;
                while !is_over.load(std::sync::atomic::Ordering::Relaxed) {
                    turn = turn.wrapping_add(1);
                    let name = sessions.join(format!("{n:04x}{turn:08x}"));
                    let _ = std::fs::File::create(&name);
                    let _ = std::fs::remove_file(&name);
                }
            })
        })
        .collect();
    std::thread::sleep(Duration::from_millis(500));
    woken.hear();
    std::fs::write(top.join("new"), "x").unwrap();
    std::fs::rename(top.join("new"), top.join("run/requests")).unwrap();
    let mut polled = [libc::pollfd { fd: woken.0.as_raw_fd(), events: libc::POLLIN, revents: 0 }];
    poll(&mut polled, Some(Instant::now() + Duration::from_secs(1)));
    is_over.store(true, std::sync::atomic::Ordering::Relaxed);
    flood.into_iter().for_each(|f| f.join().unwrap());
    assert!(polled[0].revents != 0, "not heard");
    std::fs::remove_dir_all(top).unwrap();
}

#[test]
fn one_turn_takes_only_so_much_and_a_write_into_a_holders_file_is_no_event() {
    let top = temp("turn");
    let sessions = top.join("run/run-0123456789ab/sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let places = Places { runtime: top.join("run"), computer: top.join("rouge"), apps: None };
    let mut teller = Teller::new(places).unwrap();
    let file = sessions.join("aaaaaaaaaaaa");
    std::fs::write(&file, "").unwrap();
    assert!(teller.take().is_session);
    std::fs::write(&file, "written again").unwrap();
    assert!(!teller.take().is_session, "a write is told of");
    // More than one turn's worth, and the file replaced behind it.
    for n in 0..4000 {
        std::fs::write(sessions.join(format!("{n:012x}")), "").unwrap();
    }
    std::fs::write(top.join("new"), "x").unwrap();
    std::fs::rename(top.join("new"), top.join("run/requests")).unwrap();
    assert!(!teller.take().is_replaced, "all was taken in one turn");
    assert!((0..8).any(|_| teller.take().is_replaced), "and then the rest");
    std::fs::remove_dir_all(top).unwrap();
}
