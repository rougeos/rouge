//! The player on the session bus: what it says is playing, and the process behind it.
use zbus::Connection;
use zbus::zvariant::OwnedValue;

use crate::process::Process;
use crate::song::Metadata;

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";

pub struct Player {
    pub metadata: Metadata,
    pub process: Process,
}

/// The player that has `unique` on the session bus, and what it says is playing now.
pub fn read(unique: &str) -> Option<Player> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
    runtime.block_on(async {
        let conn = Connection::session().await.ok()?;
        let process = Process::behind(&conn, unique).await.ok()?;
        let reply = conn
            .call_method(Some(unique), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(PLAYER_INTERFACE, "Metadata"))
            .await
            .ok()?;
        let metadata: OwnedValue = reply.body().deserialize().ok()?;
        Some(Player { metadata: Metadata::try_from(metadata).ok()?, process })
    })
}
