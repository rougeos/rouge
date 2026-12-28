---
id: D269
title: The first dialog puts its warning before the switches and keeps each permission to one line
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D143, D443]
specs:
  - specs/03-app-model.md
---

# D269: The first dialog puts its warning before the switches and keeps each permission to one line

The dialog that an app shows at its first start has the warning with the app, before the switches. Each permission is one line, with the app's own reason under it in quotation marks.

**Status:** decided by the owner on 2026-12-28, in the design round of task T1734. The dialog is being built, and stays switched off until the part of the system that keeps the answers is ready.

## Context

[D143](D143-one-permission-dialog-at-first-launch.md) set one dialog at an app's first start, and [D443](D443-what-the-first-dialog-asks.md) what it asks and when it warns. [D204](D204-an-app-may-give-a-reason-for-each-permission.md) lets an app give a reason. The look was open.

## The options

Two looks were shown, with the cases of the dialog:

- **A:** the warning stands with the app, before the switches. Chosen. The coordinator leaned to this one.
- **B:** the icon at the right, the warning just above the buttons.

## The owner's answers

To the first drawing:

> Looking good overall. "The app says" is a little heavy. Let's make sure we have a single control shared by dock/store/etc to show app icons so they have the same look everywhere.

In the same message the owner asked what the row for files meant:

> See and change "all your files". Does that include other app files? It's a little vague.

The row was then drawn longer, with a second line under it saying that it does not give what other apps keep for themselves. The owner:

> That's too big of an item for the files. We need to keep the single line look.

> The quote works.

> A look.

And to the last drawing:

> Ok. Good. Ship it.

## What was decided

- **Look A.**
- **Each permission is one line.** For files it reads "See and change files in your folders".
- **The app's reason** is under its permission, in quotation marks, with no words such as "The app says" before it.
- **One control draws app icons,** in the dialog, the dock, the store and elsewhere.

The drawing that was approved also had these, which the owner was told of and did not change:

- A press counts only half a second after the dialog appears.
- When nobody has confirmed who publishes the app, the dialog says so, everything starts off, and neither button is suggested.
- Return opens the app only when the person started it and the publisher is confirmed.
- An app that asks later for one permission that was refused does so with a small question of its own.

## Why

The owner gave no reason for look A. The single line is the owner's wish for the look of the files row. The shared icon control is so that app icons "have the same look everywhere".

## What it costs

- The files row no longer says that it leaves out what other apps keep for themselves.
- The app's reason is in the app's own words, and only the quotation marks set it apart from ours.

## Links

- [03-app-model.md](../specs/03-app-model.md), section 5.1
