---
id: T743
title: Clipboard history, with pictures and without secrets
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T11:01Z
---

## Goal

For later, not needed for the launch. The owner, 2026-12-23, answering the review of Omarchy (T607), on a clipboard history with pictures that skips password fields: "Yes eventually, not in the critical path for launch. Make a note of it."

What it means for us, as the coordinator reads it: the desktop keeps the last things copied, text and pictures, and one key shows them to paste one again. What an app marks as secret is never kept. No app can read the history: it is the desktop's own.

## Done when

- [ ] A design put to the owner: how much is kept and for how long, whether it is on by default, what is never kept, how it is emptied
- [ ] Built and checked, with a check that something copied from a password field is never in it
