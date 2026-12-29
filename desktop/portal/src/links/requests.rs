//! The requests that have no answer yet. Each has an identity of its own beside its path, a number:
//! an answer, the request's task and the gate's entry belong to that one request, also when its path
//! comes again. A `Close` is for the request that is open at its path as it is read, in the bus's order.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::task::AbortHandle;
use zbus::Message;
use zbus::message::{Builder, Type};
use zbus::zvariant::ObjectPath;

use super::{CHOOSER, Event};
use crate::dialogs::REQUEST;

/// A `ChooseApplication` that the gate has let through: its number and the request's path.
#[derive(Debug, Clone)]
pub struct Asked {
    pub serial: u64,
    pub path: String,
}

#[derive(Debug, Default)]
struct Paths {
    /// By path: the number of the last request that was read for it.
    open: HashMap<String, u64>,
    /// The last number given. It only rises.
    last: u64,
}

/// What decides, where a message is read, whether it comes here: the front end's calls of the chooser,
/// and its `Close` of a request that is open here. It knows the open ones as of the message before.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<Mutex<Paths>>);

impl Gate {
    /// `front_end`: who that is, as of the message before.
    pub fn admit(&self, message: &Message, front_end: Option<&str>) -> Option<Event> {
        let header = message.header();
        // (With no front end there is nobody to answer, also not a message that names no sender.)
        let front_end = front_end?;
        if message.message_type() != Type::MethodCall || header.sender().is_none_or(|sender| sender.as_str() != front_end) {
            return None;
        }
        let interface = header.interface()?.as_str();
        let path = header.path()?.as_str();
        match interface {
            CHOOSER => {
                let mut asked = None;
                if header.member()? == "ChooseApplication" && let Ok(handle) = message.body().deserialize_unchecked::<ObjectPath<'_>>() {
                    let mut paths = self.lock();
                    paths.last = paths.last.saturating_add(1);
                    let serial = paths.last;
                    paths.open.insert(handle.to_string(), serial);
                    asked = Some(Asked { serial, path: handle.to_string() });
                }
                Some(Event::Called(message.clone(), asked))
            }
            REQUEST if header.member()? == "Close" && self.lock().open.contains_key(path) => Some(Event::Called(message.clone(), None)),
            _ => None,
        }
    }

    /// The front end has changed: what was open is none of the next one's. To be called where that
    /// is read, before any message of the new one is.
    pub fn clear(&self) {
        self.lock().open.clear();
    }

    fn lock(&self) -> MutexGuard<'_, Paths> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A request's task, which ends with the request: whatever drops this stops it.
pub struct Task(pub AbortHandle);

impl Drop for Task {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// A request that has no answer yet.
pub struct Open {
    pub serial: u64,
    pub app: String,
    /// The link is of an app's own kind.
    pub is_own_kind: bool,
    /// The reply to the call that is still to be answered. The call itself, with the link, is not kept.
    pub reply: Builder<'static>,
    /// Held for its end.
    pub _task: Task,
}

/// The open requests, by path, and what the gate is told of them.
pub struct Requests {
    gate: Gate,
    open: HashMap<String, Open>,
    /// The number of the last `ChooseApplication` that has been dealt with: a higher one in the gate
    /// is still on its way here.
    seen: u64,
}

impl Requests {
    pub fn new(gate: Gate) -> Self {
        Self { gate, open: HashMap::new(), seen: 0 }
    }

    /// The open requests for web links, or those for apps' own.
    pub fn count(&self, is_own_kind: bool) -> usize {
        self.open.values().filter(|open| open.is_own_kind == is_own_kind).count()
    }

    pub fn contains(&self, path: &str) -> bool {
        self.open.contains_key(path)
    }

    pub fn apps(&self) -> HashSet<&str> {
        self.open.values().map(|open| open.app.as_str()).collect()
    }

    /// Only for a path that has no open request.
    pub fn insert(&mut self, path: String, open: Open) {
        self.open.insert(path, open);
    }

    /// The front end closes what is open at `path`.
    pub fn close(&mut self, path: &str) -> Option<Open> {
        let open = self.open.remove(path);
        self.settle(path);
        open
    }

    /// The answer of the request `serial` is there: the request, if it is still open.
    pub fn done(&mut self, path: &str, serial: u64) -> Option<Open> {
        if self.open.get(path).is_none_or(|open| open.serial != serial) {
            return None;
        }
        self.close(path)
    }

    /// The call that `asked` stands for has been dealt with, taken or refused.
    pub fn dealt_with(&mut self, asked: &Asked) {
        self.seen = asked.serial;
        self.settle(&asked.path);
    }

    /// The front end has gone, or another one is there. (The gate was cleared where that was read.)
    pub fn drain(&mut self) {
        self.open.clear();
    }

    /// The gate's entry for `path` names the request that is open there, or none; one for a call that
    /// has not come here yet stays as it is.
    fn settle(&mut self, path: &str) {
        let mut paths = self.gate.lock();
        if paths.open.get(path).is_some_and(|serial| *serial <= self.seen) {
            match self.open.get(path) {
                Some(open) => paths.open.insert(path.to_owned(), open.serial),
                None => paths.open.remove(path),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: &str = ":1.1";
    const PATH: &str = "/request/one";

    fn call(interface: &str, member: &str, path: &str) -> Message {
        let call = Message::method_call(path, member).expect("a call").interface(interface).expect("an interface").sender(FRONT).expect("a sender");
        call.build(&(ObjectPath::try_from(PATH).expect("a path"),)).expect("built")
    }

    fn choose(gate: &Gate) -> Asked {
        match gate.admit(&call(CHOOSER, "ChooseApplication", "/desktop"), Some(FRONT)) {
            Some(Event::Called(_, Some(asked))) => asked,
            other => panic!("{other:?}"),
        }
    }

    fn close_passes(gate: &Gate) -> bool {
        gate.admit(&call(REQUEST, "Close", PATH), Some(FRONT)).is_some()
    }

    /// Takes the request as `links.rs` does, and says how its task is.
    fn open(requests: &mut Requests, asked: &Asked) -> AbortHandle {
        let task = tokio::spawn(std::future::pending::<()>()).abort_handle();
        let reply = Message::method_return(&call(CHOOSER, "ChooseApplication", "/desktop").header()).expect("a reply");
        let open = Open { serial: asked.serial, app: "a.b".into(), is_own_kind: false, reply, _task: Task(task.clone()) };
        requests.insert(asked.path.clone(), open);
        requests.dealt_with(asked);
        task
    }

    async fn has_ended(task: &AbortHandle) -> bool {
        tokio::task::yield_now().await;
        task.is_finished()
    }

    fn run(check: impl Future<Output = ()>) {
        tokio::runtime::Builder::new_current_thread().build().expect("a runtime").block_on(check);
    }

    #[test]
    fn an_answer_belongs_to_the_request_it_was_asked_for() {
        run(async {
            let gate = Gate::default();
            let mut requests = Requests::new(gate.clone());
            let first = choose(&gate);
            let first_task = open(&mut requests, &first);
            // Closed, and the path comes again before the `Close` is dealt with here.
            assert!(close_passes(&gate));
            let second = choose(&gate);
            assert!(requests.close(PATH).is_some());
            assert!(has_ended(&first_task).await, "a closed request's task goes on");
            assert!(close_passes(&gate), "the gate keeps the entry of the request that is on its way");
            assert!(requests.done(PATH, first.serial).is_none(), "before the second is taken");
            let second_task = open(&mut requests, &second);
            assert!(requests.done(PATH, first.serial).is_none(), "the first one's answer is not the second's");
            assert!(!has_ended(&second_task).await && close_passes(&gate));
            assert!(requests.done(PATH, second.serial).is_some());
            assert!(has_ended(&second_task).await);
            assert!(!close_passes(&gate), "nothing is open");
        });
    }

    #[test]
    fn another_front_end_starts_with_requests_of_its_own() {
        run(async {
            let gate = Gate::default();
            let mut requests = Requests::new(gate.clone());
            let first = choose(&gate);
            let first_task = open(&mut requests, &first);
            gate.clear();
            let second = choose(&gate);
            requests.drain();
            assert!(has_ended(&first_task).await);
            let _second_task = open(&mut requests, &second);
            assert!(requests.done(PATH, first.serial).is_none());
            assert!(requests.done(PATH, second.serial).is_some());
        });
    }

    #[test]
    fn a_call_that_is_refused_leaves_nothing_in_the_gate() {
        run(async {
            let gate = Gate::default();
            let mut requests = Requests::new(gate.clone());
            let refused = choose(&gate);
            requests.dealt_with(&refused);
            assert!(!close_passes(&gate));
            // Beside an open one, the open one's entry stays, and goes with it.
            let first = choose(&gate);
            let _task = open(&mut requests, &first);
            let again = choose(&gate);
            requests.dealt_with(&again);
            assert!(close_passes(&gate));
            assert!(requests.done(PATH, first.serial).is_some());
            assert!(!close_passes(&gate));
        });
    }
}
