---
id: T878
title: Session: one call to sign out, restart and shut down
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T14:58Z
---

## Goal

The desktop can sign a person out, restart the computer and shut it down, with one call to the base.

Today it can do none of the three. Only root can sign a person out, and a restart asked from the login service can be held up by any program of any account.

Asked by the desktop for the question before a session ends (T858, T859), and needed by any menu with Sign Out in it.

What it must hold to:
- The choice of the person at the screen counts. No line of an app, theirs or another account's, holds it.
- What the system itself must finish holds it: firmware being written, for one. The answer says what it is.
- The screen changes at once and the closing goes on behind it (D404).
- Every person's folder is closed whole before the power goes.
- Only the desktop's own programs may ask, never a sandboxed app.

It runs with privilege and any program can reach it, so both outside harnesses read it before it merges.

## Done when

- [ ] One page of design: where it lives, who may call, the answers, what happens with a second person signed in; read by Kit before any code
- [ ] The owner has said what a restart does while another person is signed in
- [ ] Built, read by both outside harnesses, and tested on the image: each of the three, with a line of the person's, a line of another account's and one of the system's
