---
id: T1739
title: Compositor: it never waits for the service manager
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-26
updated: 2026-12-26T20:25Z
parent: T1552
---

## Goal

What the compositor tells the service manager (READY=1, and a sign of life each minute while nobody is there) waits up to a second when that one's socket is full. The compositor waits for nobody.

Asked by the kit coordinator on 2026-12-26, after a check of T426 met a socket that nobody read. It is a small change on a branch from kit/joint-hh-4 and lands with the next build.

## Done when

- [x] No write to the service manager's socket waits
- [x] A word that was not taken is told again with the next one, or soon after if none comes; READY=1 is never lost silently
- [x] A case with a socket that nobody reads, seen red without the change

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
- 2026-12-26T19:24Z A window that was hidden (a commit with no buffer) and shown again has no title bar of ours: seen in one trial, and it is ours, not the check's client. The library puts the window's role back to its default, and we do not set the decoration mode again. Told to the coordinator, not repaired.
- 2026-12-26T19:29Z a3f4c305d pushed: what the power service says while it is read is taken as it comes. Trials gh-51996549679 (arm64) and gh-51996564086 (x86_64) green, and those of 68896e4aa too (gh-51993306535, gh-51993315556).
- 2026-12-26T19:33Z The whole desktop run of the build had two red lines in the case where the service manager's socket is full, on both processor types. The compositor was right: the check had not filled the socket. Where the machine lets 512 messages wait, one sender stops at its own buffer before that, and the compositor's word was taken.
  - The check now fills it with one sender after another until a new one is refused. It is in the build, and the desktop's whole run was started again.
- 2026-12-26T19:35Z checked: No write to the service manager's socket waits
- 2026-12-26T19:35Z checked: A word that was not taken is told again with the next one, or soon after if none comes; READY=1 is never lost silently
- 2026-12-26T19:35Z checked: A case with a socket that nobody reads, seen red without the change
- 2026-12-26T19:35Z The case of item 3 filled its socket only where the system lets few messages wait: a hosted trial's container has a low limit, the workflow's runner lets 512 wait. Red in the joint desktop run for that, on both processor types; the coordinator repaired the check (564be7a34). The compositor was right.
- 2026-12-26T19:37Z checked: No write to the service manager's socket waits
- 2026-12-26T20:02Z The joint run was red in one line of the full queue on both processor types, and it was the check:
  - It counted every log line with "does not take". On a machine with a login service the compositor has such a line about that service too, so there were two.
  - The agent's trials ran where there is no login service, so it was green there. Repeated on a build machine that has one: the old form red on both painters, the repaired one green.
  - With the queue really full (513 messages) nothing waits, the longest answer 25 ms, and READY=1 comes once it is read, once.
- 2026-12-26T20:25Z done

## Result

On main (186cef199). The desktop never waits for the service manager. A word that it does not take is told again after a tenth of a second, and that is said once in the log.

- Seen red without the change, with a socket that nobody reads.
