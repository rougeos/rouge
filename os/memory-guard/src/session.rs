//! Who is answered: the leader of a session that our sign-in opened, which
//! hands the connection to the compositor; and the account service, which
//! says that a person is signing out. Nobody else, root's other programs
//! included. The leader's check is os/peer's, the one the account service
//! uses for a password.

pub use rouge_peer::session::{load, Peer, Real, Session};

/// The PAM service whose sessions are answered (os/accounts/own/rouge-signin).
const PAM_SERVICE: &str = "rouge-signin";
/// The account service's control group.
const ACCOUNTS: &str = "0::/system.slice/rouge-accounts.service";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// May only say that a person is signing out.
    Accounts,
    /// A person's session, by its leader.
    Person { uid: u32, session: String },
}

/// `group`: `/proc/PID/cgroup` of a process.
pub fn caller(peer: &dyn Peer, group: &dyn Fn(i32) -> Option<String>) -> Option<Who> {
    let uid = peer.uid()?;
    if uid == 0 {
        let pid = peer.pid()?;
        let is_accounts = group(pid)?.trim_end() == ACCOUNTS;
        return (is_accounts && peer.pid() == Some(pid)).then_some(Who::Accounts);
    }
    if !(1000..=60000).contains(&uid) {
        return None;
    }
    let s = rouge_peer::session::leads(peer, PAM_SERVICE)?;
    Some(Who::Person { uid, session: s.id })
}

pub fn control_group(pid: i32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn answered(peer: &Fake) -> Option<Who> {
        super::caller(peer, &|_| Some("0::/x\n".into()))
    }

    struct Fake {
        uid: u32,
        pids: Cell<u32>,
        session: Session,
    }

    impl Peer for Fake {
        fn uid(&self) -> Option<u32> {
            Some(self.uid)
        }
        fn pid(&self) -> Option<i32> {
            let n = self.pids.get();
            self.pids.set(n.saturating_sub(1));
            (n > 0).then_some(42)
        }
        fn session(&self) -> Option<Session> {
            Some(self.session.clone())
        }
    }

    fn leader() -> Fake {
        Fake { uid: 1000, pids: Cell::new(2), session: Session { id: "3".into(), service: "rouge-signin".into(), uid: 1000, leader: 42, state: "active".into() } }
    }

    #[test]
    fn only_the_leader_of_our_sign_in_and_the_account_service() {
        assert_eq!(answered(&leader()), Some(Who::Person { uid: 1000, session: "3".into() }));
        let mut other = leader();
        other.session.leader = 41;
        assert_eq!(answered(&other), None, "another process of the session");
        let mut other = leader();
        other.session.service = "sshd".into();
        assert_eq!(answered(&other), None);
        let mut other = leader();
        other.session.uid = 1001;
        assert_eq!(answered(&other), None);
        let ended = leader();
        ended.pids.set(1);
        assert_eq!(answered(&ended), None, "ended while it was checked");
        let mut system = leader();
        system.uid = 990;
        system.session.uid = 990;
        assert_eq!(answered(&system), None);
        let mut root = leader();
        root.uid = 0;
        assert_eq!(answered(&root), None, "another program of root's");
        root.pids.set(2);
        let group = |_| Some("0::/system.slice/rouge-accounts.service\n".into());
        assert_eq!(super::caller(&root, &group), Some(Who::Accounts));
    }
}
