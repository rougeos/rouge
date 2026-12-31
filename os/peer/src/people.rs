//! People's accounts, and the rule for what is meant for the person at the
//! screen (the network and Bluetooth services). Who is at the screen is the
//! service's to ask; only the rule is here.

use crate::{Caller, Kind};

/// People's user IDs.
pub const PEOPLE: std::ops::RangeInclusive<u32> = 1000..=60000;

/// The user of the setup's screens of a new computer (os/files/services/users).
pub const SETUP: u32 = 855;

/// Where a call comes from, as far as it matters for the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Root,
    /// A program outside any sandbox, of this account; the setup's too.
    Program(u32),
    /// A sandboxed app, or a system service.
    Another,
}

impl Who {
    pub fn of(caller: &Caller) -> Who {
        match caller.kind() {
            Kind::Root => Who::Root,
            _ if caller.is_user_unsandboxed() => Who::Program(caller.uid()),
            Kind::System { .. } if caller.uid() == SETUP => Who::Program(SETUP),
            _ => Who::Another,
        }
    }

    /// The person whose program it is; None: root, the setup, or a service.
    pub fn person(self) -> Option<u32> {
        if let Who::Program(uid) = self { Some(uid).filter(|uid| PEOPLE.contains(uid)) } else { None }
    }
}

/// The person whose session this is, by its user ID and the login service's
/// word for its class; None for the sign-in screen and the setup.
pub fn person_at(uid: u32, class: &str) -> Option<u32> {
    (class.starts_with("user") && PEOPLE.contains(&uid)).then_some(uid)
}

/// Who may call: root, and the person at the screen or the setup of a new
/// computer that is on it, outside a sandbox. `screen` is the active session
/// there, its user ID and class; None where it is not known, which is a no.
/// The sign-in screen (a `greeter` too) may not.
pub fn may_call(who: Who, screen: Option<(u32, &str)>) -> bool {
    match (who, screen) {
        (Who::Root, _) => true,
        (Who::Program(uid), Some((front, class))) if front == uid => person_at(uid, class).is_some() || (class == "greeter" && uid == SETUP),
        _ => false,
    }
}
