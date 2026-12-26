---
id: T1031
title: Dev environments: copy and paste in a terminal, without a tool that hangs
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T20:41Z
---

## Goal

Copy and paste work in a terminal that is open in a dev environment, and no command-line tool ever hangs an editor there.

Why it needs an answer of its own:

- In the product, Terminal opens into a dev environment, never into the main system (D502, spec 05 section 4).
- Spec 05 plans to mark the windows' connection of a container as a sandbox. T1008 lets wl-copy and wl-paste work with no window, but for programs in no sandbox only.
- So T1008 repairs the tools in development images, and does not repair them in a dev environment.

What was measured (T1008, by hand, with a connection marked as a sandbox; wl-clipboard 2.2.1, Neovim 0.13):

- wl-copy waits behind with a window of one point, and copies nothing until the person goes to that window.
- wl-paste waits the same way, for good. Neovim's "+p waits with it and no longer answers.
- Both ignore being asked to close.
- With no Wayland socket to connect to, both tools fail within 0.01 s with a message, and Neovim goes on.

A proposal, not tried:

- A dev environment gets no Wayland socket unless the person asks for windows from it. The tools then fail at once instead of hanging.
- Terminal carries copy and paste itself, through the terminal's own escape sequence for it (OSC 52). Editors and tmux can use that without wl-copy.
- Reading is more than copying: with that sequence, a program in the environment could ask Terminal for what was last copied. What the person is asked, if anything, is the owner's.

Another way: offer the protocol to dev environments by name. That would give every program in them what is copied, at any time, so it is the owner's to choose.

Terminal's side is the apps coordinator's; the socket and the mark are the base's. T826 (how a person links an app to a dev environment) touches the same ground.

## Done when

- [ ] What copies and pastes in a dev environment is chosen: Terminal's own way, the protocol by name, or another
- [ ] Tried in a real dev environment: Neovim, tmux and a script copy and paste, and none of them hangs when it cannot
- [ ] A dev environment with no wish for windows has no Wayland socket, or the reason it has one is written down
