//! A call that takes passwords, for JavaScript (`@rouge-kit/react/password-call`) over
//! `kit_core::password_calls`: JavaScript names the call and the fields, and has the connection to read the
//! answer from. An answer with a recovery key is read here (`kit_core::recovery_keys`), on a thread of its
//! own, and JavaScript gets it with the key's number in the key's place.

use std::collections::HashMap;
use std::net::Shutdown;
use std::os::fd::{IntoRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard};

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
    /// The caller's from here on, to close.
    pub connection: Option<i32>,
    pub reason: Option<String>,
    /// The system's own number, of `noConnection`.
    pub errno: Option<i32>,
    /// Of a call that makes a recovery key: its one answer, which was read here. Empty: it is not known
    /// what was done.
    pub answer: Option<String>,
}

/// The calls whose answer is being waited for here, by the number that JavaScript gave each: the connection,
/// to end the wait with. None: it was given up before there was a connection.
static WAITS: Mutex<Vec<(u32, Option<UnixStream>)>> = Mutex::new(Vec::new());

fn waits() -> MutexGuard<'static, Vec<(u32, Option<UnixStream>)>> {
    WAITS.lock().unwrap_or_else(|e| e.into_inner())
}

/// JavaScript thread: nobody waits for call `wait` any more. Its connection is ended, so that the service
/// offers no key to nobody.
#[napi]
pub fn cancel_password_call(wait: u32) {
    let mut waits = waits();
    match waits.iter().position(|(n, _)| *n == wait) {
        Some(at) => {
            if let Some(connection) = waits.swap_remove(at).1 {
                let _ = connection.shutdown(Shutdown::Both);
            }
        }
        None => waits.push((wait, None)),
    }
}

/// The answer on `connection`, which has sent its call.
fn read(connection: OwnedFd, wait: u32) -> (OwnedFd, String) {
    let mut connection = UnixStream::from(connection);
    let is_given_up = {
        let mut waits = waits();
        let is_given_up = waits.iter().any(|(n, _)| *n == wait);
        if is_given_up {
            waits.retain(|(n, _)| *n != wait);
        } else {
            waits.push((wait, connection.try_clone().ok()));
        }
        is_given_up
    };
    if is_given_up {
        return (connection.into(), String::new());
    }
    let answer = recovery_keys::read_answer(&mut connection);
    waits().retain(|(n, _)| *n != wait);
    (connection.into(), answer)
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
        Some(key) => _ = recovery_keys::forget(key),
        None => recovery_keys::forget_all(),
    }
}

/// JavaScript thread: sends the call `method` (its interface's name first) with `others`, a JSON object,
/// and with what `fields` hold, by the parameter that each is: a password's field, and after it all those that
/// have to hold the same. `wait` is a number of this call, for `cancel_password_call`. Rejected by a call that
/// is not on the list, or that is not given its passwords so.
#[napi(ts_return_type = "Promise<PasswordCallAnswer>")]
pub fn call_with_passwords(env: &Env, method: String, others: String, fields: HashMap<String, Vec<PasswordFieldName>>, wait: u32) -> Result<Object<'_>> {
    let (deferred, promise) = env.create_deferred::<PasswordCallAnswer, _>()?;
    let fields = fields.into_iter().map(|(name, alike)| (name, alike.iter().map(|field| Field::new(field.id, field.key)).collect())).collect();
    match PasswordCall::new(&method, &others, &fields) {
        Err(wrong) => deferred.reject(Error::from_reason(wrong)),
        // The connection is JavaScript's only once it is told of it: until then it closes by itself.
        Ok(call) => {
            let makes_key = call.makes_key();
            let tell = move |result: std::result::Result<(OwnedFd, Option<String>), Unsent>| {
                deferred.resolve(move |_env| {
                    // Nothing is left of a call that was given up before it could be read.
                    waits().retain(|(n, _)| *n != wait);
                    let why = |reason: &str| PasswordCallAnswer { reason: Some(reason.into()), ..Default::default() };
                    Ok(match result {
                        Ok((connection, answer)) => PasswordCallAnswer { connection: Some(connection.into_raw_fd()), answer, ..Default::default() },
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
                                let (connection, answer) = read(connection, wait);
                                tell(Ok((connection, Some(answer))));
                            }
                        });
                        // With no thread to be had nothing is read, and what was done is not known.
                        if started.is_err()
                            && let Some((connection, tell)) = take(asked)
                        {
                            tell(Ok((connection, Some(String::new()))));
                        }
                    }
                    result => tell(result.map(|connection| (connection, None))),
                }),
            );
        }
    }
    Ok(promise)
}
