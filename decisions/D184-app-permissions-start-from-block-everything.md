---
id: D184
title: An app's permissions start from "block everything"; each one is audited and kept, changed or removed
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D190, D234, D239, D240, D241, D243, D244, D246, D412, D439, D442, D454]
refines: []
specs:
  - specs/03-app-model.md
---

# D184: An app's permissions start from "block everything"; each one is audited and kept, changed or removed

What an app gets on Rouge does not start from what Flatpak gives an app on any Linux system, which is whatever its manifest declares. It starts from nothing. Every permission is then audited, and for each one the owner decides between three outcomes: Flatpak's current behaviour is acceptable and is restored; the permission is kept but its behaviour is changed; or it is removed altogether.

**Status:** decided on 2026-12-21 by the owner, answering task T091. The audit is not done and nothing is enforced yet beyond the rule for files that already exists ([Q171](../specs/open-questions.md), board task T277).

## The decision, in the owner's words

> "I refuse the existing Linux behavior as the default. Let's start from a "block everything" philosophy. We'll audit every permission and decide whether: A. It's acceptable to restore current flatpak behavior. B. It's acceptable to keep the permission, but the behavior should be tweaked. or C. We should remove it altogether."

## Context

Apps on Rouge are Flatpaks, installed per user ([specs/03-app-model.md](../specs/03-app-model.md)). When Flatpak was brought into the image (task T091), our own policy covered files only: whatever an app's manifest asks for, it reaches the user's `user` folder and its own data, and nothing else of the user's. For everything other than files, an app still got what its manifest declared.

That was measured on our image, one test app per permission (spec 03, section 5). Two permissions each undo the sandbox completely: an app that declares the whole session bus, or the one bus name that Flatpak's own helper answers on, can run any command as the user outside its sandbox, and so read and write everything the user can, the settings folder and other apps' data included. Developer tools on Flathub declare the second, to open a terminal on the host. "All devices" gives every device node, the virtual machine device on a PC among them. The sockets of the user's SSH and GnuPG agents let an app sign with the user's keys.

## Options considered

The coordinator of the base system put three options to the owner, for those permissions only:

1. Remove, for every app and with no way to grant them, the two that give the whole user; ask the user for "all devices" and the key agents. This was the coordinator's lean.
2. Ask the user for each of them, the two that give the whole user included, with a plain warning.
3. Leave the stock behaviour for now and come back to it with the permission dialog.

The owner chose none of the three and set a wider rule: the default is that everything is blocked, and each permission earns its place in an audit.

## Why this option

The owner's reason is in the answer: the existing Linux behaviour is refused as the default. No further reason was given. It is consistent with what the owner decided the same day about services, that an unsandboxed program counts as the person and so nothing unauthorized may run outside a sandbox ([D183](D183-an-apps-name-only-restricts.md)): both make the sandbox the line that holds.

## What it costs, and what is not known

The orchestrator's observations, none decided.

- **Apps written for stock Flatpak will meet refusals.** Many apps on Flathub declare broad permissions because nothing ever refused them. How many, which well-known ones, and what each does when refused (works, degrades, or does not start) is what the audit has to measure before the owner rules.
- **"Everything" is wider than the list measured so far.** Besides files, devices, sockets and bus names: the network, shared memory, the sound socket (which carries the microphone too), the display protocols, features such as debugging other processes, environment variables an app sets for itself, folders it asks to keep, and every portal (camera, location, screen capture, running in the background, notifications, and the rest). The audit's first result is the complete list.
- **Blocking must fail closed.** Flatpak's own way to change permissions is to cancel named entries one by one, and for files a single entry that drops everything an app asks for. Whether the other kinds can be dropped as a whole, so that a permission kind we never listed is blocked too, is not known; if they cannot, the options are a change to Flatpak (we already carry one patch, D108), or generating each app's permissions ourselves at install from an allowed list.
- **Two earlier decisions meet this one.** An app reads and writes the whole `user` folder by default (D26), and in the first-launch dialog everything defaults to yes "for now" (D143). The owner's answer was given to a question about permissions other than files, and does not say whether those two are reopened. The audit lists them with their existing decisions, and the owner says (Q171).
- **The dialog is how a person grants what is not given by default.** It is designed (D143) and not built (Q141). Until it exists, "blocked" means blocked for everyone, with no way to say yes.

## Links

- The measurements and the file rule: [specs/03-app-model.md](../specs/03-app-model.md), section 5.
- The first-launch dialog: [D143](D143-one-permission-dialog-at-first-launch.md).
- Open: tracker Q171; board task T277 (the audit). The question as put to the owner: board task T091.
