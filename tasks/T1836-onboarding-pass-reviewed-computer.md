---
id: T1836
title: Onboarding — Pass reviewed computer choices to the first account step
status: done
owner: Setup handoff agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:18Z
parent: T497
---

## Goal

Try the boundary between the T1823 setup choices and Kit’s T1817 first account stand-in at 258f2c9fe. Use an isolated controller with generated inputs to find out when a person can proceed. A partial edit or a changed answer must still get a review.

Use the in-memory stand-in only. Keep the registered preview, services and real accounts untouched. Follow D528 and keep all personal setup until the signed-in session.

## Done when

- [x] Compare a complete review with an incomplete edit, a change before proceeding, and returning to a page while confirmation is under way. Record operation names and counts only. Check for unrequested submissions.
- [x] Show how the caller distinguishes a lost confirmation, an unfinished sign-in and a signed-in session. Supply a repeatable private example, its limits and any mismatch with T1782 or T1817.

## Log

- 2026-12-26T23:09Z started
- 2026-12-26T23:10Z The account and computer changes are on separate Kit branches. I will pair the reviewed computer sources with the three account modules and their public exports in a private archive.
  - The account operation belongs to the program across page changes. Its end alone cannot start personal setup. Computer readings and the desktop handoff will be generated in memory.
- 2026-12-26T23:12Z The first strict check and 14 generated paths passed using only in-memory sources. Changed readings at the press blocked all three stale submissions. Returning during confirmation sent neither a second confirmation nor a second sign-in.
  - The next control will check that navigating to an earlier question cannot silently change the fixed answers of an account attempt while it awaits confirmation.
- 2026-12-26T23:13Z The additional navigation comparison deferred at the normal memory-pressure guard. No test or lock held while waiting. Prepared the private replay and handoff notes.
- 2026-12-26T23:14Z Two normal runs passed strict types and 16 generated scenarios with identical counts. The stand-in recorded 20 state reads, 13 deliberate creates, 7 confirmations and 3 linked sign-ins. No computer writes or additional submissions came from returning, remounting or pressing twice.
  - Allowing old questions to become editable while an attempt was held reproduced a stale confirmation in case 15. Keeping them read-only until explicit leave prevents that mismatch. Only an independent generated desktop signal began personal setup.
  - A missing confirmation led to a state read. An unanswered read waited for Ask Again. Ending setup did not distinguish successful and failed sign-in. T1817 handles one sign-in on the existing connection, consistent with the system handoff in T1782. The installed session and saved review history remain unverified.
- 2026-12-26T23:14Z checked: Compare a complete review with an incomplete edit, a change before proceeding, and returning to a page while confirmation is under way. Record operation names and counts only. Check for unrequested submissions.
- 2026-12-26T23:14Z checked: Show how the caller distinguishes a lost confirmation, an unfinished sign-in and a signed-in session. Supply a repeatable private example, its limits and any mismatch with T1782 or T1817.
- 2026-12-26T23:18Z My replay matched the 16 sets of operation counts. Allowing an earlier question to change during a held account attempt failed case 15. I copied the consequence to T497 for the next design round. A simulated desktop visit stood in for the signed-in handoff.
- 2026-12-26T23:18Z done

## Result

Reviewed the private transition with Kit’s stand-in. Keep earlier answers fixed until the person confirms leaving the attempt. The installed handoff remains with T1757.
