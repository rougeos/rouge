// SPDX-License-Identifier: GPL-3.0-only
//! Caller authorization policy for `rouge-dictation`.
//!
//! Only `root` and an unsandboxed user-session process belonging to the person
//! currently active on `seat0` (`rouge_peer::person_at(uid, class).is_some()`
//! and `front_uid == uid`) are permitted. Flatpak sandboxes, non-root system
//! units, background second signed-in persons, greeters, and any user caller
//! when no active `seat0` session can be determined are unconditionally refused
//! (fail closed; D183: a sandbox only restricts).

use crate::screen::AtScreen;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallerKind {
    Root,
    UserUnsandboxed,
    Flatpak { app_id: String },
    SystemUnit { unit: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedCaller {
    pub uid: u32,
    pub kind: CallerKind,
}

#[cfg(target_os = "linux")]
fn is_person_session(uid: u32, class: &str) -> bool {
    rouge_peer::person_at(uid, class).is_some()
}

#[cfg(not(target_os = "linux"))]
fn is_person_session(uid: u32, class: &str) -> bool {
    class.starts_with("user") && (1000..=60000).contains(&uid)
}

impl VerifiedCaller {
    /// Fail-closed authorization check against the active session on `seat0`.
    pub fn is_authorized(&self, screen: Option<&AtScreen>) -> bool {
        match self.kind {
            CallerKind::Root => true,
            CallerKind::UserUnsandboxed => match screen {
                Some(AtScreen { uid, class }) if *uid == self.uid => {
                    is_person_session(*uid, class)
                }
                _ => false,
            },
            CallerKind::Flatpak { .. } | CallerKind::SystemUnit { .. } => false,
        }
    }

    pub fn class(&self) -> &'static str {
        match self.kind {
            CallerKind::Root => "root",
            CallerKind::UserUnsandboxed => "user",
            CallerKind::Flatpak { .. } => "sandbox",
            CallerKind::SystemUnit { .. } => "system",
        }
    }
}

#[cfg(target_os = "linux")]
impl From<&rouge_peer::Caller> for VerifiedCaller {
    fn from(c: &rouge_peer::Caller) -> Self {
        let kind = match c.kind() {
            rouge_peer::Kind::Root => CallerKind::Root,
            rouge_peer::Kind::User {
                sandbox: rouge_peer::Sandbox::None,
            } => CallerKind::UserUnsandboxed,
            rouge_peer::Kind::User {
                sandbox: rouge_peer::Sandbox::Flatpak { app_id },
            } => CallerKind::Flatpak {
                app_id: app_id.clone(),
            },
            rouge_peer::Kind::System { unit } => CallerKind::SystemUnit { unit: unit.clone() },
        };
        Self { uid: c.uid(), kind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active(uid: u32, class: &str) -> AtScreen {
        AtScreen {
            uid,
            class: class.to_string(),
        }
    }

    #[test]
    fn authorization_matrix_matches_active_seat_policy() {
        let root = VerifiedCaller {
            uid: 0,
            kind: CallerKind::Root,
        };
        let ann = VerifiedCaller {
            uid: 1000,
            kind: CallerKind::UserUnsandboxed,
        };
        let bob = VerifiedCaller {
            uid: 1001,
            kind: CallerKind::UserUnsandboxed,
        };
        let flatpak_ann = VerifiedCaller {
            uid: 1000,
            kind: CallerKind::Flatpak {
                app_id: "org.example.App".into(),
            },
        };
        let sys_unit = VerifiedCaller {
            uid: 65534,
            kind: CallerKind::SystemUnit {
                unit: "other.service".into(),
            },
        };
        let setup_unit = VerifiedCaller {
            uid: 855,
            kind: CallerKind::UserUnsandboxed,
        };

        let ann_seat = active(1000, "user");
        let greeter_seat = active(1000, "greeter");
        let setup_seat = active(855, "user");

        // Root is allowed regardless of seat0 state.
        assert!(root.is_authorized(None));
        assert!(root.is_authorized(Some(&ann_seat)));

        // Active person on seat0 is allowed.
        assert!(ann.is_authorized(Some(&ann_seat)));
        // user-early / user-incomplete classes starting with "user" follow person_at().
        assert!(ann.is_authorized(Some(&active(1000, "user-early"))));

        // Background second signed-in person is refused.
        assert!(!bob.is_authorized(Some(&ann_seat)));

        // No active seat0 session fails closed for user callers.
        assert!(!ann.is_authorized(None));

        // Greeter session or non-person UID (outside 1000..=60000) is refused.
        assert!(!ann.is_authorized(Some(&greeter_seat)));
        assert!(!setup_unit.is_authorized(Some(&setup_seat)));

        // Flatpak sandbox and system unit are always refused even for active UID.
        assert!(!flatpak_ann.is_authorized(Some(&ann_seat)));
        assert!(!sys_unit.is_authorized(Some(&ann_seat)));
        assert!(!sys_unit.is_authorized(None));
    }
}
