---
id: T1755
title: Compositor: the sign-in screen shows no password field while nobody can sign in there
status: done
owner: t1755-padlock
area: kit
created: 2026-12-26
updated: 2026-12-26T21:05Z
parent: T1276
---

## Goal

On a TEST image the sign-in screen starts the compositor locked. Since the lock takes the password (T1516), it shows the password's field with the mark that nothing can be checked, from the first second and at every start.

It is true, for nobody can sign in there yet. But a person who sees it reads a fault.

Seen by the base's coordinator in the check of the desktop's twenty-eighth build.

## Done when

- [x] The sign-in screen shows the padlock alone, with no field, until its sign-in can take a password
- [x] The lock of a person's own session is as it was
- [x] The base's coordinator is told, for their check of the image

## Log

- 2026-12-26T19:03Z started
- 2026-12-26T19:03Z assigned: t1755-padlock
- 2026-12-26T19:04Z Plan: rule in lock.rs (greeter and no check ready: no field, keys dropped), class read once in main.rs, check in the lock_password step.
- 2026-12-26T19:05Z b175910c36 pushed (kit/t1755-padlock). Hosted jobs started: gh-51994331479 (arm64: clean, unit tests, four faults), gh-51994338157 (x86_64: clean, clippy).
- 2026-12-26T19:36Z T1755 done on the branch, head 7ea6f070b1 (kit/t1755-padlock). No code change since 0cce12b8d6, only the quiet-service case (cheap, kept).
  - arm64 gh-51995855899: clean 238 PASS, 0 failed, unit tests 450 passed. Six faults, each red on pixman and gles, each log ended with its FAIL line: rule out 14, class ignored 2 (person loses the field), readiness ignored 8, is-ready-now 2 (ready then gone), keys kept 8, main.rs first lock_field removed 2 (quiet service).
  - x86_64 gh-51994894638 (on 0cce12b8d6, so without the quiet case): 237 PASS, 0 failed, clippy exit 0.
  - Steps run: typed_log, lock_password, lock_check, lock_table, lock_input, lock_cover, lock_starts; no whole run, no image. Not landed; the base's coordinator not yet told.
- 2026-12-26T19:37Z The coordinator read the change and its trials and accepted it: 238 lines on arm64 and 237 on x86_64, none red; six faults were put back and each was red at its own lines, on both painters.
  - It goes into the build after the thirty-first. Left after that: a look at the real sign-in screen on an image.
- 2026-12-26T21:05Z checked: The sign-in screen shows the padlock alone, with no field, until its sign-in can take a password
- 2026-12-26T21:05Z checked: The lock of a person's own session is as it was
- 2026-12-26T21:05Z checked: The base's coordinator is told, for their check of the image
- 2026-12-26T21:05Z done

## Result

The sign-in screen shows its padlock alone until somebody can sign in there, and the field comes with the first check that is ready. A person's own locked screen is as it was. On main (29a9b5617).
  - The base's coordinator is told, for the check of the image that brings it.
