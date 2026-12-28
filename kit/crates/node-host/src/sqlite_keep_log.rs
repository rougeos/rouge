//! What node:sqlite cannot say about a database, each an entry of this module as an extension of
//! SQLite's, loaded into one connection (packages/react/src/platform.ts, `loadOwn`):
//!
//! - keep the log when the last connection closes (SQLITE_FCNTL_PERSIST_WAL), so that the room of
//!   `LiveDb.openState` stays set aside;
//! - do not write the log into the file at the close (SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE), so that a
//!   database that is only looked at stays as it was;
//! - let the database be emptied (SQLITE_DBCONFIG_RESET_DATABASE), for one that is damaged.
//!
//! An entry talks to the SQLite that node holds, through the table of functions SQLite hands it, and
//! brings none of its own: a second one in the process would take the file's lock away.

use std::ffi::{c_char, c_int, c_void};

/// Where `file_control` stands in SQLite's table of functions for extensions (`sqlite3_api_routines`,
/// sqlite3ext.h). The table only grows at its end, so a place in it does not change.
const FILE_CONTROL: usize = 127;
const PERSIST_WAL: c_int = 10;
/// Where `db_config` stands in it.
const DB_CONFIG: usize = 163;
const NO_CKPT_ON_CLOSE: c_int = 1006;
const RESET_DATABASE: c_int = 1009;
const OK: c_int = 0;
const ERROR: c_int = 1;

type DbConfig = unsafe extern "C" fn(*mut c_void, c_int, ...) -> c_int;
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

/// Sets one of the connection's switches, and says whether the database then says that it is set.
///
/// # Safety
/// `db` and `api` are what SQLite handed an extension's entry, and `switch` is one that takes a value
/// and a place for the value that holds.
unsafe fn turn_on(db: *mut c_void, api: *const *const c_void, switch: c_int) -> c_int {
    // SAFETY: the table holds a function of this type at this place.
    let db_config: DbConfig = unsafe { std::mem::transmute::<*const c_void, DbConfig>(*api.add(DB_CONFIG)) };
    let mut set: c_int = 0;
    // SAFETY: an open connection; the switch takes the value and an int that lives here.
    let done = unsafe { db_config(db, switch, 1 as c_int, &raw mut set) };
    if done == OK && set == 1 { OK } else { ERROR }
}

/// The entry that leaves the log as it is when this connection closes. It fails unless the database
/// then says so.
///
/// # Safety
/// As `sqlite3_extension_init`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sqlite3_kit_leave_log(db: *mut c_void, _error: *mut *mut c_char, api: *const *const c_void) -> c_int {
    // SAFETY: what SQLite handed this entry, and a switch of that kind.
    unsafe { turn_on(db, api, NO_CKPT_ON_CLOSE) }
}

/// The entry that lets this connection empty its database, damaged or not: its next `VACUUM` leaves
/// one without a table, in the same file, under SQLite's own locks. It fails unless the database then
/// says so.
///
/// # Safety
/// As `sqlite3_extension_init`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sqlite3_kit_reset(db: *mut c_void, _error: *mut *mut c_char, api: *const *const c_void) -> c_int {
    // SAFETY: as above.
    unsafe { turn_on(db, api, RESET_DATABASE) }
}
