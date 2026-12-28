//! Accents and Compose sequences made here, for the fields that the keys are written in as text
//! (typing.rs; docs/proposals/input-methods.md, section 5). An app makes its own from keys, and there
//! the letter after a dead key does not reach it as one; GTK 4 makes none once it is offered text input.
//!
//! The sequences are the system's, for the session's language, as at the lock (password.rs). A file of
//! the person's own does not count.
//!
//! What the system has no sequence for is what GTK 4 makes by itself: a letter keeps the accents of the
//! dead keys before it, as characters of their own.

use smithay::input::keyboard::{Keysym, keysyms::*, xkb::compose};

/// So many dead keys stay before the one that a sequence is at. The oldest goes first.
const BEFORE: usize = 3;

/// What a key is in a sequence.
#[derive(Debug, PartialEq)]
pub enum Made {
    /// Nothing: it is a key like any other. It may have broken one, which goes then.
    Nothing,
    /// Its beginning, or more of it; or Backspace or Escape, which take back all of it.
    Part,
    /// Its end, and this is what it makes.
    Text(String),
}

#[derive(Default)]
pub struct Accents {
    state: Option<compose::State>,
    /// The keys of the sequence that is open.
    keys: Vec<Keysym>,
    /// The dead keys before it that the system has no sequence for.
    before: Vec<Keysym>,
}

impl Accents {
    pub fn new(sequences: &compose::Table) -> Accents {
        Accents { state: Some(compose::State::new(sequences, compose::STATE_NO_FLAGS)), ..Accents::default() }
    }

    /// Whether this system has sequences.
    pub fn is_there(&self) -> bool {
        self.state.is_some()
    }

    pub fn hears(&mut self, sym: Keysym) -> Made {
        let Some(state) = &mut self.state else { return Made::Nothing };
        let is_open = !(self.keys.is_empty() && self.before.is_empty());
        if is_open && matches!(sym, Keysym::BackSpace | Keysym::Escape) {
            self.forgets();
            return Made::Part;
        }
        state.feed(sym);
        match state.status() {
            compose::Status::Composing => {
                self.keys.push(sym);
                Made::Part
            }
            compose::Status::Composed => {
                let mut text = state.utf8().unwrap_or_default();
                if text.starts_with(char::is_alphabetic) {
                    text.extend(marks(&self.before));
                }
                self.forgets();
                Made::Text(text)
            }
            compose::Status::Nothing | compose::Status::Cancelled => self.has_none(sym),
        }
    }

    /// The system has no sequence that goes on with this key.
    fn has_none(&mut self, sym: Keysym) -> Made {
        let mut dead = std::mem::take(&mut self.before);
        dead.append(&mut self.keys);
        let is_open = !dead.is_empty();
        if !dead.iter().all(|k| is_dead(*k)) {
            dead.clear();
        }
        self.forgets();
        let Some(state) = &mut self.state else { return Made::Nothing };
        // It begins one. An app that got it as a key would begin its own, and show that in the word's place.
        if is_dead(sym) || (is_open && sym == Keysym::Multi_key) {
            if !is_dead(sym) {
                dead.clear();
            }
            state.feed(sym);
            if state.status() == compose::Status::Composing {
                self.keys.push(sym);
            } else {
                dead.push(sym);
            }
            dead.drain(..dead.len().saturating_sub(BEFORE));
            self.before = dead;
            return Made::Part;
        }
        let Some(letter) = sym.key_char().filter(|c| c.is_alphabetic()) else { return Made::Nothing };
        // With the last of them it may be one character.
        let mut text = letter.to_string();
        if let Some(last) = dead.last() {
            state.feed(*last);
            state.feed(sym);
            if let Some(one) = state.utf8().filter(|_| state.status() == compose::Status::Composed) {
                text = one;
                dead.pop();
            }
            state.reset();
        }
        text.extend(marks(&dead));
        if text.chars().eq([letter]) { Made::Nothing } else { Made::Text(text) }
    }

    pub fn forgets(&mut self) {
        if let Some(state) = &mut self.state {
            state.reset();
        }
        self.keys.clear();
        self.before.clear();
    }
}

/// (Between the two rows are keys that turn sticky and slow keys on and off.)
fn is_dead(key: Keysym) -> bool {
    matches!(key.raw(), KEY_dead_grave..=KEY_dead_currency | KEY_dead_a..=KEY_dead_longsolidusoverlay)
}

/// The accents of dead keys as characters that go on the letter before them, the last pressed first.
fn marks(dead: &[Keysym]) -> impl Iterator<Item = char> {
    dead.iter().rev().filter_map(|key| {
        Some(match key.raw() {
            KEY_dead_grave => '\u{300}',
            KEY_dead_acute => '\u{301}',
            KEY_dead_circumflex => '\u{302}',
            KEY_dead_tilde => '\u{303}',
            KEY_dead_macron => '\u{304}',
            KEY_dead_breve => '\u{306}',
            KEY_dead_abovedot => '\u{307}',
            KEY_dead_diaeresis => '\u{308}',
            KEY_dead_hook => '\u{309}',
            KEY_dead_abovering => '\u{30a}',
            KEY_dead_doubleacute => '\u{30b}',
            KEY_dead_caron => '\u{30c}',
            KEY_dead_aboveverticalline => '\u{30d}',
            KEY_dead_doublegrave => '\u{30f}',
            KEY_dead_invertedbreve => '\u{311}',
            KEY_dead_abovecomma => '\u{313}',
            KEY_dead_abovereversedcomma => '\u{314}',
            KEY_dead_horn => '\u{31b}',
            KEY_dead_belowdot => '\u{323}',
            KEY_dead_belowdiaeresis => '\u{324}',
            KEY_dead_belowring => '\u{325}',
            KEY_dead_belowcomma => '\u{326}',
            KEY_dead_cedilla => '\u{327}',
            KEY_dead_ogonek => '\u{328}',
            KEY_dead_belowverticalline => '\u{329}',
            KEY_dead_belowcircumflex => '\u{32d}',
            KEY_dead_belowbreve => '\u{32e}',
            KEY_dead_belowtilde => '\u{330}',
            KEY_dead_belowmacron => '\u{331}',
            KEY_dead_lowline => '\u{332}',
            KEY_dead_stroke => '\u{335}',
            KEY_dead_longsolidusoverlay => '\u{338}',
            KEY_dead_iota => '\u{345}',
            KEY_dead_voiced_sound => '\u{3099}',
            KEY_dead_semivoiced_sound => '\u{309a}',
            _ => return None,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::input::keyboard::xkb::{self, compose::Table};

    fn accents(sequences: &str) -> Accents {
        let context = xkb::Context::new(xkb::CONTEXT_NO_DEFAULT_INCLUDES);
        Accents::new(&Table::new_from_buffer(&context, sequences, "C", compose::FORMAT_TEXT_V1, compose::COMPILE_NO_FLAGS).unwrap())
    }

    /// What the last of these keys is.
    fn press(accents: &mut Accents, syms: &[u32]) -> Made {
        syms.iter().fold(Made::Nothing, |_, s| accents.hears(Keysym::new(*s)))
    }

    #[test]
    fn a_sequence_is_made_broken_and_forgotten() {
        let mut accents = accents("<dead_acute> <e> : \"é\" eacute\n<Multi_key> <o> <o> : \"two\"\n");
        let mut press = |syms: &[u32]| press(&mut accents, syms);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_dead_acute]), Made::Part);
        assert_eq!(press(&[KEY_e]), Made::Text("é".into()));
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_Multi_key, KEY_o]), Made::Part);
        assert_eq!(press(&[KEY_o]), Made::Text("two".into()));
        assert_eq!(press(&[KEY_dead_acute, KEY_1]), Made::Nothing);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_Multi_key, KEY_o, KEY_x]), Made::Nothing);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_dead_acute, KEY_Return]), Made::Nothing);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_dead_acute, KEY_BackSpace]), Made::Part);
        assert_eq!(press(&[KEY_BackSpace]), Made::Nothing);
        assert_eq!(press(&[KEY_dead_acute, KEY_Escape]), Made::Part);
        assert_eq!(press(&[KEY_Escape]), Made::Nothing);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        accents.hears(Keysym::new(KEY_dead_acute));
        accents.forgets();
        assert_eq!(accents.hears(Keysym::new(KEY_e)), Made::Nothing);
        assert!(accents.is_there() && !Accents::default().is_there());
        assert_eq!(Accents::default().hears(Keysym::new(KEY_dead_acute)), Made::Nothing);
    }

    #[test]
    fn a_letter_keeps_the_accents_that_the_system_has_no_sequence_for() {
        let mut accents = accents("<dead_acute> <e> : \"é\"\n<dead_acute> <space> : \"'\"\n<dead_grave> <e> : \"è\"\n<dead_diaeresis> <dead_acute> <i> : \"ΐ\"\n<Multi_key> <o> <o> : \"two\"\n");
        let mut made = |syms: &[u32]| match press(&mut accents, syms) {
            Made::Text(text) => text,
            other => format!("{other:?}"),
        };
        const ACUTE: u32 = KEY_dead_acute;
        const GRAVE: u32 = KEY_dead_grave;
        assert_eq!(made(&[ACUTE, KEY_t]), "t\u{301}");
        assert_eq!(made(&[KEY_t]), "Nothing");
        assert_eq!(made(&[ACUTE, GRAVE]), "Part");
        assert_eq!(made(&[KEY_e]), "è\u{301}");
        assert_eq!(made(&[ACUTE, GRAVE, ACUTE, KEY_e]), "é\u{300}\u{301}");
        assert_eq!(made(&[ACUTE, GRAVE, KEY_t]), "t\u{300}\u{301}");
        assert_eq!(made(&[KEY_dead_diaeresis, ACUTE, KEY_e]), "é\u{308}");
        assert_eq!(made(&[ACUTE, GRAVE, KEY_1]), "Nothing");
        assert_eq!(made(&[GRAVE, ACUTE, KEY_space]), "'");
        // Of six the oldest two go.
        assert_eq!(made(&[KEY_dead_tilde, KEY_dead_caron, KEY_dead_breve, KEY_dead_macron, GRAVE, ACUTE, KEY_t]), "t\u{301}\u{300}\u{304}\u{306}");
        // Compose begins anew, and so does a dead key after it. One that the system does not know is one too.
        assert_eq!(made(&[ACUTE, KEY_Multi_key, KEY_o]), "Part");
        assert_eq!(made(&[KEY_o]), "two");
        assert_eq!(made(&[KEY_Multi_key, KEY_o, ACUTE]), "Part");
        assert_eq!(made(&[KEY_t]), "t\u{301}");
        assert_eq!(made(&[KEY_dead_caron]), "Part");
        assert_eq!(made(&[KEY_t]), "t\u{30c}");
        assert_eq!(made(&[KEY_dead_caron, ACUTE, KEY_e]), "é\u{30c}");
        assert_eq!(made(&[KEY_dead_greek, KEY_t]), "Nothing");
        // Both are over when it is told to forget.
        assert_eq!(made(&[ACUTE, GRAVE]), "Part");
        accents.forgets();
        assert_eq!(press(&mut accents, &[KEY_e]), Made::Nothing);
        assert_eq!(press(&mut accents, &[ACUTE, KEY_e]), Made::Text("é".into()));
    }
}
