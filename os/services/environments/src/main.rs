//! rouge-environments: what one person's session answers at
//! org.freedesktop.Flatpak, in place of Flatpak's session helper. `flatpak
//! run` asks it for a session at every start of an app. It refuses every host
//! command and holds no code that runs a program (README.md).

mod monitor;
mod trust;

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use zbus::zvariant::{OwnedFd, Value};

use monitor::{Monitor, Watch};

const NAME: &str = "org.freedesktop.Flatpak";
/// How long the certificate socket has to answer before an app is started with
/// its runtime's own certificates. The first one may wait for the server to start.
const ANSWER: Duration = Duration::from_secs(5);
/// Changes come in bunches: a file is written, then renamed into place.
const SETTLE: Duration = Duration::from_millis(100);

struct SessionHelper {
    monitor: String,
    socket: PathBuf,
}

#[zbus::interface(name = "org.freedesktop.Flatpak.SessionHelper")]
impl SessionHelper {
    async fn request_session(&self) -> HashMap<&str, Value<'_>> {
        let mut session = HashMap::from([("path", Value::from(self.monitor.as_str()))]);
        if trust::answers(&self.socket, ANSWER).await {
            if let Some(socket) = self.socket.to_str() {
                session.insert("pkcs11-socket", Value::from(socket.to_owned()));
            }
        } else {
            rouge_peer::log!(
                "the certificate socket does not answer: the app gets its runtime's own certificates"
            );
        }
        session
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

/// The interface that runs commands on the computer. Here it runs none.
struct Development;

#[zbus::interface(name = "org.freedesktop.Flatpak.Development")]
impl Development {
    fn host_command(
        &self,
        _cwd_path: Vec<u8>,
        _argv: Vec<Vec<u8>>,
        _fds: HashMap<u32, OwnedFd>,
        _envs: HashMap<String, String>,
        _flags: u32,
    ) -> zbus::fdo::Result<u32> {
        Err(zbus::fdo::Error::AccessDenied(
            "this app is not linked to a dev environment".into(),
        ))
    }

    fn host_command_signal(
        &self,
        _pid: u32,
        _signal: u32,
        _to_process_group: bool,
    ) -> zbus::fdo::Result<()> {
        Err(zbus::fdo::Error::UnixProcessIdUnknown("No such pid".into()))
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("no XDG_RUNTIME_DIR")?);
    // The folder outlives a restart (the unit's RuntimeDirectoryPreserve=):
    // running apps hold it.
    let monitor = Monitor::new("/etc", runtime.join("rouge-environments-run/monitor"))?;
    // SAFETY: a Watch owns its descriptor from start to end and gives no other.
    let watch = unsafe { AsyncFd::register_with_interest(Watch::new()?, Interest::READABLE) }
        .map_err(std::io::Error::from)?;
    // Watched before the first copy, so that no change falls between.
    watch.get_ref().follow(&monitor);
    monitor.refresh();

    let helper = SessionHelper {
        monitor: monitor
            .folder()
            .to_str()
            .ok_or("XDG_RUNTIME_DIR is not text")?
            .to_owned(),
        socket: runtime.join("rouge-environments/pkcs11"),
    };
    // The name is not one that another program may take over (zbus adds
    // DoNotQueue: a name that is held is an error).
    let connection = zbus::connection::Builder::session()?
        .serve_at("/org/freedesktop/Flatpak/SessionHelper", helper)?
        .serve_at("/org/freedesktop/Flatpak/Development", Development)?
        .allow_name_replacements(false)
        .replace_existing_names(false)
        .name(NAME)?
        .build()
        .await?;

    let follow = async {
        loop {
            let mut ready = watch.readable().await?;
            tokio::time::sleep(SETTLE).await;
            watch.get_ref().drain();
            ready.clear_ready();
            watch.get_ref().follow(&monitor);
            monitor.refresh();
        }
        #[allow(unreachable_code)]
        Ok::<(), std::io::Error>(())
    };
    tokio::select! {
        result = follow => result?,
        // The bus is gone: nothing can ask.
        () = connection.closed() => {}
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            rouge_peer::log!("rouge-environments: {error}");
            ExitCode::FAILURE
        }
    }
}
