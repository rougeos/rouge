---
id: D484
title: Any installed app may keep a small piece over the other windows, within tight limits
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D173, D225]
specs:
  - specs/open-questions.md
---

# D484: A small floating piece of an app

An installed app may show a small piece that stays over the other windows, such as a dictation app's sign that it is listening. The person is not asked first. The desktop holds such a piece to limits so tight that little else can be made of it.

**Status:** decided on 2026-12-30 by the owner, answering task T2573. Not built. It comes after what daily work on the first laptop needs.

## Context

Some apps show a small piece over everything: a dictation app's sign, a call's buttons, a running timer. On Linux they ask for it with a protocol made for panels and docks, `wlr-layer-shell`. Our desktop gives that protocol to its own programs only. A dictation app that we tried does not start at all without it.

The protocol allows far more than a small sign: a surface of any size, over anything, that takes the keyboard or keeps a strip of the screen for itself.

## What was decided

Every installed app may use the protocol, with no question to the person. The compositor holds it to these rules, whatever the app asks for:

1. **Its place is fixed:** over ordinary windows, and under the dock, the menu bar, notifications, and every question of the system. It is not shown at all while the screen is locked, at sign-in, or while the system asks for a password or a permission.
2. **It is small, and there are few.** A limit on its size, and one or two for each app, so that an app cannot lay small ones side by side.
3. **It keeps no part of the screen for itself.** What it asks to reserve counts as nothing.
4. **It never takes the keyboard.**
5. **There is one layer.** An app that asks for the one on top or for the background gets this one.
6. **It goes with its app,** at once.
7. **It is no reason to keep running.** An app still needs a real window or a status icon that can be seen (D173, D225). A floating piece counts as neither.

## The options

1. Yes, and the person is asked once for each app, when it first wants to show one.
2. **Yes, for every app, without a question, within strict limits** (chosen).
3. No: only the desktop's own programs, as before.

## Why

The coordinator recommended the first, so that nothing stands over a person's work without their word. The owner chose the second, as macOS does it, on the condition that the limits leave small floating signs as practically the only use.

## What it costs

- An app can put a small piece over a person's work before anybody agreed to it. The limits keep it small and away from the system's own questions; they do not judge what it shows.
- An app made for full panels gets something smaller than it asked for, and may look wrong.
- It does not make a dictation app complete. To type into another app, and to hear its shortcut while another app is in front, are questions of their own.

## Open

- The figures: the largest size, and whether an app may have one or two.
- How a person hides one, and how they see which app it belongs to.
