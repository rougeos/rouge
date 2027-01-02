---
id: T3128
title: Terminal & Apps: keep environment names and state live-synced with Settings
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T22:01Z
parent: T3127
---

## Goal

Keep Terminal (and any other app showing development environments) instantly in sync whenever an environment is renamed, created, recolored, started/stopped, or removed in Settings or via CLI.

Today apps/terminal/src/useSessions.ts only reads the environment list once at startup (and on focus only when the list was empty: line 107), because sessions.sock has no live watch stream yet (T3127).

The owner, 2027-01-01: "When I rename an env in settings, it doesn't rename instantly in terminal. We need to make sure that these things stay in sync."

Once T3127 lands (and Kit exposes it in @rouge-kit/system/environments if shared), subscribe Terminal (title bar, session switcher, session picker) and audit Settings/Software/other env views so renames and other env changes appear immediately with both windows side by side.

## Done when

- [ ] Terminal subscribes to the live environments change stream (T3127) and immediately updates its title bar, switcher menu, and picker when an environment is renamed, created, started/stopped, or removed in Settings
- [ ] Audited other apps showing environment names (Settings, Software, link dialogs) so all stay live-synced
- [ ] Verified live across Settings + Terminal side-by-side on an installed image on both architectures

## Log

- 2027-01-01T22:00Z started
- 2027-01-01T22:00Z Cause confirmed in the code: Terminal reads the list of environments once, and again on focus only when it is empty. Settings follows a list of Kit’s that is read at each change; the signal for it does not reach Terminal’s sandbox.
  - First step, now: Terminal reads the list again each time its window becomes active. A new name is there when you come back to Terminal.
  - Second step, with T3127: the signal reaches Terminal, and the name changes at once with both windows side by side.
- 2027-01-01T22:01Z The system’s part is settled (T3127): a call that Terminal may keep open, which answers at each change. It comes with the image after 44. Kit’s list takes the signal, and Terminal then follows that list. The first step, reading again when the window becomes active, is being built.
- 2027-01-01T22:01Z Part 1 started on branch kit/t3128-env-names: Terminal reads the list again each time its window becomes active, also with environments listed.
