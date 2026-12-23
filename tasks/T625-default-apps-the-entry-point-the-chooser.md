---
id: T625
title: Default apps: the entry point, the chooser, and the portal's chooser backend
status: in-progress
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T06:36Z
---

## Goal

Build what kit/docs/proposals/default-apps.md designs: one entry point that opens a file or a link in the right app, the chooser (Open With), the writer of the person's choice, and the portal's chooser backend.

Why it moved up, read on the image by the OS coordinator on 2026-12-23: with no backend, a sandboxed app's request to open a link or a file in another app fails outright. So today a link pressed in any Flatpak (a browser, a mail app) opens nothing.

Also read that day: an installed Flatpak can make itself GIO's default for programs through its own MIME package. Our entry point is safe only if it counts the kinds an entry declares and never asks GIO which apps are registered; that is a rule with a check here.

## Done when

- [ ] Step 1, the entry point and its outcomes, as the proposal's steps say, with the check that an entry reaching a kind only through sub-class-of or an alias is neither offered nor opened
- [ ] Step 2, the chooser and the writer of the person's choice (the platform's tool, started with checked arguments)
- [ ] Step 3, the portal's chooser backend: its design, with its bus names and what it asks of the session, read by the OS coordinator and by both outside readers before it is built; then built, and a sandboxed test app opens a link and a file through it on the image
- [ ] The apps coordinator told at each step; Files calls the entry point

## Log

- 2026-12-23T06:24Z assigned: t625-default-apps
- 2026-12-23T06:29Z started
- 2026-12-23T06:36Z The refusing entry and the rule that derives its kinds are in the design, on kit/t625-default-apps at 7c75fb6d2 (documents only).
  - The entry is rouge-not-opened.desktop, a name with no dot, so that no installed app can ship one of the same name.
  - The rule gives 20 kinds over the public database at the image's version (its 351 aliases match the count read on the image). Everything below the three program kinds would have been 51, JSON and notebooks among them, so text kinds are left off.
  - Uncovered, and written there: scripts, ordinary kinds and links, which an installed app can still take in the platform library's readers when no app declares them. Four readings are asked of the base system.
  - Read in public sources and computed, not tried on the image.
