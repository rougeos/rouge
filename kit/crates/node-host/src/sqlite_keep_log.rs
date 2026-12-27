//! The one thing about a database that node:sqlite cannot say: keep its log when the last connection
//! closes (SQLITE_FCNTL_PERSIST_WAL), so that the room of `LiveDb.openState` stays set aside. The
//! module is loaded into that connection as an extension of SQLite's (packages/react/src/platform.ts,
//! `keepLog`). It then talks to the SQLite that node holds, through the table of functions SQLite hands
//! it, and brings none of its own: a second one in the process would take the file's lock away.

use std::ffi::{c_char, c_int, c_void};

/// Where `file_control` stands in SQLite's table of functions for extensions (`sqlite3_api_routines`,
/// sqlite3ext.h). The table only grows at its end, so a place in it does not change.
const FILE_CONTROL: usize = 127;
const PERSIST_WAL: c_int = 10;
const OK: c_int = 0;
const ERROR: c_int = 1;

type FileControl = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut c_void) -> c_int;

/// The entry SQLite looks for in an extension. It fails unless the database then says that it keeps
/// its log.
///
/// # Safety
/// Only SQLite calls it, with an open connection and its table of functions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sqlite3_extension_init(db: *mut c_void, _error: *mut *mut c_char, api: *const *const c_void) -> c_int {
    // SAFETY: the table holds a function of this type at this place.
    let file_control: FileControl = unsafe { std::mem::transmute::<*const c_void, FileControl>(*api.add(FILE_CONTROL)) };
    let ask = |value: c_int| {
        let mut value = value;
        // SAFETY: an open connection, the name of its first database, and an int that lives here.
        let done = unsafe { file_control(db, c"main".as_ptr(), PERSIST_WAL, (&raw mut value).cast()) };
        (done == OK).then_some(value)
    };
    // -1 only asks what is set.
    if ask(1).is_some() && ask(-1) == Some(1) { OK } else { ERROR }
}
