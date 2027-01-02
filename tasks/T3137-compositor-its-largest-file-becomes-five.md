---
id: T3137
title: Compositor: its largest file becomes five, by subject
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T00:14Z
parent: T3120
---

## Goal

The compositor's state.rs has 5,543 lines on several subjects. Who repairs how a key is handled reads past how windows are placed.

It is split by subject. Nothing of what it does changes: the code is moved.

It is the second piece of the owner's list (T3120), and goes right after desktop 95, while no open branch touches the file.

## Done when

- [x] state.rs is split by subject: keys, pointer, menus, apps that do not answer, placing windows; only moved, nothing it does changes
- [x] The same PASS, FAIL and UNJUDGED names in the desktop's run before and after, on both processors

## Log

- 2027-01-01T23:23Z started
- 2027-01-01T23:23Z Started: own worktree and branch kit/t3137-state-split from origin/main; reading state.rs to split it by subject.
- 2027-01-01T23:27Z Split is scripted, one subject per commit: keys.rs, pointer.rs, menus.rs, not_answering.rs, placing.rs. First compile of every commit is running on a hosted runner (gh-53216195397).
- 2027-01-01T23:46Z Five commits pushed on kit/t3137-state-split. On a hosted runner each compiles with no warning; the last passes clippy and 838 unit tests (1 ignored), arm64. state.rs: 5543 to 2873 lines. Now the desktop workflow.
- 2027-01-02T00:00Z Desktop run 53218405711 (arm64, on push): no FAIL, no UNJUDGED; the same check names as run 53209782582 (part 7 counts one per-frame check fewer times, as timing does). Started run 53219872641 with x86_64.
- 2027-01-02T00:13Z Desktop run 53219872641 (with x86_64) on a90638010a: no FAIL, 2 UNJUDGED in portal (dialogs.framework, dialogs.framework_before), the same check names as run 53209782582 on both processors. Only per-frame checks differ in how often they print. Ready for review on kit/t3137-state-split.
- 2027-01-02T00:13Z checked: state.rs is split by subject: keys, pointer, menus, apps that do not answer, placing windows; only moved, nothing it does changes
- 2027-01-02T00:13Z checked: The same PASS, FAIL and UNJUDGED names in the desktop's run before and after, on both processors
- 2027-01-02T00:14Z done

## Result

On main (10e1bc3f0b). The compositor's state.rs is half as long: keys, the pointer, menus, apps that do not answer and the placing of windows have files of their own. Only moves: the lines were compared, and every check of the desktop ran on both processors with the same names as before.
