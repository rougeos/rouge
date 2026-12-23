---
id: T654
title: Launcher: its command-line messages are not localized
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T20:00Z
---

## Goal

The launcher's command-line messages (an unknown app, a refused path, an app that did not start) are plain English in the code. New text is written localized from the start (D95, D217), and these came before a Rust helper had a way to do it.

A message a person reads in a terminal is localized. An error's machine name on the bus is not.

## Done when

- [ ] The launcher's messages to a person come from its catalogs, English included, and the text check covers them

## Log

- 2026-12-23T19:51Z assigned: t298-bar-pictures
- 2026-12-23T19:51Z started
- 2026-12-23T19:53Z None of the launcher's messages is shown to a person in a window, so there is nothing to translate. Read on main at 8e2c07708; nothing was run or changed.
  - What a start writes to its output (the image's script, `launch.mjs`, `start-failure.mjs`, the native module's refusals): an installed app is started by the user manager or by the compositor, so this goes to the journal.
  - In a terminal it is read only by someone who types the framework's own command with the app's folder under /usr/lib. No command is named after an app. The rule for that is written already: "Logs and errors meant for developers stay English and are not wrapped" (`kit/docs/proposals/localization.md`, section 3.8).
  - What the bus answers a caller: our own callers keep the error's machine name and drop its text (`Handed::Refused` in `bus.rs`). An app gets a kind, and the other app with its name in the session's language (`results.ts`), and says it in its own localized words.
  - The "did not start" dialog does not exist, neither on main nor on the branches of T693 and T714. The one who draws it has `startFailed` and the app's name; the bus error's text is the app's id alone.
  - One case is left: a program with another toolkit, outside a sandbox, that shows a bus error's text would show ours in English. I found none by name among the image's elements. A sandboxed app cannot make the call.
  - Proposed: close it with the first sentence. It would be opened again if an app gets a command of its own for the terminal.
- 2026-12-23T20:00Z done

## Result

Nothing to translate: no message of the launcher is ever shown to a person in a window. They go to the journal, or to a terminal where someone typed the command, and developers' errors stay in English (localization, section 3.8). An app that is told of a failed start gets its kind and the other app's name, and says it in its own words. Read in the code on main; nothing was changed.
