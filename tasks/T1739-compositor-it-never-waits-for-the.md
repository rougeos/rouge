---
id: T1739
title: Compositor: it never waits for the service manager
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-26
updated: 2026-12-26T19:09Z
parent: T1552
---

## Goal

What the compositor tells the service manager (READY=1, and a sign of life each minute while nobody is there) waits up to a second when that one's socket is full. The compositor waits for nobody.

Asked by the kit coordinator on 2026-12-26, after a check of T426 met a socket that nobody read. It is a small change on a branch from kit/joint-hh-4 and lands with the next build.

## Done when

- [ ] No write to the service manager's socket waits
- [ ] A word that was not taken is told again with the next one, or soon after if none comes; READY=1 is never lost silently
- [ ] A case with a socket that nobody reads, seen red without the change

## Log

- 2026-12-26T17:47Z On kit/t1739-service-manager, from kit/joint-hh-4: no write to the service manager's socket waits. What it did not take is told again with the next word, or 100 ms later; READY=1 that cannot be told at all ends the compositor, as before.
  - The case (session_ready, a socket that is full at the start) is red with the wait put back (an answer takes 1046 ms) and with nothing told again (READY=1 never comes). Hosted trials on both architectures are running.
- 2026-12-26T17:53Z 4af1d5bfe on the same branch, a commit of its own for T1552: a missing or unreadable idle-after is told of once, and the check waits for the unit's own word before it counts.
  - machine_sleeps ten times in a row on the build machine: green (it was red eight of eight there on the joint tree alone). Six runs on each hosted architecture have started (gh-51985613580, gh-51985619835).
- 2026-12-26T18:32Z One more commit comes on the branch, on how the login service is followed. It lands with the rest.
- 2026-12-26T18:36Z Two more repairs are built and wait for their push: one in the compositor, one in the system helper, each a commit of its own with its case, seen red without it. Before them on the same branch goes T426's repair for a record that is read late.
- 2026-12-26T18:56Z 68896e4aa pushed: main merged, and the login service and the battery are followed by their services' connections. Hosted trials gh-51993306535 (arm64) and gh-51993315556 (x86_64) are running.
- 2026-12-26T19:00Z Read whole by the coordinator and joined to the next build's tree as five commits. Still to be read: the counts of the last two trials.
- 2026-12-26T19:09Z The last two trials are read, gh-51993306535 (arm64) and gh-51993315556 (x86_64), the same counts on both, 0 red: windows_return 85, three times in a row; windows_come_back 110, machine_sleeps 20, session_ready 31, unit 451; the helper's power check 44.
