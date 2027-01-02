//! The kinds that apps define (crate::app_kinds), as the opener, the list of kinds and the dialogs'
//! filters meet them, against a stand-in for the apps service.

use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::tests::World;
use super::*;
use crate::app_kinds::{AppKinds, WITHIN};
use crate::filters::{Filter, match_names};

/// The service: each call is counted and kept, and answered with `answer`; None answers nothing and
/// holds the connection.
struct Service {
    calls: Arc<AtomicUsize>,
    said: Arc<Mutex<String>>,
}

impl Service {
    fn new(w: &World, answer: Option<String>) -> Service {
        let folder = w.0.join("run/rouge-apps");
        std::fs::create_dir_all(&folder).unwrap();
        let listener = UnixListener::bind(folder.join("apps")).unwrap();
        let service = Service { calls: Arc::default(), said: Arc::default() };
        let (calls, said) = (service.calls.clone(), service.said.clone());
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for mut stream in listener.incoming().flatten() {
                let mut call = Vec::new();
                let mut byte = [0];
                while stream.read(&mut byte).is_ok_and(|n| n == 1) && byte[0] != 0 {
                    call.push(byte[0]);
                }
                *said.lock().unwrap() = String::from_utf8_lossy(&call).into_owned();
                calls.fetch_add(1, Ordering::SeqCst);
                match &answer {
                    Some(answer) => _ = stream.write_all(format!("{answer}\0").as_bytes()),
                    None => held.push(stream),
                }
            }
        });
        service
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

fn kind(app: &str, kind: &str, extensions: &[&str], name: &str) -> serde_json::Value {
    serde_json::json!({ "app": app, "kind": kind, "extensions": extensions, "name": { "en": name, "fr-FR": format!("{name} (fr)") } })
}

fn answer(kinds: &[serde_json::Value]) -> Option<String> {
    Some(serde_json::json!({ "parameters": { "kinds": kinds } }).to_string())
}

fn effect() -> Option<String> {
    answer(&[kind("org.maker", "application/x-effect", &["ecproj", "ecprojx"], "Effect project")])
}

fn places(w: &World) -> Places {
    let mut places = w.places();
    places.env.push(("XDG_RUNTIME_DIR".into(), w.0.join("run").into()));
    places
}

/// A world with the app that defines the kind, and its files.
fn world(name: &str) -> World {
    let w = World::new(name);
    w.app("flatpak", "org.maker", "application/x-effect;");
    for file in ["a.ecproj", "B.ECPROJ", "c.ecprojx", "a.txt", "x.unknown", "plain"] {
        w.put(&format!("files/{file}"), "");
    }
    w
}

/// The kind and the default app of each file.
fn of(w: &World, places: &Places, files: &[&str]) -> Vec<(String, Option<String>)> {
    let paths: Vec<PathBuf> = files.iter().map(|f| w.0.join("files").join(f)).collect();
    let found = candidates(&paths, places, &Disks::default());
    found.into_iter().map(|c| c.map(|c| (c.kind, c.default.ok().map(|d| d.0))).unwrap()).collect()
}

fn to(kind: &str, app: &str) -> (String, Option<String>) {
    (kind.into(), (!app.is_empty()).then(|| app.into()))
}

#[test]
fn an_apps_kind_opens_in_its_app_and_the_service_is_asked_once_for_many_files() {
    let w = world("ak-open");
    let service = Service::new(&w, effect());
    let found = of(&w, &places(&w), &["a.ecproj", "B.ECPROJ", "c.ecprojx", "x.unknown", "a.txt"]);
    let effect = to("application/x-effect", "org.maker");
    assert_eq!(found[..3], [effect.clone(), effect.clone(), effect]);
    assert_eq!(found[3], to("application/octet-stream", ""));
    assert_eq!(found[4].0, "text/plain");
    assert_eq!(service.calls(), 1);
    assert!(service.said.lock().unwrap().contains("com.rougeos.Apps.FileKinds"), "{}", service.said.lock().unwrap());
}

#[test]
fn it_is_not_asked_for_names_the_system_knows_or_that_have_no_ending() {
    let w = world("ak-known");
    let service = Service::new(&w, effect());
    of(&w, &places(&w), &["a.txt", "a.png", "plain"]);
    let mut sandboxed = places(&w);
    sandboxed.is_sandboxed = true;
    assert!(AppKinds::ask(&sandboxed, &Kinds::read(&Arc::new(sandboxed.clone())).mime).kinds().next().is_none());
    assert_eq!(service.calls(), 0);
}

#[test]
fn the_systems_table_wins_over_what_an_app_says() {
    let w = World::new("ak-wins");
    // Whole names, wildcards and compound endings of the system's.
    w.put("image/mime/globs2", "50:image/png:*.png\n50:a/whole:build.app\n50:a/wild:read*\n50:a/compound:*.tar.gz\n50:a/two:*.two\n");
    for file in ["build.app", "readme.own", "x.tar.gz", "a.png", "a.own", "a.app", "a.gz"] {
        w.put(&format!("files/{file}"), "");
    }
    w.app("flatpak", "org.greedy", "a/own;a/two;image/png;x-scheme-handler/x;inode/x;");
    let greedy = answer(&[
        kind("org.greedy", "a/own", &["own", "app", "gz", "png", "two", "Bad", "has.dot", "waytoolongtobeanyextension"], "Own"),
        // Kinds the system has, or that no app may define.
        kind("org.greedy", "a/two", &["two2"], "Two"),
        kind("org.greedy", "image/png", &["png2"], "Png"),
        kind("org.greedy", "x-scheme-handler/x", &["s"], "Scheme"),
        kind("org.greedy", "inode/x", &["i"], "Inode"),
    ]);
    let _service = Service::new(&w, greedy);
    let places = places(&w);
    let found: Vec<String> = of(&w, &places, &["build.app", "readme.own", "x.tar.gz", "a.png", "a.own", "a.app", "a.gz"]).into_iter().map(|f| f.0).collect();
    assert_eq!(found, ["a/whole", "a/wild", "a/compound", "image/png", "a/own", "a/own", "a/own"]);
    let db = Kinds::read(&Arc::new(places.clone())).mime;
    let checked = AppKinds::ask(&places, &db);
    assert_eq!(checked.kinds().collect::<Vec<_>>(), ["a/own"]);
    assert_eq!(checked.extensions("a/own").unwrap(), ["own", "app", "gz"]);
}

#[test]
fn a_service_that_is_absent_old_slow_or_wrong_leaves_the_system_alone() {
    let answers: [(&str, Option<Option<String>>); 6] = [
        ("absent", None),
        ("old", Some(Some(r#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#.into()))),
        ("garbage", Some(Some("not json".into()))),
        ("shape", Some(Some(r#"{"parameters":{"kinds":[{"kind":1}]}}"#.into()))),
        ("huge", Some(Some("x".repeat(crate::app_kinds::MAX_ANSWER as usize + 10)))),
        ("slow", Some(None)),
    ];
    for (name, answer) in answers {
        let w = world(&format!("ak-{name}"));
        let _service = answer.map(|answer| Service::new(&w, answer));
        let since = Instant::now();
        assert_eq!(of(&w, &places(&w), &["a.ecproj", "a.txt"])[0], to("application/octet-stream", ""), "{name}");
        assert!(since.elapsed() < WITHIN + Duration::from_secs(2), "{name}: {:?}", since.elapsed());
    }
}

#[test]
fn a_viewer_of_another_apps_kind_is_offered_and_two_apps_may_share_an_ending() {
    let w = world("ak-viewer");
    w.app("flatpak", "org.viewer", "application/x-effect;");
    let both = answer(&[kind("org.maker", "application/x-effect", &["ecproj"], "Effect"), kind("org.other", "application/x-other", &["ecproj"], "Other")]);
    let _service = Service::new(&w, both.clone());
    let path = w.0.join("files/a.ecproj");
    let one = candidates(std::slice::from_ref(&path), &places(&w), &Disks::default()).remove(0).unwrap();
    let ids: Vec<&str> = one.apps.iter().map(|a| a.id.as_str()).collect();
    assert_eq!((ids, one.default.is_err()), (vec!["org.maker", "org.viewer"], true), "two that declare it: asked");
    w.app("flatpak", "org.other", "application/x-other;");
    let one = candidates(&[path], &places(&w), &Disks::default()).remove(0).unwrap();
    assert_eq!((one.kind.as_str(), one.apps.len()), ("application/x-effect", 3), "the first app by id names the kind");
}

#[test]
fn the_list_of_kinds_has_an_apps_kind_with_its_name_and_endings() {
    let w = world("ak-list");
    let service = Service::new(&w, effect());
    let mut places = places(&w);
    places.locale = crate::entries::Locale::new("fr_FR.UTF-8@euro");
    let rows = kinds::openable(&places, &Disks::default()).unwrap();
    let row = rows.iter().find(|row| row.found.kind == "application/x-effect").expect("listed");
    assert_eq!(row.name.as_ref().map(|n| (n.text.as_str(), n.language.as_deref())), Some(("Effect project (fr)", Some("fr-FR"))));
    assert_eq!(row.extensions, ["ecproj", "ecprojx"]);
    assert!(service.said.lock().unwrap().contains(r#""languages":["fr-FR","fr"]"#), "{}", service.said.lock().unwrap());
    assert!(kinds::for_kind("Application/X-Effect", &places, &Disks::default()).unwrap().is_some());
    let asked = service.calls();
    for known in ["image/png", "x-scheme-handler/https", "inode/directory"] {
        kinds::for_kind(known, &places, &Disks::default()).unwrap();
    }
    assert_eq!(service.calls(), asked, "a kind of the system's, or a link's");
}

#[test]
fn a_filter_that_names_an_apps_kind_lets_its_files_through() {
    let w = world("ak-filter");
    let service = Service::new(&w, effect());
    let places = places(&w);
    let names: [&[u8]; 4] = [b"a.ecproj", b"a.png", b"a.txt", b"x.unknown"];
    let run = |kinds: &[&str]| {
        let filters = [Filter { kinds: kinds.iter().map(|k| k.to_string()).collect(), patterns: Vec::new() }];
        let mime = || Kinds::read(&Arc::new(places.clone())).mime;
        match_names(names.into_iter(), &filters, mime, |db| AppKinds::ask(&places, db), &AtomicBool::new(false)).unwrap()
    };
    // Bit 0: the kind is unknown; bit 1: the filter.
    assert_eq!(run(&["application/x-effect"]), [2, 0, 0, 1]);
    assert_eq!(service.calls(), 1);
    assert_eq!(run(&["image/png", "text/*"]), [1, 2, 2, 1]);
    assert_eq!(service.calls(), 1, "no filter names a kind the system lacks");
}
