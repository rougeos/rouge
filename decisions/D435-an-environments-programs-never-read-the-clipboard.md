---
id: D435
title: A program in a dev environment never reads what was copied by itself; an app with a window pastes after a press
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D247, D432]
specs:
  - specs/05-agent-runtime.md
---

# D435: A program in a dev environment never reads what was copied by itself; an app with a window pastes after a press

A command-line program or a script in a dev environment never gets the contents of the clipboard by asking for them. The person's own paste, in Terminal, always works. An app with a window of its own pastes as every app does: right after a key or a click in it ([D247](D247-an-app-gets-what-was-copied-only-after-a-press.md)).

**Status:** decided on 2026-12-27 by the owner, on task T1031. Nothing of it is built yet: it comes with the environments' helper and with Terminal (T826).

## Context

Command-line tools run in dev environments, never outside a sandbox ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)). The owner asked for a design of "how these dev environments, and the programs within them, should get clipboard access".

An environment has no way of its own to the desktop's clipboard. What is copied travels on the terminal's own line, by a sequence that terminals have long had for it (OSC 52). Copying that way gives nothing of the person's away. Reading does: a program could ask Terminal for what was last copied, which may be a password or a private message from any app.

Programs in one environment are not walled off from each other. So a yes for an editor would also have been a yes for every package installed there, and for a server reached from it.

## Options considered

1. **Ask once for each environment and keep the answer.** The coordinator's recommendation. An editor's own paste key would work after one yes.
2. **Never.** Nothing to answer. An editor's own paste key and scripts that read get nothing.
3. **Always, without asking.** Everything works at once, and any package there can read what was copied.

## Decision and why

The owner chose the second: "Never. Nothing to answer, but such an editor's own paste key and such scripts get nothing.", and added: "Wait... it's fine if it doesn't work for scripts, for graphical apps should still work like other apps, where they can paste after user interaction."

So the line runs between a program that asks through a terminal and an app with a window:

| | Copies | Pastes |
| --- | --- | --- |
| The person, in Terminal | yes | yes |
| A command-line program or a script | yes | never by itself |
| An editor that runs in the terminal (Neovim, tmux) | yes | what the person pastes, and what it keeps itself: its ordinary copy and move, or tmux's last copy |
| An app linked to an environment, such as a graphical editor | yes | yes, right after a press in it (D247) |
| A window that a program in the environment opens itself (later, [D409](D409-apps-and-dev-environments.md)) | yes | the same |

## What it costs

- The paste key of an editor in the terminal, such as Neovim's `"+p`, does not bring what was copied in another app. The person presses the desktop's own paste keys instead.
- Such an editor does not even get back what it sent to the clipboard itself. Tried with Neovim 0.13: `"+yy` and then `"+p` puts nothing back. A person who has set Neovim to use the clipboard for everything, by this way, loses a moved line until they undo it.
- Scripts that call `wl-paste`, `xclip -o` or `pbpaste` get nothing. Our stand-ins by those names say so and end at once.
- Terminal answers a program that asks with an empty text, not with silence: Neovim stands still for ten seconds when nothing answers.
- **The rule is our own Terminal's.** An editor of another maker may have a terminal inside it with rules of its own. VS Code's lets a program read without asking, as far as the desktop gives VS Code the clipboard at that moment.

## What is open

Terminal could keep, for each of its sessions, the last text that a program in that session copied, and give back that and nothing else. It would mend the second point above and never hand out what was copied in another app. But a program on a server, reached from the same session, could read it too. It is settled with Terminal's design, and put to the owner there.

## Links

- Specs: [05-agent-runtime.md](../specs/05-agent-runtime.md)
- [D247](D247-an-app-gets-what-was-copied-only-after-a-press.md), [D432](D432-a-person-links-an-app-and-a-server-in-each-environment.md), [D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)
- Task: T1031
