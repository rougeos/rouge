// SPDX-License-Identifier: GPL-3.0-only
//! Who somebody is, who is at the screen, and whether whoever asked is there still: asked of the
//! system, never of the caller.

use std::ffi::{CStr, CString};
use std::os::fd::BorrowedFd;

use rouge_peer::PEOPLE;

use crate::sys;

const SEAT: &str = "seat0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    /// The short name of the account.
    pub name: String,
    pub uid: u32,
    pub gid: u32,
}

pub trait People {
    /// None: that is no person's.
    fn person(&self, uid: u32) -> Option<Person>;
    /// The number of the person with this name. None: that is no person's.
    fn number(&self, name: &str) -> Option<u32>;
    /// None: nobody is, or it cannot be told.
    fn at_screen(&self) -> Option<u32>;
    /// Whether anybody still waits for the answer.
    fn is_waiting(&self) -> bool;
}

pub struct Real<'c> {
    pub call: BorrowedFd<'c>,
}

/// One that can be a folder's name, and is none of those that mean another one.
pub fn is_name(name: &str) -> bool {
    let is_plain = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
    !name.is_empty() && name.len() <= 64 && !name.starts_with(['.', '-']) && name.bytes().all(is_plain)
}

impl People for Real<'_> {
    fn person(&self, uid: u32) -> Option<Person> {
        if !PEOPLE.contains(&uid) {
            return None;
        }
        // SAFETY: a record of plain numbers and pointers, for which zeros are allowed.
        let mut of: libc::passwd = unsafe { std::mem::zeroed() };
        let (mut text, mut found) = (vec![0; 16384], std::ptr::null_mut());
        // SAFETY: each pointer is to something of ours that outlives the call, with its length.
        let end = unsafe { libc::getpwuid_r(uid, &mut of, text.as_mut_ptr(), text.len(), &mut found) };
        if end != 0 || found.is_null() || of.pw_uid != uid {
            return None;
        }
        // SAFETY: the call has put the name into `text`, with its zero.
        let name = unsafe { CStr::from_ptr(of.pw_name) }.to_str().ok().filter(|n| is_name(n))?.to_owned();
        Some(Person { name, uid, gid: of.pw_gid })
    }

    fn number(&self, name: &str) -> Option<u32> {
        let name = CString::new(name).ok()?;
        // SAFETY: a record of plain numbers and pointers, for which zeros are allowed.
        let mut of: libc::passwd = unsafe { std::mem::zeroed() };
        let (mut text, mut found) = (vec![0; 16384], std::ptr::null_mut());
        // SAFETY: each pointer is to something of ours that outlives the call, with its length.
        let end = unsafe { libc::getpwnam_r(name.as_ptr(), &mut of, text.as_mut_ptr(), text.len(), &mut found) };
        (end == 0 && !found.is_null() && PEOPLE.contains(&of.pw_uid)).then_some(of.pw_uid)
    }

    fn at_screen(&self) -> Option<u32> {
        rouge_peer::session::front(SEAT)
    }

    fn is_waiting(&self) -> bool {
        sys::is_there(self.call)
    }
}
