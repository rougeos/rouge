---
id: T3110
title: Display scaling: decide per-user vs machine/greeter and lock-screen behavior
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T07:47Z
parent: T2901
---

## Goal

Define and implement Rouge's per-user vs per-machine display scaling policy (for user sessions, the lock screen, and the greeter / sign-in window), following the classic macOS model where appropriate.

Today, per-user display size lives in ~/config/desktop/screen-size.json (T2901), while the greeter uses the hardware default and the lock screen is not yet fitted to a user's exact shrink logical size.

Decide with the owner (when Settings -> Screen / multi-account display scaling is wired):
- Per-user sessions: keep each person's scaling in ~/config/desktop/screen-size.json.
- Lock screen: always render at the signed-in user's active scaling with no scaling mismatch.
- Greeter / sign-in window: decide whether it stays at the hardware default or follows the last saved (or admin) display configuration on the machine (like macOS's WindowServer system plist / DisplayAnyUserSets).

The owner, 2027-01-01 (after checking macOS's per-user + last-saved-for-login-window behavior): "Ok ok. We'll have to decide a similar behavior for Rouge."

## Done when

- [ ] Owner decides the greeter / login-window scaling behavior (hardware default vs last-saved / admin scaling) alongside per-user scaling
- [ ] Lock screen renders cleanly at the signed-in user's active logical scaling (including exact shrink sizes like 1440x900) with no scaling artifact
- [ ] Chosen greeter + per-user scaling policy is recorded in specs and wired when Settings -> Screen lands

## Log

- 2027-01-02T07:47Z D285: 1440x900 is the default on the M1 Air for every account and at its sign-in window (T3204), and the locked screen at the exact size is built there too. What is left here is the owner's choice of what the sign-in window follows when accounts differ.
