//! Accents and Compose sequences made here, for the fields that the keys are written in as text
//! (typing.rs; docs/proposals/input-methods.md, section 5). An app makes its own from keys, and there
//! the letter after a dead key does not reach it as one; GTK 4 makes none once it is offered text input.
//!
//! The sequences are the system's, for the session's language, as at the lock (password.rs). A file of
//! the person's own does not count.

use smithay::input::keyboard::{Keysym, xkb::compose};

/// What a key is in a sequence.
#[derive(Debug, PartialEq)]
pub enum Made {
    /// Nothing: it is a key like any other. It may have broken one, which goes then.
    Nothing,
    /// Its beginning, or more of it; or Backspace, which takes back all of it.
    Part,
    /// Its end, and this is what it makes.
    Text(String),
}

#[derive(Default)]
pub struct Accents(Option<compose::State>);

impl Accents {
    pub fn new(sequences: &compose::Table) -> Accents {
        Accents(Some(compose::State::new(sequences, compose::STATE_NO_FLAGS)))
    }

    /// Whether this system has sequences.
    pub fn is_there(&self) -> bool {
        self.0.is_some()
    }

    pub fn hears(&mut self, sym: Keysym) -> Made {
        let Some(state) = &mut self.0 else { return Made::Nothing };
        if sym == Keysym::BackSpace && state.status() == compose::Status::Composing {
            state.reset();
            return Made::Part;
        }
        state.feed(sym);
        match state.status() {
            compose::Status::Nothing => Made::Nothing,
            compose::Status::Composing => Made::Part,
            compose::Status::Cancelled => {
                state.reset();
                Made::Nothing
            }
            compose::Status::Composed => {
                let text = state.utf8().unwrap_or_default();
                state.reset();
                Made::Text(text)
            }
        }
    }

    pub fn forgets(&mut self) {
        if let Some(state) = &mut self.0 {
            state.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::input::keyboard::{
        keysyms::*,
        xkb::{self, compose::Table},
    };

    #[test]
    fn a_sequence_is_made_broken_and_forgotten() {
        let context = xkb::Context::new(xkb::CONTEXT_NO_DEFAULT_INCLUDES);
        let table = Table::new_from_buffer(&context, "<dead_acute> <e> : \"é\" eacute\n<Multi_key> <o> <o> : \"two\"\n", "C", compose::FORMAT_TEXT_V1, compose::COMPILE_NO_FLAGS).unwrap();
        let mut accents = Accents::new(&table);
        let mut press = |syms: &[u32]| syms.iter().fold(Made::Nothing, |_, s| accents.hears(Keysym::new(*s)));
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_dead_acute]), Made::Part);
        assert_eq!(press(&[KEY_e]), Made::Text("é".into()));
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_Multi_key, KEY_o]), Made::Part);
        assert_eq!(press(&[KEY_o]), Made::Text("two".into()));
        assert_eq!(press(&[KEY_dead_acute, KEY_x]), Made::Nothing);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        assert_eq!(press(&[KEY_dead_acute, KEY_BackSpace]), Made::Part);
        assert_eq!(press(&[KEY_BackSpace]), Made::Nothing);
        assert_eq!(press(&[KEY_e]), Made::Nothing);
        accents.hears(Keysym::new(KEY_dead_acute));
        accents.forgets();
        assert_eq!(accents.hears(Keysym::new(KEY_e)), Made::Nothing);
        assert!(accents.is_there() && !Accents::default().is_there());
        assert_eq!(Accents::default().hears(Keysym::new(KEY_dead_acute)), Made::Nothing);
    }
}
