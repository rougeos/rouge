---
id: T3128
title: Terminal & Apps: keep environment names and state live-synced with Settings
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T10:21Z
parent: T3127
---

## Goal

Keep Terminal (and any other app showing development environments) instantly in sync whenever an environment is renamed, created, recolored, started/stopped, or removed in Settings or via CLI.

Today apps/terminal/src/useSessions.ts only reads the environment list once at startup (and on focus only when the list was empty: line 107), because sessions.sock has no live watch stream yet (T3127).

The owner, 2027-01-01: "When I rename an env in settings, it doesn't rename instantly in terminal. We need to make sure that these things stay in sync."

Once T3127 lands (and Kit exposes it in @rouge-kit/system/environments if shared), subscribe Terminal (title bar, session switcher, session picker) and audit Settings/Software/other env views so renames and other env changes appear immediately with both windows side by side.

## Done when

- [x] Terminal subscribes to the live environments change stream (T3127) and immediately updates its title bar, switcher menu, and picker when an environment is renamed, created, started/stopped, or removed in Settings
- [x] Audited other apps showing environment names (Settings, Software, link dialogs) so all stay live-synced
- [ ] Verified live across Settings + Terminal side-by-side on an installed image on both architectures

## Log

- 2027-01-01T22:00Z started
- 2027-01-01T22:00Z Cause confirmed in the code: Terminal reads the list of environments once, and again on focus only when it is empty. Settings follows a list of Kit’s that is read at each change; the signal for it does not reach Terminal’s sandbox.
  - First step, now: Terminal reads the list again each time its window becomes active. A new name is there when you come back to Terminal.
  - Second step, with T3127: the signal reaches Terminal, and the name changes at once with both windows side by side.
- 2027-01-01T22:01Z The system’s part is settled (T3127): a call that Terminal may keep open, which answers at each change. It comes with the image after 44. Kit’s list takes the signal, and Terminal then follows that list. The first step, reading again when the window becomes active, is being built.
- 2027-01-01T22:01Z Part 1 started on branch kit/t3128-env-names: Terminal reads the list again each time its window becomes active, also with environments listed.
- 2027-01-01T22:17Z Part 1 pushed on kit/t3128-env-names (edf578736c): Terminal reads the list again on each return, environments listed or not; no tab is closed by that read.
  - Local: types, 99 Terminal tests (15 new, all fail without the change) and structure tests pass.
  - Hosted on both processors: runs 53208146006 and 53208157505, with a real-window check of a rename made while away.
- 2027-01-01T22:29Z Hosted runs 53208146006 (arm64) and 53208157505 (x86_64) passed: 99 Terminal tests, and the window check: a rename made while away is on screen on return; the same check fails with the old code. Head edf578736c, ready for review.
  - It merges cleanly with main and the T3016/T3041 branch; one small conflict with the T2987 branch in useSessions.ts, and with it resolved 123 tests pass here.
- 2027-01-01T22:29Z The first step is done and read by the coordinator: kit/t3128-env-names at edf578736c, handed to Kit for desktop 95.
  - A new name, and an environment added, stopped or removed elsewhere, shows when you come back to Terminal. That never closes a tab.
  - 99 tests pass on both processors (53208146006, 53208157505), and a check in a real window with a stand-in for the system’s service.
  - Looked through: Settings and the desktop’s question about links already follow each change. Software, Files and Task Manager show no environment. Only Terminal was behind.
  - When T2987 joins: one conflict in create(); keep its call of waitForDownload with “known” and drop its line that ends the wait.
  - Left: the change at once with both windows side by side, with T3127, and a look on an installed image.
- 2027-01-01T22:29Z checked: Audited other apps showing environment names (Settings, Software, link dialogs) so all stay live-synced
- 2027-01-01T23:45Z The first step is on main with Kit’s cb4a7b4a8a (kit 53213344986, both processors): Terminal reads the names of environments again when a person comes back to it. The second step, at once while it is open, waits for T2987 and OS’s T3127.
- 2027-01-02T02:25Z On the build of 53219419430, x86_64 VM: the new name shows after coming back to Terminal, 2 of 2, and the open shell stays; beside, before coming back, the old name stays, as expected of the first part (gh-53234022206).
- 2027-01-02T07:54Z Looked at on installed images 46 and 47 (desktop 97, x86_64 VM), Settings and Terminal side by side. NOT live in this image: after a rename in Settings, Terminal keeps the old name while it is not pressed into (seen in three runs: 53263587493, 53265209387, 53266993433).
  - A press into Terminal, or on its switcher, then shows the new name, and the switcher menu lists the renamed and a newly created environment. The open shell stays. Settings itself follows an environment removed from outside.
  - Desktop 97 has no Terminal side of the live follow: it reads the list again only when its window gains focus. Start, stop and remove have no button in Settings and were done by command; the menu shows no running state, and a removal made while Terminal already had focus stayed in its menu, as that design predicts. The picker with no session was not reached.
- 2027-01-02T08:28Z The second step has started, together with T3210 on one branch: Terminal follows a change at once, with its window not in front.
- 2027-01-02T08:32Z Second step started on kit/t3210-terminal-first-shell: Terminal follows Kit's list of environments, which in its sandbox takes the service's Watch.
- 2027-01-02T08:34Z Second step built and pushed on kit/t3210-terminal-first-shell: a rename, a new environment, start, stop and removal show at once, also with the window not in front; Kit's list and the service's Watch were enough. Types pass, 154 Terminal tests pass here. Hosted jobs on both processors next.
- 2027-01-02T08:46Z checked: Terminal subscribes to the live environments change stream (T3127) and immediately updates its title bar, switcher menu, and picker when an environment is renamed, created, started/stopped, or removed in Settings
- 2027-01-02T08:46Z Second step ready for the coordinator at e20d9c7ea8 on kit/t3210-terminal-first-shell, checks on both processors in T3210's log. Left: both apps side by side on an installed image.
- 2027-01-02T09:06Z The second step is done and on kit/apps-99: names, state, new and removed environments show at once, with Terminal's window not in front. Settings follows the same list already. Left: both windows side by side on an installed image.
- 2027-01-02T10:21Z On main with desktop 99, 8cc0762e0b. Left: seen on an installed image that has it.
