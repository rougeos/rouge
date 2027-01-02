//! A stand-in for a web engine, for the checks: it speaks the line and draws one color a page. No
//! package holds it.
//!
//! What a page does is in its address, `stand-in:` and words with commas between them:
//!
//! - nothing: it loads, says one visit, and draws. Each press, key and turn of the wheel is a step,
//!   and the picture's blue is the number of steps. The title is `PID STEPS`, with the pid of this program.
//! - `keys`: the title ends in ` |` and each key's press and release with the code of its place.
//! - `dies`, `dies-on-wheel`, `dies-on-press`: the program is gone while it loads, or then.
//! - `refuses`: the address is not loaded, and the engine's page about it is shown, as the real engine does it: the
//!   address stays the last document's, and that page loads once more.
//! - `wheel`: the title ends in what it was given of the wheel, up and down, as ` FINGERS MOMENTUM ENDS`: the
//!   points of the fingers' strokes, those of the momentum after them, and how often a momentum ended.
//! - `frees`: it has no use for a sideways stroke that it is asked about. Without the word it keeps each.
//! - `animates`: a step once it is loaded, and one for each picture that comes back: a surface gives
//!   one back when the next has come.
//! - `asks`, `asks-9`: asks for the camera, once or so many times. Every answer stays in the title, after
//!   the steps.
//! - Each address that is opened is a visit of its history, which back and forward walk.
//! - `shown`: the title ends in `shown` or `hidden`, as the page was last told. A hidden page draws nothing.
//! - `itself`: the title is what the program got from the app, `folder`: where its files are, and `profile`: the
//!   page's profile.
//! - `opens`, `opens-9`: a press opens a page, or so many. `schedule-0` to `schedule-4`: a press opens a page that opens one more
//!   and closes at once, told in each order that the browser's tabs were proved with.
//! - `lists`: a press opens a list of the page's own over its middle, and sets a cursor and a caret. The list's
//!   blue is 200.
//! - `writes`: a press in the upper half is one in a field, and in the lower half one in a password's. What is
//!   written there and what is being composed are in the title, after the steps: `[WRITTEN|COMPOSED]`. What is written
//!   is what a copy or a cut gets, and a cut takes it away.
//! - `copies-unasked`: once it is loaded it gives a text for the clipboard that nobody asked for.
//! - `crashes`: a key ends the page's own process, and the engine goes on. A reload brings it back.
//! - `hangs`: a press keeps the engine's thread for good.
//! - What a page may do, and an engine stops before it is too much: `visits` a thousand addresses, `far`
//!   sixty that are as long as they may be, `flips`
//!   its cursor and its title 20,000 times, and `long`: an address of 1 MB, a title of 4 KB, and a download
//!   whose name is a way.
//! - What no engine may do: `visits-unheard`, `far-unheard`, `a-fourth-picture`, `a-large-picture`.
//!
//! Under another name the program speaks by itself (`by_hand`).

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    use std::time::Duration;

    use kit_web::engine::ANSWER;

    let name = std::env::args().next().unwrap_or_default();
    match name.rsplit('/').next() {
        Some("kit-web-stand-in") => stand_in::engine(Duration::ZERO),
        // Longer than a started engine may take to answer.
        Some("slow-to-start") => stand_in::engine(ANSWER + Duration::from_secs(1)),
        #[cfg(target_os = "macos")]
        Some("crowded") => stand_in::crowded(&name),
        Some(other) => stand_in::by_hand(other),
        None => {}
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod stand_in {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::Arc;
    use std::sync::mpsc::sync_channel;
    use std::time::Duration;

    use kit_core::surface::{Cursor, Input, Layer, SurfaceSize, WheelPhase};
    use kit_web::folder::Folder;
    use kit_web::line::message::{Answer, Asks, Cause, Command, Editing, Ended, Life, Profile, ToApp, ToEngine, Want};
    use kit_web::line::{Handle, Picture, Pixels, Put, Way};
    use kit_web::serve::{Lender, MOMENTUM_ENDS, PRESSES, Served, serve};

    struct Page {
        profile: Profile,
        words: Vec<String>,
        /// How many presses and releases of keys a `keys` page has noted.
        steps_of_keys: u32,
        address: String,
        /// The last document's address, and whether the page about a failure is over it.
        document: Option<String>,
        is_refused: bool,
        title: String,
        size: SurfaceSize,
        steps: u32,
        /// What a `wheel` page was given: by the fingers, by momentum, and how often a momentum ended.
        fingers: f32,
        momentum: f32,
        ends: u32,
        /// Those it got, each with a space before it.
        answers: String,
        written: String,
        composed: String,
        /// Whether the last press was in the password's field.
        is_secret: bool,
        is_hidden: bool,
        /// The addresses it went to, and where in them it is.
        history: Vec<String>,
        at: usize,
        lender: Lender,
        /// What an offered page did before anyone took it.
        later: Option<VecDeque<Later>>,
    }

    enum Later {
        Say(ToApp),
        /// Until this page is taken.
        Wait(u32),
    }

    struct StandIn {
        served: Arc<Served>,
        pages: BTreeMap<u32, Page>,
        offered: u32,
        given: u64,
        folder: Folder,
    }

    pub fn engine(starts_in: Duration) {
        let (wake, woken) = sync_channel(1);
        let Ok((served, folder)) = serve(move || _ = wake.try_send(())) else { return };
        std::thread::sleep(starts_in);
        served.hello(vec![MOMENTUM_ENDS.into(), PRESSES.into()]);
        let mut it = StandIn { served, pages: BTreeMap::new(), offered: 0, given: 0, folder };
        for () in woken {
            for message in it.served.hear() {
                if message == ToEngine::End {
                    return it.folder.remove();
                }
                it.take(message);
            }
        }
    }

    impl StandIn {
        fn say(&self, message: ToApp) -> bool {
            self.served.say(message, vec![])
        }

        fn take(&mut self, message: ToEngine) {
            match message {
                ToEngine::StillThere { mark } => _ = self.say(ToApp::Here { mark }),
                ToEngine::NewPage { page, address, size, profile, .. } => {
                    self.pages.insert(page, Page { profile, ..Page::new(String::new(), size, None) });
                    self.visit(page, address);
                }
                ToEngine::Go { page, address } => self.visit(page, address),
                ToEngine::Do { page, what: what @ (Command::Back | Command::Forward) } => {
                    let Some(p) = self.pages.get_mut(&page) else { return };
                    let to = if what == Command::Back { p.at.checked_sub(1) } else { Some(p.at + 1) };
                    if let Some(address) = to.and_then(|at| p.history.get(at).cloned()) {
                        p.at = to.unwrap_or_default();
                        self.load(page, address);
                    }
                }
                ToEngine::Show { page, on } => {
                    if let Some(p) = self.pages.get_mut(&page) {
                        p.is_hidden = !on;
                        if p.has("shown") {
                            self.state(page, None, Life::Live, false);
                        }
                        self.draw(page);
                    }
                }
                ToEngine::Do { page, what: Command::Reload } => {
                    if let Some(address) = self.pages.get(&page).map(|p| p.address.clone()) {
                        self.load(page, address);
                    }
                }
                ToEngine::Adopt { page, size } => self.adopted(page, size),
                ToEngine::Close { page } => {
                    if self.pages.remove(&page).is_some() {
                        self.say(ToApp::Closed { page });
                    }
                }
                ToEngine::Resize { page, size } => {
                    if let Some(p) = self.pages.get_mut(&page) {
                        p.size = size;
                        self.draw(page);
                    }
                }
                ToEngine::Input { page, input } => self.input(page, &input),
                ToEngine::Edit { page, edit } => self.edit(page, edit),
                // A `leaves` page uses no key. A `stalls` page stops answering at its first, and says of that one
                // later that it did not use it, as an engine of the wrong kind would.
                ToEngine::Press { page, press, input } => {
                    self.input(page, &input);
                    let Some(p) = self.pages.get(&page) else { return };
                    if p.has("stalls") {
                        self.say(ToApp::Answering { page, answering: false, since: press });
                        std::thread::sleep(Duration::from_millis(300));
                        self.say(ToApp::Unused { page, press });
                    } else if p.has("leaves") {
                        self.say(ToApp::Unused { page, press });
                    }
                }
                ToEngine::Stroke { page, stroke, input } => {
                    self.input(page, &input);
                    let Some(p) = self.pages.get(&page) else { return };
                    let free = p.has("frees");
                    self.say(ToApp::Stroke { page, stroke, free });
                }
                ToEngine::PictureDone { page, picture } => {
                    let Some(p) = self.pages.get_mut(&page) else { return };
                    let is_behind = p.lender.done(picture).is_some();
                    if p.has("animates") {
                        self.step(page);
                    } else if is_behind {
                        self.draw(page);
                    }
                }
                ToEngine::Answer { answer, .. } => {
                    for page in self.pages.keys().copied().collect::<Vec<_>>() {
                        if self.pages[&page].times("asks") > 0 {
                            self.answered(page, answer);
                        }
                    }
                }
                _ => {}
            }
        }

        fn answered(&mut self, page: u32, answer: Answer) {
            let words = serde_json::to_string(&answer).unwrap_or_default();
            if let Some(p) = self.pages.get_mut(&page) {
                p.answers = format!("{} {words}", p.answers);
                self.state(page, None, Life::Live, false);
            }
        }

        /// Opens an address: what lay ahead in the history is gone.
        fn visit(&mut self, page: u32, address: String) {
            if let Some(p) = self.pages.get_mut(&page) {
                p.history.truncate(p.at + 1);
                p.history.push(address.clone());
                p.at = p.history.len() - 1;
            }
            self.load(page, address);
        }

        fn load(&mut self, page: u32, address: String) {
            let Some(p) = self.pages.get_mut(&page) else { return };
            p.words = address.trim_start_matches("stand-in:").split(',').map(String::from).collect();
            p.address = address.clone();
            let has = |word: &str| p.has(word);
            let is_refused = has("refuses");
            let (dies, animates, is_itself, is_folder, fourth, large) = (has("dies"), has("animates"), has("itself"), has("folder"), has("a-fourth-picture"), has("a-large-picture"));
            let (far, far_unheard) = (has("far"), has("far-unheard"));
            let unasked = has("copies-unasked");
            let profile = has("profile").then(|| format!("{} {}", std::process::id(), p.profile.as_str()));
            let (visits, unheard, flips, long, asks) = (has("visits"), has("visits-unheard"), has("flips"), has("long"), p.times("asks"));
            let asks_for = address.clone();
            if !is_refused {
                (p.document, p.is_refused) = (Some(asks_for), false);
            }
            self.state(page, None, Life::Live, true);
            if dies {
                std::process::abort();
            }
            if is_refused {
                self.say(ToApp::LoadFailed { page, address, reason: "REFUSED".into() });
                if let Some(p) = self.pages.get_mut(&page) {
                    p.is_refused = true;
                }
                // Apart in time, so that the app hears of each.
                for (after, loading) in [(0, true), (0, false), (700, true), (300, false)] {
                    std::thread::sleep(Duration::from_millis(after));
                    self.state(page, None, Life::Live, loading);
                }
                return self.draw(page);
            }
            self.say(ToApp::Visit { page, address: address.clone() });
            let title = if is_itself { Some(itself()) } else { is_folder.then(|| format!("{} {}", std::process::id(), self.folder.path)).or(profile) };
            self.state(page, title, Life::Live, false);
            self.draw(page);
            // Where text goes: a field has the focus.
            if self.pages.get(&page).is_some_and(|p| p.has("field")) {
                self.say(ToApp::Caret { page, place: Some([1.0, 1.0, 1.0, 10.0]), is_secret: false });
            }
            // Nobody asked: whatever ticket it guesses, the app takes none.
            if unasked {
                (1..200).for_each(|ticket| _ = self.say(ToApp::Copied { page, ticket, text: "unasked".into(), more: false, too_long: false }));
            }
            if animates {
                self.step(page);
            }
            for _ in 0..asks {
                self.given += 1;
                let asks = Asks::Permission { wants: vec![Want::Camera], origin: "https://asks.example".into(), top: "https://top.example".into() };
                if !self.say(ToApp::Question { page, question: self.given, asks }) {
                    self.answered(page, Answer::Refuse);
                }
            }
            if visits {
                (0..1000).for_each(|n| _ = self.say(ToApp::Visit { page, address: format!("stand-in:{n}") }));
            }
            let distant = |n: u32| ToApp::Visit { page, address: format!("stand-in:{n}/{}", "x".repeat(31_000)) };
            (0..if far { 60 } else { 0 }).for_each(|n| _ = self.say(distant(n)));
            (0..if far_unheard { 60 } else { 0 }).for_each(|n| _ = self.served.line.send(distant(n), vec![]));
            if unheard {
                (0..300).for_each(|_| _ = self.served.line.send(ToApp::Visit { page, address: address.clone() }, vec![]));
            }
            for n in 0..if flips { 20_000 } else { 0 } {
                self.say(ToApp::Cursor { page, cursor: if n % 2 == 0 { Cursor::Text } else { Cursor::Default } });
                self.state(page, Some(format!("{} {n}", std::process::id())), Life::Live, false);
            }
            if long {
                let far = format!("https://bank.example@a.example:8080/{}", "x".repeat(1_000_000));
                self.say(ToApp::Visit { page, address: far.clone() });
                self.say(ToApp::Download { page, download: 1, address: far.clone(), name: "../../a\nb".into() });
                if let Some(p) = self.pages.get_mut(&page) {
                    (p.address, p.document) = (far.clone(), Some(far));
                }
                self.state(page, Some(format!("{} 0 {}", std::process::id(), "\u{e9}".repeat(2000))), Life::Live, false);
            }
            if fourth {
                (100..104).for_each(|n| self.picture(page, n, (4, 4)));
            }
            if large {
                self.picture(page, 100, (8000, 8));
            }
        }

        fn state(&mut self, page: u32, title: Option<String>, life: Life, loading: bool) {
            let Some(p) = self.pages.get_mut(&page) else { return };
            let text = if p.has("writes") {
                format!(" [{}|{}]", p.written, p.composed)
            } else if p.has("keys") {
                format!(" |{}", p.written)
            } else if p.has("wheel") {
                format!(" {:.1} {:.1} {}", p.fingers, p.momentum, p.ends)
            } else {
                String::new()
            };
            let shown = if !p.has("shown") { "" } else if p.is_hidden { " hidden" } else { " shown" };
            p.title = title.unwrap_or_else(|| format!("{} {}{}{text}{shown}", std::process::id(), p.steps, p.answers));
            let ended = (life == Life::Crashed).then_some(Ended { cause: Cause::Crashed, code: 11 });
            let (can_back, can_forward) = (p.at > 0, p.at + 1 < p.history.len());
            let state = ToApp::State { page, life, address: p.document.clone(), title: p.title.clone(), loading, can_back, can_forward, ended, shows_error: p.is_refused };
            self.say(state);
        }

        fn step(&mut self, page: u32) {
            if let Some(p) = self.pages.get_mut(&page) {
                p.steps += 1;
                self.state(page, None, Life::Live, false);
                self.draw(page);
            }
        }

        fn draw(&mut self, page: u32) {
            let Some(p) = self.pages.get_mut(&page).filter(|p| !p.is_hidden) else { return };
            let (size, blue) = (p.size.pixels(), p.steps as u8);
            p.lender.send(&self.served, page, Layer::Main, size, |_| Some(plain(size, blue)));
        }

        /// Each press and release of a key, in the title after ` |`: `d` or `u`, the key's own code, then its name,
        /// `r` before that of a repeat.
        fn note_key(&mut self, page: u32, input: &Input) {
            let Some(p) = self.pages.get_mut(&page) else { return };
            let Input::Key { key, down, repeat, native, .. } = input else { return };
            let name = match key {
                kit_core::surface::Key::Text(t) => t.clone(),
                other => format!("{other:?}"),
            };
            let kind = if !down { "u" } else if *repeat { "r" } else { "d" };
            // Numbered, and only the newest kept: a title has a limit.
            p.steps_of_keys += 1;
            p.written.push_str(&format!("{}.{kind}{native}:{name};", p.steps_of_keys));
            while p.written.matches(';').count() > 50 {
                p.written.drain(..=p.written.find(';').unwrap_or_default());
            }
            self.state(page, None, Life::Live, false);
        }

        fn write(&mut self, page: u32, input: &Input) {
            let Some(p) = self.pages.get_mut(&page) else { return };
            match input {
                Input::Button { x, y, down: true, .. } => {
                    p.is_secret = *y > p.size.height / 2.0;
                    let is_secret = p.is_secret;
                    self.say(ToApp::Caret { page, place: Some([*x, *y, 1.0, 16.0]), is_secret });
                    return;
                }
                Input::Key { text: Some(text), down: true, .. } => p.written.push_str(text),
                Input::Commit { text } => {
                    p.written.push_str(text);
                    p.composed.clear();
                }
                Input::Compose { text, .. } => p.composed.clone_from(text),
                _ => return,
            }
            self.state(page, None, Life::Live, false);
        }

        /// What is written is what is selected. It answers for a password's field too, as a careless engine would:
        /// the app is to refuse that by itself.
        fn edit(&mut self, page: u32, edit: Editing) {
            let Some(p) = self.pages.get_mut(&page) else { return };
            match edit {
                Editing::Copy { ticket } | Editing::Cut { ticket } => {
                    let text = if p.is_secret { "secret".into() } else { p.written.clone() };
                    self.served.copied(page, ticket, &text);
                }
                Editing::Delete { .. } => {
                    p.written.clear();
                    self.state(page, None, Life::Live, false);
                }
                _ => {}
            }
        }

        fn list(&mut self, page: u32) {
            let Some(p) = self.pages.get_mut(&page) else { return };
            let half = SurfaceSize { width: p.size.width / 2.0, height: p.size.height / 2.0, ..p.size };
            let place = Some([half.width / 2.0, half.height / 2.0, half.width, half.height]);
            p.lender.send(&self.served, page, Layer::Popup, half.pixels(), |_| Some(plain(half.pixels(), 200)));
            self.say(ToApp::Popup { page, place });
            self.say(ToApp::Cursor { page, cursor: Cursor::Text });
            self.say(ToApp::Caret { page, place, is_secret: false });
        }

        /// One that the app did not give room for.
        fn picture(&self, page: u32, picture: u64, (width, height): (u32, u32)) {
            let (pixels, files) = plain((width, height), 0);
            self.served.line.send(ToApp::Picture(Picture { page, layer: Layer::Main, picture, width, height, pixels }), files).ok();
        }

        fn input(&mut self, page: u32, input: &Input) {
            let Some(p) = self.pages.get(&page) else { return };
            let is_press = matches!(input, Input::Button { down: true, .. });
            let is_wheel = matches!(input, Input::Wheel { .. });
            if (is_press && p.has("dies-on-press")) || (is_wheel && p.has("dies-on-wheel")) {
                std::process::abort();
            }
            if is_press && p.has("hangs") {
                loop {
                    std::thread::park();
                }
            }
            let opens = p.times("opens");
            let schedule = p.words.iter().find_map(|w| w.strip_prefix("schedule-")?.parse::<usize>().ok());
            for _ in 0..if is_press { opens } else { 0 } {
                self.offer(page, "stand-in:".into(), VecDeque::new(), Life::Live);
            }
            if let (true, Some(schedule)) = (is_press, schedule) {
                self.schedule(page, schedule);
            }
            if is_press && self.pages[&page].has("lists") {
                self.list(page);
            }
            if self.pages[&page].has("writes") {
                self.write(page, input);
            }
            if self.pages[&page].has("keys") {
                self.note_key(page, input);
            }
            if let (Input::Wheel { dy, phase, .. }, Some(p)) = (input, self.pages.get_mut(&page)) {
                match phase {
                    WheelPhase::Began | WheelPhase::Moved | WheelPhase::Ended => p.fingers += dy,
                    WheelPhase::MomentumBegan | WheelPhase::Momentum => p.momentum += dy,
                    WheelPhase::MomentumEnded => p.ends += 1,
                }
            }
            if matches!(input, Input::Key { down: true, .. }) && self.pages[&page].has("crashes") {
                return self.state(page, None, Life::Crashed, false);
            }
            if matches!(input, Input::Key { key: kit_core::surface::Key::Tab, down: true, .. }) {
                self.say(ToApp::FocusLeaves { page, forward: true });
            }
            if is_press || is_wheel || matches!(input, Input::Key { down: true, .. }) {
                self.step(page);
            }
        }

        // -------------------------------------------------------------------------------------
        // Pages that a page opens

        /// The number of the new page.
        fn offer(&mut self, opener: u32, address: String, later: VecDeque<Later>, life: Life) -> u32 {
            self.offered += 2;
            let page = self.offered;
            let size = self.pages.get(&opener).map_or(SurfaceSize { width: 1.0, height: 1.0, scale: 1.0 }, |p| p.size);
            let profile = self.pages.get(&opener).map_or_else(Profile::default, |p| p.profile.clone());
            self.pages.insert(page, Page { profile, document: Some(address.clone()), ..Page::new(address.clone(), size, Some(later)) });
            if self.say(ToApp::Offered { page, opener, address, from_press: true }) {
                self.state(page, None, life, false);
            } else {
                self.pages.remove(&page);
            }
            page
        }

        /// A opens B, which visits, downloads, opens C, and closes before anyone took it.
        fn schedule(&mut self, a: u32, which: usize) {
            let (b, c) = (self.offered + 2, self.offered + 4);
            let visit = |page: u32, name: &str| Later::Say(ToApp::Visit { page, address: format!("stand-in:{name}") });
            let download = || Later::Say(ToApp::Download { page: b, download: 1, address: "stand-in:d".into(), name: "d".into() });
            let offers_c = || Later::Say(ToApp::Offered { page: c, opener: b, address: "stand-in:c".into(), from_press: false });
            let closed = || Later::Say(ToApp::Closed { page: b });
            let told: Vec<Later> = match which {
                0 => vec![visit(b, "b"), download(), offers_c(), Later::Wait(c), visit(c, "c"), closed()],
                1 => vec![visit(b, "b"), download(), offers_c(), Later::Wait(c), closed(), visit(c, "c")],
                2 => vec![visit(b, "b"), offers_c(), Later::Wait(c), visit(c, "c"), download(), closed()],
                3 => vec![visit(b, "b"), offers_c(), Later::Wait(c), download(), visit(c, "c"), closed()],
                _ => vec![visit(b, "b"), offers_c(), Later::Wait(c), download(), closed(), visit(c, "c")],
            };
            self.offer(a, "stand-in:b".into(), told.into(), Life::Closed);
        }

        fn adopted(&mut self, page: u32, size: SurfaceSize) {
            if let Some(p) = self.pages.get_mut(&page) {
                p.size = size;
                if p.later.as_ref().is_some_and(VecDeque::is_empty) {
                    p.later = None;
                    let address = p.address.clone();
                    return self.visit(page, address);
                }
            }
            // Whoever waited for this page goes on, and this page's own list begins.
            for id in self.pages.keys().copied().collect::<Vec<_>>() {
                let Some(mut later) = self.pages.get_mut(&id).and_then(|p| p.later.take()) else { continue };
                if id != page && !matches!(later.front(), Some(Later::Wait(w)) if *w == page) {
                    self.pages.get_mut(&id).expect("there").later = Some(later);
                    continue;
                }
                if matches!(later.front(), Some(Later::Wait(_))) {
                    later.pop_front();
                }
                while let Some(next) = later.pop_front() {
                    match next {
                        Later::Wait(_) => {
                            later.push_front(next);
                            break;
                        }
                        Later::Say(m) => {
                            if let ToApp::Offered { page: c, .. } = &m {
                                self.offered = *c;
                            }
                            if let ToApp::Closed { page } = &m {
                                self.pages.remove(page);
                            }
                            self.say(m);
                        }
                    }
                }
                if let Some(p) = self.pages.get_mut(&id) {
                    p.later = Some(later);
                }
            }
        }
    }

    impl Page {
        fn new(address: String, size: SurfaceSize, later: Option<VecDeque<Later>>) -> Page {
            let (history, at, is_hidden) = (Vec::new(), 0, false);
            Page { profile: Profile::default(), words: vec![], address, document: None, is_refused: false, title: String::new(), size, steps: 0, fingers: 0.0, momentum: 0.0, ends: 0, steps_of_keys: 0, answers: String::new(), written: String::new(), composed: String::new(), is_secret: false, is_hidden, history, at, lender: Lender::default(), later }
        }

        fn has(&self, word: &str) -> bool {
            self.words.iter().any(|w| w == word)
        }

        /// The number behind the word, 1 for the word alone.
        fn times(&self, word: &str) -> u32 {
            self.words.iter().find_map(|w| w.strip_prefix(word)).map_or(0, |n| n.strip_prefix('-').map_or(1, |n| n.parse().unwrap_or(0)))
        }
    }

    /// One color.
    #[cfg(target_os = "linux")]
    fn plain((width, height): (u32, u32), blue: u8) -> (Pixels, Vec<Handle>) {
        use std::io::Write;
        use std::os::fd::FromRawFd;
        // SAFETY: a new block of memory, taken over at once.
        let mut file = unsafe { std::fs::File::from_raw_fd(libc::memfd_create(c"picture".as_ptr(), libc::MFD_CLOEXEC)) };
        file.write_all(&[blue, 0, 0, 255].repeat(width as usize * height as usize)).expect("memory");
        (Pixels::Memory { stride: width * 4 }, vec![file.into()])
    }

    #[cfg(target_os = "macos")]
    fn plain((width, height): (u32, u32), blue: u8) -> (Pixels, Vec<Handle>) {
        let surface = kit_web::line::Surface::new(width, height).expect("a surface");
        surface.rows(|rows| rows.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[blue, 0, 0, 255]))).expect("its rows");
        (Pixels::Surface, vec![surface.right().expect("its port")])
    }

    /// The descriptors that this program has beside its own, its variables, whether it leads its group, and of how
    /// many kinds of its faults somebody else is told.
    fn itself() -> String {
        // SAFETY: a question about this process.
        let leads = unsafe { libc::getpgrp() } == std::process::id() as i32;
        let names: Vec<_> = std::env::vars().map(|(n, _)| n).collect();
        let files = files();
        format!("leads {leads}; variables {}; files {}; faults {}", names.join(" "), files.join(" "), faults())
    }

    #[cfg(target_os = "linux")]
    fn files() -> Vec<String> {
        std::fs::read_dir("/proc/self/fd").expect("proc").filter_map(|f| Some(std::fs::read_link(f.ok()?.path()).ok()?.to_string_lossy().into_owned())).collect()
    }

    /// Those that are open, by their paths, which only files have here.
    #[cfg(target_os = "macos")]
    fn files() -> Vec<String> {
        let path_of = |fd: i32| {
            let mut path = [0u8; libc::PATH_MAX as usize];
            // SAFETY: room for the longest path, as this question asks.
            let known = unsafe { libc::fcntl(fd, libc::F_GETPATH, path.as_mut_ptr()) } == 0;
            known.then(|| String::from_utf8_lossy(path.split(|b| *b == 0).next().unwrap_or_default()).into_owned())
        };
        (0..256).filter_map(path_of).collect()
    }

    #[cfg(target_os = "linux")]
    fn faults() -> u32 {
        // There is no such thing.
        0
    }

    #[cfg(target_os = "macos")]
    fn faults() -> u32 {
        unsafe extern "C" {
            static mach_task_self_: u32;
            fn task_get_exception_ports(task: u32, kinds: u32, each: *mut u32, count: *mut u32, ports: *mut u32, how: *mut i32, state: *mut i32) -> i32;
        }
        let (mut each, mut count, mut ports, mut how, mut state) = ([0; 14], 14, [0; 14], [0; 14], [0; 14]);
        // SAFETY: a question about this process, with room for an answer for every kind there is.
        let asked = unsafe { task_get_exception_ports(mach_task_self_, (1 << 14) - 2, each.as_mut_ptr(), &raw mut count, ports.as_mut_ptr(), how.as_mut_ptr(), state.as_mut_ptr()) };
        assert_eq!(asked, 0);
        each.iter().zip(ports).take(count as usize).filter(|(_, port)| *port != 0).map(|(kinds, _)| kinds.count_ones()).sum()
    }

    /// The first time a stranger comes to the door, and this program finds no room there.
    #[cfg(target_os = "macos")]
    pub fn crowded(name: &str) {
        use std::os::unix::process::CommandExt;
        if std::fs::File::create_new(format!("{name}.seen")).is_err() {
            return engine(Duration::ZERO);
        }
        // It is given the door as this program was, and greets like any that speaks by itself.
        std::process::Command::new(name).arg0("a-stranger").status().expect("a stranger");
    }

    /// Engines that are not ours: another number, a newer one, and one that sends anything.
    pub fn by_hand(name: &str) {
        let hello = r#"{"is":"hello","number":1,"can":[]}"#;
        let said: &[&str] = match name {
            "other-number" => &[r#"{"is":"hello","number":2,"can":[]}"#],
            "newer" => &[
                r#"{"is":"hello","number":1,"can":["weather"],"mood":"good"}"#,
                r#"{"is":"weather","page":1}"#,
                r#"{"is":"question","page":1,"question":1,"asks":{"kind":"weather"}}"#,
                r#"{"is":"state","page":1,"life":"live","address":"a:b","title":"newer","loading":false,"can_back":false,"can_forward":false,"mood":"good"}"#,
            ],
            "junk" => &[hello, "\u{1}\u{2}"],
            "a-strange-page" => &[hello, r#"{"is":"closed","page":7}"#],
            _ => &[],
        };
        let Ok(way) = Way::greet() else { return };
        let mut buffer = Vec::new();
        for message in said {
            // Until there is room.
            while matches!(way.put(message.as_bytes(), &[]), Ok(Put::Full)) {
                if way.receive(&mut buffer, Put::Full).is_err() {
                    return;
                }
            }
        }
        // It ends when the app closes the line.
        while way.receive(&mut buffer, Put::Sent).is_ok() {}
    }
}
