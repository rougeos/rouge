//! rouge-answers: keeps what each person said an app may do
//! (os/services/answers/README.md). Socket-activated, as its own user, with no
//! capability. Varlink on /run/rouge-answers/answers, one call a connection.
//!
//! The accept path is rouge_peer::serve: the caller is checked and takes a
//! slot before anything of it is read. Only the person's own programs outside
//! a sandbox get further than that.

mod changed;
mod folder;
mod links;
mod messages;
mod store;
mod words;

use messages::{Call, Error};
use rouge_peer::{has_left, read_message, state, write_message, Caller, Slots};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use store::Store;

const READ_TIME: Duration = Duration::from_secs(10);
const WRITE_TIME: Duration = Duration::from_secs(5);
/// Per user ID and in all: PER_UID + TOTAL threads serve callers, made at the
/// start; with the accepting one, 37, which is TasksMax= in the unit.
const PER_UID: usize = 4;
const TOTAL: usize = 32;

/// `is_there`: whether the caller still waits. A change is not made for one
/// that has gone: it was told nothing, and may have asked for another since.
fn answer(store: &Store, uid: u32, message: &[u8], is_there: &dyn Fn() -> bool) -> Result<String, Error> {
    match messages::parse(message)? {
        Call::Read { app } => store.read(uid, app.as_deref()).map(|(apps, revision)| messages::read_reply(apps, revision)),
        Call::Save { app, origin, answers, revision, asked } => {
            store.save(uid, &app, origin, &answers, revision, asked, is_there).map(|(app, revision)| messages::save_reply(app, revision))
        }
        Call::Forget { app } => store.forget(uid, &app, is_there).map(|()| messages::forget_reply()),
        Call::ReadLink { scheme } => store.read_link(uid, &scheme).map(messages::link_reply),
        Call::SaveLink { scheme, chosen } => store.save_link(uid, scheme, chosen, is_there).map(|link| messages::link_reply(Some(link))),
        Call::ForgetLink { scheme } => store.forget_link(uid, &scheme, is_there).map(|()| messages::forget_reply()),
        Call::ListLinks => store.list_links(uid).map(messages::links_reply),
    }
}

/// One checked caller holding a slot, on its own thread.
fn handle(store: &Store, mut s: UnixStream, c: Caller) {
    let reply = if c.is_user_unsandboxed() {
        match read_message(&mut s, messages::CALL_MAX, READ_TIME) {
            Ok(b) => answer(store, c.uid(), &b, &|| !has_left(&s)).unwrap_or_else(Error::reply),
            Err(rouge_peer::ReadError::TooLong) => Error::BadRequest.reply(),
            Err(_) => return,
        }
    } else {
        // It costs a caller nothing: logged sparingly, so that nobody can fill
        // the journal.
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        if n % 1000 == 0 {
            rouge_peer::log!("rouge-answers: uid {} ({}): not allowed ({} so far)", c.uid(), c.class(), n + 1);
        }
        Error::NotAllowed.reply()
    };
    // A caller that has gone, or reads too slowly, has no answer. Read says
    // what became of a Save.
    let _ = write_message(&mut s, reply.as_bytes(), WRITE_TIME);
}

fn start() -> std::io::Result<std::io::Error> {
    let listener = rouge_peer::listen_activated()?;
    let changed = changed::Files::new(changed::DIR.into(), changed::open_to);
    let store = Store::new(state::state_dir()?, words::of_the_image(), folder::Folders::default(), changed);
    store.clean()?;
    let slots = Slots::new(PER_UID, TOTAL);
    Ok(rouge_peer::serve(&listener, &slots, Error::NotAllowed.reply().into_bytes(), move |s, c| handle(&store, s, c)))
}

fn main() {
    let e = start().unwrap_or_else(|e| e);
    rouge_peer::log!("rouge-answers: {e}");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Shutdown;

    #[test]
    fn one_that_sends_no_more_is_still_there() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        assert!(!has_left(&ours));
        theirs.shutdown(Shutdown::Write).unwrap();
        assert!(!has_left(&ours));
        drop(theirs);
        assert!(has_left(&ours));
    }
}
