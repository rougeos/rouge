//! The player on the session bus: what it says is playing, and the process behind it.
use std::time::Duration;

use zbus::Connection;
use zbus::message::Body;
use zbus::zvariant::OwnedValue;

use crate::process::Process;
use crate::song::Metadata;

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";

pub struct Player {
    pub metadata: Metadata,
    pub process: Process,
}

/// The largest body of a player's that is opened. A picture inside it is taken up to 1 MB; a player that
/// sends one of 6 MB is still shown, without it, and one that says more than this is not.
pub const MAX_BODY: usize = 8 << 20;

/// Asked before a player's message is taken apart, by the helper and by the picture's program.
pub fn is_too_large(body: &Body) -> bool {
    body.len() > MAX_BODY
}

/// How long the bus and the player have to answer, all together.
const LIMIT: Duration = Duration::from_secs(2);

/// The player that has `unique` on the session bus, and what it says is playing now.
pub fn read(unique: &str) -> Option<Player> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
    let read = async {
        let conn = Connection::session().await.ok()?;
        let process = Process::behind(&conn, unique).await.ok()?;
        let reply = conn
            .call_method(Some(unique), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(PLAYER_INTERFACE, "Metadata"))
            .await
            .ok()?;
        let body = reply.body();
        if is_too_large(&body) {
            return None;
        }
        let metadata: OwnedValue = body.deserialize().ok()?;
        Some(Player { metadata: Metadata::try_from(metadata).ok()?, process })
    };
    runtime.block_on(async { tokio::time::timeout(LIMIT, read).await.ok()? })
}
