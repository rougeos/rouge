//! The question that wants an administrator's password (T2380): a restart while somebody else is signed in,
//! another person's network or device forgotten, one's own app data shown. And the question whether it is really the
//! person (T2530, D475), which an app asks for and which wants their own password: a password manager before it
//! opens. Here is what the account service and the compositor in front say of one, and what follows from each word.
//!
//! The words go over the connection for password checks (check.rs), beside those of a change between two people
//! (between.rs), and are version 2 of those. test/administrator-lines.jsonl has each of them, and whole
//! conversations; test/reauthentication-lines.jsonl has those of the question whether it is them.
//!
//! - **The question whether it is them** is an `ask` with `sure`: how sure the computer is of the app's name. `by`
//!   is the person alone, and a `what` that is not known here gets the general sentence. `app` is the app's id.
//! - **It has the keys at once only where a window of that app has them** (`asking_is_in_front`: the sandbox that
//!   the window's program came through, never what the window says of itself). Else they go on where they went,
//!   and nothing typed is the question's, until the person presses it with the pointer (`asking_takes_keys`). The
//!   pointer is its own either way, and so is all that moves the keys elsewhere.
//!
//! - **`ask`** puts a question, by a number that every other word of it has. The next one never comes before the
//!   service has said `ended`, which it does once for each, however it went.
//! - **`asked`** says that it is on a lit screen and has the keys.
//! - **`approve`** sends a password, for the administrator at a place in the question's list. Its answer names the
//!   question, so that none is ever taken for the lock's (`check::Answered`).
//! - **`confirm`** makes the yes, and is said at once after `right`. `decline` says why there is none.
//! - **Once it has gone from here** nothing more is said of it, and what the service still says of it is dropped.
//! - **While a password is out** it is given up by the connection's end, as a check is. A question goes with its
//!   connection, and the next one hears nothing of it.
//! - **Its names are other people's text.** None is in the log.
//!
//! **While it stands** (`Stand`) the person's input is its own, as at the lock (`Comp::input_is_taken`), and the
//! screen stays open behind it.
//!
//! - **The compositor reads the password**, into the lock's block and for that administrator alone (password.rs,
//!   `For`). The program that draws the locked screen draws the question too, on a surface of its own
//!   (lock_program.rs), and is told how many characters there are. No other program is told that.
//! - **It stands from when its picture is here** (`asking_takes`): until then the apps have the input. No picture
//!   within `SOON`, and it is declined.
//! - **It is over everything but the pointer**, and all behind it is dimmed, on each screen (render.rs, `asked`).
//! - **Keys and presses count `SETTLED` after its picture is on the screen**, and are nobody's before. Nor do they
//!   while the program that draws it does not answer.
//! - **A press is a word of the program's only after one that it was sent** (lock_program.rs, `Press`).
//! - **It goes at once** as the screen locks, the computer goes to sleep, its screen or its picture goes, or its
//!   connection. The input is the apps' again, and nothing is left of what was typed.

use std::time::{Duration, Instant};

use serde_json::json;
use smithay::{
    backend::renderer::element::Id,
    desktop::LayerSurface,
    input::keyboard::{Keysym, ModifiersState},
    output::Output,
    reexports::{calloop::RegistrationToken, wayland_server::Resource},
    utils::IsAlive,
};

use crate::{
    accounts_line::TURN,
    check::{Answer, HOLDER, LIMIT, until},
    feed::is_taken_out,
    lock::{DOTS_MAX, Sign, Stage},
    lock_program::{BACKTAB, ESCAPE, LockProgram, TAB, named},
    password::{Did, For},
    questions::SETTLED,
    screens::ScreenId,
    state::Comp,
};

/// How long its picture may take to be on the screen. (The service waits 2 s for `asked`.)
const SOON: Duration = Duration::from_millis(1500);
/// After an end that is not the person's own: with no key for so long, the next one is the window's again.
const PAUSE: Duration = Duration::from_millis(700);
/// The most characters of a name, and names in a list, as the service has them.
const NAME_MAX: usize = 64;
const PEOPLE_MAX: usize = 10;
/// And of an app's id.
const APP_MAX: usize = 255;
/// The engine of the sandboxes whose apps' ids the line has.
const ENGINE: &str = "org.flatpak";

/// What the service says of a question at any moment.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "say", rename_all = "snake_case")]
pub enum Word {
    Ask(Ask),
    Ended { question: u64, how: How },
}

/// How one ended. It is for the log, which has no other word of the service's.
/// `Answered`: the person's answer was right and the question is over, not that what was asked for has happened.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    Answered,
    Declined,
    Withdrawn,
    Locked,
    Sleep,
    Behind,
    Time,
    NotShown,
    Failed,
    #[serde(other)]
    Else,
}

#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Ask {
    question: u64,
    what: What,
    /// Who else is signed in, or who saved the network or paired the device; and how many more there are.
    #[serde(default)]
    people: Vec<Person>,
    #[serde(default)]
    more_people: u32,
    /// The network's or the device's name.
    #[serde(default)]
    thing: Option<String>,
    /// The administrators who can say yes, and how many more there are.
    #[serde(default)]
    by: Vec<Person>,
    #[serde(default)]
    more_by: u32,
    /// Until the first try.
    #[serde(default)]
    seconds: u64,
    /// Of the question whether it is them: the app that asks, and how sure its name is.
    #[serde(default)]
    app: Option<String>,
    #[serde(default)]
    sure: Option<Sure>,
}

/// How sure the computer is of the asking app's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all(deserialize = "snake_case", serialize = "camelCase"))]
enum Sure {
    /// It is in the signed catalogue.
    Catalogue,
    /// It is the app's own, and only its word.
    AppSays,
    /// A program outside a sandbox, which nothing names. So is any word that is not known here.
    #[serde(other)]
    NotKnown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all(deserialize = "snake_case", serialize = "camelCase"))]
enum What {
    Restart,
    ShutDown,
    ForgetNetwork,
    ForgetDevice,
    AppData,
    /// The four of the question whether it is them.
    Reauthenticate,
    Unlock,
    CommandLine,
    SshAgent,
    /// Something that is not known here.
    #[serde(other)]
    Else,
}

#[derive(Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
struct Person {
    name: String,
    /// The sign-in name.
    user: String,
    /// It is the person in front.
    #[serde(default)]
    own: bool,
}

impl Ask {
    /// Whether it can be shown: it is known here what it asks, somebody can say yes, and every name is one. (A part
    /// of a name would be another name.) Whether it is them is asked in general words where the one for what is
    /// not known here.
    fn is_whole(&self) -> bool {
        let is_text = |name: &str| (1..=NAME_MAX).contains(&name.chars().count()) && !name.chars().any(is_taken_out);
        let are_people = |list: &[Person]| list.len() <= PEOPLE_MAX && list.iter().all(|p| is_text(&p.name) && crate::greet::is_name(&p.user));
        if let Some(sure) = self.sure {
            let is_app = |id: &str| (1..=APP_MAX).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b));
            let has_app = sure == Sure::NotKnown || self.app.as_deref().is_some_and(is_app);
            // The person's own password, and nobody else's.
            let is_own = matches!(self.by.as_slice(), [by] if by.own) && self.more_by == 0;
            return has_app && is_own && are_people(&self.by) && self.people.is_empty() && self.thing.is_none();
        }
        let has_thing = match self.what {
            What::Else | What::Reauthenticate | What::Unlock | What::CommandLine | What::SshAgent => return false,
            What::ForgetNetwork | What::ForgetDevice => true,
            What::Restart | What::ShutDown | What::AppData => false,
        };
        let is_thing = self.thing.as_deref().map_or(!has_thing, |thing| has_thing && is_text(thing));
        is_thing && !self.by.is_empty() && are_people(&self.by) && are_people(&self.people)
    }

    /// What the program that draws it is told of it: the word for the sentence, and who asks. A program outside a
    /// sandbox has no id.
    fn told(&self) -> (What, serde_json::Value) {
        let Some(sure) = self.sure else { return (self.what, serde_json::Value::Null) };
        let what = match self.what {
            What::Reauthenticate | What::Unlock | What::CommandLine | What::SshAgent => self.what,
            _ => What::Else,
        };
        let id = self.app.as_ref().filter(|_| sure != Sure::NotKnown);
        (what, json!({"id": id, "sure": sure}))
    }
}

/// What happens to a question.
#[derive(Debug)]
enum Event {
    Said(Word),
    /// The answer to a password that was sent for the question of that number.
    Answered(u64, Answer),
    /// It is on a lit screen, and has the keys.
    Shown,
    /// What was typed is sent, for the administrator at that place.
    Return { by: usize },
    /// It goes, without a yes.
    Goes(Why),
}

#[derive(Debug, Clone, Copy)]
pub enum Why {
    /// The person said no.
    Person,
    /// The screen locks, or the computer goes to sleep.
    Locked,
    /// It cannot be shown, or no longer.
    Cannot,
}

impl Why {
    fn name(self) -> &'static str {
        match self {
            Why::Person => "person",
            Why::Locked => "locked",
            Why::Cannot => "cannot",
        }
    }
}

/// What is to be done about it.
#[derive(Debug, PartialEq)]
enum Does {
    Nothing,
    /// It is a new one, and is to be shown.
    Shows,
    /// This line is said.
    Says(String),
    /// The password is sent, with this start of its line (password.rs, `send`).
    Sends(String),
    /// There is no yes yet: this is shown, and the person may try again.
    Tells(Answer),
    /// The connection ends.
    Ends,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// It is not on a screen yet.
    Sent,
    Shown,
    /// A password is out.
    Checked,
    /// It has gone from here, and the service has not said `ended` yet.
    Over,
}

/// The question that the service has put, until it has ended.
#[derive(Default)]
pub struct Asking {
    question: Option<(Ask, At)>,
    /// From when it is told to the program that draws it, until it goes from here.
    stand: Option<Stand>,
    /// It ended, and not by the person: since when no key was pressed (`asking_keeps_key`).
    quiet: Option<Instant>,
    /// The number of the last app's question whose password was sent.
    sent_of_an_app: Option<u64>,
}

/// A question that is shown, and what the person has done about it.
struct Stand {
    output: Output,
    /// The administrator who is to say yes, by the place in its list.
    by: usize,
    /// Its picture is here: it has the person's pointer, and all behind it is dimmed.
    has_input: bool,
    /// And their keys.
    has_keys: bool,
    /// Since when it is on the screen.
    seen: Option<Instant>,
    /// What came of the last try, and the reason where the service gave one.
    sign: Option<Sign>,
    why: Option<String>,
    /// When the next one can be, in seconds since the machine started.
    until: Option<u64>,
    /// How many characters were sent: they are drawn while they are checked.
    sent: usize,
    /// The person has said yes, or no.
    is_answered: bool,
    clock: Option<RegistrationToken>,
    dim: Id,
}

/// What of it is drawn on one screen (render.rs).
#[derive(Clone)]
pub struct Drawn<'a> {
    /// Of the black over all that is behind it.
    pub dim: &'a Id,
    pub surface: Option<&'a LayerSurface>,
}

impl Asking {
    /// Whether it has the person's input: the pointer at least.
    pub fn has_input(&self) -> bool {
        self.stand.as_ref().is_some_and(|s| s.has_input)
    }

    /// And their keys.
    pub fn has_keys(&self) -> bool {
        self.stand.as_ref().is_some_and(|s| s.has_keys)
    }

    /// The number of the one that is shown.
    pub fn number(&self) -> Option<u64> {
        self.stand.as_ref().and(self.question.as_ref()).map(|(ask, _)| ask.question)
    }

    /// Its surface, on the output where it is seen.
    pub fn surface<'a>(&self, program: &'a LockProgram, output: &Output) -> Option<&'a LayerSurface> {
        let stand = self.stand.as_ref().filter(|s| s.has_input && s.output == *output)?;
        program.question_on(&stand.output, self.number()?)
    }

    pub fn drawn<'a>(&'a self, program: &'a LockProgram, output: &Output) -> Option<Drawn<'a>> {
        let stand = self.stand.as_ref().filter(|s| s.has_input)?;
        Some(Drawn { dim: &stand.dim, surface: self.surface(program, output) })
    }

    fn is_checked(&self) -> bool {
        matches!(self.question, Some((_, At::Checked)))
    }

    /// What a password is typed for now.
    fn what(&self) -> Option<For> {
        Some(For::Question { number: self.number()?, by: self.stand.as_ref()?.by })
    }

    /// There is no yes yet.
    fn tells(&mut self, answer: Answer) {
        let Some(stand) = &mut self.stand else { return };
        (stand.sign, stand.until, stand.why) = match answer {
            Answer::Wrong { seconds, .. } => (Some(Sign::Wrong), until(seconds), None),
            Answer::Early { seconds } => (Some(Sign::Wait), until(seconds), None),
            Answer::Busy => (Some(Sign::Wait), None, None),
            Answer::Unavailable { reason } => (Some(Sign::Cannot), None, Some(reason)),
            Answer::Right | Answer::Ready { .. } | Answer::Done { .. } | Answer::Back { .. } => return,
        };
    }

    /// Err: the connection is to end, and why.
    fn on(&mut self, event: Event) -> Result<Does, &'static str> {
        let Some((ask, at)) = &mut self.question else {
            return match event {
                Event::Said(Word::Ask(ask)) => {
                    self.question = Some((ask, At::Sent));
                    Ok(Does::Shows)
                }
                Event::Said(Word::Ended { .. }) => Err(TURN),
                // The question ended while its password was out.
                Event::Answered(..) | Event::Shown | Event::Return { .. } | Event::Goes(_) => Ok(Does::Nothing),
            };
        };
        let n = ask.question;
        let (next, does) = match (*at, event) {
            (_, Event::Said(Word::Ended { question, .. })) if question == n => {
                self.question = None;
                return Ok(Does::Nothing);
            }
            (_, Event::Said(_)) => return Err(TURN),
            // Of the one before, whose password was out as it ended.
            (at, Event::Answered(question, _)) if question != n => (at, Does::Nothing),
            (At::Checked, Event::Answered(_, answer)) => match answer {
                Answer::Right => (At::Over, Does::Says(line("confirm", n))),
                Answer::Unavailable { reason } if reason == "over" => (At::Over, Does::Nothing),
                Answer::Wrong { .. } | Answer::Early { .. } | Answer::Busy | Answer::Unavailable { .. } => (At::Shown, Does::Tells(answer)),
                Answer::Ready { .. } | Answer::Done { .. } | Answer::Back { .. } => return Err(TURN),
            },
            (_, Event::Answered(..)) => return Err(TURN),
            (At::Sent, Event::Shown) => (At::Shown, Does::Says(line("asked", n))),
            (At::Shown, Event::Return { by }) => (At::Checked, Does::Sends(format!("{{\"op\":\"approve\",\"question\":{n},\"by\":{by}"))),
            (At::Checked, Event::Goes(_)) => {
                self.question = None;
                return Ok(Does::Ends);
            }
            (At::Sent | At::Shown, Event::Goes(why)) => {
                (At::Over, Does::Says(format!("{{\"op\":\"decline\",\"question\":{n},\"why\":\"{}\"}}\n", why.name())))
            }
            (at, Event::Shown | Event::Return { .. } | Event::Goes(_)) => (at, Does::Nothing),
        };
        *at = next;
        Ok(does)
    }
}

fn line(op: &str, question: u64) -> String {
    format!("{{\"op\":\"{op}\",\"question\":{question}}}\n")
}

impl Comp {
    /// Whether the person's input is no app's now: the screen is locked, or a question for an administrator stands.
    pub fn input_is_taken(&self) -> bool {
        self.lock.is_shut() || self.asking.has_input()
    }

    /// And whether the keys are no app's: not so while a question stands that has not been pressed, and whose app
    /// was not in front.
    pub fn keys_are_taken(&self) -> bool {
        self.lock.is_shut() || self.asking.has_keys()
    }

    /// One of the service's two words. Err: the connection is to end, and why.
    pub fn asking_word(&mut self, word: Word) -> Result<(), &'static str> {
        // As between.rs's own: only a service that was told `people` says any.
        if !self.between.is_open() {
            return Err(TURN);
        }
        match &word {
            Word::Ask(ask) => tracing::info!("the account service: ask, question {}: {:?}, {:?}", ask.question, ask.what, ask.sure),
            Word::Ended { question, how } => tracing::info!("the account service: ended, question {question}: {how:?}"),
        }
        self.asking_on(Event::Said(word))
    }

    /// The answer to a password that was sent for the question of that number.
    pub fn asking_answered(&mut self, question: u64, answer: Answer) -> Result<(), &'static str> {
        let (took, is_in_time) = self.accounts_answered(HOLDER, Some(question))?;
        tracing::info!("the password for question {question}: {answer:?} after {:.1} s", took.as_secs_f64());
        // (The computer slept meanwhile. A yes from before that is none.)
        if !is_in_time {
            return Err("the answer for a question came too late");
        }
        self.asking_on(Event::Answered(question, answer))?;
        // The answer was for the one before the one that waits for it.
        let waits = self.asking.stand.is_none() && matches!(&self.asking.question, Some((ask, At::Sent)) if ask.question != question);
        match waits {
            true => self.asking_shows(),
            false => Ok(()),
        }
    }

    /// Whether the question is an administrator's, and the line waits for the answer to an app's before it.
    fn asking_waits_for_an_apps(&mut self) -> bool {
        let is_administrators = self.asking.question.as_ref().is_some_and(|(ask, _)| ask.sure.is_none());
        let runs = (HOLDER.line)(self).runs().and_then(|what| what.question());
        is_administrators && runs.is_some() && runs == self.asking.sent_of_an_app
    }

    /// Something happens to the question, and what follows from that. Err: the connection is to end, and why.
    fn asking_on(&mut self, event: Event) -> Result<(), &'static str> {
        let mut done = Ok(());
        let is_answer = matches!(event, Event::Goes(Why::Person) | Event::Answered(_, Answer::Right));
        let does = self.asking.on(event)?;
        // (`Nothing`: the answer was for one before it.)
        if let Some(stand) = self.asking.stand.as_mut().filter(|_| is_answer && does != Does::Nothing) {
            stand.is_answered = true;
        }
        match does {
            Does::Nothing => {}
            Does::Shows => done = self.asking_shows(),
            Does::Says(line) => done = (self.between_holder().line)(self).say(&line),
            Does::Sends(asks) => self.asking_sends(asks),
            Does::Tells(answer) => self.asking.tells(answer),
            Does::Ends => self.asking_gives_up("the question goes"),
        }
        self.asking_settles();
        done
    }

    /// The same where it is not the service that did it.
    fn asking_happens(&mut self, event: Event) {
        if let Err(why) = self.asking_on(event) {
            (HOLDER.lost)(self, &why);
        }
    }

    /// A new one is told to the program that draws it, or declined.
    fn asking_shows(&mut self) -> Result<(), &'static str> {
        let seconds = self.asking.question.as_ref().and_then(|(ask, _)| ask.is_whole().then_some(ask.seconds));
        // Near the press that it comes from, as a rule.
        let has_program = self.shell.iter().any(|p| p.lock);
        let near = std::iter::once(self.pointer_screen()).chain(self.screens.ids()).find(|s| has_program && self.asking_can_be_on(*s));
        // The service ends an app's question for an administrator's. Where the app's password is still with it, the
        // next one waits for that answer, which is for no other, and is shown then (`asking_answered`).
        if seconds.is_some() && self.asking_waits_for_an_apps() {
            return Ok(());
        }
        // A password can be typed, and be sent: the answer to one before it is not still to come.
        let has_field = self.password.is_there() && (HOLDER.line)(self).runs().is_none();
        if let (Some(seconds), Some(screen), true) = (seconds, near, has_field) {
            let clock = self.after(SOON, |state| {
                let Some(stand) = &mut state.asking.stand else { return };
                stand.clock = None;
                if stand.seen.is_none() {
                    state.asking_goes(Why::Cannot, "it is not on the screen in time");
                }
            });
            if clock.is_some() {
                let output = self.screens[screen].output.clone();
                let until = until(seconds);
                self.asking.stand =
                    Some(Stand { output, by: 0, has_input: false, has_keys: false, seen: None, sign: None, why: None, until, sent: 0, is_answered: false, clock, dim: Id::new() });
                return Ok(());
            }
        }
        self.asking_on(Event::Goes(Why::Cannot))
    }

    /// Whether somebody sees what is on that screen now, and has the desktop there.
    fn asking_can_be_on(&self, screen: ScreenId) -> bool {
        let is_open = self.lock.stage() == Stage::Open && !self.lock.is_greeter && self.lock.is_in_front() && self.early.is_none();
        is_open && !self.unused.rests() && !self.screens[screen].is_dark && !self.is_held(screen)
    }

    /// At the end of each turn of the loop, before the program that draws it is told how things are.
    pub fn asking_turn(&mut self) {
        let (Some(stand), Some(number)) = (&self.asking.stand, self.asking.number()) else { return };
        let screen = self.screens.ids().find(|s| self.screens[*s].output == stand.output && self.asking_can_be_on(*s));
        let is_drawn = self.lock_program.question_on(&stand.output, number).is_some();
        match (screen, is_drawn, stand.has_input) {
            (None, ..) => self.asking_goes(Why::Cannot, "nobody sees that screen any more"),
            (_, false, true) => self.asking_goes(Why::Cannot, "what is drawn of it is gone"),
            (_, false, false) => {}
            (_, true, false) => self.asking_takes(),
            (Some(screen), true, true) => {
                if stand.seen.is_none() && self.lock.question_is_seen(screen) {
                    if let Some(stand) = &mut self.asking.stand {
                        stand.seen = Some(Instant::now());
                    }
                    self.asking_happens(Event::Shown);
                }
            }
        }
    }

    /// Its picture is here: the person's input is its own, as at the lock. The keys only where the app that asks
    /// is the one they are in.
    fn asking_takes(&mut self) {
        let has_keys = self.asking_is_in_front();
        // What was typed goes to its app.
        if !self.typing.is_going_on {
            self.typing_settles();
        }
        self.release_comes();
        // Before anything is taken: who has the keyboard now has it again after, or goes on with it.
        let had = self.keyboard_had();
        let Some(stand) = &mut self.asking.stand else { return };
        (stand.has_input, stand.has_keys) = (true, has_keys);
        self.lock.question_comes();
        self.take_from_all(had);
        self.typing_at_lock_forgets();
        self.schedule_redraw();
    }

    /// Whether the keys are the question's as it comes. One for an administrator has them; one whether it is them
    /// only where a window of the asking app has them: the window of a program that came through that app's sandbox.
    fn asking_is_in_front(&self) -> bool {
        let Some((ask, _)) = &self.asking.question else { return false };
        let Some(sure) = ask.sure else { return true };
        let Some(app) = ask.app.as_deref().filter(|_| sure != Sure::NotKnown) else { return false };
        // (A list or an app that the person is opening has them for something else.)
        if self.switching().is_some() || self.is_opening() {
            return false;
        }
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        let window = focus.filter(|f| f.alive()).and_then(|f| self.window_of(&f));
        let client = window.and_then(|w| w.toplevel()?.wl_surface().client());
        client.is_some_and(|c| crate::clients::app_of(&c).is_some_and(|a| a.engine.as_deref() == Some(ENGINE) && a.id.as_deref() == Some(app)))
    }

    /// The person pressed it with the pointer: the keys are its own now, where they were not.
    pub fn asking_takes_keys(&mut self) {
        let is_counted = self.asking_counts();
        if !is_counted || !self.asking.stand.as_ref().is_some_and(|s| s.has_input && !s.has_keys) {
            return;
        }
        tracing::info!("the question is pressed, and has the keys from now");
        // What was typed goes to its app.
        if !self.typing.is_going_on {
            self.typing_settles();
        }
        let had = self.keyboard_had();
        let Some(stand) = &mut self.asking.stand else { return };
        stand.has_keys = true;
        self.key_repeat_stop();
        self.keyboard_to_nobody();
        self.focus_return = had;
        self.held_keys_end();
        self.typing_at_lock_forgets();
        self.schedule_redraw();
    }

    /// Where it stands no longer it is taken down, and the apps have the person's input again.
    fn asking_settles(&mut self) {
        if matches!(self.asking.question, Some((_, At::Sent | At::Shown | At::Checked))) {
            return;
        }
        let Some(stand) = self.asking.stand.take() else { return };
        if let Some(t) = stand.clock {
            self.handle.remove(t);
        }
        // A password that waits to be sent is not sent any more.
        if !(HOLDER.line)(self).is_asked() {
            self.accounts_over(HOLDER);
        }
        self.password.wipe();
        if stand.has_input {
            self.asking.quiet = (stand.has_keys && !stand.is_answered).then(Instant::now);
            self.give_back_to_all();
            // (Where the keys stayed with a window that has gone meanwhile.)
            let focus = self.seat.get_keyboard().unwrap().current_focus();
            if !stand.has_keys && focus.is_some_and(|f| !f.alive()) {
                self.keyboard_to_top();
            }
            self.typing_at_lock_forgets();
            self.schedule_redraw();
        }
    }

    /// It goes, without a yes, if one is shown.
    pub fn asking_goes(&mut self, why: Why, by: &str) {
        if self.asking.stand.is_some() {
            tracing::info!("the question for an administrator goes: {by}");
            self.asking_happens(Event::Goes(why));
        }
    }

    /// The screen locks, or the computer goes to sleep. An answer that is still to come, also for a question that is
    /// over, ends with its connection: the next password is the lock's.
    pub fn asking_locks(&mut self, by: &str) {
        self.asking_goes(Why::Locked, by);
        if (HOLDER.line)(self).runs().is_some_and(|what| what != For::Lock) {
            self.asking_gives_up(by);
        }
    }

    /// Its connection has ended, and it with that.
    pub fn asking_ends(&mut self) {
        self.asking.question = None;
        self.asking_settles();
    }

    fn asking_gives_up(&mut self, why: &str) {
        self.accounts_over(HOLDER);
        self.check_closes(why);
    }

    /// Whether a key or a press on it counts now.
    pub fn asking_counts(&self) -> bool {
        let seen = self.asking.stand.as_ref().and_then(|s| s.seen);
        seen.is_some_and(|at| at.elapsed() >= SETTLED) && !self.lock_program.is_late()
    }

    /// And whether anything but its end can be asked for.
    pub fn asking_is_free(&self) -> bool {
        self.asking_counts() && !self.asking.is_checked()
    }

    /// A key is pressed with no question there: whether it is nobody's, as one has ended by itself, and no `PAUSE` in
    /// the keys has come since. A press of the pointer ends that too (`asking_pointed`), and a lock or the next
    /// question, which have them all.
    pub fn asking_keeps_key(&mut self) -> bool {
        let is_kept = !self.keys_are_taken() && self.asking.quiet.is_some_and(|since| since.elapsed() < PAUSE);
        self.asking.quiet = is_kept.then(Instant::now);
        is_kept
    }

    pub fn asking_pointed(&mut self) {
        self.asking.quiet = None;
    }

    /// What a key pressed while it stands is (state.rs, `key_input`; `asking_typed` follows): `syms`, as a rule one.
    /// While a password is checked, only Escape is taken.
    pub fn asking_key(&mut self, syms: &[Keysym], held: &ModifiersState) -> Did {
        let name = named(syms, held);
        self.lock_program.press_over();
        let Some(what) = self.asking.what().filter(|_| self.asking_counts()) else { return Did::Nothing };
        if name == Some(ESCAPE) && !self.lock_program.has_menu() {
            return Did::Emptied;
        }
        if self.asking.is_checked() {
            return Did::Nothing;
        }
        if matches!(name, Some(TAB | BACKTAB)) {
            self.lock_program.question_opens_bar();
        }
        if name.is_some_and(|name| self.lock_program.key(name)) {
            return Did::Nothing;
        }
        let did = self.password.key(what, syms, held);
        self.lock_program.typed(&did);
        did
    }

    /// And what follows from it, or from a press on it.
    pub fn asking_typed(&mut self, did: Did) {
        match did {
            Did::Emptied => self.asking_goes(Why::Person, "the person says no"),
            Did::Ask => self.asking_asks(),
            Did::Changed => {
                if let Some(stand) = &mut self.asking.stand {
                    (stand.sign, stand.why) = (None, None);
                }
                self.typed_clock();
            }
            Did::Nothing | Did::Chooses(_) | Did::Turns | Did::Others => {}
        }
    }

    /// Another administrator is to say yes: what was typed is not for them.
    pub fn asking_by(&mut self, by: usize) {
        let is_one = self.asking.question.as_ref().is_some_and(|(ask, _)| by < ask.by.len());
        if let Some(stand) = self.asking.stand.as_mut().filter(|s| is_one && s.by != by) {
            (stand.by, stand.sign, stand.why) = (by, None, None);
            self.password.wipe();
        }
    }

    fn asking_asks(&mut self) {
        let Some(what @ For::Question { by, .. }) = self.asking.what() else { return };
        let dots = self.password.dots(what);
        if dots == 0 {
            return;
        }
        if let Some(stand) = &mut self.asking.stand {
            (stand.sent, stand.sign, stand.why) = (dots.min(DOTS_MAX), None, None);
        }
        self.asking_happens(Event::Return { by });
    }

    fn asking_sends(&mut self, asks: String) {
        let Some(what) = self.asking.what() else { return };
        self.asking.sent_of_an_app = self.asking.question.as_ref().and_then(|(ask, _)| ask.sure.map(|_| ask.question));
        // (Also where the question is over by then: nothing else ends the wait for its answer.)
        let late = |state: &mut Comp| state.asking_gives_up("there was no answer in time");
        if !self.accounts_ask(HOLDER, what, asks, self.check.limit(LIMIT), late) {
            self.asking_gives_up("the password for a question cannot be sent");
        }
    }

    /// What the program that draws it is told: the question, and how it stands.
    pub fn asking_told(&self) -> Option<serde_json::Value> {
        let (stand, (ask, at)) = (self.asking.stand.as_ref()?, self.asking.question.as_ref()?);
        let check = match stand.sign {
            _ if *at == At::Checked => "checking",
            None => "ready",
            Some(Sign::Wrong) => "wrong",
            Some(Sign::Wait) => "wait",
            Some(Sign::Cannot) => "cannot",
        };
        let typed = if *at == At::Checked { stand.sent } else { self.password.dots(self.asking.what()?).min(DOTS_MAX) };
        // (Until it has the keys they are the apps'.)
        // An administrator's always has them. Whether one of an app's does is known once it takes input, and until
        // then nothing is said of it: the program would say to click where no click is wanted.
        let keys = if ask.sure.is_none() { Some(true) } else { stand.has_input.then_some(stand.has_keys) };
        let is_caps = stand.has_keys && self.seat.get_keyboard().unwrap().modifier_state().caps_lock;
        let (what, app) = ask.told();
        Some(json!({
            // (As text: it is more than a number there can hold.)
            "number": ask.question.to_string(), "screen": stand.output.name(), "what": what, "app": app, "keys": keys, "thing": ask.thing,
            "people": ask.people, "more": ask.more_people, "by": ask.by, "moreBy": ask.more_by, "chosen": stand.by,
            "typed": typed, "caps": is_caps, "check": check, "until": stand.until, "why": stand.why,
            "layouts": self.typing_at_lock(),
        }))
    }

    /// The control socket's, with `lock_state`.
    pub fn asking_report(&self) -> serde_json::Value {
        let stand = self.asking.stand.as_ref();
        json!({"stands": stand.is_some(), "input": self.asking.has_input(), "keys": self.asking.has_keys(), "seen": stand.is_some_and(|s| s.seen.is_some()), "counts": self.asking_counts()})
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::check::{Answered, Said};

    /// The base system's own (test/administrator-lines.jsonl), and so the same for its half.
    fn examples() -> Vec<Value> {
        include_str!("../test/administrator-lines.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// What is said, as the service has it: a line, or the connection's end.
    fn said(does: Result<Does, &'static str>) -> Option<Value> {
        match does.unwrap() {
            Does::Says(line) => Some(serde_json::from_str(&line).unwrap()),
            // (The password's length is password.rs's part.)
            Does::Sends(start) => Some(serde_json::from_str(&format!("{start},\"length\":12}}")).unwrap()),
            Does::Ends => Some("ends the connection".into()),
            Does::Nothing | Does::Shows | Does::Tells(_) => None,
        }
    }

    #[test]
    fn every_line_of_the_service_is_known() {
        let mut heard = Vec::new();
        for example in examples() {
            let Some(line) = example.get("to_compositor") else { continue };
            let name = example["name"].as_str().unwrap();
            match serde_json::from_value(line.clone()).unwrap_or_else(|e| panic!("{name}: {e}")) {
                Said::Question(Word::Ask(ask)) => {
                    assert_eq!((ask.what == What::Else, ask.is_whole()), if name == "ask-a-setting-of-the-computer" { (true, false) } else { (false, true) }, "{name}");
                    assert_eq!(ask.by.len(), line["by"].as_array().unwrap().len(), "{name}");
                    assert_eq!(ask.by.iter().any(|p| p.own), name.ends_with("an-administrator-is-in-front"), "{name}");
                    assert_eq!((ask.more_people > 0, ask.more_by > 0), (line.get("more_people").is_some(), line.get("more_by").is_some()), "{name}");
                    assert_eq!((ask.seconds, ask.thing.as_deref()), (line["seconds"].as_u64().unwrap_or(0), line["thing"].as_str()), "{name}");
                    assert_eq!(ask.people.first().map(|p| p.user.as_str()), line["people"][0]["user"].as_str(), "{name}");
                    heard.push("ask");
                }
                Said::Question(Word::Ended { question, how }) => {
                    assert!(question == 8123456789 && how != How::Else, "{name}: {how:?}");
                    heard.push("ended");
                }
                Said::Answer(Answered { question: Some(8123456789), .. }) => heard.push("answer"),
                Said::Answer(Answered { question: None, answer: Answer::Ready { people: 2, others: true } }) => {}
                other => panic!("{name}: {other:?}"),
            }
        }
        let count = |what| heard.iter().filter(|h| **h == what).count();
        assert_eq!((count("ask"), count("ended"), count("answer")), (11, 9, 13));
    }

    /// The lines of the question whether it is them, which the base system can take as they are.
    fn own_examples() -> Vec<Value> {
        include_str!("../test/reauthentication-lines.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    #[test]
    fn every_line_of_the_question_whether_it_is_them() {
        let mut heard = Vec::new();
        for example in own_examples() {
            let Some(line) = example.get("to_compositor") else { continue };
            let name = example["name"].as_str().unwrap();
            match serde_json::from_value(line.clone()).unwrap_or_else(|e| panic!("{name}: {e}")) {
                Said::Question(Word::Ask(ask)) => {
                    assert!(ask.is_whole(), "{name}");
                    assert_eq!(ask.what == What::Else, name == "ask-a-what-that-is-not-known", "{name}");
                    let (what, app) = ask.told();
                    assert_eq!(what, ask.what, "{name}");
                    let sure = match line["sure"].as_str() {
                        Some("catalogue") => "catalogue",
                        Some("app_says") => "appSays",
                        _ => "notKnown",
                    };
                    let id = if sure == "notKnown" { &Value::Null } else { &line["app"] };
                    assert_eq!(app, json!({"id": id, "sure": sure}), "{name}");
                    heard.push("ask");
                }
                Said::Question(Word::Ended { how, .. }) => {
                    assert!(how != How::Else, "{name}");
                    heard.push("ended");
                }
                Said::Answer(Answered { question: Some(_), .. }) => heard.push("answer"),
                Said::Answer(Answered { question: None, answer: Answer::Ready { people: 2, .. } }) => {}
                other => panic!("{name}: {other:?}"),
            }
        }
        let count = |what| heard.iter().filter(|h| **h == what).count();
        assert_eq!((count("ask"), count("ended"), count("answer")), (8, 9, 7));
        // A word for how one ended that is not known here ends it all the same.
        let later = serde_json::from_str(r#"{"say":"ended","question":7,"how":"asker"}"#).unwrap();
        assert!(matches!(later, Said::Question(Word::Ended { question: 7, how: How::Else })));
    }

    #[test]
    fn a_question_whether_it_is_them_that_is_not_whole() {
        let whole = json!({"say": "ask", "question": 1, "what": "unlock", "app": "a.b.C", "sure": "catalogue", "by": [{"name": "Paul", "user": "paul", "own": true}]});
        let is_whole = |change: &dyn Fn(&mut Value)| {
            let mut line = whole.clone();
            change(&mut line);
            match serde_json::from_value(line).unwrap() {
                Said::Question(Word::Ask(ask)) => ask.is_whole(),
                other => panic!("{other:?}"),
            }
        };
        assert!(is_whole(&|_| {}));
        // A sureness that is not known here is the least.
        assert!(is_whole(&|l| (l["sure"], l["app"]) = (json!("probably"), Value::Null)));
        assert!(is_whole(&|l| l["app"] = json!("a".repeat(APP_MAX))));
        for (what, change) in [
            ("no app", Box::new(|l: &mut Value| l["app"] = Value::Null) as Box<dyn Fn(&mut Value)>),
            ("an empty app", Box::new(|l| l["app"] = json!(""))),
            ("an app that is no id", Box::new(|l| l["app"] = json!("a b"))),
            ("an app of another writing", Box::new(|l| l["app"] = json!("a.b.\u{202e}C"))),
            ("an app too long", Box::new(|l| l["app"] = json!("a".repeat(APP_MAX + 1)))),
            ("somebody else", Box::new(|l| l["by"][0]["own"] = json!(false))),
            ("two", Box::new(|l| l["by"] = json!([l["by"][0].clone(), l["by"][0].clone()]))),
            ("nobody", Box::new(|l| l["by"] = json!([]))),
            ("more of them", Box::new(|l| l["more_by"] = json!(1))),
            ("others", Box::new(|l| l["people"] = l["by"].clone())),
            ("a thing", Box::new(|l| l["thing"] = json!("x"))),
            // Without `sure` it is a question for an administrator, which has none of these words.
            ("no sure", Box::new(|l| l["sure"] = Value::Null)),
        ] {
            assert!(!is_whole(&*change), "{what}");
        }
    }

    #[test]
    fn every_conversation() {
        let mut played = 0;
        for example in examples().into_iter().chain(own_examples()) {
            let Some(talk) = example["talk"].as_array() else { continue };
            let name = example["name"].as_str().unwrap();
            // In this one the person says no after `right`. Here `confirm` has been said by then.
            if name == "no-after-right" {
                continue;
            }
            // (What the program that asked says and hears is the service's part.)
            let mut steps: Vec<_> = talk.iter().filter(|s| s.get("asker").is_none() && s.get("to_asker").is_none()).collect();
            // What the service hears of a question after its `ended` was said before that was read here.
            for i in 1..steps.len() {
                if steps[i - 1]["to_compositor"]["say"] == "ended" && steps[i]["to_service"]["question"].is_u64() {
                    steps.swap(i - 1, i);
                }
            }
            let (mut asking, mut owed) = (Asking::default(), None);
            for step in steps {
                if let Some(line) = step.get("to_compositor") {
                    // (In the one it is said too late, for the service.)
                    assert!(owed.is_none() || name == "right-and-no-confirm-within-2-seconds", "{name}: {owed:?} is not in it");
                    owed = match serde_json::from_value(line.clone()).unwrap() {
                        Said::Question(word) => said(asking.on(Event::Said(word))),
                        Said::Answer(Answered { question: Some(n), answer }) => said(asking.on(Event::Answered(n, answer))),
                        // The next connection, and a change between two people.
                        _ => {
                            assert!(asking.question.is_none(), "{name}");
                            None
                        }
                    };
                    continue;
                }
                let line = &step["to_service"];
                let event = match (line["op"].as_str(), line["why"].as_str()) {
                    (Some("people" | "locked"), _) => continue,
                    (Some("asked"), _) => Some(Event::Shown),
                    (Some("approve"), _) => Some(Event::Return { by: line["by"].as_u64().unwrap() as usize }),
                    (Some("decline"), Some("person")) | (None, _) => Some(Event::Goes(Why::Person)),
                    (Some("decline"), Some("locked")) => Some(Event::Goes(Why::Locked)),
                    (Some("decline"), Some("cannot")) => Some(Event::Goes(Why::Cannot)),
                    // Nobody has to do anything for it.
                    (Some("confirm"), _) => None,
                    other => panic!("{name}: {other:?}"),
                };
                let ours = match event {
                    Some(event) => said(asking.on(event)),
                    None => owed.take(),
                };
                assert_eq!(ours.as_ref(), Some(line), "{name}");
            }
            assert_eq!(asking.question.is_some(), name == "a-second-question", "{name}");
            played += 1;
        }
        assert_eq!(played, 21);
    }

    #[test]
    fn every_cell_of_the_table() {
        let word = |line: String| Event::Said(serde_json::from_str(&line).unwrap());
        let ask = |n: u64| word(format!(r#"{{"say":"ask","question":{n},"what":"app_data"}}"#));
        let ended = |n: u64| word(format!(r#"{{"say":"ended","question":{n},"how":"time"}}"#));
        let wrong = || Event::Answered(7, Answer::Wrong { seconds: 60, password_set: None });
        let over = || Event::Answered(7, Answer::Unavailable { reason: "over".into() });
        // Each of these happens to question 7 where it stands, or where there is none.
        let begin = |at: &str| match at {
            "none" => vec![],
            "sent" => vec![ask(7)],
            "shown" => vec![ask(7), Event::Shown],
            "checked" => vec![ask(7), Event::Shown, Event::Return { by: 1 }],
            _ => vec![ask(7), Event::Goes(Why::Cannot)],
        };
        let events: [(&str, &dyn Fn() -> Event); 10] = [
            ("another ask", &|| ask(8)),
            ("ended", &|| ended(7)),
            ("ended, of another", &|| ended(8)),
            ("right", &|| Event::Answered(7, Answer::Right)),
            ("wrong", &wrong),
            ("over", &over),
            ("right, of another", &|| Event::Answered(6, Answer::Right)),
            ("it is shown", &|| Event::Shown),
            ("return", &|| Event::Return { by: 2 }),
            ("it goes", &|| Event::Goes(Why::Locked)),
        ];
        // What is done, and where it is then; "-" for nothing, and "fault" where the connection ends for it.
        for (at, wants) in [
            ("none", ["shows sent", "fault none", "fault none", "- none", "- none", "- none", "- none", "- none", "- none", "- none"]),
            ("sent", ["fault sent", "- none", "fault sent", "fault sent", "fault sent", "fault sent", "- sent", "asked shown", "- sent", "decline over"]),
            ("shown", ["fault shown", "- none", "fault shown", "fault shown", "fault shown", "fault shown", "- shown", "- shown", "approve checked", "decline over"]),
            ("checked", ["fault checked", "- none", "fault checked", "confirm over", "tells shown", "- over", "- checked", "- checked", "- checked", "ends none"]),
            ("over", ["fault over", "- none", "fault over", "fault over", "fault over", "fault over", "- over", "- over", "- over", "- over"]),
        ] {
            for ((what, event), want) in events.iter().zip(wants) {
                let mut asking = Asking::default();
                for event in begin(at) {
                    asking.on(event).unwrap();
                }
                let op = |line: &str| line.split('"').nth(3).unwrap().to_owned();
                let does = match asking.on(event()) {
                    Ok(Does::Nothing) => "-".into(),
                    Ok(Does::Shows) => "shows".into(),
                    Ok(Does::Says(line) | Does::Sends(line)) => op(&line),
                    Ok(Does::Tells(_)) => "tells".into(),
                    Ok(Does::Ends) => "ends".into(),
                    Err(_) => "fault".into(),
                };
                let is = asking.question.map_or("none".into(), |(_, at)| format!("{at:?}").to_lowercase());
                assert_eq!(format!("{does} {is}"), want, "{at}: {what}");
            }
        }
    }

    #[test]
    fn a_line_has_room() {
        // What the service reads at once, and what password.rs has room for before a password.
        for op in ["asked", "confirm"] {
            assert!(line(op, u64::MAX).len() <= 256);
        }
        let ask = serde_json::from_value(json!({"question": u64::MAX, "what": "restart"})).unwrap();
        let mut asking = Asking { question: Some((ask, At::Shown)), ..Default::default() };
        let Ok(Does::Sends(start)) = asking.on(Event::Return { by: 9 }) else { panic!("it is not sent") };
        assert!(format!("{start},\"length\":1024}}\n").len() <= crate::password::LINE);
    }
}
