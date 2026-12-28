---
id: D418
title: A sandboxed app gets one secret of its own, kept beside its data
status: decided
date: 2026-12-26
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
refines: [D196]
specs:
  - specs/03-app-model.md
---

# D418: A sandboxed app gets one secret of its own, kept beside its data

A sandboxed app that asks the system for a place to keep the key to its saved sign-ins gets 64 random bytes. They are its own, the same every time, and no other app can read them. A small service of ours for each person hands them out, through the portal that Flatpak apps already know. They lie in the app's folder, `~/apps/<id>/secret`, where the app itself cannot see the file. The person is never asked for a second password.

**Status:** decided on 2026-12-26 by the coordinator of the base system, within the owner's ruling that each app has a store of its own (D196). Built (T1536), so far in the test and development images only.

## Context

An app that keeps a sign-in, a mail program for example, locks it with a key. In a sandbox it asks the desktop portal for that key. Our image had nothing that answered. The app's saving then failed.

On other desktops a keyring answers: a program with a store of its own, locked by a password.

D196 had ruled on whether apps get such a store ("Per app sounds good."). How it is kept was left open.

## The options

1. An existing keyring service behind the portal. Many apps have been tried with one. It brings a second encrypted store, with its own password and its own unlock question.
2. A small service of ours that keeps one file for each app. Chosen.
3. Nothing: apps lock their data with a key built into the program, or not at all.

## Why

- The person's folder is encrypted already, and opens with the password they sign in with (D28). A second lock inside it would protect against nobody new, and could ask a second question.
- The portal asks for very little: the same bytes each time. The app does its own locking.
- Beside the app's data, the secret shares the data's fate without any code. It is deleted with the app's data, comes back with a restored folder, and goes along when an app is renamed.
- A small program that does one thing can be read whole, and it was, by three independent readers.

## What it costs, and what follows

- It is a program of ours to maintain.
- **It protects nothing from the person's own programs outside a sandbox,** which can read the file. That follows from D183. Only the system's own programs run there (D413).
- **Browsers and apps built on Electron mostly do not use it yet.** As read in Chromium's source in December 2026, it knows the portal but does not lock new data with the portal's key. Such an app uses a key built into the program, which is no lock. What protects its data is that no other app can read its folder, and the folder's encryption.
- A damaged secret is refused and not made again, because a new one would make everything the app had saved unreadable for good.
- It is not the synchronized keychain that the owner wants later (Q180), and not the place for the system's own online accounts.
- A deleted secret stays in backups and older snapshots until they age out, like the data it opened.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md), the app's folder
- [os/services/secrets](../os/services/secrets/README.md), the service
- [D196](D196-app-permissions-second-rulings.md), the ruling it refines
- [D28](D028-verified-os-encrypted-users.md), [D183](D183-an-apps-name-only-restricts.md), [D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)
