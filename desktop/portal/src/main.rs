//! `rouge-portal`: the desktop's portal backend, one session service for the portals that show or
//! hold something of the desktop's (README.md). An app reaches it through the portal's front end.
//!
//! Each interface is a module with its own state and its own task: none waits for another, none
//! shares a lock, and a panic in a call or a task ends that one alone.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing))]

mod appearance;
mod settings;
mod store;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use tokio::sync::watch;
use zbus::connection::Builder;

const NAME: &str = "org.freedesktop.impl.portal.desktop.rouge";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// How long the first read of the file may hold up the start. The front end waits for this program
/// as it starts itself, and apps wait for the front end.
const FIRST_READ: Duration = Duration::from_millis(500);

fn main() -> ExitCode {
    let Some(folder) = folder() else {
        eprintln!("rouge-portal: usage: rouge-portal [--folder FOLDER] (by default ~/config/desktop)");
        return ExitCode::from(2);
    };
    match start(folder) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rouge-portal: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The folder of the desktop's own settings (specs/04-state-model.md, section 9.3).
fn folder() -> Option<PathBuf> {
    let mut arguments = std::env::args_os().skip(1);
    let folder = match arguments.next() {
        None => PathBuf::from(std::env::var_os("HOME")?).join("config/desktop"),
        Some(option) if option == "--folder" => arguments.next()?.into(),
        Some(_) => return None,
    };
    (arguments.next().is_none() && folder.is_absolute()).then_some(folder)
}

fn start(folder: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let (send, values) = watch::channel(None);
    std::thread::Builder::new().name("store".into()).spawn(move || store::follow(&folder, &send))?;
    // One thread answers everything: no handler does blocking work.
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build()?;
    runtime.block_on(serve(values))
}

/// Returns only when the bus is gone, or could not be had.
async fn serve(mut values: watch::Receiver<Option<appearance::Appearance>>) -> Result<(), Box<dyn std::error::Error>> {
    // Past the wait it starts with the defaults, and what the file says is signaled when it is read.
    let _ = tokio::time::timeout(FIRST_READ, values.wait_for(Option::is_some)).await;
    let settings = settings::Settings { values: values.clone() };
    let connection = Builder::session()?.serve_at(PATH, settings)?.name(NAME)?.replace_existing_names(false).build().await?;
    tokio::spawn(settings::announce(connection.clone(), PATH, values));
    connection.closed().await;
    Err("the session bus went away".into())
}
