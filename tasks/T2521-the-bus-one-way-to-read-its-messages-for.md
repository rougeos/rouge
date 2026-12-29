---
id: T2521
title: The bus: one way to read its messages for the portal and the shell's helper, measured before they are kept
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T02:55Z
parent: T109
---

## Goal

The portal's service and the shell's helper read the session's bus in one way.

The portal measures each message before it keeps it (`desktop/portal/src/bus.rs`, T109). That reading becomes a small crate of its own, and the shell's helper (`kit-system`) uses it too: for media players, status icons and all else that it hears from the bus.

After the sixty-ninth joint branch.

## Done when

- [ ] What reads the session's bus by its own connection is one small crate, which the portal and the shell's helper both use.
- [ ] The size of a message is known before the message is kept, and one over the limit is passed over; a test holds it and was seen to fail.
- [ ] Media controls, status icons and notices work as before, with their own checks green.
- [ ] The memory of the helper at rest is no more than before, measured.
- [ ] Checked by the coordinator and on main.
