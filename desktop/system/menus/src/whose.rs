//! Whose menu an address leads to. An address is a claim: any program can name another's. The
//! desktop calls a connection only if the bus says that it is held by the client whose window it
//! is, so no app can have the desktop read or press something in another program.
use kit_artwork::process::Process;
use serde_json::Value as Json;
use zbus::Connection;

/// A process's control group, by its number.
pub type GroupOf = fn(i32) -> Option<String>;

/// Who holds a connection of the bus, as it was when the bus was asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Who {
    /// The process; none if it is not the person's, or has gone.
    pub number: Option<i32>,
    /// The sandboxed app that it speaks for, and which of its running instances.
    pub sandbox: Option<(String, String)>,
}

impl Who {
    pub async fn behind(conn: &Connection, name: &str, group_of: GroupOf) -> zbus::Result<Who> {
        let process = Process::behind(conn, name).await?;
        let who = Who { number: process.number(), sandbox: process.sandbox(group_of) };
        let is_untold = who.sandbox.is_none() && process.is_in_a_sandboxs_group(group_of);
        // (One that ended between the two would be in no sandbox.)
        Ok(if !is_untold && process.number() == who.number { who } else { Who { number: None, sandbox: None } })
    }

    /// Whether both are of one program, by which limits are counted: the same app, in whichever
    /// instances, or the same process. Of one that nothing is known of: no.
    pub fn is_same_program(&self, other: &Who) -> bool {
        match (&self.sandbox, &other.sandbox) {
            (Some((app, _)), Some((other, _))) => app == other,
            (None, None) => self.number.is_some() && self.number == other.number,
            _ => false,
        }
    }
}

/// Who has a window, as the compositor knows it from the connection it draws on.
#[derive(Clone, Debug, PartialEq)]
pub enum Client {
    /// A program in no sandbox, by its process.
    Process(i32),
    /// An app in a sandbox, and which of its running instances.
    Sandbox { app: String, instance: String },
}

impl Client {
    /// The feed's `client`; `None` for one that says too little to be known again.
    pub fn read(told: &Json) -> Option<Client> {
        if let Some(sandbox) = told.get("sandbox") {
            // (Only Flatpak's instances can be found here.)
            sandbox["engine"].as_str().filter(|engine| *engine == "org.flatpak")?;
            let word = |name: &str| sandbox[name].as_str().map(str::to_string);
            return Some(Client::Sandbox { app: word("app")?, instance: word("instance")? });
        }
        told["process"].as_i64().and_then(|n| i32::try_from(n).ok()).filter(|n| *n > 0).map(Client::Process)
    }

    /// Whether a connection is that client's. In a sandbox it is the bus's proxy for that one
    /// running instance that holds it, which is in the instance's own control group, as the app is.
    pub fn is(&self, who: &Who) -> bool {
        match self {
            Client::Process(number) => who.sandbox.is_none() && who.number == Some(*number),
            Client::Sandbox { app, instance } => who.sandbox.as_ref().is_some_and(|(a, i)| a == app && i == instance),
        }
    }
}

impl std::fmt::Display for Client {
    /// For the log: nothing of the window's.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Client::Process(number) => write!(f, "process {number}"),
            Client::Sandbox { app, .. } => write!(f, "{}", kit_system::clean(app, 255).unwrap_or_default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_plain_program_is_never_a_sandboxs_connection() {
        let who = |sandbox| Who { number: Some(12), sandbox };
        assert!(Client::Process(12).is(&who(None)));
        assert!(!Client::Process(12).is(&who(Some(("org.a.B".into(), "7".into())))));
    }

    #[test]
    fn a_client_is_known_by_its_process_or_its_running_instance() {
        assert_eq!(Client::read(&json!({ "process": 12 })), Some(Client::Process(12)));
        let sandbox = json!({ "sandbox": { "engine": "org.flatpak", "app": "org.a.B", "instance": "7" } });
        assert_eq!(Client::read(&sandbox), Some(Client::Sandbox { app: "org.a.B".into(), instance: "7".into() }));
        for no in [
            json!(null),
            json!({}),
            json!({ "process": null }),
            json!({ "process": 0 }),
            json!({ "process": -1 }),
            json!({ "process": 1u64 << 40 }),
            json!({ "process": 12, "sandbox": null }),
            json!({ "sandbox": { "engine": "org.flatpak", "app": "org.a.B", "instance": null } }),
            json!({ "sandbox": { "engine": "org.flatpak", "app": null, "instance": "7" } }),
            json!({ "sandbox": { "engine": "org.other", "app": "org.a.B", "instance": "7" } }),
        ] {
            assert_eq!(Client::read(&no), None, "{no}");
        }
    }
}
