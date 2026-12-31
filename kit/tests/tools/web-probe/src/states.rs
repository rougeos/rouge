//! What the engine says of a page, with a real engine: which address a reload opens when another one is on
//! its way, a page that says more than an app takes, sizes that are not a usual display's, and windows that a
//! page opens. Each check is a PASS or a FAIL line.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Button, Caret, Input, Key, Layer, Mods};

use super::{Log, Probe, Said};

const LIMIT: Duration = Duration::from_secs(20);

/// A site of this machine's own. Each page's title is its path and how often it was asked for. `/slow`
/// is asked for and never answers, and `/half` sends its beginning and no more, the first time. `/frames`
/// has one frame all over, which opens a window by itself, one of no site for a press, and one of this site
/// for a press after that. `/fields` has places for text, the last in a frame in a frame of another site.
struct Site {
    address: String,
    asked: Arc<(Mutex<HashMap<String, u32>>, Condvar)>,
}

impl Site {
    fn new() -> Site {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let address = format!("http://{}", listener.local_addr().expect("its address"));
        let asked: Arc<(Mutex<HashMap<String, u32>>, Condvar)> = Arc::default();
        let counts = asked.clone();
        let port = listener.local_addr().expect("its address").port();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let counts = counts.clone();
                std::thread::spawn(move || answer(stream, port, &counts));
            }
        });
        Site { address, asked }
    }

    fn times(&self, path: &str) -> u32 {
        self.asked.0.lock().unwrap().get(path).copied().unwrap_or(0)
    }

    fn was_asked(&self, path: &str, times: u32) -> bool {
        let g = self.asked.1.wait_timeout_while(self.asked.0.lock().unwrap(), LIMIT, |a| a.get(path).copied().unwrap_or(0) < times).unwrap();
        !g.1.timed_out()
    }
}

fn answer(mut stream: TcpStream, port: u16, asked: &(Mutex<HashMap<String, u32>>, Condvar)) {
    let mut lines = BufReader::new(stream.try_clone().expect("a copy")).lines();
    let Some(Ok(first)) = lines.next() else { return };
    let path = first.split(' ').nth(1).unwrap_or_default().to_string();
    // To the end of what is asked, or the browser may hear of a reset before it reads the answer.
    lines.by_ref().map_while(Result::ok).take_while(|l| !l.is_empty()).for_each(drop);
    let times = {
        let mut asked = asked.0.lock().unwrap();
        let times = asked.entry(path.clone()).or_default();
        *times += 1;
        *times
    };
    asked.1.notify_all();
    if path == "/slow" {
        // Until the browser gives up.
        lines.next();
        return;
    }
    // Longer than a browser waits for before it shows a beginning.
    let fields = format!(
        "{PLACED}<input id=text style='top:20px'><input id=password type=password style='top:60px'><input id=read readonly style='top:270px'><div id=box tabindex=0 style='top:100px'></div>
        <iframe id=frame src=http://localhost:{port}/outer style='top:140px;width:300px;height:120px'></iframe>"
    );
    let outer = format!("{PLACED}<input style='top:2px'><iframe src=http://127.0.0.1:{port}/inner style='top:30px;width:200px;height:80px'></iframe>");
    let inner = format!("{PLACED}<input style='top:10px'>");
    let body: &str = match &*path {
        "/fields" => &fields,
        "/outer" => &outer,
        "/inner" => &inner,
        "/editor" => "<style>p { margin: 0 }</style><body contenteditable style='margin:0;height:100px'><script>document.body.focus()</script>",
        "/frames" => "<iframe src=/frame style='position:fixed;inset:0;width:100%;height:100%;border:0'></iframe>",
        "/frame" => "<body style='height:100vh;margin:0'><script>
            const says = what => parent.document.title = what;
            let isStill = false;
            open('/by-itself');
            says('opened');
            const stays = () => { isStill = true; says('still here after a press'); };
            onclick = () => { if (isStill) open('/by-a-press'); else { open('about:blank'); setTimeout(stays, 500); } };
            </script>",
        "/text" => "<input id=field><script>field.focus(); setInterval(() => document.title = `field:${field.value}:${field.selectionStart}.`, 50)</script>",
        _ => &path,
    };
    let page = format!("<!doctype html><title>{path} {times}</title><p>{body}</p><!--{}-->", "x".repeat(8192));
    let is_half = path == "/half" && times == 1;
    let length = page.len() + if is_half { 1000 } else { 0 };
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{page}").ok();
    if is_half {
        lines.next();
    }
}

/// Everything in a page of fields is at its place, 20 points from the left.
const PLACED: &str = "<style>input, div, iframe { position: fixed; left: 20px; width: 160px; height: 24px; margin: 0; border: 0; box-sizing: border-box }</style>";

fn check(name: &str, ok: bool, seen: impl std::fmt::Debug) {
    println!("{} {name}: {seen:?}", if ok { "PASS" } else { "FAIL" });
}

fn newest_url(l: &Log) -> Option<String> {
    l.events.iter().rev().find_map(|(_, e)| if let Said::Address(u) = e { Some(u.clone()) } else { None })
}

pub fn states(p: &mut Probe) {
    let site = Site::new();
    let page = format!("{}/b", site.address);
    let v = p.open("page", &page, false);
    let other = p.open("page2", &format!("{}/other", site.address), false);
    let begun = Instant::now();
    let is_there = p.title_since(v, begun, "/b 1", LIMIT).is_some() && p.title_since(other, begun, "/other 1", LIMIT).is_some();
    check("states.loads", is_there, site.times("/b"));
    let url = |p: &Probe| newest_url(&p.log(v).0.lock().unwrap());
    let rests = |p: &Probe, since: Instant| p.wait(v, LIMIT, |l| l.events.iter().any(|(t, e)| *t >= since && matches!(e, Said::Loading(false))));

    // Another address is asked for and does not answer: the page that is there is still the one told.
    p.views[v].1.go(&format!("{}/slow", site.address));
    let is_asked = site.was_asked("/slow", 1);
    check("states.the-address-is-the-page-that-is-there", is_asked && url(p).as_ref() == Some(&page), (is_asked, url(p)));
    let since = Instant::now();
    p.views[v].1.stop();
    let is_stopped = rests(p, since);
    let since = Instant::now();
    p.views[v].1.reload();
    // By its count: the browser may tell the title of the page that is there once more after a stop.
    let is_again = p.title_since(v, since, "/b 2", LIMIT).is_some();
    let asked = (site.times("/b"), site.times("/slow"));
    check("states.a-reload-after-a-stop-opens-that-page", is_stopped && is_again && asked == (2, 1), (is_stopped, is_again, asked));

    // The same without the stop.
    p.views[v].1.go(&format!("{}/slow", site.address));
    site.was_asked("/slow", 2);
    p.views[v].1.reload();
    let end = Instant::now() + LIMIT;
    while site.times("/b") < 3 && site.times("/slow") < 3 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    check("states.a-reload-while-another-loads-opens-the-page-that-is-there", (site.times("/b"), site.times("/slow")) == (3, 2), (site.times("/b"), site.times("/slow")));
    p.views[v].1.stop();
    let since = Instant::now();
    p.views[v].1.go(&page);
    // The fourth: the third may still be told after this, and what is asked of it would go with it.
    check("states.goes-on", p.title_since(v, since, "/b 4", LIMIT).is_some(), site.times("/b"));

    // One that has begun to arrive is the page that is there, also when it is stopped halfway.
    let half = format!("{}/half", site.address);
    let since = Instant::now();
    p.views[v].1.go(&half);
    let has_begun = p.title_since(v, since, "/half 1", LIMIT).is_some();
    let since = Instant::now();
    p.views[v].1.stop();
    let is_stopped = rests(p, since);
    let at_stop = url(p);
    let since = Instant::now();
    p.views[v].1.reload();
    let is_whole = p.title_since(v, since, "/half 2", LIMIT).is_some() && rests(p, since);
    let told = (at_stop.as_ref() == Some(&half), url(p).as_ref() == Some(&half), (site.times("/half"), site.times("/b")));
    check("states.a-page-stopped-halfway-is-the-one-a-reload-opens", has_begun && is_stopped && is_whole && told == (true, true, (2, 4)), (has_begun, is_stopped, is_whole, told));

    // A page that says too much, and the one beside it.
    let since = Instant::now();
    p.views[v].1.script("document.title = 'long ' + '\\u00e9'.repeat(4000)");
    let title = p.title_since(v, since, "long ", LIMIT).map_or(0, |t| t.1.len());
    check("states.a-long-title-is-cut", (1000..=1024).contains(&title), title);
    p.views[v].1.script("history.pushState(0, '', '/' + 'x'.repeat(100000)); document.title = 'far'");
    let is_far = p.title_since(v, since, "far", LIMIT).is_some();
    check("states.a-long-address-is-told-as-whose-it-is", is_far && url(p) == Some(format!("{}/", site.address)), (is_far, url(p).map(|u| u.len())));
    p.views[v].1.script("for (let n = 0; n < 20000; n++) document.title = 'n' + n; for (let n = 0; n < 150; n++) history.replaceState(0, '', '/v' + n); document.title = 'done'");
    let is_done = p.title_since(v, since, "done", LIMIT).is_some();
    let since = Instant::now();
    p.views[other].1.script("document.title = 'still here'");
    let is_here = p.title_since(other, since, "still here", LIMIT).is_some();
    check("states.a-page-that-says-much-takes-no-other-along", is_done && is_here && url(p) == Some(format!("{}/v149", site.address)), (is_done, is_here, url(p)));

    // A display of less than a pixel a point, and more points than the view ever had. The page is drawn, and is
    // there afterwards.
    let since = Instant::now();
    p.views[other].3.inject_layout(2000.0, 2000.0, 0.9);
    let is_drawn = p.wait(other, LIMIT, |l| l.presents.iter().any(|(t, layer, w, _)| *t > since && *layer == Layer::Main && *w == 2000));
    p.views[other].1.script("document.title = 'small'");
    let is_there = p.title_since(other, since, "small", LIMIT).is_some();
    check("states.a-small-scale-is-drawn", is_drawn && is_there, (is_drawn, is_there));
    // A view that is longer than any picture, where the engine takes a scale (docs/web-view.md, "What is missing").
    if cfg!(target_os = "macos") {
        let since = Instant::now();
        p.views[other].3.inject_layout(18_000.0, 20.0, 1.0);
        let is_drawn = p.wait(other, LIMIT, |l| l.presents.iter().any(|(t, layer, w, _)| *t > since && *layer == Layer::Main && (16_000..=16_384).contains(w)));
        check("states.a-long-view-is-drawn", is_drawn, is_drawn);
    }

    // What an input method makes: in the field while it is made, gone when given up, there to stay when kept. With
    // the place of its cursor, which a page counts in another way than we do.
    let holds = |p: &Probe, since: Instant, text: &str| p.title_since(v, since, &format!("field:{text}."), LIMIT).is_some();
    p.inject(v, Input::Focus { on: true });
    let since = Instant::now();
    p.views[v].1.go(&format!("{}/text", site.address));
    let mut held = vec![holds(p, since, ":0")];
    let compose = |text: &str| Input::Compose { text: text.into(), cursor: text.chars().count(), parts: vec![] };
    let before_its_end = Input::Compose { text: "😀a".into(), cursor: 1, parts: vec![] };
    for (input, text) in [(compose("né"), "né:2"), (compose(""), ":0"), (Input::Commit { text: "è!".into() }, "è!:2"), (before_its_end, "è!😀a:4")] {
        let since = Instant::now();
        p.inject(v, input);
        held.push(holds(p, since, text));
    }
    check("states.composed-text-is-in-the-page", held == [true; 5], held);

    where_text_goes(p, v, &site);

    // Windows that a frame of a page opens: they are the view's next page, for a press and a site only.
    let since = Instant::now();
    p.views[v].1.go(&format!("{}/frames", site.address));
    let is_loaded = p.title_since(v, since, "opened", LIMIT).is_some();
    // The browser drops a press on a page that it has not shown yet: so until it is heard.
    let hears = |p: &Probe, title: &str| {
        let end = Instant::now() + LIMIT;
        loop {
            for down in [true, false] {
                p.inject(v, Input::Button { x: 100.0, y: 100.0, button: Button::Primary, down, clicks: 1, mods: Mods::default() });
            }
            let is_heard = p.title_since(v, since, title, Duration::from_secs(1)).is_some();
            if is_heard || Instant::now() > end {
                return is_heard;
            }
        }
    };
    let is_still = is_loaded && hears(p, "still here after a press");
    check("states.a-window-of-no-site-is-not", is_still, is_still);
    let is_open = hears(p, "/by-a-press");
    check("states.a-window-is-the-next-page-for-a-press", is_open, is_open);
    check("states.a-window-by-itself-is-not", site.times("/by-itself") == 0, site.times("/by-itself"));
}

/// What the app is told of the place where text goes: which kind of field, and where its list is.
fn where_text_goes(p: &Probe, v: usize, site: &Site) {
    let caret = |p: &Probe| p.log(v).0.lock().unwrap().caret;
    let corner = |x: f32, y: f32, is_secret: bool| Some(Caret { place: [x, y, 1.0, 0.0], is_secret });
    // Told in the end: a page's processes say it one after the other.
    let is = |p: &Probe, wanted: Option<Caret>, limit: Duration| p.wait(v, limit, |l| l.caret == wanted);
    // The browser drops a press on a page, or a frame, that it has not shown yet.
    let press = |p: &Probe, x: f32, y: f32, wanted: Option<Caret>| {
        let end = Instant::now() + LIMIT;
        while !is(p, wanted, Duration::from_secs(1)) && Instant::now() < end {
            for down in [true, false] {
                p.inject(v, Input::Button { x, y, button: Button::Primary, down, clicks: 1, mods: Mods::default() });
            }
        }
        caret(p) == wanted
    };
    let letter = |p: &Probe| {
        for down in [true, false] {
            p.inject(v, Input::Key { key: Key::Text("a".into()), down, repeat: false, mods: Mods::default(), native: 0, text: down.then(|| "a".into()) });
        }
    };
    let compose = |text: &str| Input::Compose { text: text.into(), cursor: text.chars().count(), parts: vec![] };

    p.views[v].1.go(&format!("{}/fields", site.address));
    let is_text = press(p, 30.0, 30.0, corner(20.0, 44.0, false));
    check("states.a-field-has-its-list-at-its-corner", is_text, caret(p));
    // At the text itself while it is composed: inside the field, and with a line's height.
    let is_at = |c: Option<Caret>, [left, top, right, bottom]: [f32; 4]| c.is_some_and(|c| c.place[0] > left && c.place[0] < right && c.place[1] >= top && c.place[1] + c.place[3] <= bottom && c.place[3] > 5.0);
    p.inject(v, compose("né"));
    let is_word = p.wait(v, LIMIT, |l| is_at(l.caret, [20.0, 20.0, 180.0, 44.0]));
    let word = caret(p);
    p.inject(v, compose(""));
    let is_back = is(p, corner(20.0, 44.0, false), LIMIT);
    check("states.composed-text-has-its-list-with-it", is_word && is_back, (word, caret(p)));
    p.views[v].1.script("text.type = 'password'");
    letter(p);
    check("states.a-field-is-asked-for-its-kind-at-a-letter", is(p, corner(20.0, 44.0, true), LIMIT), caret(p));
    check("states.a-passwords-field-is-told-as-one", press(p, 30.0, 70.0, corner(20.0, 84.0, true)), caret(p));
    let is_none = press(p, 30.0, 280.0, None) && press(p, 30.0, 70.0, corner(20.0, 84.0, true)) && press(p, 30.0, 110.0, None);
    check("states.what-is-only-read-and-a-box-are-none", is_none, caret(p));
    p.views[v].1.script("box.contentEditable = true");
    letter(p);
    check("states.a-box-that-is-made-one-is", is(p, corner(20.0, 124.0, false), LIMIT), caret(p));

    // 20 and 140 to the first frame, 20 and 30 to the one in it, 20 and 10 to the field.
    let is_inner = press(p, 70.0, 190.0, corner(60.0, 204.0, false));
    let seen = caret(p);
    p.inject(v, compose("né"));
    let is_word = p.wait(v, LIMIT, |l| is_at(l.caret, [60.0, 180.0, 220.0, 204.0]));
    check("states.a-field-in-frames-of-other-sites-has-its-place", is_inner && is_word, (seen, caret(p)));
    p.inject(v, compose(""));
    is(p, corner(60.0, 204.0, false), LIMIT);
    // In the frame of the other site itself: its process goes with it, and says nothing more. The one of the frame
    // in it is the page's own, which does.
    let is_outer = press(p, 70.0, 154.0, corner(40.0, 166.0, false));
    p.views[v].1.script("frame.remove()");
    check("states.a-frame-that-is-gone-has-no-field", is_outer && is(p, None, LIMIT), (is_outer, caret(p)));

    let is_text = press(p, 30.0, 70.0, corner(20.0, 84.0, true));
    p.views[v].1.go(&format!("{}/editor", site.address));
    check("states.a-page-of-text-has-its-list-below-it", is_text && is(p, corner(0.0, 100.0, false), LIMIT), (is_text, caret(p)));
    let since = Instant::now();
    p.views[v].1.go(&format!("{}/b", site.address));
    check("states.a-page-that-is-gone-has-no-field", is(p, None, LIMIT), caret(p));

    let is_loaded = p.title_since(v, since, "/b ", LIMIT).is_some();
    p.views[v].1.script("onfocus = onblur = e => document.title = 'keyboard: ' + e.type; document.title = 'keyboard: listens'");
    let listens = is_loaded && p.title_since(v, since, "keyboard: listens", LIMIT).is_some();
    let hears = [(false, "keyboard: blur"), (true, "keyboard: focus")].map(|(on, title)| {
        let since = Instant::now();
        p.inject(v, Input::Focus { on });
        p.title_since(v, since, title, LIMIT).is_some()
    });
    check("states.a-page-knows-whether-it-has-the-keyboard", listens && hears == [true; 2], (listens, hears));
}
