# agentcom

A command line program for messages between agents. [README.md](README.md) describes it. `src/store.rs` is the database, `src/main.rs` the commands and their help, and `tests/cli.rs` runs the real program.

Agents learn the program from its help, so a change to a command updates the help and the README too. Before you finish, run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.

How agents use it is in the repository's own `AGENTS.md`, "Messages between agents". The command installed on a machine is built from this folder by that machine's owner (`README.md`, Install); a change here reaches nobody until it is installed again.
