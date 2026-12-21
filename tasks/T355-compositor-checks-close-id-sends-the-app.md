---
id: T355
title: Compositor checks: 'close ID sends the app its close request' reads the count before the close can arrive
status: in-progress
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T15:22Z
---

## Goal

A check of our compositor races on its own request.

The GLES pass's check 'close ID sends the app its close request' failed once on 2026-12-21 (desktop run 50823478012, first attempt, on a branch that does not touch it). It reads the app's close count right after asking for the close; its own message, read a moment later, shows the close had arrived. The second attempt passed.

Same kind as T348: a check that fails by timing costs a re-run each time and teaches people to re-run.

## Done when

- [ ] How often it has failed: the desktop workflow's runs of the last days read for this check, on both renderers
- [ ] The check waits for the close to arrive, to a bound, and fails with what it saw at the bound; seen to pass 20 times in a row under load
- [ ] The other checks in that file that read a count right after a request are listed, and fixed the same way where they race

## Log

- 2026-12-21T15:22Z started
