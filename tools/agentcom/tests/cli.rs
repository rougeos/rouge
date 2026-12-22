//! Runs the real program, each test against its own database.

use std::io::Write;
use std::process::{Child, Command, Output, Stdio};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;

struct World(TempDir);

impl World {
    fn new(agents: &[&str]) -> Self {
        let world = World(tempfile::tempdir().unwrap());
        for agent in agents {
            world.ok(&["register", agent]);
        }
        world
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_agentcom"));
        command
            .args(args)
            .env("AGENTCOM_DIR", self.0.path())
            .env_remove("AGENTCOM_NAME")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
        String::from_utf8(output.stdout).unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&self.ok(&[&["--json"], args].concat())).unwrap()
    }

    fn check(&self, name: &str) -> Vec<String> {
        bodies(&self.json(&["listen", "--as", name, "--timeout", "0"]))
    }

    fn is_listening(&self, name: &str) -> bool {
        let agents = self.json(&["list"]);
        let mut agents = agents.as_array().unwrap().iter();
        agents.any(|agent| agent["name"] == name && agent["listening"] == true)
    }

    /// Starts a background listener, and returns once it is the current one.
    fn listen(&self, name: &str) -> Child {
        let child = self
            .command(&["--json", "listen", "--as", name])
            .spawn()
            .unwrap();
        wait_until(|| self.is_listening(name));
        child
    }
}

fn wait_until(condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(started.elapsed() < Duration::from_secs(10), "timed out");
        sleep(Duration::from_millis(10));
    }
}

fn finish(mut child: Child) -> Output {
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(10) {
            child.kill().unwrap();
            panic!("the listener did not return");
        }
        sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn bodies(messages: &Value) -> Vec<String> {
    let messages = messages.as_array().unwrap().iter();
    messages
        .map(|message| message["body"].as_str().unwrap().to_owned())
        .collect()
}

fn names(value: &Value) -> Vec<&str> {
    let names = value.as_array().unwrap().iter();
    names.map(|name| name.as_str().unwrap()).collect()
}

#[test]
fn a_message_can_have_several_recipients() {
    let world = World::new(&["a", "b", "c", "d"]);
    let listener = world.listen("b");
    let sent = world.json(&["send", "--as", "a", "b", "C", "c", "hello"]);
    assert_eq!(sent["to"].as_array().unwrap().len(), 2);

    let got: Value = serde_json::from_slice(&finish(listener).stdout).unwrap();
    assert_eq!(bodies(&got), ["hello"]);
    assert_eq!(names(&got[0]["to"]), ["b", "c"]);

    // One recipient reading it does not deliver it to the other.
    let history = world.json(&["history", "--as", "a"]);
    assert_eq!(bodies(&history), ["hello"]);
    assert_eq!(names(&history[0]["waiting_for"]), ["c"]);
    assert_eq!(world.check("c"), ["hello"]);
    assert!(world.check("d").is_empty());
}

#[test]
fn options_can_stand_anywhere() {
    let world = World::new(&["a", "b", "c"]);
    world.ok(&["send", "b", "--as", "a", "c", "one"]);
    world.ok(&["send", "b", "c", "two", "--as", "a"]);
    world.ok(&["broadcast", "three", "--as", "a"]);
    assert_eq!(world.check("b"), ["one", "two", "three"]);
    assert_eq!(world.check("c"), ["one", "two", "three"]);

    let output = world.run(&["send", "--as", "a", "only one argument"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("at least one recipient"));
}

#[test]
fn one_unknown_recipient_stops_the_whole_message() {
    let world = World::new(&["a", "b"]);
    let output = world.run(&["send", "--as", "a", "b", "nobody", "hello"]);
    assert!(!output.status.success());
    assert!(world.check("b").is_empty());
    assert!(bodies(&world.json(&["history", "--as", "a"])).is_empty());
}

#[test]
fn a_broadcast_reaches_everyone_but_the_sender() {
    let world = World::new(&["a"]);
    assert!(
        !world
            .run(&["broadcast", "--as", "a", "hi"])
            .status
            .success()
    );

    world.ok(&["register", "b"]);
    world.ok(&["register", "c"]);
    let listener = world.listen("b");
    world.ok(&["broadcast", "--as", "A", "--", "- hello"]);
    let got: Value = serde_json::from_slice(&finish(listener).stdout).unwrap();
    assert_eq!(bodies(&got), ["- hello"]);
    assert_eq!(got[0]["broadcast"], true);
    assert_eq!(world.check("c"), ["- hello"]);
    assert!(world.check("a").is_empty());
}

#[test]
fn waiting_messages_are_returned_at_once_and_only_once() {
    let world = World::new(&["os-coordinator", "Fix the login bug"]);
    world.ok(&["send", "--as", "os-coordinator", "fix the LOGIN bug", "one"]);
    world.ok(&["send", "Fix the login bug", "two", "--as", "os-coordinator"]);

    let got = world.json(&["listen", "--as", "Fix the login bug"]);
    assert_eq!(bodies(&got), ["one", "two"]);
    assert_eq!(got[0]["from"], "os-coordinator");
    assert_eq!(names(&got[0]["to"]), ["Fix the login bug"]);
    assert!(world.check("Fix the login bug").is_empty());

    let history = world.json(&["history", "--as", "Fix the login bug"]);
    assert_eq!(bodies(&history), ["one", "two"]);
}

#[test]
fn a_listener_wakes_up_when_a_message_arrives() {
    let world = World::new(&["a", "b"]);
    let listener = world.listen("b");
    let sent = world.json(&["send", "--as", "a", "b", "hello"]);
    assert_eq!(sent["to"][0]["listening"], true);

    let output = finish(listener);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        bodies(&serde_json::from_slice(&output.stdout).unwrap()),
        ["hello"]
    );
    assert!(!world.is_listening("b"));
}

#[test]
fn a_newer_listener_replaces_an_older_one() {
    let world = World::new(&["a", "b"]);
    let old = world.listen("b");
    let new = world
        .command(&["--json", "listen", "--as", "b"])
        .spawn()
        .unwrap();

    let output = finish(old);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("replaced this one"));

    world.ok(&["send", "--as", "a", "b", "hello"]);
    let output = finish(new);
    assert_eq!(
        bodies(&serde_json::from_slice(&output.stdout).unwrap()),
        ["hello"]
    );
}

#[test]
fn checking_the_inbox_leaves_the_listener_running() {
    let world = World::new(&["a", "b"]);
    let listener = world.listen("b");
    assert!(world.check("b").is_empty());
    world.ok(&["send", "--as", "a", "b", "hello"]);
    assert!(finish(listener).status.success());
}

#[test]
fn a_killed_listener_loses_nothing() {
    let world = World::new(&["a", "b"]);
    let mut listener = world.listen("b");
    listener.kill().unwrap();
    listener.wait().unwrap();
    assert!(!world.is_listening("b"));
    world.ok(&["send", "--as", "a", "b", "hello"]);
    assert_eq!(world.check("b"), ["hello"]);
}

#[test]
fn messages_that_cannot_be_printed_go_back_to_the_inbox() {
    let world = World::new(&["a", "b"]);
    let mut listener = world.listen("b");
    // The harness goes away, and leaves a broken pipe.
    drop(listener.stdout.take());
    world.ok(&["send", "--as", "a", "b", "hello"]);
    let status = finish(listener).status;
    assert!(!status.success());
    assert_eq!(world.check("b"), ["hello"]);
}

#[test]
fn a_timeout_returns_no_messages() {
    let world = World::new(&["a"]);
    let got = world.json(&["listen", "--as", "a", "--timeout", "1"]);
    assert!(bodies(&got).is_empty());
    assert!(!world.is_listening("a"));
}

#[test]
fn bodies_survive_unchanged() {
    let world = World::new(&["a", "b"]);
    let body = "line one\n\n  `$(echo no)` \"quoted\" 'too' \u{1f980}";
    let mut send = world
        .command(&["send", "--as", "a", "b", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = send.stdin.take().unwrap();
    stdin.write_all(body.as_bytes()).unwrap();
    drop(stdin);
    assert!(send.wait().unwrap().success());
    world.ok(&["send", "--as", "a", "b", "--", "- a list item"]);
    world.ok(&["send", "b", "--as", "a", "options in the middle"]);
    world.ok(&["send", "b", "--as", "a", "--", "--json is an option"]);
    // Without the --, it is taken for an option, and nothing is sent.
    let refused = world.run(&["send", "--as", "a", "b", "- a list item"]);
    assert!(stderr(&refused).contains("unexpected argument"));
    assert_eq!(
        world.check("b"),
        [
            body,
            "- a list item",
            "options in the middle",
            "--json is an option"
        ]
    );
}

#[test]
fn unknown_names_are_refused() {
    let world = World::new(&["a"]);
    for args in [
        &["send", "--as", "a", "nobody", "hi"][..],
        &["send", "--as", "nobody", "a", "hi"],
        &["listen", "--as", "nobody"],
    ] {
        let output = world.run(args);
        assert!(!output.status.success());
        assert!(stderr(&output).contains("no agent is registered as \"nobody\""));
    }
    assert!(world.check("a").is_empty());
}

#[test]
fn registering_again_keeps_the_inbox() {
    let world = World::new(&["a", "b"]);
    world.ok(&["register", "b", "--about", "builds things"]);
    world.ok(&["send", "--as", "a", "b", "hello"]);
    let again = world.json(&["register", "b"]);
    assert_eq!(again["new"], false);
    assert_eq!(again["waiting"], 1);
    let agents = world.json(&["list"]);
    let mut agents = agents.as_array().unwrap().iter();
    assert!(agents.any(|agent| agent["about"] == "builds things"));
}

#[test]
fn unregistering_ends_the_listener() {
    let world = World::new(&["a"]);
    let listener = world.listen("a");
    world.ok(&["unregister", "a"]);
    assert!(!finish(listener).status.success());
    assert_eq!(world.ok(&["list"]), "No agents are registered.\n");
}

/// Also covers many processes creating the database at the same moment.
#[test]
fn concurrent_senders_lose_and_duplicate_nothing() {
    const SENDERS: usize = 8;
    const EACH: usize = 10;
    let world = World::new(&[]);
    let mut got = Vec::new();
    thread::scope(|scope| {
        for sender in 0..SENDERS {
            let world = &world;
            scope.spawn(move || {
                let name = format!("sender-{sender}");
                world.ok(&["register", "inbox"]);
                world.ok(&["register", &name]);
                for n in 0..EACH {
                    world.ok(&["send", "--as", &name, "inbox", &format!("{sender}-{n}")]);
                }
            });
        }
        wait_until(|| world.run(&["history", "--as", "inbox"]).status.success());
        while got.len() < SENDERS * EACH {
            let batch = bodies(&world.json(&["listen", "--as", "inbox", "--timeout", "10"]));
            assert!(!batch.is_empty(), "only {} messages arrived", got.len());
            got.extend(batch);
        }
    });
    got.sort();
    let mut expected: Vec<_> = (0..SENDERS)
        .flat_map(|sender| (0..EACH).map(move |n| format!("{sender}-{n}")))
        .collect();
    expected.sort();
    assert_eq!(got, expected);
}
