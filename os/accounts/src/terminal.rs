//! Which terminal a sign-in's session gets (task T1980; spec 34). Each
//! session has one of its own, so that several people can be signed in at
//! once, and the account service alone chooses it: the first from 8 on that no
//! session and no text login holds. A number is taken only while something
//! holds it, so there is nothing to give back.
//!
//! The choice is written to `SESSION_RUN/USER.tty` as `XDG_VTNR=N`, which
//! `rouge-session@USER.service` reads as its environment.

use crate::own::SESSION_RUN;
use crate::util;
use std::collections::BTreeSet;
use std::time::Duration;

/// 1 is the sign-in screen's, 2 to 7 are the text logins that logind starts on
/// their first use, 63 is the last there is.
const FIRST: u32 = 8;
const LAST: u32 = 62;

/// Every state in which a unit still holds its terminal. "activating" is also
/// a session's wait for its own restart after a crash.
const LIVE: &str = "--state=active,activating,reloading,refreshing,deactivating,maintenance";

/// The terminals held by the live units of `list-units` (sessions, by their
/// note, and text logins) and by login sessions.
fn taken(units: &str, note: impl Fn(&str) -> Option<String>, logins: &[u32]) -> BTreeSet<u32> {
    let mut taken: BTreeSet<u32> = logins.iter().copied().collect();
    for unit in units.lines().filter_map(|l| l.split_whitespace().next()) {
        let Some((kind, of)) = unit.strip_suffix(".service").and_then(|u| u.split_once('@')) else { continue };
        let vt = match kind {
            // A session started by hand has no note: the unit's own 8.
            "rouge-session" => Some(note(of).and_then(|n| n.trim().strip_prefix("XDG_VTNR=")?.parse().ok()).unwrap_or(FIRST)),
            "getty" | "autovt" => of.strip_prefix("tty").and_then(|n| n.parse().ok()),
            _ => None,
        };
        taken.extend(vt);
    }
    taken
}

fn free(taken: &BTreeSet<u32>) -> Option<u32> {
    (FIRST..=LAST).find(|n| !taken.contains(n))
}

fn answer(prog: &'static str, args: &[&str]) -> Option<String> {
    match util::run(prog, args, &[], Duration::from_secs(5)) {
        Ok(o) if o.code == 0 => Some(o.stdout),
        Ok(o) => {
            eprintln!("greet: {prog} {args:?}: {}", o.text());
            None
        }
        Err(e) => {
            eprintln!("greet: {prog} {args:?}: {e}");
            None
        }
    }
}

/// Choose `user`'s session its terminal and write it down. False, with a line
/// in the journal, where none is free or that cannot be known.
pub(crate) fn give(user: &str) -> bool {
    let kinds = ["rouge-session@*.service", "getty@*.service", "autovt@*.service"];
    let Some(units) = answer("systemctl", &[&["list-units", LIVE, "--no-legend", "--plain"][..], &kinds].concat()) else { return false };
    let Some(sessions) = answer("loginctl", &["list-sessions", "--no-legend"]) else { return false };
    // One that has ended since the list holds nothing.
    let logins: Vec<u32> = sessions
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter_map(|id| answer("loginctl", &["show-session", id, "-p", "VTNr", "--value"])?.trim().parse().ok())
        .collect();
    let note = |of: &str| std::fs::read_to_string(format!("{SESSION_RUN}/{of}.tty")).ok();
    let Some(vt) = free(&taken(&units, note, &logins)) else {
        eprintln!("greet: no terminal from {FIRST} to {LAST} is free for {user}");
        return false;
    };
    let (new, path) = (format!("{SESSION_RUN}/{user}.tty.new"), format!("{SESSION_RUN}/{user}.tty"));
    std::fs::create_dir_all(SESSION_RUN)
        .and_then(|()| std::fs::write(&new, format!("XDG_VTNR={vt}\n")))
        .and_then(|()| std::fs::rename(&new, &path))
        .map_err(|e| eprintln!("greet: {path}: {e}"))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(of: &str) -> Option<String> {
        match of {
            "ana" => Some("XDG_VTNR=8\n".into()),
            "ben" => Some("XDG_VTNR=10\n".into()),
            _ => None,
        }
    }

    #[test]
    fn the_first_terminal_nothing_holds_is_chosen() {
        assert_eq!(free(&taken("", note, &[1])), Some(8));
        // A session by its note, a text login by its unit, a login by logind.
        let units = "rouge-session@ana.service loaded active running\ngetty@tty9.service loaded active running\n\
                     rouge-session@ben.service loaded activating auto-restart\ngetty@tty1.service loaded active running\n";
        assert_eq!(free(&taken(units, note, &[11])), Some(12));
        // One started by hand has no note.
        assert_eq!(free(&taken("rouge-session@cara.service loaded active running\n", note, &[])), Some(9));
    }

    #[test]
    fn there_may_be_none() {
        let all: Vec<u32> = (FIRST..=LAST).collect();
        assert_eq!(free(&taken("", note, &all)), None);
    }
}
