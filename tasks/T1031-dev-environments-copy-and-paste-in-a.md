---
id: T1031
title: Dev environments: copy and paste in a terminal, without a tool that hangs
status: in-progress
owner: t448-resize-corners
area: os
created: 2026-12-23
updated: 2026-12-26T10:13Z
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

## Log

- 2026-12-26T10:09Z The owner's words, 2026-12-26, answering T1008: "We WILL NOT allow programs outside of a sandbox. [...] We will allow terminals to run command line tools in dev environments. Think about how these dev environments, and the programs within them, should get clipboard access."
  - The desktop's agent on T1008 writes the design page for it, for kit/docs/proposals/. What the base has to do for it stays with this task.
  - What the base gives as ground: an environment has no way of its own to the desktop's clipboard, and no display socket unless a person asks for windows from it. What is copied goes through the window the person works in.
- 2026-12-26T10:09Z assigned: t448-resize-corners
- 2026-12-26T10:09Z started
- 2026-12-26T10:13Z started
- 2026-12-26T10:13Z Tried with a stand-in for Terminal in the Linux machine, with no Wayland socket at all (Neovim 0.13, tmux 3.8, wl-clipboard 2.2.1). Not yet in a real container.
  - Neovim and tmux copy and paste as they are, through the terminal's own sequence (OSC 52). Nothing had to be set up.
  - When the terminal refuses in silence, Neovim waits 10 seconds. When it answers with nothing, Neovim goes on at once.
  - The real wl-copy, wl-paste and xclip fail within 0.1 s with a message. None hangs.
  - Small stand-ins by those names copy and paste in a script, in tmux and from inside an editor. With no terminal at all they fail at once and say so.
  - Next: the same in a rootless container on our image, with an older distribution's Neovim and tmux; then the page.
