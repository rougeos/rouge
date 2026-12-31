---
id: T2819
title: Terminal: a terminal that no view shows is ended
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:49Z
parent: T2721
---

## Goal

An app gets a terminal with useTerminal. When that component goes away without its handle ever having been shown in a TerminalView, the terminal and its thread stay until the app ends, since the hook has no end of its own.

Terminal will make many of them: tabs, split panes and sessions that are kept while not shown. So it must be said who ends a terminal, and when.

## Done when

- [x] It is written down when a terminal ends: with its hook, with a call of the app's, or both, and what happens to one that is kept while no view shows it
- [x] A handle that was never shown frees its terminal and its thread, with a check that is red without it
- [x] A session kept in the background keeps its screen, and Apps has said that this fits tabs and split panes (T507)

## Log

- 2026-12-30T23:08Z Apps needs one terminal per pane. Its useTerminal hook can live in the pane’s controller while a tab or session is hidden. Switching tabs or rearranging a split may remove the view. Keep the screen, scroll position and incoming output while that hook lives.
  - Drop focus, pending keystrokes, old resize callbacks and clipboard access as soon as the view goes away. A hidden pane must not resize to zero. On return show output received while hidden.
  - When the owning hook goes away, release the engine and thread even if a view never appeared. Settle pending writes. No extra release call should be required.
  - The environment owns the shell. Closing the window detaches the connection. Reopening restores it by session ID and replays history before taking input. Releasing a local terminal must never end that shell.
- 2026-12-30T23:08Z Settled by the coordinator, from what Apps needs: a terminal lives as long as the useTerminal hook that made it, not as long as its view.
  - The view only shows it: it can go and come back, and the screen, the scroll position and output that came meanwhile are there.
  - No call to end it is added; the hook's cleanup does it, for a handle that was never shown too.
  - An agent takes it on kit/t2819-terminal-life, which joins T2721's second round and T2815.
- 2026-12-30T23:10Z started
- 2026-12-30T23:10Z Merged T2815 into the branch. Read the code: a native terminal opens at the handle's first write, reset, goLive, size or action, and only a view's going closes it.
- 2026-12-30T23:12Z Change written: the hook ends the terminal, the view only shows it; core gets set_view. Committed and pushed; hosted checks next.
- 2026-12-30T23:13Z Hosted jobs started: arm64 gh-52859964447 and x86_64 gh-52859978667 (checks), arm64 gh-52859902267 (without the change).
- 2026-12-30T23:18Z Without the change (gh-52859902267): the 4 native thread-count checks and 10 of 13 handle checks fail, and 2 core checks with a view's going ignored.
- 2026-12-30T23:30Z Read by the coordinator at 508e0f46ec: the terminal's life with its hook is right, and green on both processors.
  - One change of the interface before it is taken: onInput, onTitleChange and onBell move from the view to the hook. A terminal in a tab that is not shown can then answer a program that asks something, and its title and bell reach the row of tabs.
  - Typed input, sizes and copies stay the view's.
- 2026-12-30T23:31Z Coordinator changed the design: onInput, onTitleChange and onBell move to useTerminal, so a hidden terminal answers. Building it.
- 2026-12-30T23:31Z The proposed hook fits Terminal’s tabs and split panes. The pane controller can pass a callback that uses its current connection. Keep the handle stable if the callback changes. A hidden pane may answer a running program’s queries and update its title and bell. Suppress replies during replay and discard stale input on reset or detach.
- 2026-12-30T23:33Z Hook now listens for onInput, onTitleChange, onBell (TerminalInputHandler exported); committed 1102251348.
  - Hosted: arm64 gh-52862859566, x86_64 gh-52862873747 (checks), arm64 gh-52862887213 (without it).
- 2026-12-30T23:41Z Without it, red as meant: gh-52862928251 (never-shown handle leaves 1 terminal and thread, Node does not exit), gh-52862887213 (hidden terminal: 5 core, 1 engine, 1 native check; typed input kept: 1 core).
- 2026-12-30T23:42Z Head 1102251348 green: arm64 gh-52862859566, x86_64 gh-52862873747 (core 48, engine 22, components 322, clippy, tsc). Reported to the coordinator.
- 2026-12-30T23:43Z Accepted by the coordinator at 1102251348, green on both processors, and joined into the 83rd build. Apps has the new signatures.
  - Two follow-ups: a paste that has begun is finished when its tab is left, and one drawn check that hides and shows a real terminal.
- 2026-12-30T23:46Z Paste is now whole or not at all, and a drawn two-tab check (terminal-tabs) is added: 4c565d7ed9. Hosted: gh-52864631525 (arm64), gh-52864657096 (x86_64), gh-52864690628 (without), gh-52864724841 (drawn, real engine).
- 2026-12-30T23:55Z Drawn check passed with the real engine (gh-52864724841, arm64), pictures looked at. Running it once on the stand-in (gh-52865993367), which a kit run's module has.
- 2026-12-31T00:02Z Clippy on the new engine test fixed (35c012390d). Both processors again: gh-52866956304, gh-52866976448. Stand-in drawn check passed too (gh-52865993367).
- 2026-12-31T00:19Z x86_64 green at 021f6c5285 (gh-52867994025); arm64 green at 35c012390d (gh-52866956304), since then one older core test's race fixed. Reported.
- 2026-12-31T00:46Z In the 83rd build (kit/joint-83). Nothing is left for its author; it waits for that build's whole runs.
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Left: Apps' word that a session kept in the background fits tabs and split panes (T507)
- 2026-12-31T03:49Z checked: It is written down when a terminal ends: with its hook, with a call of the app's, or both, and what happens to one that is kept while no view shows it
- 2026-12-31T03:49Z checked: A handle that was never shown frees its terminal and its thread, with a check that is red without it
- 2026-12-31T03:49Z checked: A session kept in the background keeps its screen, and Apps has said that this fits tabs and split panes (T507)
- 2026-12-31T03:49Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): a terminal that no view shows ends with the hook that started it, and frees its thread. One that is kept while no view shows it keeps its screen.

Checked on both processors, red without it. Apps says that it fits tabs and split panes (T507): one terminal is kept for each pane, and only the views change.
