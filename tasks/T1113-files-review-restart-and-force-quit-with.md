---
id: T1113
title: Files — Review restart and Force Quit with the desktop
status: done
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T23:36Z
parent: T118
---

## Goal

Review the desktop restoration proposal in T426 and the app states in T662 against Files as shipped. Check what the current window identifiers reveal and how a restart differs from a desktop launch, reopening windows or recovering from Force Quit.

## Done when

- [x] Compare the proposed launch with the actual paths for opening windows, dialogs and transfers. Identify any changes needed to avoid reopening discarded work or exposing paths.
- [x] Give Kit the findings. Keep the owner’s open questions and any implementation separate.

## Log

- 2026-12-23T23:33Z started
- 2026-12-23T23:35Z Files creates random window keys, keeps them on Quit or process end and retires one on explicit close. The browser currently renders one Window without an id. Its React key only tracks the lifetime of the current instance. Ordinary activation can create a new saved row while older ones remain.
  - Kit T426 proposes a restore launch without keys. Asked Kit to distinguish the saved set, including an empty one, from all rows held by Files. A transient dialog, Quick Look or transfer must not reopen old browsers by itself.
- 2026-12-23T23:35Z T662 restarts Files without a window after Force Quit. The current windowless path warms Home. Shutdown ends queue admission and disposes pending dialogs. A forced kill can skip shutdown, so no transfer completion follows from a restart. Ordinary Quit stays with T856.
- 2026-12-23T23:35Z checked: Compare the proposed launch with the actual paths for opening windows, dialogs and transfers. Identify any changes needed to avoid reopening discarded work or exposing paths.
- 2026-12-23T23:35Z checked: Give Kit the findings. Keep the owner’s open questions and any implementation separate.
- 2026-12-23T23:36Z done

## Result

Reviewed the saved window keys, restart and Force Quit paths. Sent Kit the need to distinguish windows still open at restart from older rows and temporary dialogs. T426 holds the owner’s questions. No launch behavior changed.
