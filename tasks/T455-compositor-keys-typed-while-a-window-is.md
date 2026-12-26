---
id: T455
title: Compositor: keys typed while a window is opening go to that window (type-ahead across a launch)
status: done
owner: t616-emoji-picker
area: kit
created: 2026-12-22
updated: 2026-12-24T05:05Z
---

## Goal

Found while designing T444 (input held behind an app's outstanding answer): typing ahead across a window that is opening.

An app has one window per process today. A key that opens a window (a launcher's Return, a shortcut that starts an app) opens another process's window, and the compositor gives it the keyboard only when it maps. Keys typed in between go to the old window, so a person who types ahead loses the first letters or sends them to the wrong place.

The idea to weigh, not yet a design: the compositor holds keyboard input typed after the key that asked for the activation (an activation token made from that key) until the new window maps or a short bound passes (500 ms was proposed), then sends that input to the new window.

Design first. It touches who gets keystrokes, so it is read by both outside readers before it merges, and a held key must never be sent to a window the person did not expect.

## Done when

- [x] A proposal: what starts the hold (which token, from which key), its bound, what happens to held keys when no window comes, when another window takes the focus first, and for the compositor's own shortcuts; how macOS and other desktops behave, from public documentation and from outside.
- [x] The coordinator's choice, or the owner's where it is theirs (the bound, and whether it is on by default).
- [x] Built with headless checks, read by both outside readers, checked by the coordinator and on main.

## Log

- 2026-12-23T17:56Z started: The proposal first, nothing built. Branch kit/t455-type-ahead from main.
- 2026-12-23T18:01Z A trial is running on a hosted runner, nothing of it to be landed: does text typed while a program starts reach it, if the compositor holds the keys until the window is there?
  - Eight programs: GTK 3, GTK 4, Qt 6, a terminal, Firefox, Chromium, Electron and an app of ours. The proposal follows its result.
  - Read so far: no public document found of a desktop that holds keys for a window that opens. KDE was asked to keep split typing apart and answers with focus rules only.
- 2026-12-23T18:12Z First trial (hosted run 51401335543, arm64): text typed while a program starts, held and given to its window with its first picture, 8 starts each.
  - Right 8 of 8: GTK 3, GTK 4, Qt 6, a terminal with a shell, Chromium's address field, and an app of ours; also with letters typed on across the moment the window comes.
  - Electron: 5 of 8, and 8 of 8 when the keys come 300 ms after the window. Its page is not there yet at the first picture.
  - Firefox: nothing arrived in 24 starts, not even after 300 ms. That may be the trial's own mistake: a second run types long after the window is up, to compare with.
- 2026-12-23T18:22Z Second trial (hosted run 51403574901): Firefox's zero was the trial's own mistake. The package opens on a start page with a search field, and the text went there, whole.
  - With Firefox already open, a new window got the address 8 of 8, from its first picture on. Chromium already open: 8 of 8.
  - Electron: 5 of 8 at the first picture, 7 of 8 after 50 ms, 8 of 8 after 100 ms.
  - A third, short trial covers Firefox's cold start on its own home page.
- 2026-12-23T18:29Z The proposal is written: desktop/compositor/docs/proposals/type-ahead.md on kit/t455-type-ahead, 5a09ea810. Nothing is built.
  - After a press in the launcher or the dock that opens an app, no window has the keyboard until the app's window is there, for 5 s at most. What is typed goes to that window only. If it does not come, it is dropped and the keyboard goes back.
  - An app, or a command typed in a terminal, never starts this.
  - Third trial (hosted run 51405734667): Firefox's cold start, 8 of 8 at the first picture, on its own home page and on a blank one. So all programs tried get the text whole but Electron, which needs 100 ms more.
  - 5 s and not the 500 ms first thought of: Chromium's window takes about 540 ms, and the slowest start of 376 took 3 s.
  - Not done, so the first item stays open: how macOS behaves, seen from outside. Its public documents do not say, and the test machine was not used.
- 2026-12-23T18:29Z blocked: the coordinator: to read the proposal and choose (its section 11), and to say who tries macOS's behavior on the test machine
- 2026-12-23T18:30Z The coordinator's first word on the four choices, before a full reading (#7702): built with the launcher and not before; 5 s; dropped at the end; no setting. The time and the setting go to the owner with the launcher in hand.
  - How macOS behaves is left open, and nobody needs the test machine for it. The page says all this now (7d2367067).
- 2026-12-23T18:30Z blocked: the launcher (T143): it is built with it and not before; the coordinator's full reading of the proposal comes first
- 2026-12-23T18:30Z blocked: the launcher (T143): it is built with it and not before
- 2026-12-23T18:30Z Head 33322f89d. A correction: whether the coordinator has read the whole page already is not known to me, so the page and the block no longer say that it has not.
- 2026-12-23T18:43Z Read in full by the coordinator and accepted as it is (#7744). The page lands on main. The first landing goes in as the launcher's second commit (T972); the queue after both outside readers.
- 2026-12-23T19:41Z The first landing is written, on kit/t455-hold, on top of the launcher's key (T972): nobody has the keyboard from the shell's press that opens an app until its window, 5 s at most, and what is typed is dropped.
  - Its first compile and checks are running. The queue comes after both outside readings.
- 2026-12-23T19:56Z First run (gh-51421604355): 281 unit tests pass, and the new step passes with both renderers. Two things to repair, both done: an import that nothing used, and one older check of the activation tokens.
  - That check typed a key into a window right after the bar's press. By this rule the key now reaches nobody, so the check ends the wait with Escape first. The second run is going.
- 2026-12-23T20:38Z The first landing stands on the launcher's repairs now: kit/t455-hold 5d28431b8. The panel that comes back also waits for a held mouse button. Its steps run on both renderers.
- 2026-12-23T21:16Z The first landing on the repaired launcher and on the fifth tree: kit/t455-hold 970a6bc46. Its step passes on both renderers (gh-51438518212), the neighbours before it (gh-51432703002).
  - Nine of its rules were each taken out and the check failed. Two of them had no line of their own until now: a second window of the app behind, and a short prompt.
  - It goes to the coordinator with the launcher's head, for both outside readers.
- 2026-12-23T21:26Z Sent for reading: kit/t455-hold ec7c0b454, on the launcher's step 1 as it is in the fifth tree. Twelve steps pass on both renderers at that head (gh-51440292246). No push to it until the readers' points are here.
- 2026-12-23T21:43Z The coordinator has read it whole; both outside readers have it. One guard more is written and kept back until their points are here: who had the keyboard before an app opens is asked once.
  - Now waiting: for the two readings, and for the fifth tree's first full run, whose lines on the launcher I read.
- 2026-12-23T21:47Z Read by both outside readers, repairs under way.
  - One head comes with all of them, and T1059 with it: after a press on the desktop, closing the launcher gives the keyboard to nobody.
- 2026-12-23T22:21Z The repairs after both readings are one head: a43618153 on kit/t455-hold.
  - Who had the keyboard is one record now, noted once as the app is started. The rules that follow from it are at the head of src/opening.rs and on the page (docs/proposals/type-ahead.md, "The rules, as built").
  - T1059 is in it: after a press on the desktop, the launcher and a prompt give the keyboard to nobody.
  - Checked so far, both renderers: opening, opening_edges (new, 12 s), launcher, launcher_edges, activation and the steps of menus and popups. Each rule taken away makes its own check fail.
  - Every step on both renderers runs now.
- 2026-12-23T22:47Z The coordinator read a43618153 whole: no fault to report in it. What is left is where it meets the dialogs' rules (T664), which are on main now. That merge is under way, by hand, with checks of its own. The full run on a43618153 goes on meanwhile.
- 2026-12-23T22:50Z The hold of the keyboard and the dialogs' rules (T664) are merged by hand, not pushed yet. Their steps run on a hosted runner.
  - A modal dialog that opens over the window behind while an app opens does not take the keyboard. It has it in that window's place once it is given back.
  - Giving the keyboard back ends no press, so an app slower than the 5 s still comes forward.
  - Before the push it takes in T664's repair of where a press ends.
- 2026-12-23T23:01Z The full check on a43618153 has passed: every step on both renderers, 0 failed (gh-51452120183). Next is the merged head with the dialogs' rules and their repair (T664).
- 2026-12-23T23:10Z The merged head is pushed: 128ba8c6f on kit/t455-hold. It holds the fifth tree, the dialogs' rules with their repair (T664) and this.
  - The steps where the two meet pass on both renderers, and each rule taken away makes its own check fail (gh-51457210934).
  - The whole desktop run on it is under way (51460428918).
- 2026-12-23T23:29Z The head is dfaac7f18 on kit/t455-hold: two repairs where this meets the dialogs' rules (T664), and their checks.
  - A dialog that takes the keyboard while an app opens ends no press, so that app's window still comes forward.
  - There is one way to give the keyboard back: to the window that had it, where it stands. That is so after a menu of the bar too.
  - The desktop run on the head before them ended with one line failed: what the check expected after a menu of the bar, corrected since.
- 2026-12-23T23:42Z Green in the full desktop run, together with T972: ee09c6e93 on kit/t972-framework (51463737468, 158 of 158 steps). Ready to land from there.
- 2026-12-24T01:24Z The coordinator's repair in the sixth joint tree is read, and right: a letter typed after Return, before the launcher asked for the app's token, counts as typed. So the launcher does not come back over it.
  - One sentence of the design page no longer fits; its new text is with the coordinator.
  - This work and T972 are in that tree already, and its runs are under way.
- 2026-12-24T02:26Z checked: A proposal: what starts the hold (which token, from which key), its bound, what happens to held keys when no window comes, when another window takes the focus first, and for the compositor's own shortcuts; how macOS and other desktops behave, from public documentation and from outside.
- 2026-12-24T02:26Z checked: The coordinator's choice, or the owner's where it is theirs (the bound, and whether it is on by default).
- 2026-12-24T02:26Z checked: Built with headless checks, read by both outside readers, checked by the coordinator and on main.
- 2026-12-24T02:26Z done
- 2026-12-24T05:05Z A letter typed between Return and an app's token is on the page now: 0e3c16185.

## Result

On main in f05e85419): while an app the person started is opening, no window has the keyboard, so what is typed never lands in the wrong one. Page and code read by both outside readers; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS).
