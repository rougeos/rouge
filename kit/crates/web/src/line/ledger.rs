//! What the framework's side asked of its engine and what is still open, so that nothing is taken
//! from the engine that nobody asked for. It touches no file and no thread: each message goes
//! through [`Ledger::take`] before anything is done with it.
//!
//! A page's life here: `Open` when the framework asked for it, or `Offered` when a page opened it
//! and nobody has taken it yet, then `Open`. After the framework's `close` it is `Closing`: what the
//! engine had already sent still arrives and is left alone. `closed` is its last word; from then on
//! its number is no page's, and a message with it ends the line.

use std::collections::HashMap;

use kit_core::surface::Layer;

use super::message::ToApp;
use super::{End, NUMBER};

/// The most pages at once that either side opens. As both may be opening some, twice as many end the line.
pub const PAGES: usize = 512;
/// The most profiles that the app has pages of at once. Twice as many end the line.
pub const PROFILES: usize = 32;
/// The most offers of one page at once that nobody has answered.
pub const OFFERS: usize = 16;
/// The most questions of one page at once that nobody has answered.
pub const QUESTIONS: usize = 16;
/// The most pictures of one page's layer that are ours at once: the one shown, the one that will be
/// shown next, and one that the graphics card is still reading.
pub const LENT: usize = 3;

/// What to do with a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Take,
    /// Nobody wants it any more, and the engine could not know: a page that is closing.
    Leave,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// By the page with this number.
    Offered(u32),
    Open,
    Closing,
}

struct Page {
    stage: Stage,
    /// The number of its newest picture.
    newest: u64,
    lent: Vec<(Layer, u64)>,
    /// Whether it has shown a document.
    has_address: bool,
}

impl Page {
    fn new(stage: Stage) -> Page {
        Page { stage, newest: 0, lent: Vec::new(), has_address: false }
    }
}

#[derive(Default)]
pub struct Ledger {
    greeted: bool,
    pages: HashMap<u32, Page>,
    /// Open questions, and the page that asks.
    questions: HashMap<u64, u32>,
    /// The mark of the question "are you still there" that is open.
    mark: Option<u64>,
    marks: u64,
    /// The highest number given so far, for each kind: a number is never used twice.
    asked: u32,
    offered: u32,
    question: u64,
    download: u64,
}

impl Ledger {
    /// Judges one message from the engine.
    pub fn take(&mut self, message: &ToApp) -> Result<Verdict, End> {
        if let ToApp::Hello { number, .. } = message {
            if std::mem::replace(&mut self.greeted, true) {
                return Err(End::Broken("a second hello"));
            }
            return if *number == NUMBER { Ok(Verdict::Take) } else { Err(End::OtherNumber(*number)) };
        }
        if !self.greeted {
            return Err(End::Broken("a message before the hello"));
        }
        if let ToApp::Here { mark } = message {
            return if self.mark.take() == Some(*mark) { Ok(Verdict::Take) } else { Err(End::Broken("an answer to no question")) };
        }
        // A download outlives its page. The run matches this against its outstanding saves.
        if matches!(message, ToApp::Downloaded { .. }) {
            return Ok(Verdict::Take);
        }
        let Some(page) = message.page() else { return Ok(Verdict::Leave) };
        let Some(known) = self.pages.get_mut(&page) else { return Err(End::Broken("a page that is not open")) };
        if matches!(known.stage, Stage::Offered(_)) && !matches!(message, ToApp::State { .. } | ToApp::Closed { .. } | ToApp::Download { .. } | ToApp::Offered { .. }) {
            return Err(End::Broken("an event of a page that nobody has taken"));
        }
        let leaving = known.stage == Stage::Closing;
        match message {
            ToApp::Closed { .. } => {
                self.pages.remove(&page);
                self.questions.retain(|_, p| *p != page);
                // Also one that was closing: whoever closed it hears of its end the same way.
                return Ok(Verdict::Take);
            }
            // An offer stands when its opener is already closing, as on the web, and a download goes on.
            ToApp::Offered { page: new, .. } => {
                if new % 2 != 0 || *new <= self.offered {
                    return Err(End::Broken("an offer under a number that is not its own"));
                }
                if self.pages.len() >= 2 * PAGES || self.pages.values().filter(|p| p.stage == Stage::Offered(page)).count() >= OFFERS {
                    return Err(End::Broken("too many offers"));
                }
                self.offered = *new;
                self.pages.insert(*new, Page::new(Stage::Offered(page)));
                return Ok(Verdict::Take);
            }
            ToApp::Download { download, .. } => {
                rising(&mut self.download, *download)?;
                return Ok(Verdict::Take);
            }
            ToApp::Visit { .. } => return Ok(Verdict::Take),
            ToApp::Question { question, .. } => {
                rising(&mut self.question, *question)?;
                if self.questions.values().filter(|p| **p == page).count() >= QUESTIONS {
                    return Err(End::Broken("too many questions"));
                }
                if !leaving {
                    self.questions.insert(*question, page);
                }
            }
            ToApp::Picture(p) => {
                rising(&mut known.newest, p.picture)?;
                if known.lent.iter().filter(|(l, _)| *l == p.layer).count() >= LENT {
                    return Err(End::Broken("more pictures than there is room for"));
                }
                if !leaving {
                    known.lent.push((p.layer, p.picture));
                }
            }
            // The app would go on with the address of a page that is not shown any more.
            ToApp::State { address: None, .. } if known.has_address => return Err(End::Broken("a page without its address")),
            ToApp::State { address, .. } => known.has_address = address.is_some(),
            _ => {}
        }
        Ok(if leaving { Verdict::Leave } else { Verdict::Take })
    }

    /// The number for a page that the framework is about to ask for; `None` when there are too many.
    pub fn open(&mut self) -> Option<u32> {
        if self.pages.len() >= PAGES {
            return None;
        }
        let page = if self.asked == 0 { 1 } else { self.asked.checked_add(2)? };
        self.asked = page;
        self.pages.insert(page, Page::new(Stage::Open));
        Some(page)
    }

    /// Takes an offered page. False when it is not on offer (any more): an offer is answered once.
    pub fn adopt(&mut self, page: u32) -> bool {
        match self.pages.get_mut(&page) {
            Some(p) if matches!(p.stage, Stage::Offered(_)) => {
                p.stage = Stage::Open;
                true
            }
            _ => false,
        }
    }

    /// Whether the engine is to be told `close`: once for each page, whoever asks how often.
    pub fn close(&mut self, page: u32) -> bool {
        match self.pages.get_mut(&page) {
            Some(p) if p.stage != Stage::Closing => {
                p.stage = Stage::Closing;
                p.lent.clear();
                self.questions.retain(|_, q| *q != page);
                true
            }
            _ => false,
        }
    }

    /// Whether the engine is to be told `picture-done`: once for each picture, and not for a page
    /// that is closing or gone, whose pictures the engine has back with it.
    pub fn done(&mut self, page: u32, picture: u64) -> bool {
        let Some(p) = self.pages.get_mut(&page) else { return false };
        let before = p.lent.len();
        p.lent.retain(|(_, n)| *n != picture);
        p.lent.len() < before
    }

    /// Whether the engine is to be told the answer: once for each question, while its page is there.
    pub fn answer(&mut self, question: u64) -> bool {
        self.questions.remove(&question).is_some()
    }

    /// The mark for a new "are you still there"; `None` while one is open.
    pub fn ask(&mut self) -> Option<u64> {
        if self.mark.is_some() {
            return None;
        }
        self.marks += 1;
        self.mark = Some(self.marks);
        self.mark
    }

    /// The pages that are open or on offer: with none, the engine may end.
    pub fn pages(&self) -> usize {
        self.pages.values().filter(|p| p.stage != Stage::Closing).count()
    }
}

/// Numbers of one kind rise, so one that was used is known without keeping them all.
fn rising(newest: &mut u64, number: u64) -> Result<(), End> {
    if number <= *newest {
        return Err(End::Broken("a number that was used before"));
    }
    *newest = number;
    Ok(())
}

#[cfg(test)]
#[path = "ledger_tests.rs"]
mod tests;
