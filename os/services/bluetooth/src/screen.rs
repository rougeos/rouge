// SPDX-License-Identifier: GPL-3.0-only
//! What the one at the screen may do here (who may call: rouge_peer::may_call).
//! Whatever is not known is a no.

use rouge_peer::SETUP;
pub use rouge_peer::Who;

use crate::bus::Screen;
use crate::messages::{Fault, PairedBy, Refused, Watched};
use crate::model::For;

/// What this service makes of who calls.
pub trait Sees {
    fn sees(self) -> For;
}

impl Sees for Who {
    fn sees(self) -> For {
        if self == Who::Program(SETUP) { For::Setup } else { For::Person }
    }
}

/// Whether this one may read the list ([`rouge_peer::may_call`]).
pub fn may(who: Who, screen: Option<&Screen>) -> bool {
    rouge_peer::may_call(who, screen.map(|s| (s.uid, s.class.as_str())))
}

/// The list as this caller has it. It is made for the person at the screen:
/// root is nobody's "me". An administrator may forget each device.
pub fn for_caller(mut list: Watched, who: Who, is_administrator: bool) -> Watched {
    for device in &mut list.devices {
        if who == Who::Root && device.paired_by == PairedBy::Me {
            device.paired_by = PairedBy::Another;
        }
        // The setup of a new computer may do nothing with a device.
        if is_administrator && !device.may.is_empty() && !device.may.iter().any(|m| m == "forget") {
            device.may.push("forget".into());
        }
    }
    list
}

/// And whether this one may change something now.
pub fn may_change(who: Who, screen: Option<&Screen>) -> Result<(), Fault> {
    if !may(who, screen) {
        Err(Fault::Refused(Refused::NotAllowed))
    } else if who != Who::Root && screen.is_some_and(|s| s.is_locked) {
        Err(Fault::Refused(Refused::Locked))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(uid: u32, class: &str, is_locked: bool) -> Screen {
        Screen { uid, class: class.into(), is_locked }
    }

    #[test]
    fn who_may() {
        let no = Err(Fault::Refused(Refused::NotAllowed));
        let person = at(1000, "user", false);
        assert_eq!(may_change(Who::Program(1000), Some(&person)), Ok(()));
        assert_eq!(may_change(Who::Program(1001), Some(&person)), no, "somebody behind");
        assert_eq!(may_change(Who::Another, Some(&person)), no, "a sandbox");
        assert_eq!(may_change(Who::Program(1000), None), no, "not known");
        assert_eq!(may_change(Who::Root, None), Ok(()));
        let locked = at(1000, "user", true);
        assert_eq!(may_change(Who::Program(1000), Some(&locked)), Err(Fault::Refused(Refused::Locked)));
        assert!(may(Who::Program(1000), Some(&locked)), "Watch goes on");
        assert_eq!(may_change(Who::Program(SETUP), Some(&at(SETUP, "greeter", false))), Ok(()));
        assert_eq!(may_change(Who::Program(1000), Some(&at(1000, "greeter", false))), no, "a sign-in screen");
        assert!(Who::Program(SETUP).sees() == For::Setup);
    }
}
