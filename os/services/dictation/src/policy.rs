// SPDX-License-Identifier: GPL-3.0-only
//! Caller authorization policy for `rouge-dictation`.
//!
//! Only root and direct unsandboxed user-session processes are permitted.
//! Flatpak sandboxes and non-root system units are unconditionally refused
//! (D183: a sandbox only restricts).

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

impl VerifiedCaller {
    pub fn is_allowed(&self) -> bool {
        matches!(self.kind, CallerKind::Root | CallerKind::UserUnsandboxed)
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
