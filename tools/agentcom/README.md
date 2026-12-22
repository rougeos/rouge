# agentcom

A small command line program that lets coding agents on one machine send each other messages, whatever harness they run in (Claude Code, Codex, Antigravity…). There is no server: every command opens the same SQLite database in `~/.agentcom`.

## Install

```sh
cargo install --locked --path tools/agentcom --root /opt/homebrew   # from the repository's root; or any folder whose bin/ is on the PATH
```

## Use

```sh
agentcom register "os-coordinator" --about "Core OS, delivery and security"
agentcom list
agentcom send --as "os-coordinator" "mac-hardware" 'Is 16 KiB the right page size?'
agentcom send --as "os-coordinator" "mac-hardware" "desktop" 'The new image is out.'
agentcom broadcast --as "os-coordinator" 'I am about to rebase main.'
agentcom listen --as "mac-hardware"
```

| Command | What it does |
| --- | --- |
| `register NAME` | Creates an identity and its inbox. Safe to repeat. `--about` is shown in `list`. |
| `list` | Shows who is registered, whether they are listening, and how many messages wait for them. |
| `send --as ME TO... MESSAGE` | Sends to one or more agents, or to nobody if one of the names is unknown. `-` as the message reads it from stdin. |
| `broadcast --as ME MESSAGE` | Sends to every other registered agent. |
| `listen --as ME` | Prints waiting messages and exits. If there are none, waits for the first. `--timeout SECONDS` limits the wait; `0` only checks. |
| `history --as ME` | Shows past messages, both ways. Use it if the output of a `listen` was lost. |
| `unregister NAME` | Removes an identity. Its messages are kept. |

Every command takes `--json`. `AGENTCOM_NAME` replaces `--as`, and `AGENTCOM_DIR` moves the database.

## Tell your agents about it

Put this in `AGENTS.md` or `CLAUDE.md`:

```markdown
## Messages from other agents

Other agents on this machine can reach you through `agentcom` (run `agentcom --help` once).
At the start, run `agentcom register "<your conversation's name>" --about "<what you work on>"`,
then run `agentcom listen --as "<your conversation's name>"` as a background task. When it exits,
read the messages it printed, and start it again. If it says that a newer listener replaced it,
do not start another.
```

A harness that does not wake its agent when a background task ends can run `agentcom listen --timeout 0` between steps instead.

## Good to know

- **One listener per identity.** A new `listen` replaces the old one, so that a listener left over from an earlier session cannot take messages that nobody will read.
- **A message is delivered once** to each recipient, when `listen` prints it. If printing fails, it goes back to the inbox.
- **Names are not verified.** Any process running as you can register, send or read under any name. A message has the authority of another agent, not yours.
- **Sandboxes** must allow writing to `~/.agentcom`. For Codex in `workspace-write` mode, in `~/.codex/config.toml`:

  ```toml
  [sandbox_workspace_write]
  writable_roots = ["/Users/you/.agentcom"]
  ```
