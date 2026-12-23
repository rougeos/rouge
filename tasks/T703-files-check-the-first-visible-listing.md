---
id: T703
title: Files — Check the first visible listing after Kit changed when windows appear
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T09:41Z
parent: T589
---

## Goal

T589 saw an empty list on the first presentation of 35 of 36 cold launches. Repeat the Files measurement on main with Kit T590 and generated folders.

Verify the first presented frame and the changed listing after a windowless reopen. Keep the approved design and folder validation intact.

## Done when

- [ ] Identify the tested app, Kit and renderer revisions. Use a clean install and a private headless Linux session.
- [ ] Measure cold Home and named folder launches, then reopen after renaming an item. Report which first presentations include the correct rows.
- [ ] Compare with T589 and tell Kit whether the app needs a change. Separate software rendering from any claim about a physical display.

## Log

- 2026-12-23T09:41Z started
- 2026-12-23T09:41Z Using origin/main 62a80091b with T590 at 366af2e78. Checking production inputs for the private arm64 Linux measurement before any build.
