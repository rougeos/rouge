//! An app's own kind of link, such as `example://` (D473): whether this caller's link goes to an app,
//! and to which (docs/app-links.md has the rules and why). No input or output of its own: what it
//! asks of the computer, of the person and of what is kept comes through the three traits below.
//!
//! **The link is not here.** Nothing below takes it, so nothing below can show, log or keep it.
use std::future::Future;
use std::time::Duration;

use tokio::sync::Semaphore;
use tokio::time::timeout;

use rouge_portal::text;

/// How long the compositor, the look for the caller, rouge-apps, the store and the card's word
/// about the screen may each take.
const PRESS_WITHIN: Duration = Duration::from_secs(2);
const BROWSER_WITHIN: Duration = Duration::from_secs(3);
const LINKS_WITHIN: Duration = Duration::from_secs(5);
const STORE_WITHIN: Duration = Duration::from_secs(2);
const SCREEN_WITHIN: Duration = Duration::from_secs(1);
/// How long the question may stand.
pub const QUESTION_WITHIN: Duration = Duration::from_secs(120);
/// The longest name of an app or of a source in the question, in characters.
const LONGEST_NAME: usize = 64;
/// The longest name of a kind of link, as rouge-apps takes one.
const LONGEST_SCHEME: usize = 255;
/// Kinds that no app is given whatever any service says: the web's, mail and files.
const NEVER: [&str; 4] = ["http", "https", "mailto", "file"];

/// The reason where the person pressed nothing: there is nothing to say of it.
pub const NO_PRESS: &str = "";

/// An installed app that declares the kind, as rouge-apps says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub id: String,
    /// As the app's files have it: hostile text.
    pub name: Option<String>,
    pub source: String,
    /// This install. None for a copy that comes with the system, and where it is not recorded.
    pub installation: Option<String>,
    pub is_of_image: bool,
    /// Its desktop entries that declare the kind.
    pub entries: Vec<String>,
}

/// The person's kept choice for one kind of link, as the store has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: String,
    pub source: String,
    /// The install that was chosen; None for the copy that comes with the system.
    pub installation: Option<String>,
}

/// One app in the question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    /// The app's own name: one line, cut, of characters that are all seen. None where it has none, or
    /// one that is not so: the card says the id in its place. Never a name made up for it.
    pub name: Option<String>,
    /// The same, of the source; the id where it is not so.
    pub source: String,
    /// The answer may be this one.
    pub can_open: bool,
}

/// What the person is asked. With one app it is "Open NAME?", with more it is which one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The browser that asks, by its id.
    pub browser: String,
    /// The kind of link, without the colon: small letters, digits, `+`, `-`, `.`; up to 255.
    pub scheme: String,
    /// Every installed app that declares the kind.
    pub apps: Vec<Named>,
    /// A yes will be kept. False where the store is known to be full: the card then promises nothing.
    pub is_kept: bool,
}

/// The person's yes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// Which of the question's apps.
    pub index: usize,
    /// An activation token for the person's answer: the one for the press in the browser may be
    /// too old by now.
    pub token: Option<String>,
}

/// What the desktop's question card does.
pub trait Card {
    /// The person's yes; None for no, for a question that was closed, for a locked screen and where
    /// nobody can be asked. When the future is dropped the question is over, and the card takes it down.
    /// `press` is the token of the person's press in the browser: a secret, by which the card shows
    /// that the person asked.
    fn ask(&self, question: Question, press: String) -> impl Future<Output = Option<Reply>> + Send;
    /// Whether the screen is unlocked now.
    fn is_unlocked(&self) -> impl Future<Output = bool> + Send;
}

/// The store did not answer, or with something else than what was asked for: nothing is handed over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unanswered;

/// Where kept choices live, one for each kind of link of one person: where no app can write.
pub trait Store {
    /// What is kept for the kind, if anything.
    fn kept(&self, scheme: &str) -> impl Future<Output = Result<Option<Kept>, Unanswered>> + Send;
    /// Takes the place of what was kept for the kind. Also well where the store is full: nothing is kept
    /// then, what the person chose stands for this link, and they are asked again next time.
    fn keep(&self, scheme: &str, choice: &Kept) -> impl Future<Output = Result<(), Unanswered>> + Send;
    /// False while the last keeping found the store full.
    fn keeps(&self) -> bool;
    /// What was found of a full store is forgotten: the next choice is kept again, if it can be.
    fn try_again(&self);
}

/// What is asked of the computer.
pub trait Computer {
    /// A token for the person's press in `app`, or none; once for a press.
    fn press(&self, app: &str) -> impl Future<Output = Result<Option<String>, ()>> + Send;
    /// Whether `app` is the system's browser or the one the person chose for web links.
    fn is_browser(&self, app: &str) -> impl Future<Output = bool> + Send;
    /// rouge-apps' `Links`, asked now. None on `kind: system`, on any error and on nonsense.
    fn links(&self, scheme: &str) -> impl Future<Output = Option<Vec<Installed>>> + Send;
}

/// The kind of link that this content type names, if it is one that an app may have.
pub fn scheme(content_type: &str) -> Option<&str> {
    let scheme = content_type.strip_prefix("x-scheme-handler/")?;
    let mut bytes = scheme.bytes();
    let is_formed = bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"+-.".contains(&byte))
        && (2..=LONGEST_SCHEME).contains(&scheme.len());
    (is_formed && !NEVER.contains(&scheme)).then_some(scheme)
}

/// The entry that the link goes to and the activation token, or why it goes nowhere. The press is
/// asked first, at once: the one that is meant is the last as the request comes. `places` are those of
/// the requests that may go on to an app or the person: one is taken only for a browser.
pub async fn open<C, K, S>(computer: &C, card: &K, store: &S, places: &Semaphore, browser: &str, scheme: &str) -> Result<(String, String), &'static str>
where
    C: Computer + Sync,
    K: Card + Sync,
    S: Store + Sync,
{
    let token = match timeout(PRESS_WITHIN, computer.press(browser)).await {
        Ok(Ok(Some(token))) => token,
        Ok(Ok(None)) => return Err(NO_PRESS),
        _ => return Err("the compositor does not say whether the person pressed anything"),
    };
    if timeout(BROWSER_WITHIN, computer.is_browser(browser)).await != Ok(true) {
        return Err("the app that asks is not the person's web browser");
    }
    let _place = places.try_acquire().map_err(|_| "too many links wait already")?;
    let apps = declaring(computer, scheme).await?;
    if apps.iter().all(|app| entry(app).is_none()) {
        return Err("no app for this kind of link can be opened");
    }
    let kept = timeout(STORE_WITHIN, store.kept(scheme)).await.ok().and_then(Result::ok).ok_or("the kept choice could not be read")?;
    // With no choice kept at all. One that no longer holds is the person's all the same: they are asked.
    if let (None, Some(app)) = (&kept, vouched(&apps)) {
        // Nobody is asked and nothing is kept. Right before the answer it has to be the only one still.
        let choice = choice_of(app);
        let now = declaring(computer, scheme).await?;
        let chosen = vouched(&now).filter(|app| holds(&choice, app)).and_then(entry).ok_or("the chosen app is not what it was")?;
        unlocked(card).await?;
        return Ok((chosen, token));
    }
    // The choice stays, whatever else declares the kind by now, and whichever browser asks.
    let (choice, token) = match kept.filter(|kept| apps.iter().any(|app| holds(kept, app) && entry(app).is_some())) {
        Some(kept) => (kept, token),
        None => {
            let named: Vec<Named> = apps.iter().map(named).collect();
            // A full store is told once: by this question, whatever is answered to it.
            let is_kept = store.keeps();
            if !is_kept {
                store.try_again();
            }
            let question = Question { browser: browser.to_owned(), scheme: scheme.to_owned(), apps: named, is_kept };
            let reply = timeout(QUESTION_WITHIN, card.ask(question, token.clone())).await.ok().flatten().ok_or("the person did not choose an app")?;
            let app = apps.get(reply.index).filter(|app| entry(app).is_some()).ok_or("the answer names no app that can be opened")?;
            let choice = choice_of(app);
            // The question may have stood for long: a yes is kept only for what is still there.
            still(computer, scheme, &choice).await?;
            // Looked at before the choice is kept.
            unlocked(card).await?;
            // A choice is kept only where the question said that it would be. The next one says it again.
            if is_kept {
                timeout(STORE_WITHIN, store.keep(scheme, &choice)).await.ok().and_then(Result::ok).ok_or("the choice could not be kept")?;
            }
            (choice, reply.token.filter(|token| !token.is_empty()).unwrap_or(token))
        }
    };
    // Right before the answer, what is installed is asked once more; the screen last of all.
    let chosen = still(computer, scheme, &choice).await?;
    unlocked(card).await?;
    Ok((chosen, token))
}

/// The app that is opened with no question: the only one that declares the kind, where it is the
/// system's own copy. That copy is of our own building, in a folder that nothing can write to. Nothing
/// says as much of any other app, its source's name included, so the person is asked about it.
fn vouched(apps: &[Installed]) -> Option<&Installed> {
    match apps {
        [app] if app.is_of_image && app.installation.is_none() && entry(app).is_some() => Some(app),
        _ => None,
    }
}

fn choice_of(app: &Installed) -> Kept {
    Kept { id: app.id.clone(), source: app.source.clone(), installation: app.installation.clone() }
}

/// The entry of the chosen app, asked of rouge-apps now; none if it is not the same app any more.
async fn still<C: Computer + Sync>(computer: &C, scheme: &str, choice: &Kept) -> Result<String, &'static str> {
    let now = declaring(computer, scheme).await?;
    now.iter().find(|app| holds(choice, app)).and_then(entry).ok_or("the chosen app is not what it was")
}

async fn unlocked<K: Card + Sync>(card: &K) -> Result<(), &'static str> {
    let is_unlocked = timeout(SCREEN_WITHIN, card.is_unlocked()).await == Ok(true);
    is_unlocked.then_some(()).ok_or("the screen is locked, or nothing says that it is not")
}

async fn declaring<C: Computer + Sync>(computer: &C, scheme: &str) -> Result<Vec<Installed>, &'static str> {
    let apps = timeout(LINKS_WITHIN, computer.links(scheme)).await.ok().flatten();
    apps.filter(|apps| !apps.is_empty()).ok_or("no app is named for this kind of link")
}

/// The entry that would get the link, if the app can be opened: of those that declare the kind, the one
/// with the app's own name, else the first. A copy of the person's whose install is not recorded cannot be told from
/// any other, so it cannot.
fn entry(app: &Installed) -> Option<String> {
    let is_told_apart = app.is_of_image || app.installation.is_some();
    let entry = app.entries.iter().find(|entry| **entry == app.id).or_else(|| app.entries.first());
    entry.filter(|_| is_told_apart).cloned()
}

/// Whether `kept` is this app: the same id and source, and the system's copy or the very same install.
fn holds(kept: &Kept, app: &Installed) -> bool {
    let is_same_copy = match &kept.installation {
        None => app.is_of_image,
        Some(installation) => !app.is_of_image && app.installation.as_ref() == Some(installation),
    };
    app.id == kept.id && app.source == kept.source && is_same_copy
}

fn named(app: &Installed) -> Named {
    let id = || shown(&app.id).unwrap_or_else(|| cut(&app.id));
    // A name that is the id is not cut: whoever draws it must see that the two are the same, and keep
    // the id's end.
    let name = app.name.as_deref().and_then(|name| shown(name).map(|cut| if name == app.id { name.to_owned() } else { cut }));
    Named { id: app.id.clone(), name, source: shown(&app.source).unwrap_or_else(id), can_open: entry(app).is_some() }
}

/// An app's words for the question, cut; none where they are empty or have anything that is not seen:
/// a character without a picture, a break of a line, a mark that turns the direction, a space at an end
/// or beside another.
fn shown(words: &str) -> Option<String> {
    let is_hidden = |char: char| char.is_control() || (char.is_whitespace() && char != ' ') || text::is_unseen(char) || matches!(char, '\u{fff9}'..='\u{fffb}');
    let is_plain = !words.is_empty() && !words.starts_with(' ') && !words.ends_with(' ') && !words.contains("  ") && !words.chars().any(is_hidden);
    is_plain.then(|| cut(words))
}

fn cut(words: &str) -> String {
    if words.chars().count() <= LONGEST_NAME {
        return words.to_owned();
    }
    let kept: String = words.chars().take(LONGEST_NAME.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

#[cfg(test)]
mod tests {
    //! The promises of docs/app-links.md, one test each at the least, with stand-ins for the computer, the
    //! question card and the store.
    use std::sync::Mutex;

    use super::*;

    const BROWSER: &str = "org.example.Browser";
    const SURFER: &str = "org.example.Surfer";
    const CHAT: &str = "org.example.Chat";
    const OTHER: &str = "org.example.Other";

    struct Places(Semaphore);

    impl Default for Places {
        fn default() -> Self {
            Self(Semaphore::new(4))
        }
    }

    /// The computer, the card and the store in one.
    #[derive(Default)]
    struct World {
        /// The presses that the compositor has, each told once.
        presses: Mutex<Vec<String>>,
        /// What `Links` says, ask by ask; the last one stays.
        links: Mutex<Vec<Option<Vec<Installed>>>>,
        asked_links: Mutex<usize>,
        kept: Mutex<Option<Kept>>,
        /// What the store was given, each time.
        given: Mutex<Vec<Kept>>,
        is_store_full: bool,
        is_known_full: Mutex<bool>,
        /// The store's reading, or its keeping, fails; or neither is ever answered.
        is_store_unread: bool,
        is_store_unkept: bool,
        is_store_silent: bool,
        questions: Mutex<Vec<Question>>,
        /// The app the person answers with, by its id, and the card's token.
        says: Mutex<Option<(&'static str, Option<&'static str>)>>,
        /// What the card says of the screen, ask by ask; the last one stays. None: unlocked.
        screen: Mutex<Vec<bool>>,
        places: Places,
        /// The places that were free while each question stood.
        free: Mutex<Vec<usize>>,
        /// Nothing answers: the card.
        is_card_silent: bool,
        /// How long the last request took, by the clock that stands still.
        took: Mutex<Duration>,
    }

    impl Computer for World {
        async fn press(&self, app: &str) -> Result<Option<String>, ()> {
            let mut presses = self.presses.lock().expect("a lock");
            let at = presses.iter().position(|pressed| pressed == app);
            Ok(at.map(|at| {
                presses.remove(at);
                "press-token".into()
            }))
        }

        async fn is_browser(&self, app: &str) -> bool {
            app == BROWSER || app == SURFER
        }

        async fn links(&self, _scheme: &str) -> Option<Vec<Installed>> {
            *self.asked_links.lock().expect("a lock") += 1;
            let mut links = self.links.lock().expect("a lock");
            if links.len() > 1 { links.remove(0) } else { links.first().cloned().flatten() }
        }
    }

    impl Card for World {
        async fn ask(&self, question: Question, press: String) -> Option<Reply> {
            assert_eq!(press, "press-token", "the browser's press goes with the question");
            self.questions.lock().expect("a lock").push(question.clone());
            self.free.lock().expect("a lock").push(self.places.0.available_permits());
            if self.is_card_silent {
                std::future::pending::<()>().await;
            }
            let (id, token) = (*self.says.lock().expect("a lock"))?;
            let index = question.apps.iter().position(|app| app.id == id)?;
            Some(Reply { index, token: token.map(String::from) })
        }

        async fn is_unlocked(&self) -> bool {
            let mut screen = self.screen.lock().expect("a lock");
            if screen.len() > 1 { screen.remove(0) } else { screen.first().copied().unwrap_or(true) }
        }
    }

    impl Store for World {
        fn keeps(&self) -> bool {
            !*self.is_known_full.lock().expect("a lock")
        }

        fn try_again(&self) {
            *self.is_known_full.lock().expect("a lock") = false;
        }

        async fn kept(&self, _scheme: &str) -> Result<Option<Kept>, Unanswered> {
            if self.is_store_silent {
                std::future::pending::<()>().await;
            }
            (!self.is_store_unread).then(|| self.kept.lock().expect("a lock").clone()).ok_or(Unanswered)
        }

        async fn keep(&self, _scheme: &str, choice: &Kept) -> Result<(), Unanswered> {
            self.given.lock().expect("a lock").push(choice.clone());
            if self.is_store_unkept {
                return Err(Unanswered);
            }
            *self.is_known_full.lock().expect("a lock") = self.is_store_full;
            if !self.is_store_full {
                *self.kept.lock().expect("a lock") = Some(choice.clone());
            }
            Ok(())
        }
    }

    fn app(id: &str) -> Installed {
        Installed { id: id.into(), name: Some(id.rsplit('.').next().expect("a part").into()), source: "flathub".into(), installation: Some("1".into()), is_of_image: false, entries: vec![id.into()] }
    }

    fn of_image(id: &str) -> Installed {
        Installed { installation: None, is_of_image: true, ..app(id) }
    }

    fn unrecorded(id: &str) -> Installed {
        Installed { installation: None, ..app(id) }
    }

    fn world(apps: &[Installed]) -> World {
        let world = World::default();
        installed(&world, apps);
        world
    }

    fn installed(world: &World, apps: &[Installed]) {
        *world.links.lock().expect("a lock") = vec![Some(apps.to_vec())];
    }

    /// A link from `browser`, with whatever presses there are.
    fn link_from(world: &World, browser: &str) -> Result<(String, String), &'static str> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().expect("a runtime");
        // (The clock stands still: a wait is over at once, and counts as long as it was.)
        runtime.block_on(async {
            let began = tokio::time::Instant::now();
            let answer = timeout(Duration::from_secs(3600), open(world, world, world, &world.places.0, browser, "example")).await.expect("it ends");
            *world.took.lock().expect("a lock") = began.elapsed();
            answer
        })
    }

    fn press(world: &World, app: &str) {
        world.presses.lock().expect("a lock").push(app.into());
    }

    fn pressed_link(world: &World) -> Result<(String, String), &'static str> {
        press(world, BROWSER);
        link_from(world, BROWSER)
    }

    fn says(world: &World, id: &'static str) {
        *world.says.lock().expect("a lock") = Some((id, None));
    }

    fn questions(world: &World) -> usize {
        world.questions.lock().expect("a lock").len()
    }

    fn kept(world: &World) -> Option<Kept> {
        world.kept.lock().expect("a lock").clone()
    }

    fn opened(entry: &str) -> Result<(String, String), &'static str> {
        Ok((entry.into(), "press-token".into()))
    }

    const NOT_CHOSEN: Result<(String, String), &str> = Err("the person did not choose an app");
    const LOCKED: Result<(String, String), &str> = Err("the screen is locked, or nothing says that it is not");
    const CHANGED: Result<(String, String), &str> = Err("the chosen app is not what it was");

    #[test]
    fn promise_1_only_a_browser_may_ask_and_takes_a_place() {
        let world = world(&[app(CHAT)]);
        says(&world, CHAT);
        for caller in [CHAT, "org.example.Film"] {
            press(&world, caller);
            assert_eq!(link_from(&world, caller), Err("the app that asks is not the person's web browser"), "{caller}");
        }
        assert_eq!((questions(&world), *world.asked_links.lock().expect("a lock")), (0, 0));
        assert_eq!(pressed_link(&world), opened(CHAT));
        assert_eq!(*world.free.lock().expect("a lock"), [3], "the browser's request has a place while the question stands");
        // With every place taken, one who is no browser is told what it is, and a browser waits for none.
        let taken = world.places.0.try_acquire_many(4).expect("the places");
        press(&world, CHAT);
        assert_eq!(link_from(&world, CHAT), Err("the app that asks is not the person's web browser"));
        assert_eq!(pressed_link(&world), Err("too many links wait already"));
        drop(taken);
    }

    #[test]
    fn promise_2_one_press_opens_one_link() {
        let world = world(&[app(CHAT)]);
        says(&world, CHAT);
        assert_eq!(link_from(&world, BROWSER), Err(NO_PRESS), "no press");
        assert_eq!(pressed_link(&world), opened(CHAT));
        assert_eq!(link_from(&world, BROWSER), Err(NO_PRESS), "the same press again");
        assert_eq!(questions(&world), 1);
    }

    #[test]
    fn promise_3_the_link_goes_where_links_says_and_nowhere_else() {
        for links in [None, Some(Vec::new())] {
            let world = World::default();
            *world.links.lock().expect("a lock") = vec![links];
            says(&world, CHAT);
            assert_eq!(pressed_link(&world), Err("no app is named for this kind of link"));
            assert_eq!(questions(&world), 0);
        }
        // The entry with the app's name, else one that declares the kind.
        let entries = |entries: &[&str]| Installed { entries: entries.iter().map(ToString::to_string).collect(), ..app(CHAT) };
        for (declaring, expected) in [(["org.example.Chat.a", CHAT].as_slice(), CHAT), (&["org.example.Chat.links"], "org.example.Chat.links")] {
            let world = world(&[entries(declaring)]);
            says(&world, CHAT);
            assert_eq!(pressed_link(&world), opened(expected));
        }
        // Asked anew for each request: what is kept does not stand in for it.
        let world = world(&[app(CHAT)]);
        says(&world, CHAT);
        assert_eq!(pressed_link(&world), opened(CHAT));
        *world.links.lock().expect("a lock") = vec![None];
        assert!(pressed_link(&world).is_err());
        // And once more after the question.
        for (now, expected) in [
            (None, Err("no app is named for this kind of link")),
            (Some(vec![app(OTHER)]), CHANGED),
            (Some(vec![Installed { source: "elsewhere".into(), ..app(CHAT) }]), CHANGED),
            (Some(vec![Installed { installation: Some("2".into()), ..app(CHAT) }]), CHANGED),
            (Some(vec![unrecorded(CHAT)]), CHANGED),
            (Some(vec![of_image(CHAT)]), CHANGED),
        ] {
            let world = self::world(&[app(CHAT)]);
            says(&world, CHAT);
            world.links.lock().expect("a lock").push(now.clone());
            assert_eq!(pressed_link(&world), expected, "{now:?}");
            assert_eq!((questions(&world), kept(&world)), (1, None), "{now:?}");
        }
        // The system's copy, and one of the person's in its place by the time of the answer.
        let replaced = self::world(&[of_image(CHAT), app(OTHER)]);
        says(&replaced, CHAT);
        replaced.links.lock().expect("a lock").push(Some(vec![unrecorded(CHAT), app(OTHER)]));
        assert_eq!(pressed_link(&replaced), CHANGED);
        assert_eq!((questions(&replaced), kept(&replaced)), (1, None));
        // And right before the answer: after the yes was kept, and where the choice was kept before.
        let after = self::world(&[app(CHAT)]);
        says(&after, CHAT);
        let changed = Some(vec![Installed { installation: Some("2".into()), ..app(CHAT) }]);
        after.links.lock().expect("a lock").extend([Some(vec![app(CHAT)]), changed.clone()]);
        assert_eq!(pressed_link(&after), CHANGED);
        assert!(kept(&after).is_some(), "the yes was for what was there");
        installed(&after, &[app(CHAT)]);
        after.links.lock().expect("a lock").push(changed);
        assert_eq!(pressed_link(&after), CHANGED, "with a kept choice");
        assert_eq!(questions(&after), 1, "and nothing was asked for it");
    }

    #[test]
    fn promise_4_a_choice_stays_until_the_chosen_app_is_another() {
        let world = world(&[app(CHAT), app(OTHER)]);
        assert_eq!(pressed_link(&world), NOT_CHOSEN, "nothing before a choice");
        assert_eq!(kept(&world), None);
        says(&world, OTHER);
        assert_eq!(pressed_link(&world), opened(OTHER));
        *world.says.lock().expect("a lock") = None;
        installed(&world, &[app(CHAT), app("org.example.Later"), app(OTHER)]);
        assert_eq!(pressed_link(&world), opened(OTHER), "a later app changes nothing");
        press(&world, SURFER);
        assert_eq!(link_from(&world, SURFER), opened(OTHER), "nor does another browser");
        installed(&world, &[app(OTHER)]);
        assert_eq!(pressed_link(&world), opened(OTHER));
        assert_eq!(questions(&world), 2);
        let asked_again = |what: &str, apps: &[Installed]| {
            let before = questions(&world);
            installed(&world, apps);
            assert!(pressed_link(&world).is_err(), "{what}: nothing without an answer");
            assert_eq!(questions(&world), before + 1, "{what}");
            assert_eq!(world.questions.lock().expect("a lock").last().expect("a question").apps.len(), apps.len(), "{what}: all are named");
        };
        asked_again("another source", &[app(CHAT), Installed { source: "elsewhere".into(), ..app(OTHER) }]);
        asked_again("another install", &[app(CHAT), Installed { installation: Some("2".into()), ..app(OTHER) }]);
        asked_again("the system's copy", &[app(CHAT), of_image(OTHER)]);
        asked_again("the chosen one is gone", &[app(CHAT)]);
        asked_again("and another has its place", &[app(CHAT), app("org.example.Later")]);
    }

    #[test]
    fn promise_4_a_kept_choice_of_the_systems_copy_is_for_that_copy() {
        let world = world(&[of_image(CHAT), app(OTHER)]);
        says(&world, CHAT);
        assert_eq!(pressed_link(&world), opened(CHAT));
        *world.says.lock().expect("a lock") = None;
        assert_eq!(pressed_link(&world), opened(CHAT));
        for copy in [app(CHAT), unrecorded(CHAT)] {
            installed(&world, std::slice::from_ref(&copy));
            assert!(pressed_link(&world).is_err(), "{copy:?}");
        }
        // Nor is a copy of the person's with no recorded install matched by a choice with none.
        installed(&world, &[unrecorded(CHAT), app(OTHER)]);
        assert_eq!(pressed_link(&world), NOT_CHOSEN);
        // And a choice of an install of the person's is not one of the system's copy.
        *world.kept.lock().expect("a lock") = Some(Kept { id: CHAT.into(), source: "flathub".into(), installation: Some("1".into()) });
        installed(&world, &[of_image(CHAT)]);
        assert_eq!(pressed_link(&world), NOT_CHOSEN);
    }

    #[test]
    fn promise_5_one_app_is_asked_for_the_first_time_and_only_a_yes_is_kept() {
        let one = world(&[app(CHAT)]);
        assert_eq!(pressed_link(&one), NOT_CHOSEN, "closed");
        assert_eq!(one.given.lock().expect("a lock").len(), 0);
        *one.says.lock().expect("a lock") = Some((CHAT, Some("card-token")));
        assert_eq!(pressed_link(&one), Ok((CHAT.into(), "card-token".into())), "the card's token");
        assert_eq!(pressed_link(&one), opened(CHAT), "kept");
        assert_eq!(questions(&one), 2);
        *one.kept.lock().expect("a lock") = None;
        *one.says.lock().expect("a lock") = Some((CHAT, Some("")));
        assert_eq!(pressed_link(&one), opened(CHAT), "an empty token is none");
        // Where the store is full, the person is asked each time.
        let full = World { is_store_full: true, ..world(&[app(CHAT)]) };
        says(&full, CHAT);
        assert_eq!((pressed_link(&full), pressed_link(&full), pressed_link(&full)), (opened(CHAT), opened(CHAT), opened(CHAT)));
        assert_eq!((questions(&full), kept(&full)), (3, None));
        // A choice is given to the store only where the question said that it would be kept.
        assert_eq!(full.given.lock().expect("a lock").len(), 2);
        let promised = |world: &World| world.questions.lock().expect("a lock").iter().map(|question| question.is_kept).collect::<Vec<_>>();
        assert_eq!((promised(&full), promised(&one)[0]), (vec![true, false, true], true));
        // It is said once, also where the question that says it gets a no.
        let refused = World { is_store_full: true, ..world(&[app(CHAT)]) };
        says(&refused, CHAT);
        assert_eq!(pressed_link(&refused), opened(CHAT));
        *refused.says.lock().expect("a lock") = None;
        assert_eq!((pressed_link(&refused), pressed_link(&refused)), (NOT_CHOSEN, NOT_CHOSEN));
        assert_eq!(promised(&refused), [true, false, true]);
    }

    #[test]
    fn promise_8_the_systems_own_app_alone_is_opened_with_no_question() {
        let one = world(&[of_image(CHAT)]);
        assert_eq!(pressed_link(&one), opened(CHAT));
        assert_eq!((questions(&one), kept(&one), one.given.lock().expect("a lock").len()), (0, None, 0), "no question, and nothing kept");
        assert_eq!(*one.asked_links.lock().expect("a lock"), 2, "asked once more right before the answer");
        // A choice that no longer holds is asked about, and only a yes takes its place.
        let gone = world(&[of_image(CHAT)]);
        *gone.kept.lock().expect("a lock") = Some(choice_of(&app(OTHER)));
        assert_eq!(pressed_link(&gone), NOT_CHOSEN);
        assert_eq!((questions(&gone), kept(&gone)), (1, Some(choice_of(&app(OTHER)))));
        says(&gone, CHAT);
        assert_eq!(pressed_link(&gone), opened(CHAT));
        assert_eq!((questions(&gone), kept(&gone)), (2, Some(choice_of(&of_image(CHAT)))));
        // Any other app, and more than one, is asked about: also where nothing says which place it is from.
        let no_entry = Installed { entries: Vec::new(), ..app(OTHER) };
        for apps in [vec![app(CHAT)], vec![of_image(CHAT), app(OTHER)], vec![of_image(CHAT), of_image(OTHER)], vec![of_image(CHAT), unrecorded(OTHER)], vec![of_image(CHAT), no_entry]] {
            let world = world(&apps);
            assert_eq!(pressed_link(&world), NOT_CHOSEN, "{apps:?}");
            assert_eq!(questions(&world), 1, "{apps:?}");
        }
        // What is no longer the same by the time of the answer gets nothing.
        for now in [app(CHAT), unrecorded(CHAT), of_image(OTHER), Installed { source: "elsewhere".into(), ..of_image(CHAT) }] {
            let world = world(&[of_image(CHAT)]);
            world.links.lock().expect("a lock").push(Some(vec![now.clone()]));
            assert_eq!(pressed_link(&world), CHANGED, "{now:?}");
        }
        let joined = world(&[of_image(CHAT)]);
        joined.links.lock().expect("a lock").push(Some(vec![of_image(CHAT), app(OTHER)]));
        assert_eq!(pressed_link(&joined), CHANGED, "another app came");
        let silent = world(&[of_image(CHAT)]);
        silent.links.lock().expect("a lock").push(None);
        assert_eq!(pressed_link(&silent), Err("no app is named for this kind of link"), "nothing said the second time");
        let busy = world(&[of_image(CHAT)]);
        let taken = busy.places.0.try_acquire_many(4).expect("the places");
        assert_eq!(pressed_link(&busy), Err("too many links wait already"));
        drop(taken);
        // The press, the browser, the screen and the store count as for every link.
        assert_eq!(link_from(&one, BROWSER), Err(NO_PRESS));
        press(&one, CHAT);
        assert_eq!(link_from(&one, CHAT), Err("the app that asks is not the person's web browser"));
        *one.screen.lock().expect("a lock") = vec![false];
        assert_eq!(pressed_link(&one), LOCKED);
        for is_silent in [false, true] {
            let unread = World { is_store_unread: !is_silent, is_store_silent: is_silent, ..world(&[of_image(CHAT)]) };
            assert_eq!(pressed_link(&unread), Err("the kept choice could not be read"), "silent: {is_silent}");
        }
    }

    #[test]
    fn a_name_that_is_the_id_keeps_its_end() {
        let id = format!("org.example.{}", "part.".repeat(20));
        let id = format!("{id}App");
        let same = Installed { name: Some(id.clone()), ..app(&id) };
        assert_eq!(named(&same).name, Some(id.clone()));
        let other = Installed { name: Some("x".repeat(100)), ..app(&id) };
        assert!(named(&other).name.is_some_and(|name| name.ends_with('…')));
    }

    #[test]
    fn promise_5_a_store_that_fails_hands_over_nothing() {
        const UNREAD: Result<(String, String), &str> = Err("the kept choice could not be read");
        for silent in [false, true] {
            let world = World { is_store_unread: !silent, is_store_silent: silent, ..world(&[app(CHAT)]) };
            says(&world, CHAT);
            assert_eq!(pressed_link(&world), UNREAD);
            assert_eq!(questions(&world), 0, "nobody is asked either");
        }
        let unkept = World { is_store_unkept: true, ..world(&[app(CHAT)]) };
        says(&unkept, CHAT);
        assert_eq!(pressed_link(&unkept), Err("the choice could not be kept"));
    }

    #[test]
    fn promise_5_an_app_that_cannot_be_told_apart_is_named_and_not_opened() {
        let empty = Installed { entries: Vec::new(), ..app(OTHER) };
        for cannot in [unrecorded(OTHER), empty] {
            let alone = world(std::slice::from_ref(&cannot));
            says(&alone, OTHER);
            assert_eq!(pressed_link(&alone), Err("no app for this kind of link can be opened"), "{cannot:?}");
            assert_eq!(questions(&alone), 0);
            // Beside another it is named, and an answer for it is not taken.
            let beside = world(&[app(CHAT), cannot.clone()]);
            says(&beside, OTHER);
            assert_eq!(pressed_link(&beside), Err("the answer names no app that can be opened"));
            assert_eq!(*beside.asked_links.lock().expect("a lock"), 1, "nothing more is asked for it");
            let question = beside.questions.lock().expect("a lock")[0].clone();
            assert_eq!(question.apps.iter().map(|app| (app.id.as_str(), app.can_open)).collect::<Vec<_>>(), [(CHAT, true), (OTHER, false)]);
        }
    }

    #[test]
    fn promise_6_the_question_has_words_that_are_seen_and_no_link() {
        let named = |name: &str| {
            let world = world(&[Installed { name: Some(name.into()), ..app(CHAT) }]);
            assert_eq!(pressed_link(&world), NOT_CHOSEN);
            let question = world.questions.lock().expect("a lock")[0].clone();
            assert_eq!((question.browser.as_str(), question.scheme.as_str(), question.apps[0].id.as_str()), (BROWSER, "example", CHAT));
            question.apps[0].name.clone()
        };
        assert_eq!(named("Bank of Example").as_deref(), Some("Bank of Example"));
        assert_eq!(named(&"a".repeat(10_000)), Some(format!("{}…", "a".repeat(63))));
        assert_eq!(named(&format!("{} b", "a".repeat(62)) .repeat(2)), Some(format!("{}…", "a".repeat(62))));
        for hidden in ["", " ", "Bank ", " Bank", "Ba  nk", "Ban\nk", "Ban\tk", "Ban\u{a0}k", "Bank\u{200c}", "Ban\u{34f}k", "Bank\u{fe0f}", "\u{2800}", "\u{3164}Bank", "Bank\u{202e}txt", "Bank\u{200f}", "\u{2067}Bank", "Bank\u{61c}", "Bank\u{e0020}", "Bank\u{7}"] {
            assert_eq!(named(hidden), None, "{hidden:?}");
        }
        assert_eq!(named(&format!("{}ab", "\u{200c}".repeat(63))), None);
        for source in ["", "   ", "flathub ", "flathub\u{200b}"] {
            let world = world(&[Installed { source: source.into(), name: None, ..app(CHAT) }]);
            assert_eq!(pressed_link(&world), NOT_CHOSEN);
            let question = world.questions.lock().expect("a lock")[0].clone();
            assert_eq!((question.apps[0].name.as_deref(), question.apps[0].source.as_str()), (None, CHAT), "{source:?}: an app with no name gets none");
        }
        // What no app is given, whatever the services say.
        for kind in ["http", "https", "mailto", "file", "", "a", "Example", "ex ample", "example\n", "1x"] {
            assert_eq!(scheme(&format!("x-scheme-handler/{kind}")), None, "{kind:?}");
        }
        assert_eq!(scheme("text/html"), None);
        assert_eq!(scheme(&format!("x-scheme-handler/{}", "a".repeat(256))), None);
        assert_eq!(scheme("x-scheme-handler/org.example+a-b.2"), Some("org.example+a-b.2"));
    }

    #[test]
    fn promise_7_a_question_ends_in_its_time() {
        let silent = World { is_card_silent: true, ..world(&[app(CHAT)]) };
        assert_eq!(pressed_link(&silent), NOT_CHOSEN);
        let took = *silent.took.lock().expect("a lock");
        assert!(took >= Duration::from_secs(120) && took < Duration::from_secs(121), "{took:?}");
        assert_eq!(silent.places.0.available_permits(), 4, "its place is free again");
    }

    #[test]
    fn promise_7_a_locked_screen_hands_over_nothing_and_keeps_nothing() {
        // Locked as the answer comes.
        let locked = world(&[app(CHAT)]);
        *locked.screen.lock().expect("a lock") = vec![false];
        says(&locked, CHAT);
        assert_eq!(pressed_link(&locked), LOCKED);
        assert_eq!((questions(&locked), kept(&locked), locked.given.lock().expect("a lock").len()), (1, None, 0));
        // Locked while the choice is kept.
        let later = world(&[app(CHAT)]);
        *later.screen.lock().expect("a lock") = vec![true, false];
        says(&later, CHAT);
        assert_eq!(pressed_link(&later), LOCKED);
        // With a kept choice, where nothing is asked.
        let with_choice = world(&[app(CHAT)]);
        says(&with_choice, CHAT);
        assert_eq!(pressed_link(&with_choice), opened(CHAT));
        *with_choice.screen.lock().expect("a lock") = vec![false];
        assert_eq!(pressed_link(&with_choice), LOCKED);
        assert_eq!(questions(&with_choice), 1, "the second was not asked");
    }
}
