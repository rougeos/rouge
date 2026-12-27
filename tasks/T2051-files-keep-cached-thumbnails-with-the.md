---
id: T2051
title: Files — Keep cached thumbnails with the correct external volume
status: in-progress
owner: apps-disk-thumbnails
area: apps
created: 2026-12-27
updated: 2026-12-27T12:33Z
parent: T2031
---

## Goal

When one drive replaces another, the new drive can have the same filenames. Check which picture appears if Files still has thumbnails from the first drive, including across a restart.

Compare the current reader and the private T1735 cache with generated pictures. Keep the choice of persistent storage and its size separate.

## Done when

- [ ] Use two volume openings and a Home folder to exercise a delayed cache hit or save and a fresh process. Count which pictures reach each reader and which inputs required decoding.
- [ ] Try keeping reusable thumbnails separate across openings while preserving Home reuse. Record what the private comparison proves and what remains for a real disk.

## Log

- 2026-12-27T12:33Z started: Comparing current thumbnails and the private cache with a fresh folder per opening. I will hold a cache operation across a change of drive, then reopen in a fresh process.
