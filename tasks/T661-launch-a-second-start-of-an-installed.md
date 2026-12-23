---
id: T661
title: Launch: a second start of an installed app reaches the one that is open
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T06:54Z
---

## Goal

A click on the icon of an installed app that is already open does nothing today: the second start is refused.

Each start of an installed app is a sandbox of its own. The second finds the app's name taken and cannot read the process that holds it. Once it can, our own rule refuses a sandboxed owner, and the running app refuses a sandboxed caller. Read in kit/crates/core/src/launch.rs (check_owner, check_caller) on 2026-12-23, not run.

Two parts:
- the caller is known from the bus (GetConnectionCredentials gives a process handle), not from /proc, which a process cannot read across user namespaces. The Mac hardware work already does it this way;
- a rule that lets a sandboxed app take a launch from another copy of the same app. How it knows that it is the same app is the design question.

It blocks the first real installed app (T245, T656). A program of the image with a private temporary folder of its own needs only the first part.

## Done when

- [ ] A short design, read by the coordinator; the second start of an installed app that is open brings it forward, in the image; a launch from another app's sandbox is still refused; both outside readers have read the change before it merges
