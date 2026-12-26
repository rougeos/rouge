---
id: T1744
title: Settings needs the same notification answers as the desktop
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T17:57Z
parent: T1733
---

## Goal

Settings needs a public Kit interface to read notification choices for the current account and save one change against the revision in OS T1733. Reuse the desktop receiver’s connection where possible. The desktop and Settings must agree about what is saved.

Example. Settings reads an app’s answer. The app is removed and reinstalled before the person presses the switch. Return Changed for the previous revision so Settings can read again. A dropped reply also requires another read.

## Done when

- [ ] Expose the distinction between unanswered, refused, allowed and unavailable. Keep the account revision exact. A changed answer and an uncertain reply can both be distinguished from success.
- [ ] Check the new methods against the OS reader. Tell Apps how to follow changes from another window or the desktop when the change signal is available.

## Log

- 2026-12-26T17:48Z Taken. It becomes a small part of the framework's system package, beside the one for installed apps, and speaks to the base's service directly.
  - A save ends in one of three: kept, refused with a reason (the answers changed since is one), or not known, after which the app reads again and never repeats the save by itself.
  - It waits for the base's final interface (T1733).
- 2026-12-26T17:49Z The base's interface is final for its first piece, so this can be built. The number that tells whether the answers changed is one for the person: a switch in Settings can be refused because of another app's answer. Read again, show it, and let the person press again.
  - It starts after the thirtieth build has landed; the service itself is still being written.
- 2026-12-26T17:57Z For the later change signal, a case from Apps' trial: while Settings stays in front, an answer that is gone meanwhile (the app was removed) is still shown until the next press, which is then refused and read again. The signal has to cover it.
