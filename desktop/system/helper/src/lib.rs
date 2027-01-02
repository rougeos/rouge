//! `kit-system FAMILY`: the framework's helper for system values (desktop/system/README.md, D228).
//!
//! The app's package (`@rouge-kit/system`) starts it at the first watch of a value of FAMILY and
//! reads its standard output as lines of JSON: first `{"family":"…","protocol":1}`, then a line
//! for a source each time what it holds changes. A write to a source comes as a line on its
//! standard input. It ends when its standard input is closed (the app ended, or watches nothing
//! of the family any more), or when a write to its output fails.
//!
//! Nothing here polls: between changes every thread sleeps. One reading is by the clock, that of
//! the apps' folders every five minutes (folders.rs); the storage report has a timer for the moment
//! it is too old (storage.rs).
#[path = "../../../../kit/crates/core/src/app_folders.rs"]
mod app_folders;
mod accent;
mod apps;
mod artwork;
mod bus;
mod computer;
mod displays;
mod dump;
mod entry;
mod folders;
mod holders;
mod icons;
pub mod input;
mod kept_icons;
mod levels;
mod loudness;
pub mod lines;
pub mod menus;
mod notices;
mod player;
mod power;
mod reads;
mod session;
mod settings_file;
mod sound;
mod status_icon;
mod status_icons;
mod status_menu;
mod storage;
mod units;
mod wallpaper;

pub use player::clean;

use std::ffi::c_int;
use std::path::PathBuf;
use std::process::ExitCode;

/// The protocol's number, on the first line. The package refuses a helper of another number.
pub const PROTOCOL: u32 = 1;

/// What the helper takes from outside to tell the app behind a player, which the checks stand in for
/// (fake-helper): the shipped program gives its own, and reads no setting that changes them.
pub struct Outside {
    /// A process's control group, by its number.
    pub group_of: fn(i32) -> Option<String>,
    /// The folder of the units the image ships for the person's session.
    pub units: PathBuf,
    /// The folder where the account service writes each account's storage report, and the user
    /// whose files are believed there: root.
    pub space: PathBuf,
    pub space_owner: u32,
    /// The folder of the base's list of what the computer keeps, and the user that list is of: root.
    pub computer: PathBuf,
    pub computer_owner: u32,
    /// The folder where the account service writes what it has to say to a session; its files are
    /// believed of `space_owner` too.
    pub notices: PathBuf,
    /// The base's decoding helper (os/docs/picture-helper.md).
    pub decoder: PathBuf,
}

unsafe extern "C" {
    /// The C library's: how it keeps memory. It takes any two numbers, so it is safe to call.
    safe fn mallopt(parameter: c_int, value: c_int) -> c_int;
}

/// mallopt's: a piece at least this large is given back to the system as soon as it is let go of.
const M_MMAP_THRESHOLD: c_int = -3;

/// A program on the bus can send megabytes. The C library raises this by itself at the first such
/// piece, and then keeps up to 64 MB for good.
pub fn give_large_pieces_back() {
    mallopt(M_MMAP_THRESHOLD, 1 << 20);
}

pub fn run(outside: Outside) -> ExitCode {
    give_large_pieces_back();
    let family = std::env::args().nth(1).unwrap_or_default();
    // Not a family: nothing is watched.
    if family == "holders" {
        return holders::run(&std::env::args_os().skip(2).map(PathBuf::from).collect::<Vec<_>>());
    }
    if !["power", "sound", "player", "apps", "units", "storage", "appearance", "keyboard", "screen", "display", "network", "reopen", "wallpaper", "computer", "notices", "session", "statusIcons"].contains(&family.as_str()) {
        eprintln!("kit-system: usage: kit-system power|sound|player|apps|units|storage|appearance|keyboard|screen|display|network|wallpaper|computer|notices|session|statusIcons");
        return ExitCode::from(2);
    }
    // An app that somebody said to end is ended, though who asked has gone.
    if family == "units" {
        lines::outlive_reader();
    }
    lines::send(&serde_json::json!({ "protocol": PROTOCOL, "family": family }));
    if family == "sound" {
        sound::run();
        return ExitCode::SUCCESS;
    }

    if family == "appearance" {
        return accent::run(outside.decoder);
    }
    if family == "keyboard" {
        return settings_file::run(&settings_file::KEYBOARD);
    }
    if family == "screen" {
        return settings_file::run(&settings_file::SCREEN);
    }
    if family == "display" {
        return displays::run();
    }
    if family == "network" {
        return settings_file::run(&settings_file::NETWORK);
    }
    if family == "reopen" {
        return settings_file::run(&settings_file::REOPEN);
    }
    if family == "wallpaper" {
        return wallpaper::run(outside.decoder);
    }

    // Power, the apps, the storage report and the notices take no writes: their input only ends them. The others read their own.
    if !["player", "units", "computer", "session", "statusIcons"].contains(&family.as_str()) {
        input::spawn(|_| true, || std::process::exit(0));
    }
    if family == "apps" {
        apps::run();
    }
    if family == "notices" {
        notices::run(&outside.notices, outside.space_owner);
    }
    if family == "storage" {
        return storage::run(&outside.space, outside.space_owner);
    }

    // One thread runs everything. The bus connection's start uses Tokio's pool for a blocking
    // call or two; its threads end as soon as they are done (by default one waits ten seconds and
    // then wakes to end), so that at rest the helper is this thread and the input's.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .thread_keep_alive(std::time::Duration::from_millis(1))
        .build()
        .expect("a runtime of one thread");
    match family.as_str() {
        "computer" => return runtime.block_on(computer::run(&outside.computer, outside.computer_owner)),
        "power" => runtime.block_on(power::run()),
        "units" => runtime.block_on(units::run(outside.group_of)),
        "session" => runtime.block_on(session::run(outside.group_of)),
        "statusIcons" => runtime.block_on(status_icons::run(outside.group_of)),
        _ => runtime.block_on(player::run(outside)),
    }
    ExitCode::SUCCESS
}
