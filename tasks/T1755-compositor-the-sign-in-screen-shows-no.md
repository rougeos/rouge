---
id: T1755
title: Compositor: the sign-in screen shows no password field while nobody can sign in there
status: in-progress
owner: t1755-padlock
area: kit
created: 2026-12-26
updated: 2026-12-26T19:05Z
parent: T1276
---

## Goal

On a TEST image the sign-in screen starts the compositor locked. Since the lock takes the password (T1516), it shows the password's field with the mark that nothing can be checked, from the first second and at every start.

It is true, for nobody can sign in there yet. But a person who sees it reads a fault.

Seen by the base's coordinator in the check of the desktop's twenty-eighth build.

## Done when

- [ ] The sign-in screen shows the padlock alone, with no field, until its sign-in can take a password
- [ ] The lock of a person's own session is as it was
- [ ] The base's coordinator is told, for their check of the image

## Log

- 2026-12-26T19:03Z started
- 2026-12-26T19:03Z assigned: t1755-padlock
- 2026-12-26T19:04Z Plan: rule in lock.rs (greeter and no check ready: no field, keys dropped), class read once in main.rs, check in the lock_password step.
- 2026-12-26T19:05Z b175910c36 pushed (kit/t1755-padlock). Hosted jobs started: gh-51994331479 (arm64: clean, unit tests, four faults), gh-51994338157 (x86_64: clean, clippy).
