---
id: T1674
title: The web engine's trial: are pages shut in on our system without a new permission
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T13:46Z
parent: T1662
---

## Goal

Find out whether pages from the open web can be shut in well enough inside our app sandbox, with no permission added.

Chromium puts each page's process behind two walls of its own. Inside a Flatpak the first wall is not allowed, so today's packages ask Flatpak for one smaller sandbox instead. The desktop's page on the engine (T1659) proposes a stricter form of that way, and lists six steps that show whether it holds on our system.

It needs no build: the prebuilt Chromium from Flathub, under our own permission ceiling.

It comes before all other work on the engine, because its answer decides which way is taken.

## Done when

- [ ] The six steps of the desktop's page are run on x86_64 with an image from main, each with its pass or fail
- [ ] The same on the image with 16 KiB memory pages
- [ ] The answer is given to the desktop's coordinator: the plan stands, or the smallest thing that is missing goes to the owner
