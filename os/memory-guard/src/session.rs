//! Who is answered: on the socket for the desktop, the leader of a session
//! that our sign-in opened, which hands the connection to the compositor; on
//! root's own socket, the account service, which says that a person is
//! signing out. Nobody else on either, root's other programs included. The
//! leader's check is os/peer's, the one the account service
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

/// On the account service's socket. `group`: `/proc/PID/cgroup` of a
/// process.
pub fn accounts(peer: &dyn Peer, group: &dyn Fn(i32) -> Option<String>) -> Option<Who> {
    if peer.uid()? != 0 {
        return None;
    }
    let pid = peer.pid()?;
    let is_accounts = group(pid)?.trim_end() == ACCOUNTS;
    (is_accounts && peer.pid() == Some(pid)).then_some(Who::Accounts)
}

/// On the desktop's socket.
pub fn leader(peer: &dyn Peer) -> Option<Who> {
    let uid = peer.uid()?;
    if !rouge_peer::PEOPLE.contains(&uid) {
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

    fn fake() -> Fake {
        Fake { uid: 1000, pids: Cell::new(2), session: Session { id: "3".into(), service: "rouge-signin".into(), uid: 1000, leader: 42, state: "active".into() } }
    }

    #[test]
    fn each_socket_answers_its_own_caller_only() {
        assert_eq!(leader(&fake()), Some(Who::Person { uid: 1000, session: "3".into() }));
        let mut other = fake();
        other.session.leader = 41;
        assert_eq!(leader(&other), None, "another process of the session");
        let mut other = fake();
        other.session.service = "sshd".into();
        assert_eq!(leader(&other), None);
        let mut other = fake();
        other.session.uid = 1001;
        assert_eq!(leader(&other), None);
        let ended = fake();
        ended.pids.set(1);
        assert_eq!(leader(&ended), None, "ended while it was checked");
        let mut system = fake();
        system.uid = 990;
        system.session.uid = 990;
        assert_eq!(leader(&system), None);
        let mut root = fake();
        root.uid = 0;
        assert_eq!(leader(&root), None, "root leads nobody's session for us");
        let other = |_| Some("0::/system.slice/other.service\n".into());
        root.pids.set(2);
        assert_eq!(accounts(&root, &other), None, "another program of root's");
        root.pids.set(2);
        let group = |_| Some("0::/system.slice/rouge-accounts.service\n".into());
        assert_eq!(accounts(&root, &group), Some(Who::Accounts));
        let person = fake();
        assert_eq!(accounts(&person, &group), None, "nobody but root on that socket");
    }
}
