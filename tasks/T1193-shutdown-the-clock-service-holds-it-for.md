---
id: T1193
title: Shutdown: the clock service holds it for 5 seconds now and then
status: queued
owner: small-faults
area: os
created: 2026-12-24
updated: 2026-12-25T07:15Z
parent: T1136
---

## Goal

In 2 of 100 shutdowns of the image's tests the clock service (systemd-timesyncd) took 5 seconds to stop, where it takes 0.04 otherwise. Nothing else was running any more, so the whole shutdown waited for it.

Five seconds is the usual wait of a name lookup, so a lookup under way is the likely cause. That is not checked. On a laptop without a network it could happen more often than in the tests.

## Done when

- [ ] The cause is read in the source and made to happen on purpose
- [ ] A shutdown never waits more than a second for it, with a test

## Log

- 2026-12-25T07:15Z assigned: small-faults
