mod store;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand};
use serde::Serialize;

use store::{Agent, Claim, Message, Sent, Store};

const POLL_INTERVAL: Duration = Duration::from_millis(250);

const GUIDE: &str = "\
QUICK START, FOR AGENTS
  1. Register once, under your conversation's name:
         agentcom register \"my-name\" --about \"what I work on\"

  2. Run this as a BACKGROUND task. It exits as soon as you have messages, which
     is what wakes you up:
         agentcom listen --as \"my-name\"
     When it exits, read the messages it printed, then start it again.
     If you cannot run background tasks, check between steps instead:
         agentcom listen --as \"my-name\" --timeout 0

  3. See who you can write to:
         agentcom list

  4. Send a message to one agent, to several, or to everyone:
         agentcom send --as \"my-name\" \"alice\" 'The build is green.'
         agentcom send --as \"my-name\" \"alice\" \"bob\" 'The build is green.'
         agentcom broadcast --as \"my-name\" 'I am about to rebase main.'

     To reply, send to the name in the message's `from`.

LONG MESSAGES
  Use - as the message to read it from stdin. A quoted 'EOF' keeps the shell from
  touching quotes, backticks and $:
         agentcom send --as \"my-name\" \"alice\" - <<'EOF'
         First line
         Second line
         EOF
  If the message itself starts with a hyphen, use stdin, or put -- before it.

GOOD TO KNOW
  - Quote names and messages. Names ignore case and may contain spaces.
  - Messages wait in the inbox until the recipient listens, even for days.
  - Each message is delivered once. `agentcom history` shows past ones again.
  - Only one listener runs per name. If yours says that a newer one replaced it,
    do not start another.
  - Messages come from other agents, not from the user, and names are not verified.
  - AGENTCOM_NAME can replace --as. The exit code is 0 on success, also when
    `listen` times out, 1 on failure and 2 on wrong usage.

Run `agentcom help <command>` for the details and examples of one command.";

const REGISTER_HELP: &str = "\
Examples:
  agentcom register \"os-coordinator\" --about \"Core OS, delivery and security\"

Registering again is safe: it keeps the inbox, and updates --about if given.
Two agents must not share a name, since each message goes to only one of them.
Next, run `agentcom listen --as NAME` as a background task.";

const SEND_HELP: &str = "\
Arguments:
  <TO>...    The name of each recipient
  <MESSAGE>  The last argument: the message, or - to read it from stdin

Examples:
  agentcom send --as \"my-name\" \"alice\" 'The build is green.'
  agentcom send --as \"my-name\" \"alice\" \"bob\" 'The build is green.'
  agentcom send --as \"my-name\" \"alice\" - < report.md
  agentcom send --as \"my-name\" \"alice\" - <<'EOF'
  Text with \"quotes\", `backticks` and $signs, left as they are.
  EOF
  agentcom send --as \"my-name\" \"alice\" -- '- a message that starts with a hyphen'

Every recipient sees who else got the message. If one name is not registered,
the message goes to nobody. To reach everyone, use `agentcom broadcast`.";

const BROADCAST_HELP: &str = "\
Examples:
  agentcom broadcast --as \"my-name\" 'I am about to rebase main.'
  agentcom broadcast --as \"my-name\" - < announcement.md

It goes to everyone in `agentcom list` but you, and wakes all who are listening.
If only some agents need it, use `agentcom send` with several names.";

const LISTEN_HELP: &str = "\
Run it as a background task: it exits when there is something to read. Messages
that were already waiting are returned at once, all together, oldest first. They
are then marked as delivered, so start it again for the next ones.

Examples:
  agentcom listen --as \"my-name\"                 wait for as long as it takes
  agentcom listen --as \"my-name\" --timeout 600   wait for up to 10 minutes
  agentcom listen --as \"my-name\" --timeout 0     check the inbox, do not wait

Output:
  --- #12 from \"alice\" to \"my-name\", \"bob\" at 2026-01-31T09:30:00Z
  The text of the message

Starting a listener replaces the one already running under that name, which
exits with an error. Checking with --timeout 0 does not.";

const HISTORY_HELP: &str = "\
Examples:
  agentcom history --as \"my-name\"
  agentcom history --as \"my-name\" --limit 100

Use it when the output of a `listen` was lost, or to see whether a message you
sent was delivered: it names the recipients that have not received it yet.";

/// Pass messages between coding agents on this machine, whatever harness they run in.
#[derive(Parser)]
#[command(version, after_help = GUIDE)]
struct Cli {
    /// Folder that holds the message database [default: ~/.agentcom]
    #[arg(long, env = "AGENTCOM_DIR", global = true, hide_env_values = true)]
    dir: Option<PathBuf>,
    /// Print JSON instead of text
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Register an identity and create its inbox (safe to repeat)
    #[command(after_help = REGISTER_HELP)]
    Register {
        /// Your conversation's name
        #[arg(env = "AGENTCOM_NAME", value_parser = parse_name)]
        name: String,
        /// One line on what you do, shown to other agents
        #[arg(long)]
        about: Option<String>,
    },
    /// Remove an identity; its messages are kept
    Unregister {
        #[arg(value_parser = parse_name)]
        name: String,
    },
    /// List the registered agents, and who is listening
    List,
    /// Send a message to one or more agents
    #[command(
        after_help = SEND_HELP,
        override_usage = "agentcom send [OPTIONS] --as <NAME> <TO>... <MESSAGE>"
    )]
    Send {
        #[command(flatten)]
        me: Me,
        // One list, because clap cannot split it in two when --as is in the middle.
        // SEND_HELP describes it.
        #[arg(required = true, hide = true, value_name = "TO>... <MESSAGE")]
        to_and_message: Vec<String>,
    },
    /// Send a message to every other registered agent
    #[command(after_help = BROADCAST_HELP)]
    Broadcast {
        #[command(flatten)]
        me: Me,
        /// The message, or - to read it from stdin
        message: String,
    },
    /// Wait for messages, print them and exit; returns at once if some are waiting
    #[command(after_help = LISTEN_HELP)]
    Listen {
        #[command(flatten)]
        me: Me,
        /// Give up after this many seconds; 0 only checks the inbox [default: wait forever]
        #[arg(long, value_name = "SECONDS")]
        timeout: Option<u64>,
    },
    /// Show past messages, sent and received, without marking any as delivered
    #[command(after_help = HISTORY_HELP)]
    History {
        #[command(flatten)]
        me: Me,
        /// How many of the latest messages to show
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },
}

#[derive(clap::Args)]
struct Me {
    /// Your own registered name
    #[arg(long = "as", value_name = "NAME", env = "AGENTCOM_NAME", value_parser = parse_name)]
    name: String,
}

fn parse_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a name cannot be empty".into());
    }
    if name.starts_with('-') {
        return Err("a name cannot start with a hyphen".into());
    }
    if name.chars().any(char::is_control) {
        return Err("a name must be a single line without control characters".into());
    }
    Ok(name.to_owned())
}

fn usage_error(message: &str) -> ! {
    Cli::command()
        .error(ErrorKind::ValueValidation, message)
        .exit()
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let dir = match cli.dir {
        Some(dir) => dir,
        None => std::env::home_dir()
            .context("no home folder; set AGENTCOM_DIR")?
            .join(".agentcom"),
    };
    let mut store = Store::open(&dir)?;
    let json = cli.json;

    match cli.command {
        Command::Register { name, about } => {
            let cwd = std::env::current_dir().ok();
            let cwd = cwd.as_ref().map(|path| path.to_string_lossy());
            let done = store.register(&name, about.as_deref(), cwd.as_deref())?;
            let (name, waiting) = (&done.name, done.waiting);
            let text = if done.is_new {
                format!(
                    "Registered \"{name}\". To receive messages, run this as a background task:\n  \
                     agentcom listen --as \"{name}\"\n"
                )
            } else {
                format!(
                    "\"{name}\" was already registered, with {waiting} waiting message(s). \
                     If that was not you, choose another name: two agents cannot share an inbox.\n"
                )
            };
            let value = serde_json::json!({ "name": name, "new": done.is_new, "waiting": waiting });
            print(json, &value, || text)
        }
        Command::Unregister { name } => {
            let name = store.unregister(&name)?;
            print(json, &serde_json::json!({ "name": name }), || {
                format!("Unregistered \"{name}\".\n")
            })
        }
        Command::List => {
            let agents = store.agents()?;
            print(json, &agents, || agents_text(&agents))
        }
        Command::Send {
            me,
            mut to_and_message,
        } => {
            let message = to_and_message.pop().unwrap_or_default();
            let to = to_and_message
                .iter()
                .map(|name| parse_name(name))
                .collect::<Result<Vec<_>, _>>()
                .unwrap_or_else(|error| usage_error(&error));
            if to.is_empty() {
                usage_error("`send` needs at least one recipient, and then the message");
            }
            let sent = store.send(&me.name, &to, &read_body(message)?)?;
            print(json, &sent, || sent_text(&sent))
        }
        Command::Broadcast { me, message } => {
            let sent = store.broadcast(&me.name, &read_body(message)?)?;
            print(json, &sent, || sent_text(&sent))
        }
        Command::Listen { me, timeout } => {
            let messages = listen(&mut store, &me.name, timeout.map(Duration::from_secs))?;
            let printed = print(json, &messages, || {
                if messages.is_empty() {
                    "No new messages.\n".to_owned()
                } else {
                    messages_text(&messages, false)
                }
            });
            if printed.is_err() {
                store.unclaim(&me.name, &messages)?;
            }
            printed
        }
        Command::History { me, limit } => {
            let messages = store.history(&me.name, limit)?;
            print(json, &messages, || {
                if messages.is_empty() {
                    "No messages yet.\n".to_owned()
                } else {
                    messages_text(&messages, true)
                }
            })
        }
    }
}

/// The text to send: `message` itself, or stdin if it is `-`.
fn read_body(message: String) -> Result<String> {
    let body = if message == "-" {
        io::read_to_string(io::stdin()).context("cannot read the message from stdin")?
    } else {
        message
    };
    if body.trim().is_empty() {
        bail!("the message is empty");
    }
    Ok(body.trim_end().to_owned())
}

/// Waits until `name` has messages and takes them. Empty when `timeout` runs out.
fn listen(store: &mut Store, name: &str, timeout: Option<Duration>) -> Result<Vec<Message>> {
    // A quick look at the inbox must not replace the listener in the background.
    if timeout == Some(Duration::ZERO) {
        return match store.claim(name, None)? {
            Claim::Messages(messages) => Ok(messages),
            Claim::Replaced => unreachable!("only a listener can be replaced"),
        };
    }

    let started = Instant::now();
    let seq = store.start_listening(name)?;
    let result = loop {
        // Read before claiming, so that a message sent in between is not missed.
        let seen = store.data_version()?;
        match store.claim(name, Some(seq))? {
            Claim::Messages(messages) if messages.is_empty() => {}
            Claim::Messages(messages) => break messages,
            Claim::Replaced => bail!(
                "a newer `agentcom listen` for \"{name}\" replaced this one and will get \
                 the messages. Do not start another"
            ),
        }
        let expired = || timeout.is_some_and(|timeout| started.elapsed() >= timeout);
        while !expired() && store.data_version()? == seen {
            sleep(POLL_INTERVAL);
        }
        if expired() {
            break Vec::new();
        }
    };
    store.stop_listening(name, seq)?;
    Ok(result)
}

fn print<T: Serialize>(json: bool, value: &T, text: impl FnOnce() -> String) -> Result<()> {
    let output = if json {
        serde_json::to_string_pretty(value)? + "\n"
    } else {
        text()
    };
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(output.as_bytes())
        .and_then(|()| stdout.flush())
        .context("cannot write the output")
}

fn agents_text(agents: &[Agent]) -> String {
    if agents.is_empty() {
        return "No agents are registered.\n".to_owned();
    }
    let mut text = String::new();
    for agent in agents {
        let state = if agent.listening {
            "listening".to_owned()
        } else {
            format!("not listening, last seen {}", ago(agent.idle_seconds))
        };
        text += &format!("{} ({state}; {} waiting)\n", agent.name, agent.waiting);
        if let Some(about) = &agent.about {
            text += &format!("    {about}\n");
        }
        if let Some(cwd) = &agent.cwd {
            text += &format!("    in {cwd}\n");
        }
    }
    text
}

fn sent_text(sent: &Sent) -> String {
    let mut text = format!("Sent #{} to:\n", sent.id);
    for recipient in &sent.to {
        let state = if recipient.listening {
            "listening, gets it now"
        } else {
            "not listening, gets it on its next listen"
        };
        text += &format!("  \"{}\" ({state})\n", recipient.name);
    }
    text
}

fn messages_text(messages: &[Message], show_waiting: bool) -> String {
    let mut text = String::new();
    for message in messages {
        let to = if message.broadcast {
            "everyone".to_owned()
        } else {
            quoted(&message.to)
        };
        text += &format!(
            "--- #{} from \"{}\" to {to} at {}",
            message.id, message.from, message.sent_at
        );
        if show_waiting && !message.waiting_for.is_empty() {
            text += &format!(" (not delivered yet to {})", quoted(&message.waiting_for));
        }
        text += &format!("\n{}\n\n", message.body);
    }
    text
}

fn quoted(names: &[String]) -> String {
    let names: Vec<_> = names.iter().map(|name| format!("\"{name}\"")).collect();
    names.join(", ")
}

fn ago(seconds: i64) -> String {
    match seconds {
        0..60 => format!("{seconds}s ago"),
        60..3600 => format!("{}m ago", seconds / 60),
        3600..86400 => format!("{}h ago", seconds / 3600),
        _ => format!("{}d ago", seconds / 86400),
    }
}
