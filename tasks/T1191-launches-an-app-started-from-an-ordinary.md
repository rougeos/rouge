---
id: T1191
title: Launches: an app started from an ordinary window comes forward, and shows as opening
status: in-progress
owner: t1191-launch-token
area: kit
created: 2026-12-24
updated: 2026-12-24T03:39Z
---

## Goal

Opening a photo from Files, or a link to Settings, starts another app by a person's press. Today only a surface of the shell can ask the compositor for a launch token: the renderer has no such call for an ordinary window.

So an app that is already running only asks for attention, and nothing shows as opening while a new one starts (T662).

The renderer already asks for a token when it opens a link. The same is needed as a call of its own, with the app's id where it is known.

To settle: `openFile` finds the app only after it has read the file, while the token has to be asked for at the press.

## Done when

- [ ] The renderer has a call that asks for a launch token for the last press or key in an ordinary window, with an app's id where one is known; it answers once, and with none where the compositor gives none (a proposed patch with its note, on the pin of the day)
- [ ] startApp, openFile, openFileWith, openFiles, openSettings and launchEnvironment use it from an ordinary window; a surface of the shell keeps its own way
- [ ] The part launch-token has the same cases from a window as from the bar, each seen to fail with the call taken out
- [ ] Nothing changes on macOS and under a compositor without the protocol, and no token is written to a log
- [ ] kit/docs/changes.md has its entry, and docs/app-structure.md and the compositor's docs/activation.md no longer say that a window has none

## Log

- 2026-12-24T02:50Z assigned: t1191-launch-token
- 2026-12-24T02:51Z started
- 2026-12-24T02:53Z Plan sent to kit-coordinator; waiting for the answer. Finding: all five callers already meet in launches.rs ask_token, so the change is the renderer's call and that one function.
- 2026-12-24T02:53Z Plan sent to kit-coordinator; waiting for the answer. Finding: all five callers already meet in launches.rs ask_token, so the change is the renderer's call and that one function.
- 2026-12-24T03:01Z Plan accepted with three changes (press taken at the call and token asked once the app is found; a closing window keeps its request; the press kept at its arrival). Renderer patch and kit side written and pushed (498f10291, then the window's cases of launch-token). A hosted job is compiling the first of the two.
- 2026-12-24T03:10Z Apps asked (T1195): a launch made after an await takes whatever was pressed by then. By design: the press is taken at the call, so call first thing in the handler. Told apps and kit coordinators: carrying an earlier press would be new API, a task of its own; not built here. Hosted compile job gh-51496265607 still running.
- 2026-12-24T03:11Z Hosted gh-51496265607 (498f10291): the addon compiles with the patch; backend 61 passed, apps tests 77 passed 1 skipped, typecheck ok, kit-core 381 passed 1 failed (a test that did not ask for the press first: fixed). launch-token UNJUDGED there, no compositor. gh-51498092150 (4a18d2fdf) builds the compositor, runs the part, then again with the faults put in.
- 2026-12-24T03:24Z gh-51498092150 (4a18d2fdf): kit-core 382 passed; with a token asked for where no file is found, the new unit test fails as expected. The compositor did not build there (the renderer patches' cargo setting reached its lock file), so the launch-token part is still not run. gh-51500006126 (1cadff3b7) builds the compositor first.
- 2026-12-24T03:39Z gh-51500006126 (1cadff3b7), the first run of the part with a compositor: good run 5 failures. Three were the checks' own (the opened file was under /tmp and refused; the last-window check also counted other apps' windows; the log check missed the file's start). One (app-opening, the bar's) is put right on the base branch since (bfa824d22). With the window's press never taken, 15 failures: every window case fails, the bar's stay as they were. gh-51502236312 (8d74523ae) runs with these repaired.
