//! A call that takes passwords, for JavaScript (`@rouge-kit/react/password-call`) over
//! `kit_core::password_calls`: JavaScript names the call and the fields, and has the connection to read the
//! answer from.

use std::collections::HashMap;
use std::os::fd::IntoRawFd;

use kit_core::backend::Backend;
use kit_core::password_calls::{PasswordCall, Unsent};
use napi::Env;
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// What came of the sending: a connection, or why there is none.
#[napi(object)]
#[derive(Default)]
pub struct PasswordCallAnswer {
    /// The caller's from here on, to close.
    pub connection: Option<i32>,
    /// The service has the whole call.
    pub is_taken: Option<bool>,
    pub reason: Option<String>,
    /// The system's own number, of `noConnection`.
    pub errno: Option<i32>,
}

/// JavaScript thread: sends the call `method` (its interface's name first) with `others`, a JSON object,
/// and with what the password fields of `keys` hold. Rejected by a call that is not on the list, or that is
/// not given its passwords so.
#[napi(ts_return_type = "Promise<PasswordCallAnswer>")]
pub fn call_with_passwords(env: &Env, method: String, others: String, keys: HashMap<String, f64>) -> Result<Object<'_>> {
    let (deferred, promise) = env.create_deferred::<PasswordCallAnswer, _>()?;
    let keys = keys.into_iter().map(|(name, key)| (name, key as u64)).collect();
    match PasswordCall::new(&method, &others, &keys) {
        Err(wrong) => deferred.reject(Error::from_reason(wrong)),
        // The connection is JavaScript's only once it is told of it: until then it closes by itself.
        Ok(call) => crate::backend().call_with_passwords(
            call,
            Box::new(move |result| {
                deferred.resolve(move |_env| {
                    let why = |reason: &str| PasswordCallAnswer { reason: Some(reason.into()), ..Default::default() };
                    Ok(match result {
                        Ok(sent) => PasswordCallAnswer { connection: Some(sent.connection.into_raw_fd()), is_taken: Some(sent.is_taken), ..Default::default() },
                        Err(Unsent::NoPassword) => why("noPassword"),
                        Err(Unsent::NotSame) => why("notSame"),
                        Err(Unsent::TooLong) => why("tooLong"),
                        Err(Unsent::NoConnection(errno)) => PasswordCallAnswer { errno: Some(errno), ..why("noConnection") },
                    })
                })
            }),
        ),
    }
    Ok(promise)
}
