//! An app's own kind of link, such as `example://` (D473): whether this caller's link goes to an app,
//! and to which (docs/app-links.md has the rules and why). No input or output of its own: what it
//! asks of the computer, of the person and of what is kept comes through the three traits below.
//!
//! **The link is not here.** Nothing below takes it, so nothing below can show, log or keep it.
use std::future::Future;
use std::time::Duration;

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
    /// This install. None for a copy that comes with the system.
    pub installation: Option<String>,
    pub is_of_image: bool,
    /// Its desktop entries that declare the kind.
    pub entries: Vec<String>,
}

/// The person's kept choice for one kind of link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: String,
    pub source: String,
    pub installation: Option<String>,
    /// The id and source of every app that declared the kind when the person chose.
    pub known: Vec<(String, String)>,
}

/// One app in the question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    /// One line, cut, with nothing in it that turns the text's direction. Never empty.
    pub name: String,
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
    /// The person's answer; None for no, for a locked screen and where nobody can be asked. When
    /// the future is dropped the question is over, and the card takes it down.
    fn ask(&self, question: Question) -> impl Future<Output = Option<Reply>> + Send;
    /// Whether the screen is unlocked now. Asked last, before anything is handed over.
    fn is_unlocked(&self) -> impl Future<Output = bool> + Send;
}

/// Where kept choices live: where no app can write, also not one that may change the person's files.
pub trait Store {
    /// None where nothing is kept or it cannot be read: the person is then asked.
    fn kept(&self, scheme: &str) -> impl Future<Output = Option<Kept>> + Send;
    fn keep(&self, scheme: &str, choice: Kept) -> impl Future<Output = ()> + Send;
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

/// The entry that the link goes to and the activation token, or why it goes nowhere. `offered` are
/// the entries that the front end named. The press is asked first, at once: the one that is meant is
/// the last as the request comes.
pub async fn open<C, K, S>(computer: &C, card: &K, store: &S, browser: &str, scheme: &str, offered: &[String]) -> Result<(String, String), &'static str>
where
    C: Computer + Sync,
    K: Card + Sync,
    S: Store + Sync,
{
    let (press, is_browser) = tokio::join!(timeout(PRESS_WITHIN, computer.press(browser)), timeout(BROWSER_WITHIN, computer.is_browser(browser)));
    let token = match press {
        Ok(Ok(Some(token))) => token,
        Ok(Ok(None)) => return Err(NO_PRESS),
        _ => return Err("the compositor does not say whether the person pressed anything"),
    };
    if is_browser != Ok(true) {
        return Err("the app that asks is not the person's web browser");
    }
    let apps = declaring(computer, scheme).await?;
    let entry = |app: &Installed| app.entries.iter().find(|entry| offered.contains(entry)).cloned();
    if apps.iter().all(|app| entry(app).is_none()) {
        return Err("the front end offers no app for this kind of link");
    }
    let kept = timeout(STORE_WITHIN, store.kept(scheme)).await.ok().flatten();
    let chosen = kept.as_ref().and_then(|kept| holds(kept, &apps)).and_then(entry);
    let (chosen, token) = match chosen {
        Some(chosen) => (chosen, token),
        None => {
            let named = apps.iter().map(|app| named(app, entry(app).is_some())).collect();
            let question = Question { browser: browser.to_owned(), scheme: scheme.to_owned(), apps: named };
            let reply = timeout(QUESTION_WITHIN, card.ask(question)).await.ok().flatten().ok_or("the person did not choose an app")?;
            let app = apps.get(reply.index).ok_or("the answer names no app")?;
            // The question may have stood for long: what is installed is asked again.
            let now = declaring(computer, scheme).await?;
            let choice = Kept {
                id: app.id.clone(),
                source: app.source.clone(),
                installation: app.installation.clone(),
                known: apps.iter().map(|app| (app.id.clone(), app.source.clone())).collect(),
            };
            let chosen = holds(&choice, &now).and_then(entry).ok_or("the installed apps changed while the person was asked")?;
            // (A copy of the person's that has no install of its own to name would pass the choice on.)
            if app.is_of_image || app.installation.is_some() {
                let _ = timeout(STORE_WITHIN, store.keep(scheme, choice)).await;
            }
            (chosen, reply.token.unwrap_or(token))
        }
    };
    if timeout(SCREEN_WITHIN, card.is_unlocked()).await != Ok(true) {
        return Err("the screen is locked, or nothing says that it is not");
    }
    Ok((chosen, token))
}

async fn declaring<C: Computer + Sync>(computer: &C, scheme: &str) -> Result<Vec<Installed>, &'static str> {
    let apps = timeout(LINKS_WITHIN, computer.links(scheme)).await.ok().flatten();
    apps.filter(|apps| !apps.is_empty()).ok_or("no app is named for this kind of link")
}

/// The app that `kept` still holds for: the same id, source and install, and no app declares the
/// kind that the person did not know of.
fn holds<'a>(kept: &Kept, apps: &'a [Installed]) -> Option<&'a Installed> {
    let is_known = |app: &Installed| kept.known.iter().any(|(id, source)| *id == app.id && *source == app.source);
    let is_chosen = |app: &&Installed| app.id == kept.id && app.source == kept.source && app.installation == kept.installation;
    apps.iter().all(is_known).then(|| apps.iter().find(is_chosen)).flatten()
}

fn named(app: &Installed, can_open: bool) -> Named {
    let name = app.name.as_deref().map(shown).filter(|name| !name.is_empty());
    Named { id: app.id.clone(), name: name.unwrap_or_else(|| shown(&app.id)), source: shown(&app.source), can_open }
}

/// An app's words for the question: one line, without the marks of direction, and short.
fn shown(words: &str) -> String {
    let line = text::title(words);
    let mut plain: String = line.chars().filter(|char| !matches!(char, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).collect();
    if plain.chars().count() > LONGEST_NAME {
        plain = plain.chars().take(LONGEST_NAME.saturating_sub(1)).chain(['…']).collect();
    }
    plain
}

#[cfg(test)]
mod tests {
    //! The promises of docs/app-links.md, one test each at the least, with stand-ins for the computer, the
    //! question card and the store.
    use std::sync::Mutex;

    use super::*;

    const BROWSER: &str = "org.example.Browser";
    const CHAT: &str = "org.example.Chat";
    const OTHER: &str = "org.example.Other";

    /// The computer, the card and the store in one.
    #[derive(Default)]
    struct World {
        /// The presses that the compositor has, each told once.
        presses: Mutex<Vec<&'static str>>,
        /// What `Links` says, ask by ask; the last one stays.
        links: Mutex<Vec<Option<Vec<Installed>>>>,
        asked_links: Mutex<usize>,
        kept: Mutex<Option<Kept>>,
        questions: Mutex<Vec<Question>>,
        /// The app the person answers with, by its id, and the card's token.
        says: Mutex<Option<(&'static str, Option<&'static str>)>>,
        is_locked: bool,
        /// Nothing answers: the card.
        is_card_silent: bool,
    }

    impl Computer for World {
        async fn press(&self, app: &str) -> Result<Option<String>, ()> {
            let mut presses = self.presses.lock().expect("a lock");
            let at = presses.iter().position(|pressed| *pressed == app);
            Ok(at.map(|at| {
                presses.remove(at);
                "press-token".into()
            }))
        }

        async fn is_browser(&self, app: &str) -> bool {
            app == BROWSER
        }

        async fn links(&self, _scheme: &str) -> Option<Vec<Installed>> {
            *self.asked_links.lock().expect("a lock") += 1;
            let mut links = self.links.lock().expect("a lock");
            if links.len() > 1 { links.remove(0) } else { links.first().cloned().flatten() }
        }
    }

    impl Card for World {
        async fn ask(&self, question: Question) -> Option<Reply> {
            self.questions.lock().expect("a lock").push(question.clone());
            if self.is_card_silent {
                std::future::pending::<()>().await;
            }
            let (id, token) = (*self.says.lock().expect("a lock"))?;
            let index = question.apps.iter().position(|app| app.id == id)?;
            Some(Reply { index, token: token.map(String::from) })
        }

        async fn is_unlocked(&self) -> bool {
            !self.is_locked
        }
    }

    impl Store for World {
        async fn kept(&self, _scheme: &str) -> Option<Kept> {
            self.kept.lock().expect("a lock").clone()
        }

        async fn keep(&self, _scheme: &str, choice: Kept) {
            *self.kept.lock().expect("a lock") = Some(choice);
        }
    }

    fn app(id: &str) -> Installed {
        Installed { id: id.into(), name: Some(id.rsplit('.').next().expect("a part").into()), source: "flathub".into(), installation: Some("1".into()), is_of_image: false, entries: vec![id.into()] }
    }

    fn world(apps: &[Installed]) -> World {
        let world = World::default();
        *world.links.lock().expect("a lock") = vec![Some(apps.to_vec())];
        world
    }

    /// A press, then a link from `browser`.
    fn link_from(world: &World, browser: &str) -> Result<(String, String), &'static str> {
        let offered: Vec<String> = [CHAT, OTHER, "org.example.Own"].map(String::from).to_vec();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().expect("a runtime");
        // (The clock stands still: a wait with no end of its own is over at once, and is a fault.)
        runtime.block_on(async { timeout(Duration::from_secs(3600), open(world, world, world, browser, "example", &offered)).await.expect("it ends") })
    }

    fn pressed_link(world: &World) -> Result<(String, String), &'static str> {
        world.presses.lock().expect("a lock").push(BROWSER);
        link_from(world, BROWSER)
    }

    fn says(world: &World, id: &'static str) {
        *world.says.lock().expect("a lock") = Some((id, None));
    }

    fn questions(world: &World) -> usize {
        world.questions.lock().expect("a lock").len()
    }

    fn opened(entry: &str) -> Result<(String, String), &'static str> {
        Ok((entry.into(), "press-token".into()))
    }

    #[test]
    fn promise_1_only_a_browser_may_ask() {
        let world = world(&[app(CHAT)]);
        says(&world, CHAT);
        for caller in [CHAT, "org.example.Film"] {
            world.presses.lock().expect("a lock").push(if caller == CHAT { CHAT } else { "org.example.Film" });
            assert!(link_from(&world, caller).is_err(), "{caller}");
        }
        assert_eq!((questions(&world), *world.asked_links.lock().expect("a lock")), (0, 0));
        assert_eq!(pressed_link(&world), opened(CHAT));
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
    fn promise_3_the_link_goes_only_where_links_and_the_front_end_both_say() {
        for links in [None, Some(Vec::new())] {
            let world = World::default();
            *world.links.lock().expect("a lock") = vec![links];
            says(&world, CHAT);
            assert!(pressed_link(&world).is_err());
            assert_eq!(questions(&world), 0);
        }
        // Declares the kind, and the front end does not offer it.
        let stranger = world(&[app("org.example.Stranger")]);
        says(&stranger, "org.example.Stranger");
        assert!(pressed_link(&stranger).is_err());
        assert_eq!(questions(&stranger), 0);
        // Asked anew for each request: what is kept does not stand in for it.
        let world = world(&[app(CHAT)]);
        says(&world, CHAT);
        assert_eq!(pressed_link(&world), opened(CHAT));
        *world.links.lock().expect("a lock") = vec![None];
        assert!(pressed_link(&world).is_err());
        // And once more after the question.
        let gone = self::world(&[app(CHAT)]);
        says(&gone, CHAT);
        gone.links.lock().expect("a lock").push(None);
        assert!(pressed_link(&gone).is_err());
        assert_eq!(*gone.kept.lock().expect("a lock"), None);
        let replaced = self::world(&[app(CHAT)]);
        says(&replaced, CHAT);
        replaced.links.lock().expect("a lock").push(Some(vec![Installed { source: "elsewhere".into(), ..app(CHAT) }]));
        assert!(pressed_link(&replaced).is_err());
        assert_eq!(*replaced.kept.lock().expect("a lock"), None);
    }

    #[test]
    fn promise_4_with_two_apps_the_person_chooses_and_the_choice_is_not_taken_over() {
        let world = world(&[app(CHAT), app(OTHER)]);
        assert!(pressed_link(&world).is_err(), "nothing before a choice");
        assert_eq!(*world.kept.lock().expect("a lock"), None);
        says(&world, OTHER);
        assert_eq!(pressed_link(&world), opened(OTHER));
        *world.says.lock().expect("a lock") = None;
        assert_eq!(pressed_link(&world), opened(OTHER), "kept");
        assert_eq!(questions(&world), 2);

        let asked_again = |what: &str, apps: &[Installed]| {
            let before = questions(&world);
            *world.links.lock().expect("a lock") = vec![Some(apps.to_vec())];
            assert!(pressed_link(&world).is_err(), "{what}: nothing without an answer");
            assert_eq!(questions(&world), before + 1, "{what}");
            assert_eq!(world.questions.lock().expect("a lock").last().expect("a question").apps.len(), apps.len(), "{what}: all are named");
        };
        asked_again("a further app", &[app(CHAT), app(OTHER), app("org.example.Own")]);
        asked_again("another source", &[app(CHAT), Installed { source: "elsewhere".into(), ..app(OTHER) }]);
        asked_again("another install", &[app(CHAT), Installed { installation: Some("2".into()), ..app(OTHER) }]);
        asked_again("the chosen one is gone", &[app(CHAT)]);
        asked_again("and another has its place", &[app(CHAT), app("org.example.Own")]);
    }

    #[test]
    fn promise_5_one_app_is_asked_for_the_first_time() {
        let world = world(&[app(CHAT)]);
        assert!(pressed_link(&world).is_err(), "no");
        *world.says.lock().expect("a lock") = Some((CHAT, Some("card-token")));
        assert_eq!(pressed_link(&world), Ok((CHAT.into(), "card-token".into())), "the card's token");
        assert_eq!(pressed_link(&world), opened(CHAT), "kept");
        assert_eq!(questions(&world), 2);
        // Another app alone in its place is asked about.
        *world.links.lock().expect("a lock") = vec![Some(vec![app(OTHER)])];
        assert!(pressed_link(&world).is_err());
        assert_eq!(questions(&world), 3);
        // With no install of its own to name, a copy of the person's is asked about each time.
        let unnamed = self::world(&[Installed { installation: None, ..app(CHAT) }]);
        says(&unnamed, CHAT);
        assert_eq!(pressed_link(&unnamed), opened(CHAT));
        assert_eq!(*unnamed.kept.lock().expect("a lock"), None);
        let of_image = self::world(&[Installed { installation: None, is_of_image: true, ..app(CHAT) }]);
        says(&of_image, CHAT);
        assert_eq!(pressed_link(&of_image), opened(CHAT));
        assert!(of_image.kept.lock().expect("a lock").is_some());
    }

    #[test]
    fn promise_6_the_question_has_names_fit_to_be_drawn_and_no_link() {
        let hostile = "Bank\u{202e}txt.exe\nOpen\u{200f} \u{2067}me\u{61c}\u{200e}";
        let long = "a".repeat(10_000);
        let world = world(&[Installed { name: Some(hostile.into()), ..app(CHAT) }, Installed { name: Some(long), source: "so\u{202e}urce".into(), ..app(OTHER) }, Installed { name: Some("\u{200b}\u{200e}".into()), ..app("org.example.Own") }]);
        assert!(pressed_link(&world).is_err());
        let question = world.questions.lock().expect("a lock")[0].clone();
        let names: Vec<&str> = question.apps.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(names[0], "Banktxt.exe Open me");
        assert_eq!(names[1], format!("{}…", "a".repeat(63)));
        assert_eq!(names[2], "org.example.Own", "a name with nothing to see is the id");
        assert_eq!(question.apps[1].source, "source");
        assert_eq!((question.browser.as_str(), question.scheme.as_str()), (BROWSER, "example"));
        // What no app is given, whatever the services say.
        for kind in ["http", "https", "mailto", "file", "", "a", "Example", "ex ample", "example\n", "1x"] {
            assert_eq!(scheme(&format!("x-scheme-handler/{kind}")), None, "{kind:?}");
        }
        assert_eq!(scheme("text/html"), None);
        assert_eq!(scheme(&format!("x-scheme-handler/{}", "a".repeat(256))), None);
        assert_eq!(scheme("x-scheme-handler/org.example+a-b.2"), Some("org.example+a-b.2"));
    }

    #[test]
    fn promise_7_a_question_ends_in_time_and_a_locked_screen_hands_over_nothing() {
        let silent = World { is_card_silent: true, ..world(&[app(CHAT)]) };
        assert_eq!(pressed_link(&silent), Err("the person did not choose an app"));
        let locked = World { is_locked: true, ..world(&[app(CHAT)]) };
        says(&locked, CHAT);
        assert!(pressed_link(&locked).is_err(), "after the question");
        assert!(pressed_link(&locked).is_err(), "with a kept choice");
        assert!(locked.kept.lock().expect("a lock").is_some());
    }
}
