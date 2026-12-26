---
id: T1305
title: Accounts: one request that only checks a password, for the lock screen
status: done
owner: t1305-check
area: os
created: 2026-12-24
updated: 2026-12-25T05:28Z
parent: T1276
---

## Goal

The lock screen can ask the account service whether a password is right, without anything being opened.

A second socket, /run/rouge-accounts/check, for programs outside a sandbox. The account is the caller's own, by the user ID that the kernel gives.

The answers: right, wrong, wait, not signed in, busy, not available.

A password with an accent can be typed in two ways that look the same. The service brings both into one form itself, wherever it takes a password, so that no caller has to think of it (RFC 8265, OpaqueString).

A check needs 512 MB for a moment. The service looks first whether that much is there, and otherwise says so, before the kernel ends somebody's app to make room.

Design: desktop/compositor/docs/proposals/lock-and-sign-in.md, sections 5 and 6. It follows T1178.

## Done when

- [x] Right, wrong and busy are answered; nothing is opened, mounted or repaired by it
- [x] A sandboxed app cannot reach the socket; nobody can ask about another account
- [x] One check for an account at a time, a time limit for a connection that says nothing, and a limit of connections for each account
- [x] A password typed with a composed or a separate accent opens the same account, after creation, a change and a repair
- [x] With less than a check's memory free, the answer says so and no program is ended
- [x] Spec 26 section 18.4 says what is built; both outside harnesses have read it

## Log

- 2026-12-24T07:36Z After the outside readings of T1276's page, settled with the kit coordinator:
  - No socket that every program may open. The session's leader opens the connection and hands it to the compositor; the service accepts one connection a session, only from a process in a logind session's scope, for that session's account.
  - One count for signing in and unlocking. Only the count is stored, on the disk before the answer; waits run on the clock since start-up, sleep included, and begin again after a restart. A count that cannot be written does not keep the right password out.
  - At most one check waiting per account, in the order they came, with a test.
  - The password follows the call's line as plain bytes, its length in the line, 1 KiB at most, into one locked buffer that is emptied. The one form (NFC, plain spaces) is made in that buffer.
- 2026-12-24T09:46Z assigned: t1305-check
- 2026-12-24T09:46Z Begins now, on top of T1178's pushed branch. Written and tried without a push first; its full run follows once T1178 is on main.
  - Test numbers LK1 to LK6 are this task's.
  - The counts and the waits (T1307) come after it; the answer has room for them.
- 2026-12-24T09:49Z started
- 2026-12-24T09:51Z Short design written and sent to the screens' agent; the form of the line is settled with it.
  - The socket is /run/rouge/accounts-check: beside the service's folder, which stays root's alone.
  - Only the leader of a session of our sign-in is answered; one limit of 10 s for a check's waiting.
  - The code is written; unit tests next.
- 2026-12-24T10:22Z Code, unit tests and image tests LK1 to LK6 committed on base/password-check, not pushed.
  - 171 unit tests pass; each new rule's test caught a planted fault.
  - LK1 to LK6 passed by hand on the build machine, with real login sessions (LK5 with a stand-in for the free memory). Not yet run in the image.
  - Spec 26 section 18.4 has what is built, as a proposal.
- 2026-12-24T10:24Z Built and committed on its branch (25391b24c), not pushed. I have read the whole change; both outside readings are running.
  - Holds: one line of request, the answer for the session's own account only, the image opened to be read, one locked block for the password, 171 unit tests.
  - A point of mine: where less than 576 MiB is free, the right password is refused. A person whose own apps hold the memory would stay locked out. Room has to be made first; the memory guard's design (T1308) says how, and the readings were asked too.
  - It waits for T1178 to land, then main is merged in and one full run is made.
- 2026-12-24T18:09Z Coordinator's repair round begun: service points 1 to 8, the test points, the open point on memory and the contract's sentence.
- 2026-12-24T18:35Z Repair round committed on base/password-check, main merged.
  - Unit tests 181 passed on the build machine; LK1 to LK6 passed by hand, LK5 there with a recorded meminfo.
  - Planted faults are being run again; then one push, one full run.
- 2026-12-24T18:44Z Pushed base/password-check (f6c426217).
  - Full base run 51646315908 and accounts-root run 51646315903 are under way.
  - Planted faults all caught.
- 2026-12-24T19:57Z For the next build of the account service (T803's): the room for a password check counts free compressed swap that nothing could fill, on a computer whose memory is mostly held by devices. It takes the same bound as the memory guard: no more than the memory that can be moved there (found in the reading of T1308). It holds up nothing here.
- 2026-12-24T20:29Z accounts-root run green.
  - base run still under way: it builds the kernel from source (65 min on aarch64).
  - x86_64 image still in its build step at 20:30Z; coordinator told, waiting.
- 2026-12-24T21:30Z Both runs green on f6c426217: base 51646315908 and accounts-root 51646315903.
  - LK1 to LK6 pass in the VM. A check: 1.42 s middle, 2.42 s slowest of 38; two accounts at once 2.85 s.
  - Ready for the coordinator's review and landing.
- 2026-12-24T21:32Z checked: Right, wrong and busy are answered; nothing is opened, mounted or repaired by it
- 2026-12-24T21:32Z checked: A sandboxed app cannot reach the socket; nobody can ask about another account
- 2026-12-24T21:32Z checked: One check for an account at a time, a time limit for a connection that says nothing, and a limit of connections for each account
- 2026-12-24T21:32Z checked: A password typed with a composed or a separate accent opens the same account, after creation, a change and a repair
- 2026-12-24T21:32Z checked: With less than a check's memory free, the answer says so and no program is ended
- 2026-12-24T21:32Z checked: Spec 26 section 18.4 says what is built; both outside harnesses have read it
- 2026-12-24T21:32Z done
- 2026-12-25T05:28Z Added for the desktop: an admitted connection is told {"answer":"ready"} (check and sign-in screen), committed on base/joint-1, not pushed.

## Result

On main. The lock screen can ask whether a password is right, and nothing is opened, mounted or repaired by it.

- Only the program that leads the person's own session is answered, about that person alone. A sandboxed app, a second connection and root are closed without an answer.
- In the image's test a check takes 1.4 s in the middle, 2.4 s at the slowest of 38, and 2.8 s with two people's checks at once.
- With too little memory the answer says so, no program is ended, and the recovery key still works.
- The full run: 245 tests pass, 6 recorded, none failed. Both outside harnesses read it before.
- Not tried on a real computer yet: the case where compressed memory has to make the room. The waits after wrong passwords are T1307.
