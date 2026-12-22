//! The shared SQLite database: who is registered, and every message sent.

use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, Params, Transaction, TransactionBehavior, params};
use serde::Serialize;

const SCHEMA_VERSION: i64 = 1;

const SCHEMA: &str = "
CREATE TABLE agents (
    name          TEXT PRIMARY KEY COLLATE NOCASE,
    about         TEXT,
    cwd           TEXT,
    registered_at INTEGER NOT NULL DEFAULT (unixepoch()),
    last_seen     INTEGER NOT NULL DEFAULT (unixepoch()),
    -- Goes up each time a listener starts. A listener holding an older number
    -- has been replaced and must not take messages.
    listener_seq  INTEGER NOT NULL DEFAULT 0,
    listener_pid  INTEGER
);
CREATE TABLE messages (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    sender    TEXT NOT NULL COLLATE NOCASE,
    body      TEXT NOT NULL,
    broadcast INTEGER NOT NULL,
    sent_at   INTEGER NOT NULL DEFAULT (unixepoch())
);
-- One row for each recipient of a message.
CREATE TABLE deliveries (
    message_id   INTEGER NOT NULL REFERENCES messages (id),
    recipient    TEXT NOT NULL COLLATE NOCASE,
    delivered_at INTEGER,
    PRIMARY KEY (message_id, recipient)
) WITHOUT ROWID;
CREATE INDEX deliveries_by_recipient ON deliveries (recipient, message_id);
CREATE INDEX deliveries_waiting ON deliveries (recipient, message_id) WHERE delivered_at IS NULL;
";

/// The columns that `read_messages` expects, one row for each recipient.
const MESSAGE_COLUMNS: &str = "m.id, m.sender, m.body, m.broadcast, \
     strftime('%Y-%m-%dT%H:%M:%SZ', m.sent_at, 'unixepoch'), \
     d.recipient, d.delivered_at IS NULL";

#[derive(Debug, Serialize)]
pub struct Agent {
    pub name: String,
    pub about: Option<String>,
    pub cwd: Option<String>,
    pub listening: bool,
    pub waiting: i64,
    pub idle_seconds: i64,
}

#[derive(Debug, Serialize)]
pub struct Message {
    pub id: i64,
    pub from: String,
    /// Everyone it was sent to, not only whoever reads it.
    pub to: Vec<String>,
    pub broadcast: bool,
    pub body: String,
    pub sent_at: String,
    /// The recipients that have not received it yet.
    pub waiting_for: Vec<String>,
}

pub struct Registration {
    pub name: String,
    pub is_new: bool,
    pub waiting: i64,
}

#[derive(Serialize)]
pub struct Sent {
    pub id: i64,
    pub to: Vec<Recipient>,
}

#[derive(Serialize)]
pub struct Recipient {
    pub name: String,
    pub listening: bool,
}

pub enum Claim {
    Messages(Vec<Message>),
    /// A newer listener has started for the same identity.
    Replaced,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        let open = || -> Result<Self> {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            let conn = Connection::open(dir.join("agentcom.db"))?;
            conn.busy_timeout(Duration::from_secs(10))?;
            let mut store = Store { conn };
            store.migrate()?;
            Ok(store)
        };
        open().with_context(|| {
            format!(
                "cannot open the message database in {}. If this command runs in a sandbox, \
                 that folder must be writable (AGENTCOM_DIR moves it)",
                dir.display()
            )
        })
    }

    fn migrate(&mut self) -> Result<()> {
        let version = |conn: &Connection| -> rusqlite::Result<i64> {
            conn.query_row("PRAGMA user_version", [], |row| row.get(0))
        };
        if version(&self.conn)? == SCHEMA_VERSION {
            return Ok(());
        }
        // Look again under the write lock: another process may have got here first.
        let tx = self.write()?;
        match version(&tx)? {
            SCHEMA_VERSION => {}
            0 => {
                tx.execute_batch(SCHEMA)?;
                tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
            }
            other => bail!("the database has version {other}, which this agentcom does not know"),
        }
        Ok(tx.commit()?)
    }

    fn write(&mut self) -> rusqlite::Result<Transaction<'_>> {
        self.conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
    }

    pub fn register(
        &mut self,
        name: &str,
        about: Option<&str>,
        cwd: Option<&str>,
    ) -> Result<Registration> {
        let tx = self.write()?;
        let is_new = find(&tx, name)?.is_none();
        tx.execute(
            "INSERT INTO agents (name, about, cwd) VALUES (?1, ?2, ?3)
             ON CONFLICT (name) DO UPDATE SET
                 about = coalesce(excluded.about, about),
                 cwd = excluded.cwd,
                 last_seen = unixepoch()",
            params![name, about, cwd],
        )?;
        let name = require(&tx, name)?;
        let waiting = tx.query_row(
            "SELECT count(*) FROM deliveries WHERE recipient = ?1 AND delivered_at IS NULL",
            [&name],
            |row| row.get(0),
        )?;
        tx.commit()?;
        Ok(Registration {
            name,
            is_new,
            waiting,
        })
    }

    pub fn unregister(&mut self, name: &str) -> Result<String> {
        let tx = self.write()?;
        let name = require(&tx, name)?;
        tx.execute("DELETE FROM agents WHERE name = ?1", [&name])?;
        tx.commit()?;
        Ok(name)
    }

    pub fn agents(&self) -> Result<Vec<Agent>> {
        let mut query = self.conn.prepare(
            "SELECT name, about, cwd, listener_pid,
                    (SELECT count(*) FROM deliveries
                     WHERE recipient = agents.name AND delivered_at IS NULL),
                    max(0, unixepoch() - last_seen)
             FROM agents ORDER BY last_seen DESC, name",
        )?;
        let agents = query.query_map([], |row| {
            Ok(Agent {
                name: row.get(0)?,
                about: row.get(1)?,
                cwd: row.get(2)?,
                listening: is_alive(row.get(3)?),
                waiting: row.get(4)?,
                idle_seconds: row.get(5)?,
            })
        })?;
        Ok(agents.collect::<rusqlite::Result<_>>()?)
    }

    /// Sends to every name in `to`, or to nobody if one of them is unknown.
    pub fn send(&mut self, from: &str, to: &[String], body: &str) -> Result<Sent> {
        let tx = self.write()?;
        let from = require(&tx, from)?;
        let to = to
            .iter()
            .map(|name| require(&tx, name))
            .collect::<Result<Vec<_>>>()?;
        let sent = deliver(&tx, &from, &to, body, false)?;
        tx.commit()?;
        Ok(sent)
    }

    /// Sends to every registered agent except the sender.
    pub fn broadcast(&mut self, from: &str, body: &str) -> Result<Sent> {
        let tx = self.write()?;
        let from = require(&tx, from)?;
        let to = tx
            .prepare("SELECT name FROM agents WHERE name <> ?1 ORDER BY name")?
            .query_map([&from], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        if to.is_empty() {
            bail!("nobody else is registered, so there is no one to broadcast to");
        }
        let sent = deliver(&tx, &from, &to, body, true)?;
        tx.commit()?;
        Ok(sent)
    }

    /// Makes this process the listener for `name`, replacing any earlier one.
    pub fn start_listening(&mut self, name: &str) -> Result<i64> {
        let tx = self.write()?;
        let name = require(&tx, name)?;
        touch(&tx, &name)?;
        let seq = tx.query_row(
            "UPDATE agents SET listener_seq = listener_seq + 1, listener_pid = ?2
             WHERE name = ?1 RETURNING listener_seq",
            params![name, std::process::id()],
            |row| row.get(0),
        )?;
        tx.commit()?;
        Ok(seq)
    }

    pub fn stop_listening(&mut self, name: &str, seq: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE agents SET listener_pid = NULL, last_seen = unixepoch()
             WHERE name = ?1 AND listener_seq = ?2",
            params![name, seq],
        )?;
        Ok(())
    }

    /// Takes every waiting message and marks it delivered. With `seq`, only
    /// while that listener is still the current one.
    pub fn claim(&mut self, name: &str, seq: Option<i64>) -> Result<Claim> {
        let tx = self.write()?;
        let name = require(&tx, name)?;
        if let Some(seq) = seq {
            let current: i64 = tx.query_row(
                "SELECT listener_seq FROM agents WHERE name = ?1",
                [&name],
                |row| row.get(0),
            )?;
            if current != seq {
                return Ok(Claim::Replaced);
            }
        }
        let mut messages = read_messages(
            &tx,
            &format!(
                "SELECT {MESSAGE_COLUMNS} FROM messages m JOIN deliveries d ON d.message_id = m.id
                 WHERE m.id IN (SELECT message_id FROM deliveries
                                WHERE recipient = ?1 AND delivered_at IS NULL)
                 ORDER BY m.id, d.recipient"
            ),
            params![name],
        )?;
        if !messages.is_empty() {
            tx.execute(
                "UPDATE deliveries SET delivered_at = unixepoch()
                 WHERE recipient = ?1 AND delivered_at IS NULL",
                [&name],
            )?;
            tx.commit()?;
            for message in &mut messages {
                message
                    .waiting_for
                    .retain(|waiting| !waiting.eq_ignore_ascii_case(&name));
            }
        }
        Ok(Claim::Messages(messages))
    }

    /// Puts claimed messages back in the inbox, when they could not be handed over.
    pub fn unclaim(&mut self, name: &str, messages: &[Message]) -> Result<()> {
        let tx = self.write()?;
        for message in messages {
            tx.execute(
                "UPDATE deliveries SET delivered_at = NULL WHERE recipient = ?1 AND message_id = ?2",
                params![name, message.id],
            )?;
        }
        Ok(tx.commit()?)
    }

    /// The last `limit` messages to or from `name`, oldest first.
    pub fn history(&self, name: &str, limit: u32) -> Result<Vec<Message>> {
        let name = require(&self.conn, name)?;
        read_messages(
            &self.conn,
            &format!(
                "SELECT {MESSAGE_COLUMNS} FROM messages m JOIN deliveries d ON d.message_id = m.id
                 WHERE m.id IN (SELECT id FROM messages
                                WHERE sender = ?1 OR id IN (SELECT message_id FROM deliveries
                                                            WHERE recipient = ?1)
                                ORDER BY id DESC LIMIT ?2)
                 ORDER BY m.id, d.recipient"
            ),
            params![name, limit],
        )
    }

    /// A number that changes whenever another process writes to the database.
    pub fn data_version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("PRAGMA data_version", [], |row| row.get(0))?)
    }
}

fn deliver(
    conn: &Connection,
    from: &str,
    to: &[String],
    body: &str,
    broadcast: bool,
) -> Result<Sent> {
    conn.execute(
        "INSERT INTO messages (sender, body, broadcast) VALUES (?1, ?2, ?3)",
        params![from, body, broadcast],
    )?;
    let id = conn.last_insert_rowid();
    let mut recipients = Vec::new();
    for name in to {
        // Nothing is inserted for a name that was given twice.
        let added = conn.execute(
            "INSERT OR IGNORE INTO deliveries (message_id, recipient) VALUES (?1, ?2)",
            params![id, name],
        )?;
        if added == 1 {
            let pid = conn.query_row(
                "SELECT listener_pid FROM agents WHERE name = ?1",
                [name],
                |row| row.get(0),
            )?;
            recipients.push(Recipient {
                name: name.clone(),
                listening: is_alive(pid),
            });
        }
    }
    touch(conn, from)?;
    Ok(Sent { id, to: recipients })
}

/// Gathers the rows of each message, which must be next to each other.
fn read_messages(conn: &Connection, sql: &str, params: impl Params) -> Result<Vec<Message>> {
    let mut query = conn.prepare(sql)?;
    let mut rows = query.query(params)?;
    let mut messages: Vec<Message> = Vec::new();
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        if messages.last().is_none_or(|last| last.id != id) {
            messages.push(Message {
                id,
                from: row.get(1)?,
                body: row.get(2)?,
                broadcast: row.get(3)?,
                sent_at: row.get(4)?,
                to: Vec::new(),
                waiting_for: Vec::new(),
            });
        }
        if let Some(message) = messages.last_mut() {
            let recipient: String = row.get(5)?;
            if row.get(6)? {
                message.waiting_for.push(recipient.clone());
            }
            message.to.push(recipient);
        }
    }
    Ok(messages)
}

/// The name as it was registered; lookups ignore ASCII case.
fn find(conn: &Connection, name: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row("SELECT name FROM agents WHERE name = ?1", [name], |row| {
        row.get(0)
    })
    .optional()
}

fn require(conn: &Connection, name: &str) -> Result<String> {
    find(conn, name)?.with_context(|| {
        format!(
            "no agent is registered as \"{name}\". `agentcom list` shows who is; \
             `agentcom register \"{name}\"` registers that name if it is yours"
        )
    })
}

fn touch(conn: &Connection, name: &str) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE agents SET last_seen = unixepoch() WHERE name = ?1",
        [name],
    )
}

/// Whether a listener's process still runs. A killed one leaves its pid behind.
fn is_alive(pid: Option<i32>) -> bool {
    pid.is_some_and(|pid| {
        // SAFETY: signal 0 only checks that the process exists.
        let found = unsafe { libc::kill(pid, 0) } == 0;
        // Not being allowed to signal it also means that it exists.
        found || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    })
}
