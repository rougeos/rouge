---
id: T1031
title: Dev environments: copy and paste in a terminal, without a tool that hangs
status: in-progress
owner: t448-resize-corners
area: os
created: 2026-12-23
updated: 2026-12-30T15:59Z
blocked: Waits for the environments' second piece on main (image 29) and for sessions (T2354), then tried in a real environment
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

## Choice

May a program in a dev environment read what you last copied, when you have not pasted it yourself?

Your own copy and paste in Terminal always work. As proposed, programs there may also copy without asking. This is only about a program that reads by itself, such as an editor with a paste key of its own, or a script.

What you copied may be a password or a private message, from any app. A yes for your editor is also a yes for every package installed in that environment. Whatever you choose, it works only in the session you are typing in, right after you press a key, and never for what a password manager marked as a password.

iTerm2 and Ghostty ask, Windows Terminal does not allow it, and VS Code allows it without asking.

Nothing is built yet.

1. Ask me once for each environment, and keep the answer: "Let programs in work read what you copy?" It can be changed in Settings. The cost is one question.
2. Never. Nothing to answer, but such an editor's own paste key and such scripts get nothing.
3. Always, without asking. Everything works at once, and any package there can read what you copied while you type.

Lean: 1

## Answer

- 2026-12-27T02:11Z option 2: Never. Nothing to answer, but such an editor's own paste key and such scripts get nothing.; Wait... it's fine if it doesn't work for scripts, for graphical apps should still work like other apps, where they can paste after user interaction.

## Done when

- [x] What copies and pastes in a dev environment is chosen: Terminal's own way, the protocol by name, or another
- [x] Tried in a real dev environment: Neovim, tmux and a script copy and paste, and none of them hangs when it cannot
- [x] A dev environment with no wish for windows has no Wayland socket, or the reason it has one is written down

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
- 2026-12-26T10:37Z The page is written, for both coordinators to read before the owner: `kit/docs/proposals/dev-environment-clipboard.md`, on `kit/t1031-clipboard` at ca629ebd5. Only text; nothing is built.
  - An environment gets no way of its own to the desktop's clipboard. What is copied goes through Terminal or a linked app, on the terminal's own line.
  - Small programs of ours by the names scripts call (wl-copy, pbcopy and others) are shown in every environment.
  - One question for the owner: may a program there read what was last copied when the person did not paste it? The page recommends asking once for each environment.
  - Tried in rootless containers on our aarch64 image (Podman 6.2.1; Ubuntu 24.04 and Debian 13), with a stand-in for Terminal and for wl-copy and wl-paste:
  - A script copies and pastes, in tmux too. With no terminal, copying uses the one of the program that started it, and pasting fails at once with a message. Nothing hung.
  - Older editors do less: Neovim 0.9.5 copies only inside tmux, and 0.10.4 by itself only over SSH. In the tmux of both, Neovim pastes tmux's last copy, not the desktop's.
  - The virtual machine used for it is removed.
  - Not tried: a Terminal of ours, an editor's own window, x86_64, and stand-ins for xclip, xsel, pbcopy and pbpaste.
- 2026-12-26T10:45Z The OS coordinator accepted the page from the base's side, with four points. They are in it now, at 6a387f600.
  - Where our tools are put was tried in four distributions on our image. A folder put first in the path is lost in Debian's login shells and under sudo.
  - Each tool as a file of its own in /usr/local/bin holds: bash, sh, zsh and fish as login shells and sudo found ours first in Ubuntu 24.04, Debian 13, Fedora 43 and Alpine 3.21.
  - A command run by su -, and sudo inside tmux, copy nothing and end with a message.
  - The owner's question is written and goes to the inbox once both coordinators have read it.
- 2026-12-26T10:49Z asked: May a program in a dev environment read what you last copied, when you have not pasted it yourself? Your own copy and paste in Terminal always work. As proposed, programs there may also copy without asking. This is only about a program that reads by itself, such as an editor with a paste key of its own, or a script. What you copied may be a password or a private message, from any app. A yes for your editor is also a yes for every package installed in that environment. Whatever you choose, it works only in the session you are typing in, right after you press a key, and never for what a password manager marked as a password. iTerm2 and Ghostty ask, Windows Terminal does not allow it, and VS Code allows it without asking. Nothing is built yet. (1: Ask me once for each environment, and keep the answer: "Let programs in work read what you copy?" It can be changed in Settings. The cost is one question.; 2: Never. Nothing to answer, but such an editor's own paste key and such scripts get nothing.; 3: Always, without asking. Everything works at once, and any package there can read what you copied while you type.)
- 2026-12-27T02:11Z answered: option 2 (Never. Nothing to answer, but such an editor's own paste key and such scripts get nothing.); Wait... it's fine if it doesn't work for scripts, for graphical apps should still work like other apps, where they can paste after user interaction.
- 2026-12-27T02:12Z The owner chose "never", and added: "Wait... it's fine if it doesn't work for scripts, for graphical apps should still work like other apps, where they can paste after user interaction." Recorded as D435.
  - The person's own paste in Terminal always works, and programs may copy.
  - A program or a script that asks for what was copied gets nothing, at once and never in silence, because Neovim waits ten seconds for an answer that does not come.
  - An app with a window pastes as every app does, right after a press in it (D247): one that is linked to the environment, and later a window opened from inside it.
  - The page on the desktop's branch changes with it: no question, no switch in Settings, and the reading half of our small tools ends with a message.
- 2026-12-27T02:12Z checked: What copies and pastes in a dev environment is chosen: Terminal's own way, the protocol by name, or another
- 2026-12-27T02:15Z The owner has answered: option 2, never (D435). In the owner's words: "Wait... it's fine if it doesn't work for scripts, for graphical apps should still work like other apps, where they can paste after user interaction."
  - In Terminal: the person's own paste always works, programs may copy, and a program that asks for what was copied gets an empty answer at once.
  - An app with a window: the rule of every app (D247), for a linked app and later for a window opened from inside an environment.
  - Next: the page is brought in line, on kit/t1031-never.
  - Tried now with a stand-in for Terminal (Neovim 0.13): an editor whose settings send every copy to the desktop cannot put back its own copy when the answer is empty. A line it moves (dd, then p) is gone from the document. With Neovim's own defaults the same move works.
  - A way out, tried with the stand-in and for the coordinators to judge: Terminal gives a session back only what a program in that same session copied last.
- 2026-12-27T02:20Z The page is in line with D435, on kit/t1031-never, for the desktop's coordinator to land. Text only.
  - It leaves one point open, for the coordinators to judge: whether Terminal gives a session back what a program in that same session copied last. Without it, Neovim with one common way of setup loses a line that is only moved; undo brings it back. Inside tmux the cases tried were right.
  - A copied picture does not reach a command-line agent either. How a person gives it one belongs to Terminal's design.
- 2026-12-27T02:20Z blocked: The choice is made (D435) and the page is written. The other two items wait for the environments' helper (T826) and for Terminal. Nothing to build here until then.
- 2026-12-27T02:20Z A correction to the entry before the last: I called that way of setting up Neovim common. How many people use it was not looked at. It is clipboard=unnamedplus with OSC 52 chosen by hand.
- 2026-12-27T02:20Z A row of D435 is corrected: an editor in the terminal gets back what it keeps itself, not what it sent to the clipboard. Tried with Neovim 0.13.
  - Open, for Terminal's design and then for the owner: whether Terminal gives a session back the last text that a program in that same session copied.
- 2026-12-27T02:24Z The page is on main: a program in an environment may copy, and never reads what was copied by asking for it. The one open point, an editor that puts back its own copy, is put to the owner with Terminal's design.
- 2026-12-28T19:17Z The design of dev environments (T826) is done and on main (specs/43). What is left here is built with its first piece.
- 2026-12-29T18:21Z blocked: Waits for the environments' second piece on main (image 29) and for sessions (T2354), then tried in a real environment
- 2026-12-30T14:40Z started
- 2026-12-30T14:43Z Began the trial in a real environment on image 31, on a hosted x86_64 machine: distribution tools, a session as Terminal would attach to it, and a look for any display socket from inside.
- 2026-12-30T15:24Z Tried in real environments on image 31 (x86_64), Fedora and Debian, with a stand-in for Terminal on the sessions' socket.
  - wl-copy, wl-paste, xclip and xsel fail in milliseconds with a message, also with display variables set by hand. A script's OSC 52 copy reaches the terminal.
  - Neovim 0.11 copies; its paste from the desktop says at once that there is nothing, given an empty answer, and stands about 10 s if the terminal is silent.
  - Neovim 0.10 outside tmux says at once that it has no clipboard. tmux copies, and its default drops a program's own OSC 52.
  - The person's paste worked. Not tried: a Terminal of ours, a linked graphical app, arm64 image.
- 2026-12-30T15:24Z An environment has no display or bus socket and no variable naming one: no environment can ask for windows yet. Seen from inside on the image; row EE40 holds it (green, and seen red with a socket planted, on arm64), on base/env-clipboard at 563fd50d9b.
- 2026-12-30T15:24Z checked: Tried in a real dev environment: Neovim, tmux and a script copy and paste, and none of them hangs when it cannot
- 2026-12-30T15:24Z checked: A dev environment with no wish for windows has no Wayland socket, or the reason it has one is written down
- 2026-12-30T15:24Z Read by the coordinator and accepted for image 33.
  - In real environments (Fedora, Debian) on image 31: a program may copy, no program reads what was copied, and nothing hangs when the terminal answers. The clipboard tools that want a display fail within 3 ms with a message.
  - An environment has no socket of the desktop's; a new test holds that.
  - The Terminal app's part (answer a read at once with nothing) is with the apps coordinator.
- 2026-12-30T15:35Z The row is EE41 beside the other new environment rows. The whole environments series passed on arm64 with the three joined; the installed Terminal's row is skipped there, as it needs the image.
- 2026-12-30T15:59Z In image 33, whose full run goes since 16:01Z (52786450312).
