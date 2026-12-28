---
id: T2398
title: Desktop: the locked screen's program shows who is chosen, so that it can be the sign-in screen's look too
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T14:16Z
parent: T1276
---

## Goal

The sign-in screen has the approved look of the locked screen.

Today the sign-in screen is the compositor's own plain cover: the chosen person's sign-in name, the password's field, and marks where Left and Right choose somebody (T2326). That works, and is what the next image has.

The compositor already tells the locked screen's program the people, who is chosen, the step of a sign-in and why the last one failed. The program (`kit/apps/lock`) reads none of it. It shows the account it runs as.

- So at the sign-in screen it would lie over the cover, show the screen's own user and never say who is chosen.
- That is why the unit (`os/files/session/rouge-greeter.service`) keeps `--no-shell-folders`. The base takes it out once the program can do this.

Found by the base system's work on joint branch 19 (T2391).

## Done when

- [ ] At the sign-in screen the program shows the people, who is chosen, the step of a sign-in and why the last one came to nothing
- [ ] With no such program, or while it is gone, the compositor's own cover does the same, as today
- [ ] The base's coordinator is told, and the sign-in screen's unit loses --no-shell-folders
