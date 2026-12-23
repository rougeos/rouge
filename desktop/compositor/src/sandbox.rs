//! Apps in a sandbox: `wp_security_context_v1`
//! (docs/proposals/security-context.md).
//!
//! Before a sandbox starts an app, it hands us a listening socket with its
//! own name, the app's id and the instance's. Whoever connects there is that
//! app, for as long as the connection lasts; no request changes it. The
//! sandbox ends it by closing its end of the second descriptor: no new
//! connection is taken then, and those there are go on.
//!
//! What a sandbox says is taken as said: a program that can make a context
//! is not in a sandbox, and so could connect as itself. A context therefore
//! only ever takes from what a client may do, and never gives.
//!
//! The protocol's code is ours and not Smithay's: that one hands on a source
//! that takes the connections itself, and all of ours are taken in one way
//! (clients.rs).

use std::{
    collections::HashMap,
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::net::UnixListener,
    },
    sync::{Arc, Mutex},
};

use smithay::{
    reexports::{
        calloop::{Interest, Mode, PostAction, generic::Generic},
        wayland_protocols::wp::security_context::v1::server::{
            wp_security_context_manager_v1::{self as mgr, WpSecurityContextManagerV1},
            wp_security_context_v1::{self as ctx, WpSecurityContextV1},
        },
        wayland_server::{Client, DataInit, DisplayHandle, New, Resource},
    },
    wayland::{Dispatch2, GlobalDispatch2},
};

use crate::{
    clients::{self, Key},
    state::Comp,
};

/// Contexts listened to at once: one for each app that runs, or a few. Each
/// is two descriptors of ours.
const MAX_CONTEXTS: usize = 1024;
/// Of one app: some have a sandbox of their own for each of their parts.
const MAX_PER_APP: usize = 256;
/// The longest name or id that is one.
const MAX_ID: usize = 255;

/// An app, as its sandbox named it. What the sandbox did not say, or said
/// in a form that is none, is None: it is an app all the same.
#[derive(Debug, Default, PartialEq)]
pub struct App {
    /// The sandbox's own name ("org.flatpak").
    pub engine: Option<String>,
    pub id: Option<String>,
    pub instance: Option<String>,
    /// Its context's number, never given again.
    pub context: u64,
}

/// The global, and how many contexts are listened to for each app.
pub struct Contexts {
    listening: HashMap<Key, usize>,
    /// The last one's number.
    last: u64,
}

impl Contexts {
    pub fn new(dh: &DisplayHandle) -> Self {
        dh.create_global::<Comp, WpSecurityContextManagerV1, _>(1, ManagerGlobal);
        Contexts { listening: HashMap::new(), last: 0 }
    }

    fn may_add(&self, app: &Key) -> bool {
        self.listening.values().sum::<usize>() < MAX_CONTEXTS && self.listening.get(app).is_none_or(|n| *n < MAX_PER_APP)
    }

    fn gone(&mut self, app: &Key) {
        if let Some(n) = self.listening.get_mut(app) {
            *n -= 1;
            if *n == 0 {
                self.listening.remove(app);
            }
        }
    }
}

pub struct ManagerGlobal;
pub struct ManagerData;

/// A context until it is committed; None after.
pub struct ContextData(Mutex<Option<Draft>>);

struct Draft {
    listen: OwnedFd,
    close: OwnedFd,
    said: App,
}

impl GlobalDispatch2<WpSecurityContextManagerV1, Comp> for ManagerGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<WpSecurityContextManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, ManagerData);
    }
}

impl Dispatch2<WpSecurityContextManagerV1, Comp> for ManagerData {
    fn request(
        &self, _: &mut Comp, _: &Client, res: &WpSecurityContextManagerV1, req: mgr::Request, _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        if let mgr::Request::CreateListener { id, listen_fd, close_fd } = req {
            let listens = is_listening(&listen_fd);
            let draft = listens.then(|| Draft { listen: listen_fd, close: close_fd, said: App::default() });
            init.init(id, ContextData(Mutex::new(draft)));
            if !listens {
                res.post_error(mgr::Error::InvalidListenFd, "listen_fd is not a listening Unix socket");
            }
        }
    }
}

impl Dispatch2<WpSecurityContextV1, Comp> for ContextData {
    fn request(
        &self, state: &mut Comp, _: &Client, res: &WpSecurityContextV1, req: ctx::Request, _: &DisplayHandle,
        _: &mut DataInit<'_, Comp>,
    ) {
        if matches!(req, ctx::Request::Destroy) {
            return;
        }
        let mut data = self.0.lock().unwrap();
        let Some(draft) = data.as_mut() else {
            res.post_error(ctx::Error::AlreadyUsed, "the context was committed");
            return;
        };
        let (field, said) = match req {
            ctx::Request::SetSandboxEngine { name } => (&mut draft.said.engine, name),
            ctx::Request::SetAppId { app_id } => (&mut draft.said.id, app_id),
            ctx::Request::SetInstanceId { instance_id } => (&mut draft.said.instance, instance_id),
            ctx::Request::Commit => {
                let draft = data.take().unwrap();
                state.listen_for(draft);
                return;
            }
            _ => return,
        };
        if field.is_some() {
            res.post_error(ctx::Error::AlreadySet, "it was set before");
            return;
        }
        *field = Some(said);
    }
}

impl App {
    /// As it is kept: what is no name or id is dropped.
    fn checked(self) -> Self {
        let id = |s: Option<String>| s.filter(|s| !s.is_empty() && s.len() <= MAX_ID && !s.chars().any(char::is_control));
        App { engine: id(self.engine), id: id(self.id), instance: id(self.instance), ..self }
    }
}

impl Comp {
    fn listen_for(&mut self, draft: Draft) {
        self.contexts.last += 1;
        let app = Arc::new(App { context: self.contexts.last, ..draft.said.checked() });
        let key = Key::of_app(&app);
        if !self.contexts.may_add(&key) {
            tracing::warn!("not listened to for {app:?}: it has {MAX_PER_APP} sandboxes, or there are {MAX_CONTEXTS} in all");
            return;
        }
        let socket = UnixListener::from(draft.listen);
        let listener = match socket.set_nonblocking(true).and_then(|()| clients::listen(&self.handle, socket, Some(app.clone()))) {
            Ok(t) => t,
            Err(e) => {
                tracing::warn!("not listened to for {app:?}: {e}");
                return;
            }
        };
        // Nothing is read from it: only its hanging up is waited for, which
        // is told whatever is asked for.
        let counted = key.clone();
        let closed = self.handle.insert_source(Generic::new(draft.close, Interest::EMPTY, Mode::Level), move |_, _, state| {
            state.handle.remove(listener);
            state.contexts.gone(&counted);
            Ok(PostAction::Remove)
        });
        match closed {
            Ok(_) => {
                *self.contexts.listening.entry(key).or_default() += 1;
                tracing::info!("a sandbox's socket is listened to: {app:?}");
            }
            Err(e) => {
                self.handle.remove(listener);
                tracing::warn!("not listened to for {app:?}: its end cannot be watched: {e}");
            }
        }
    }
}

/// Whether it is a Unix socket that listens.
fn is_listening(fd: &OwnedFd) -> bool {
    let ask = |option| {
        let mut value: libc::c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        // SAFETY: reads one int into a value of its size.
        let r = unsafe { libc::getsockopt(fd.as_raw_fd(), libc::SOL_SOCKET, option, (&raw mut value).cast(), &mut len) };
        (r == 0).then_some(value)
    };
    ask(libc::SO_ACCEPTCONN) == Some(1) && ask(libc::SO_DOMAIN) == Some(libc::AF_UNIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_id_is_none() {
        let app = |id: &str| App { id: Some(id.into()), ..App::default() }.checked().id;
        assert_eq!(app("org.example.App").as_deref(), Some("org.example.App"));
        assert_eq!(app(&"a".repeat(255)).map(|s| s.len()), Some(255));
        for none in ["", "a\nb", "a\u{1b}[0m", &"a".repeat(256)] {
            assert_eq!(app(none), None, "{none:?}");
        }
    }

    #[test]
    fn only_a_listening_unix_socket_listens() {
        let (a, _b) = std::os::unix::net::UnixStream::pair().unwrap();
        assert!(!is_listening(&a.into()));
        assert!(!is_listening(&std::net::TcpListener::bind("127.0.0.1:0").unwrap().into()));
        assert!(!is_listening(&std::fs::File::open("/dev/null").unwrap().into()));
    }
}
