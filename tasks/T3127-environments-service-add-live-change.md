---
id: T3127
title: Environments service: add live change stream on sessions.sock for sandboxed apps
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T06:57Z
---

## Goal

Add a live event-driven change stream (e.g. Varlink more:true Watch/Follow method, zero idle wake-ups) to com.rougeos.Environments on sessions.sock so sandboxed apps (starting with Terminal, plus Settings and any other client) receive instant updates whenever environments change: created, renamed, recolored, folders updated, download/setup state changed, started/stopped, removed, sessions changed, or Developer Mode toggled.

Today com.rougeos.Environments.varlink has no watch/follow call on sessions.sock, so sandboxed Terminal has no way to learn when Settings renames or modifies an environment (apps/terminal/src/useSessions.ts:101: 'In the sandbox nothing tells of a change').

The owner, 2027-01-01: "When I rename an env in settings, it doesn't rename instantly in terminal. We need to make sure that these things stay in sync."

## Done when

- [x] com.rougeos.Environments (sessions.sock) exposes an event-driven live watch/follow stream (zero idle wake-ups) that notifies sandboxed clients immediately on Rename, Create, SetColor, SetFolders, Fetch/setup changes, Stop, Remove, session changes, and Developer Mode changes
- [x] Covered by environments service tests on both architectures and documented in com.rougeos.Environments.varlink / os/services/environments/README.md

## Log

- 2027-01-01T22:01Z started
- 2027-01-01T22:01Z The way is chosen: a call that Terminal keeps open and that answers after each change. An agent builds it for the image after 44. The apps coordinator makes Terminal read the list again whenever its window becomes active, until then.
- 2027-01-01T22:05Z started
- 2027-01-01T22:05Z Agent os-t3127 began: reading what replaces the requests file today, then building Watch on branch base/env-watch
- 2027-01-01T23:30Z Watch is built on base/env-watch: unit tests and the new parts of the engine test (EE57, EE58) pass and were seen red; 30 s of strace with two watchers shows no wake-up. The whole engine test runs now
- 2027-01-01T23:55Z Watch committed on base/env-watch (9ea962e677, not pushed): unit tests and the engine test pass on aarch64. Waits for the coordinator's reading of the diff; x86_64 and the Terminal's side are not done
- 2027-01-02T00:03Z Review points repaired in a second commit (d on base/env-watch, not pushed); unit tests, clippy, six engine tests and check-sources pass on it
- 2027-01-02T00:04Z The live signal is built and read by me (local, 6752599809): Terminal and Settings are told the moment an environment is renamed, added, started, stopped or removed, by whatever program did it. Two outside readings run now; then it is pushed and tried on an image. It is for image 46; Kit's side is already in desktop 95.
- 2027-01-02T00:12Z Both outside readings are in. Review points go back for one more commit, then it is pushed for image 46.
- 2027-01-02T00:28Z Review points repaired in a third commit on base/env-watch, not pushed. Unit tests, clippy, EE29, EE31, EE32, EE40, EE57, EE58 and check-sources pass on aarch64.
- 2027-01-02T00:28Z Review points repaired and read (851e6a9fcc). It is on the branch of image 46 and will be tried there with the real Terminal.
- 2027-01-02T00:28Z Accepted by the coordinator and merged for image 46 from the local branch; nothing pushed by me. Build folders removed; nothing of mine left running.
- 2027-01-02T06:57Z checked: com.rougeos.Environments (sessions.sock) exposes an event-driven live watch/follow stream (zero idle wake-ups) that notifies sandboxed clients immediately on Rename, Create, SetColor, SetFolders, Fetch/setup changes, Stop, Remove, session changes, and Developer Mode changes
- 2027-01-02T06:57Z checked: Covered by environments service tests on both architectures and documented in com.rougeos.Environments.varlink / os/services/environments/README.md
- 2027-01-02T06:57Z done

## Result

A change of a dev environment is told at once to every program that follows, so a new name in Settings shows in Terminal without asking again.
In images 46 and 47, landed together on main (fa61d2fd1a). Full run 53247924097; its one red, in another test, was the test's own accident (run 53260730833).
- The service's tests pass on both processors, the whole engine test on Arm.
- Seen with the eye in the two apps: not yet; it is on the list for the M1 Air and the test PC.
