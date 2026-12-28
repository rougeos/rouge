---
id: T1984
title: Settings: a new recovery key, shown once and confirmed
status: in-progress
owner: t2424-accounts-reset
area: kit
created: 2026-12-27
updated: 2026-12-28T16:24Z
parent: T1830
---

## Goal

A person can ask for a new recovery key in Settings. The accounts service makes it, and the person confirms that they have written it down (`NewRecoveryKey` and `Confirm` of the base's interface, T1813, stage 4).

The other calls of the accounts are built (T1830). These two are apart, because the key is a secret that the screen shows: it goes from the service to the screen without passing through the app's own state, as a password does the other way (D248).

It begins when the base has stage 4, and after the owner has said who sees a new person's key.

## Done when

- [ ] The key is drawn by the native part from the service's answer, and is in no state, log or inspect output of the app
- [ ] The confirmation goes out by its own call, and an end that is not known is said as such
- [ ] Tried against the real service on an image

## Log

- 2026-12-28T15:45Z assigned: t2424-accounts-reset
- 2026-12-28T15:45Z Next for the agent of T2424, right after it. Until this is on main, Settings has no button that ends in a new key.
- 2026-12-28T16:16Z started
- 2026-12-28T16:24Z Built on kit/t1984-recovery-key at 2b9df9d9d: native store, the key read by the native part, RecoveryKeyText, confirm refused until drawn, the wipes, a behaviour part with a stand-in (recovery-key), docs and change note. Node tests and types pass here. First hosted run gh-52336214603 (Rust tests, clippy, behaviour) is under way; nothing of the Rust or the window behaviour is checked yet.
