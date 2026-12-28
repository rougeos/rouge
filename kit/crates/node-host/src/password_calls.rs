//! A call that takes passwords, for JavaScript (`@rouge-kit/react/password-call`) over
//! `kit_core::password_calls`: JavaScript names the call and the fields, and has the connection to read the
//! answer from. An answer with a recovery key is read here (`kit_core::recovery_keys`), on a thread of its
//! own, and JavaScript gets it with the key's number in the key's place.

use std::collections::HashMap;
use std::net::Shutdown;
use std::os::fd::{IntoRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use kit_core::backend::Backend;
use kit_core::password_calls::{Field, PasswordCall, Unsent};
use kit_core::recovery_keys;
use napi::Env;
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// A password field: its node, and the key of the password that it was given.
#[napi(object)]
pub struct PasswordFieldName {
    pub id: f64,
    pub key: f64,
}

/// What came of the sending: a connection, or why there is none.
#[napi(object)]
#[derive(Default)]
pub struct PasswordCallAnswer {
    /// The caller's from here on, to close. Of a call that makes a recovery key, only with a key.
    pub connection: Option<i32>,
    pub reason: Option<String>,
    /// The system's own number, of `noConnection`.
    pub errno: Option<i32>,
    /// Of a call that makes a recovery key: its one answer, which was read here. Empty: it is not known
    /// what was done.
    pub answer: Option<String>,
}

/// JavaScript thread: a number for the call that is about to be made with `call_with_passwords`.
#[napi]
pub fn password_call_wait() -> u32 {
    recovery_keys::new_wait()
}

/// JavaScript thread: nobody waits for call `wait` any more. Its connection is ended, so that the service
/// offers no key to nobody.
#[napi]
pub fn cancel_password_call(wait: u32) {
    recovery_keys::cancel(wait);
}

/// JavaScript thread: whether a frame has been drawn with recovery key `key`.
#[napi]
pub fn recovery_key_drawn(key: u32) -> bool {
    recovery_keys::is_drawn(key)
}

/// JavaScript thread: wipes recovery key `key`, or with none all of them, as before the app's code is
/// loaded anew.
#[napi]
pub fn forget_recovery_key(key: Option<u32>) {
    match key {
        Some(key) => recovery_keys::forget(key),
        None => recovery_keys::forget_all(),
    }
}

/// JavaScript thread: sends the call `method` (its interface's name first) with `others`, a JSON object,
/// and with what `fields` hold, by the parameter that each is: a password's field, and after it all those that
/// have to hold the same. `wait` is this call's number from `password_call_wait`. Rejected by a call that
/// is not on the list, or that is not given its passwords so.
#[napi(ts_return_type = "Promise<PasswordCallAnswer>")]
pub fn call_with_passwords(env: &Env, method: String, others: String, fields: HashMap<String, Vec<PasswordFieldName>>, wait: u32) -> Result<Object<'_>> {
    let (deferred, promise) = env.create_deferred::<PasswordCallAnswer, _>()?;
    let fields = fields.into_iter().map(|(name, alike)| (name, alike.iter().map(|field| Field::new(field.id, field.key)).collect())).collect();
    match PasswordCall::new(&method, &others, &fields) {
        Err(wrong) => {
            recovery_keys::end(wait);
            deferred.reject(Error::from_reason(wrong))
        }
        // The connection is JavaScript's only once it is told of it: until then it closes by itself.
        Ok(call) => {
            let makes_key = call.makes_key();
            let tell = move |result: std::result::Result<(Option<OwnedFd>, Option<String>), Unsent>| {
                deferred.resolve(move |_env| {
                    recovery_keys::end(wait);
                    let why = |reason: &str| PasswordCallAnswer { reason: Some(reason.into()), ..Default::default() };
                    Ok(match result {
                        Ok((connection, answer)) => PasswordCallAnswer { connection: connection.map(IntoRawFd::into_raw_fd), answer, ..Default::default() },
                        Err(Unsent::NoPassword) => why("noPassword"),
                        Err(Unsent::NotSame) => why("notSame"),
                        Err(Unsent::TooLong) => why("tooLong"),
                        Err(Unsent::NoConnection(errno)) => PasswordCallAnswer { errno: Some(errno), ..why("noConnection") },
                    })
                })
            };
            crate::backend().call_with_passwords(
                call,
                Box::new(move |result| match result {
                    // Not on the thread that draws, which has sent it: the service takes its time.
                    Ok(connection) if makes_key => {
                        let asked = Arc::new(Mutex::new(Some((connection, tell))));
                        let theirs = asked.clone();
                        let take = |asked: Arc<Mutex<Option<_>>>| asked.lock().unwrap_or_else(|e| e.into_inner()).take();
                        let started = std::thread::Builder::new().name("kit-recovery-key".into()).spawn(move || {
                            if let Some((connection, tell)) = take(theirs) {
                                let (answer, connection) = recovery_keys::read_answer(UnixStream::from(connection), wait);
                                tell(Ok((connection.map(OwnedFd::from), Some(answer))));
                            }
                        });
                        // With no thread to be had nothing is read, and what was done is not known.
                        if started.is_err()
                            && let Some((connection, tell)) = take(asked)
                        {
                            let _ = UnixStream::from(connection).shutdown(Shutdown::Both);
                            tell(Ok((None, Some(String::new()))));
                        }
                    }
                    result => tell(result.map(|connection| (Some(connection), None))),
                }),
            );
        }
    }
    Ok(promise)
}
