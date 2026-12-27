//! A call that takes passwords, for JavaScript (`@rouge-kit/react/password-call`) over
//! `kit_core::password_calls`: JavaScript names the call and the fields, and has the connection to read the
//! answer from.

use std::collections::HashMap;
use std::os::fd::IntoRawFd;

use kit_core::backend::Backend;
use kit_core::password_calls::{Field, PasswordCall, Unsent};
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
}

/// JavaScript thread: sends the call `method` (its interface's name first) with `others`, a JSON object,
/// and with what `fields` hold, by the parameter that each is: a password's field, and after it all those that
/// have to hold the same. Rejected by a call that is not on the list, or that is not given its passwords so.
#[napi(ts_return_type = "Promise<PasswordCallAnswer>")]
pub fn call_with_passwords(env: &Env, method: String, others: String, fields: HashMap<String, Vec<PasswordFieldName>>) -> Result<Object<'_>> {
    let (deferred, promise) = env.create_deferred::<PasswordCallAnswer, _>()?;
    let fields = fields.into_iter().map(|(name, alike)| (name, alike.iter().map(|field| Field::new(field.id, field.key)).collect())).collect();
    match PasswordCall::new(&method, &others, &fields) {
        Err(wrong) => deferred.reject(Error::from_reason(wrong)),
        // The connection is JavaScript's only once it is told of it: until then it closes by itself.
        Ok(call) => crate::backend().call_with_passwords(
            call,
            Box::new(move |result| {
                deferred.resolve(move |_env| {
                    let why = |reason: &str| PasswordCallAnswer { reason: Some(reason.into()), ..Default::default() };
                    Ok(match result {
                        Ok(connection) => PasswordCallAnswer { connection: Some(connection.into_raw_fd()), ..Default::default() },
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
