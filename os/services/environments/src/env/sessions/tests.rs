use super::*;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

/// `connection` with places of its own.
fn served(person: &Person, who: Who, conn: UnixStream) {
    let place = Place::take(&Arc::new(AtomicUsize::new(0)), 1).unwrap();
    connection(person, who, conn, &Arc::new(AtomicUsize::new(0)), place);
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("re-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sessions")).unwrap();
    dir
}

#[test]
fn a_holder_is_reached_through_no_link_and_only_at_a_socket() {
    let dir = scratch("connect");
    let folder = dir.join("sessions");
    let _outside = UnixListener::bind(dir.join("outside")).unwrap();
    let _holder = UnixListener::bind(folder.join("real")).unwrap();
    std::os::unix::fs::symlink(dir.join("outside"), folder.join("link")).unwrap();
    std::fs::write(folder.join("file"), "x").unwrap();
    assert!(connect(&folder, "real").is_ok());
    for bad in ["link", "file", "none", "../outside"] {
        assert!(connect(&folder, bad).is_err(), "{bad}");
    }
    // The folder itself as a link.
    std::os::unix::fs::symlink(&folder, dir.join("other")).unwrap();
    assert!(connect(&dir.join("other"), "real").is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_list_says_development_mode_on_or_off_and_nothing_where_it_is_not_known() {
    let said = |dev_mode| list_answer(Vec::new(), dev_mode)["parameters"].clone();
    assert_eq!(said(Some(true)), json!({"environments": [], "takes_no_folder": true, "dev_mode": true}));
    assert_eq!(said(Some(false)), json!({"environments": [], "takes_no_folder": true, "dev_mode": false}));
    assert_eq!(said(None), json!({"environments": [], "takes_no_folder": true}));
}

#[test]
fn what_a_holder_says_of_itself_is_bounded() {
    assert_eq!(info(br#"{"name":"work","windows":2}"#), Some(("work".into(), 2)));
    let long = format!(r#"{{"name":"a\nb{}","windows":1}}"#, "x".repeat(500));
    let (name, _) = info(long.as_bytes()).unwrap();
    assert!(name.chars().count() <= 64 && !name.contains('\n'), "{name}");
    assert_eq!(info(b"{"), None);
    assert_eq!(info(br#"{"name":"x","windows":-1}"#), None);
}

/// A window and a holder, with `relay` between them.
fn between(early: Vec<u8>, why: Option<&'static str>) -> (UnixStream, UnixStream, std::thread::JoinHandle<()>) {
    let (window, ours) = UnixStream::pair().unwrap();
    let (holder, theirs) = UnixStream::pair().unwrap();
    for stream in [&window, &holder] {
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    }
    let running = std::thread::spawn(move || relay(ours, theirs, early, move || why.map(str::to_owned)));
    (window, holder, running)
}

fn framed(frames: &[(u8, &[u8])]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (kind, payload) in frames {
        crate::frame::put(&mut bytes, *kind, payload);
    }
    bytes
}

fn all(mut stream: &UnixStream) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    bytes
}

#[test]
fn frames_go_both_ways_and_those_that_are_not_a_sides_to_send_close_it() {
    use crate::frame::*;
    let early = framed(&[(INPUT, b"early")]);
    let (mut window, mut holder, running) = between(early.clone(), None);
    let input = framed(&[(INPUT, b"ls\r"), (SIZE, &size(30, 100))]);
    window.write_all(&input).unwrap();
    let mut got = vec![0; early.len() + input.len()];
    holder.read_exact(&mut got).unwrap();
    assert_eq!(got, [early, input].concat());
    let output = framed(&[(IN_FORCE, &size(30, 100)), (OUTPUT, b"hi"), (REPLAYED, b""), (ENDED, &[0; 4])]);
    holder.write_all(&output).unwrap();
    drop(holder);
    // Ended: nothing is added.
    assert_eq!(all(&window), output);
    running.join().unwrap();
    // A window may not end a session or ask the holder's own.
    for kind in [END, INFO, ATTACH, ENDED] {
        let (mut window, holder, running) = between(Vec::new(), None);
        window.write_all(&framed(&[(kind, b"")])).unwrap();
        assert_eq!(all(&holder), b"", "{kind}");
        running.join().unwrap();
    }
    // Nor a holder send what is not output.
    let (window, mut holder, running) = between(Vec::new(), None);
    holder.write_all(&framed(&[(INFO, b"{}")])).unwrap();
    assert_eq!(all(&window), b"");
    running.join().unwrap();
}

#[test]
fn a_window_that_detaches_is_passed_on_and_let_go() {
    use crate::frame::*;
    let (mut window, holder, running) = between(Vec::new(), None);
    window.write_all(&framed(&[(DETACH, b"")])).unwrap();
    assert_eq!(all(&holder), framed(&[(DETACH, b"")]));
    assert_eq!(all(&window), b"");
    running.join().unwrap();
}

#[test]
fn a_stream_that_stops_without_an_end_says_why_where_that_is_known() {
    use crate::frame::*;
    let (window, holder, running) = between(Vec::new(), Some("Developer Mode is off"));
    drop(holder);
    let said = all(&window);
    assert_eq!(said, framed(&[(OUTPUT, b"\r\n\x1b[0m[Developer Mode is off]\r\n")]));
    running.join().unwrap();
}

#[test]
fn a_window_that_reads_nothing_is_let_go_when_its_holder_drops_it() {
    use crate::frame::*;
    let (window, mut holder, running) = between(Vec::new(), None);
    let chunk = framed(&[(OUTPUT, &[b'x'; 60_000])]);
    holder.set_write_timeout(Some(Duration::from_secs(1))).unwrap();
    // Until the way is full: the relay holds no more than it may.
    let mut sent = 0;
    while holder.write_all(&chunk).is_ok() {
        sent += chunk.len();
        assert!(sent < 8 << 20, "held without end");
    }
    // It took some before it was full.
    assert!(sent > 200_000, "{sent}");
    drop(holder);
    running.join().unwrap();
    drop(window);
}

/// A person with one environment, in a scratch folder.
fn someone(name: &str) -> (std::path::PathBuf, Person, String) {
    let dir = scratch(name);
    let person = Person { uid: 1000, home: dir.join("home"), runtime: dir.join("run") };
    let id = "0123456789ab".to_owned();
    std::fs::create_dir_all(person.environments()).unwrap();
    let record = crate::record::Record { id: id.clone(), name: "one".into(), image: "x".into(), folders: vec![], home: crate::record::root_home(), color: String::new() };
    person.save(&record).unwrap();
    std::fs::create_dir_all(holders(&person, &id)).unwrap();
    (dir, person, id)
}

/// A holder that says `answer` to whatever it is asked, and closes; with none,
/// it keeps the connection and says nothing.
fn holder(folder: &Path, session: &str, answer: Option<Vec<u8>>) {
    let listener = UnixListener::bind(folder.join(session)).unwrap();
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let _ = stream.read(&mut [0; 64]);
            match &answer {
                Some(answer) => drop(stream.write_all(answer)),
                None => kept.push(stream),
            }
        }
    });
}

#[test]
fn sessions_that_do_not_end_have_one_time_for_all_of_them() {
    let (dir, person, id) = someone("ending");
    let folder = holders(&person, &id);
    for session in ["aaaaaaaaaaaa", "bbbbbbbbbbbb", "cccccccccccc"] {
        // Says what it is, and takes the end without ending.
        let listener = UnixListener::bind(folder.join(session)).unwrap();
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            for (n, stream) in listener.incoming().enumerate() {
                let Ok(mut stream) = stream else { return };
                let _ = stream.read(&mut [0; 64]);
                match n {
                    0 => drop(stream.write_all(&named_so("stays").unwrap())),
                    _ => kept.push(stream),
                }
            }
        });
    }
    let began = Instant::now();
    assert_eq!(end_all(&person, &id, "rebuilt").len(), 3);
    assert!(began.elapsed() < ENDING + Duration::from_secs(2), "{:?}", began.elapsed());
    let _ = std::fs::remove_dir_all(dir);
}

fn named_so(name: &str) -> Option<Vec<u8>> {
    Some(framed(&[(crate::frame::INFO, format!(r#"{{"name":"{name}","windows":0}}"#).as_bytes())]))
}

fn ids(found: &[Value]) -> Vec<&str> {
    found.iter().filter_map(|s| s["id"].as_str()).collect()
}

#[test]
fn a_holder_that_says_much_of_itself_is_not_listened_to() {
    let (dir, person, id) = someone("much");
    let folder = holders(&person, &id);
    holder(&folder, "aaaaaaaaaaaa", named_so("work"));
    let more = format!(r#"{{"name":"much","windows":0,"more":"{}"}}"#, "x".repeat(8000));
    holder(&folder, "bbbbbbbbbbbb", Some(framed(&[(crate::frame::INFO, more.as_bytes())])));
    assert_eq!(ids(&sessions_of(&person, &id)), ["aaaaaaaaaaaa"]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn holders_that_say_nothing_hide_no_other() {
    let (dir, person, id) = someone("silent");
    let folder = holders(&person, &id);
    holder(&folder, "000000000000", None);
    holder(&folder, "000000000001", None);
    holder(&folder, "ffffffffffff", named_so("work"));
    assert_eq!(ids(&sessions_of(&person, &id)), ["ffffffffffff"]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn files_that_are_no_socket_hide_no_session() {
    let (dir, person, id) = someone("junk");
    let folder = holders(&person, &id);
    holder(&folder, "ffffffffffff", named_so("work"));
    for i in 0..2000 {
        std::fs::write(folder.join(format!("{i:012x}")), "").unwrap();
    }
    assert_eq!(ids(&sessions_of(&person, &id)), ["ffffffffffff"]);
    let _ = std::fs::remove_dir_all(dir);
}

/// What `Attach` answers where the session's holder does as `holder` does.
fn attached(name: &str, says: Option<Vec<u8>>) -> (Value, Vec<u8>) {
    attached_to(name, Value::Null, |folder| holder(folder, "aaaaaaaaaaaa", says))
}

/// The same, with `sizes` as the call has it and a holder made by `make`.
fn attached_to(name: &str, sizes: Value, make: impl FnOnce(&Path)) -> (Value, Vec<u8>) {
    let (dir, person, id) = someone(name);
    make(&holders(&person, &id));
    let (mut window, ours) = UnixStream::pair().unwrap();
    window.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let serving = std::thread::spawn(move || served(&person, Who::Person, ours));
    let call = json!({"method": format!("{INTERFACE}.Attach"), "upgrade": true,
                      "parameters": {"environment": id, "session": "aaaaaaaaaaaa", "rows": 24, "columns": 80, "sizes": sizes}});
    window.write_all(format!("{call}\0").as_bytes()).unwrap();
    let heard = all(&window);
    serving.join().unwrap();
    let end = heard.iter().position(|&b| b == 0).unwrap();
    let _ = std::fs::remove_dir_all(dir);
    (serde_json::from_slice(&heard[..end]).unwrap(), heard[end + 1..].to_vec())
}

#[test]
fn attach_says_yes_only_once_the_holder_has_let_the_window_in() {
    use crate::frame::*;
    // Closed with no word, as a holder does with a ninth window.
    let (said, _) = attached("not-let-in", Some(Vec::new()));
    assert_eq!(said["error"], format!("{INTERFACE}.Refused"), "{said}");
    let frames = framed(&[(IN_FORCE, &size(24, 80)), (REPLAYED, b""), (ENDED, &[0; 4])]);
    let (said, after) = attached("let-in", Some(frames.clone()));
    assert_eq!(said, json!({"parameters": {}}));
    assert_eq!(after, frames);
}

/// A holder of a session that knows `ATTACH_SIZED`, or one from before it,
/// which closes at it; `asked` gets the kind of each question.
fn holder_of(folder: &Path, knows_sizes: bool, answer: Vec<u8>, asked: std::sync::mpsc::Sender<u8>) {
    let listener = UnixListener::bind(folder.join("aaaaaaaaaaaa")).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut head = [0; 9];
            if stream.read_exact(&mut head).is_err() {
                continue;
            }
            let _ = asked.send(head[0]);
            if head[0] == crate::frame::ATTACH || knows_sizes {
                let _ = stream.write_all(&answer);
            }
        }
    });
}

#[test]
fn the_sizes_are_asked_of_the_holder_only_for_a_window_that_asks_for_them() {
    use crate::frame::*;
    let frames = framed(&[(IN_FORCE, &size(30, 110)), (OUTPUT, b"a"), (IN_FORCE, &size(24, 80)), (REPLAYED, b""), (ENDED, &[0; 4])]);
    let cases = [
        ("new-asked", json!(true), true, vec![ATTACH_SIZED]),
        ("new-not", json!(false), true, vec![ATTACH]),
        ("new-left-out", Value::Null, true, vec![ATTACH]),
        ("old-not", Value::Null, false, vec![ATTACH]),
        // It closes at the question it does not know, and is asked as before.
        ("old-asked", json!(true), false, vec![ATTACH_SIZED, ATTACH]),
    ];
    for (name, sizes, knows, kinds) in cases {
        let (asked, hears) = std::sync::mpsc::channel();
        let (said, after) = attached_to(name, sizes, |folder| holder_of(folder, knows, frames.clone(), asked));
        assert_eq!(said, json!({"parameters": {}}), "{name}");
        assert_eq!(after, frames, "{name}");
        assert_eq!(hears.try_iter().collect::<Vec<_>>(), kinds, "{name}");
    }
    let (said, _) = attached_to("not-a-bool", json!(1), |_| {});
    assert_eq!(said["error"], format!("{INTERFACE}.BadRequest"), "{said}");
}

/// The frames in `bytes`, all of them whole.
fn frames(mut bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut found = Vec::new();
    while !bytes.is_empty() {
        let length = u32::from_le_bytes(bytes[1..5].try_into().unwrap()) as usize;
        found.push((bytes[0], bytes[5..5 + length].to_vec()));
        bytes = &bytes[5 + length..];
    }
    found
}

#[test]
fn a_long_input_is_passed_on_in_pieces_and_no_other_frame_is_held_whole() {
    use crate::frame::*;
    let (mut window, mut holder, running) = between(Vec::new(), None);
    let long: Vec<u8> = (0..MAX).map(|i| (i % 251) as u8).collect();
    let sent = framed(&[(INPUT, &long), (SIZE, &size(30, 100))]);
    let writing = std::thread::spawn(move || {
        window.write_all(&sent).unwrap();
        window
    });
    // Sixteen pieces and the size.
    let mut got = vec![0; MAX + 16 * 5 + 9];
    holder.read_exact(&mut got).unwrap();
    let window = writing.join().unwrap();
    let got = frames(&got);
    let (last, pieces) = got.split_last().unwrap();
    assert!(pieces.iter().all(|(kind, piece)| *kind == INPUT && piece.len() <= 1 << 16), "{}", pieces.len());
    assert_eq!(pieces.iter().flat_map(|p| p.1.clone()).collect::<Vec<u8>>(), long);
    assert_eq!(*last, (SIZE, size(30, 100).to_vec()));
    drop(window);
    running.join().unwrap();
    // A holder gives its output in pieces: a longer one is none of its.
    let (window, mut holder, running) = between(Vec::new(), None);
    let _ = holder.write_all(&framed(&[(OUTPUT, &vec![b'x'; 100_000])]));
    assert_eq!(all(&window), b"");
    running.join().unwrap();
}

#[test]
fn a_frame_with_a_payload_that_is_not_its_kinds_closes_the_stream() {
    use crate::frame::*;
    for (kind, payload) in [(IN_FORCE, &b"123"[..]), (IN_FORCE, &[0; 4][..]), (ENDED, &b""[..]), (REPLAYED, &b"x"[..])] {
        let (window, mut holder, running) = between(Vec::new(), None);
        holder.write_all(&framed(&[(kind, payload)])).unwrap();
        assert_eq!(all(&window), b"", "{kind}");
        running.join().unwrap();
    }
    for (kind, payload) in [(SIZE, &b"1"[..]), (DETACH, &b"x"[..])] {
        let (mut window, holder, running) = between(Vec::new(), None);
        window.write_all(&framed(&[(kind, payload)])).unwrap();
        assert_eq!(all(&holder), b"", "{kind}");
        running.join().unwrap();
    }
}

#[test]
fn a_command_that_does_not_end_is_ended() {
    let mut slow = std::process::Command::new("/bin/sleep");
    slow.arg("600");
    assert_eq!(within(Duration::from_millis(200), &slow).status().unwrap().code(), Some(124));
}

#[test]
fn what_a_window_sent_last_reaches_its_holder_though_it_has_gone() {
    use crate::frame::*;
    for detaches in [false, true] {
        let (mut window, holder, running) = between(Vec::new(), None);
        let mut sent = framed(&[(INPUT, b"exit\r")]);
        if detaches {
            sent.extend(framed(&[(DETACH, b"")]));
        }
        window.write_all(&sent).unwrap();
        drop(window);
        assert_eq!(all(&holder), sent, "{detaches}");
        running.join().unwrap();
    }
}

#[test]
fn a_first_frame_has_a_size_that_can_be_and_one_time_for_all_of_it() {
    use crate::frame::*;
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    theirs.write_all(&framed(&[(IN_FORCE, &size(0, 0))])).unwrap();
    assert_eq!(let_in(&mut ours, ATTACH, 24, 80), None);
    // A byte at a time, each well within the time, all of them far past it.
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    ours.set_read_timeout(Some(HOLDER)).unwrap();
    let dripping = std::thread::spawn(move || {
        for byte in framed(&[(IN_FORCE, &size(24, 80))]) {
            std::thread::sleep(Duration::from_millis(1500));
            if theirs.write_all(&[byte]).is_err() {
                break;
            }
        }
    });
    assert_eq!(let_in(&mut ours, ATTACH, 24, 80), None);
    drop(ours);
    dripping.join().unwrap();
}

#[test]
fn a_call_longer_than_the_longest_is_not_taken_though_its_end_has_come() {
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    let writing = std::thread::spawn(move || {
        let mut call = vec![b'x'; CALL + 100];
        call.push(0);
        let _ = theirs.write_all(&call);
        theirs
    });
    assert_eq!(next_call(&mut ours, &mut Vec::new()), None);
    drop(ours);
    let _ = writing.join();
}

#[test]
fn an_exec_that_failed_is_not_said_to_have_started_nothing_where_that_is_not_known() {
    use std::os::unix::process::ExitStatusExt;
    let status = |raw| std::process::ExitStatus::from_raw(raw);
    let code = |code: i32| status(code << 8);
    assert_eq!(begun(code(0), || false), Ok(()));
    assert_eq!(begun(code(125), || true), Ok(()));
    assert_eq!(begun(code(125), || false), Err(refused("not_started")));
    for unsaid in [code(124), code(137), status(9)] {
        assert_eq!(begun(unsaid, || false), Err(not_known()), "{unsaid}");
    }
}

#[test]
fn who_is_answered() {
    let dir = scratch("answered");
    let (terminal, reserved) = (dir.join("terminal"), dir.join("reserved-ids"));
    std::fs::write(&reserved, "rouge-reserved-ids 1\ncom.rougeos\n").unwrap();
    let core = Path::new("/usr/share/core");
    // The image's build of whatever asks.
    let mounts = |id: &str| {
        let theirs = format!("50 1 0:40 /usr/share/core/app/{id}/a/b/c/files /app ro - x o ro\n51 1 0:40 /usr/share/core/runtime/r/a/1/c/files /usr ro - x o ro\n");
        Some((theirs, "20 1 0:40 / / rw - x d rw\n".to_owned()))
    };
    let is = |sandbox: Sandbox| {
        let kind = Kind::User { sandbox };
        let id = match &kind {
            Kind::User { sandbox: Sandbox::Flatpak { app_id } } => app_id.clone(),
            _ => String::new(),
        };
        who(&kind, &terminal, &reserved, core, &|| mounts(&id))
    };
    let app = |id: &str| is(Sandbox::Flatpak { app_id: id.into() }) == Some(Who::Terminal);
    assert!(is(Sandbox::None) == Some(Who::Person) && !app("com.rougeos.Terminal"), "an image that names no Terminal");
    std::fs::write(&terminal, "rouge-terminal 1\ncom.rougeos.Terminal\n").unwrap();
    assert!(is(Sandbox::None) == Some(Who::Person) && app("com.rougeos.Terminal"));
    for id in ["com.rougeos.Store", "com.rougeos.Files", "org.example.Terminal"] {
        assert!(!app(id), "{id}");
    }
    for kind in [Kind::Root, Kind::System { unit: "x.service".into() }] {
        assert!(who(&kind, &terminal, &reserved, core, &|| mounts("com.rougeos.Terminal")).is_none(), "{kind:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Spec 43 section 5: the Terminal's calls, and every other one is the
/// person's alone.
#[test]
fn the_terminal_has_its_calls_and_no_other() {
    let declared: Vec<&str> = DESCRIPTION.lines().filter_map(|l| l.strip_prefix("method ")?.split('(').next()).collect();
    assert!(declared.len() > 12, "{declared:?}");
    let may = |m: &str| Who::Terminal.may_call(&format!("{INTERFACE}.{m}"));
    let its: Vec<&str> = declared.iter().copied().filter(|m| may(m)).collect();
    assert_eq!(its, ["List", "Sessions", "NewSession", "EndSession", "Watch", "Attach"]);
    assert!(declared.iter().all(|m| Who::Person.may_call(&format!("{INTERFACE}.{m}"))));
    assert!(Who::Terminal.may_call("org.varlink.service.GetInfo"));
    assert!(!Who::Terminal.may_call("Create") && !Who::Terminal.may_call("com.example.List"));
}

/// What a connection of `who` hears to one call, with a person's environment.
fn called(name: &str, who: Who, method: &str) -> (Value, bool) {
    let (dir, person, id) = someone(name);
    let (mut caller, ours) = UnixStream::pair().unwrap();
    caller.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let call = json!({"method": format!("{INTERFACE}.{method}"), "parameters": {"environment": id}});
    caller.write_all(format!("{call}\0").as_bytes()).unwrap();
    caller.shutdown(std::net::Shutdown::Write).unwrap();
    let kept = person.folder_of(&id);
    served(&person, who, ours);
    let heard = all(&caller);
    let end = heard.iter().position(|&b| b == 0).unwrap();
    let there = kept.join("environment.json").exists();
    let _ = std::fs::remove_dir_all(dir);
    (serde_json::from_slice(&heard[..end]).unwrap(), there)
}

#[test]
fn a_call_that_is_not_the_terminals_is_refused_and_not_done() {
    for method in ["Create", "Images", "Apps", "SetColor", "Rename", "SetFolders", "Stop", "Remove", "Fetch", "Link", "Unlink", "Rebuild", "CancelRebuild"] {
        let (said, there) = called("not-its", Who::Terminal, method);
        assert_eq!(said["parameters"]["reason"], "not_allowed", "{method}: {said}");
        assert!(there, "{method}");
    }
}

#[test]
fn create_takes_an_id_of_the_list_and_the_default_without_one() {
    let entry = |id: &str, default| image::Image { id: id.into(), name: id.into(), image: format!("a.io/{id}"), default };
    let of = |parameters: Value| image_of(Ok(vec![entry("one", false), entry("two", true)]), &parameters);
    assert_eq!(of(json!({})), Ok(Ok("a.io/two".into())));
    assert_eq!(of(json!({"image": null})), Ok(Ok("a.io/two".into())));
    assert_eq!(of(json!({"image": "one"})), Ok(Ok("a.io/one".into())));
    for unknown in ["three", "", "a.io/one"] {
        assert_eq!(of(json!({ "image": unknown })).unwrap_err()["parameters"]["reason"], "image", "{unknown}");
    }
    assert_eq!(of(json!({"image": 1})), Err(bad()));
    // A list that cannot be read is no fault of the word.
    assert_eq!(image_of(Err("no list".into()), &json!({"image": "one"})), Ok(Err("no list".into())));
}

#[test]
fn a_watch_is_asked_with_more_takes_no_connections_place_and_there_are_only_so_many() {
    let _no_teller = watch::TELLER_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (top, person, _) = someone("watch");
    let person = Arc::new(person);
    let connections = Arc::new(AtomicUsize::new(0));
    let watching = Arc::new(AtomicUsize::new(0));
    // What a call of `Watch` is answered with, and the places held then.
    let call = |more: bool, most_taken: bool| {
        let (mut caller, ours) = UnixStream::pair().unwrap();
        let place = Place::take(&connections, CONNECTIONS).unwrap();
        watching.store(if most_taken { WATCHERS } else { 0 }, Ordering::Relaxed);
        let (person, watching_there) = (Arc::clone(&person), Arc::clone(&watching));
        let serving = std::thread::spawn(move || connection(&person, Who::Terminal, ours, &watching_there, place));
        let said = json!({"method": format!("{INTERFACE}.Watch"), "more": more, "parameters": {}});
        caller.write_all(format!("{said}\0").as_bytes()).unwrap();
        caller.shutdown(std::net::Shutdown::Write).unwrap();
        let said = all(&caller);
        serving.join().unwrap();
        let said: Value = serde_json::from_slice(said.strip_suffix(b"\0").unwrap()).unwrap();
        said["error"].as_str().map(|e| e.rsplit('.').next().unwrap().to_owned() + &said["parameters"]["reason"].to_string())
    };
    assert_eq!(call(false, false).as_deref(), Some("BadRequestnull"));
    assert_eq!(call(true, true).as_deref(), Some("Refused\"busy\""));
    // No teller in a test: refused, having taken and given back its places.
    assert_eq!(call(true, false).as_deref(), Some("Refused\"failed\""));
    assert_eq!((connections.load(Ordering::Relaxed), watching.load(Ordering::Relaxed)), (0, 0));
    std::fs::remove_dir_all(top).unwrap();
}

#[test]
fn an_empty_list_of_folders_is_taken_and_a_call_with_no_list_is_malformed() {
    let (dir, person, _) = someone("no-folder");
    assert_eq!(folders_of(&person, &json!({"folders": []})), Ok(vec![]));
    for parameters in [json!({}), json!({"folders": null}), json!({"folders": "a"}), json!({"folders": [1]})] {
        assert_eq!(folders_of(&person, &parameters), Err(bad()), "{parameters}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_session_of_an_environment_with_no_folder_is_listed_with_none() {
    let (dir, person, id) = someone("listed-none");
    holder(&holders(&person, &id), "aaaaaaaaaaaa", named_so("work"));
    let found = sessions_of(&person, &id);
    assert_eq!(ids(&found), ["aaaaaaaaaaaa"]);
    assert!(!found[0].as_object().unwrap().contains_key("folder"), "{found:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_terminals_connections_take_no_place_of_the_persons_programs() {
    let held = Held::default();
    let take = |who| Place::take(held.of(who), CONNECTIONS);
    for (full, other) in [(Who::Terminal, Who::Person), (Who::Person, Who::Terminal)] {
        let all: Vec<_> = (0..CONNECTIONS).map(|_| take(full).unwrap()).collect();
        assert!(take(full).is_none());
        assert!(take(other).is_some(), "{full:?} left no place");
        drop(all);
    }
}
