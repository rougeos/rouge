---
id: T1516
title: Lock: the compositor takes the password and has it checked (T1276, step 3)
status: in-progress
owner: lock-password
area: kit
created: 2026-12-24
updated: 2026-12-25T05:31Z
parent: T1276
---

## Goal

The desktop is locked and opened again with the person's password.

The lock itself is on main (T1360), and so is the account service's check (T1305). This piece joins them: the compositor takes what is typed, asks the service, and opens on "right".

The design is in `desktop/compositor/docs/proposals/lock-and-sign-in.md`, sections 4 to 6 and the third step of section 12.

It begins once the session has its own unit on main (T1317): the service answers the leader of a login session, and only there is that the compositor.

The lock screen's approved look comes later, with a program of its own (step 5). Here the cover shows a field with dots and three signs.

## Done when

- [ ] The compositor collects the password itself, dead keys included, in one block that is zeroed as the page says, and nothing that was typed is in a log at any level
- [ ] It asks the account service, and each answer of the contract is shown; an answer that comes after a sleep, after Escape or after 45 s opens nothing
- [ ] The screen can be locked by hand, and never where the password could not be checked
- [ ] Both outside readers have read it, and each finding is settled
- [ ] Seen on an image: locked, a wrong password, the right one, open again

## Log

- 2026-12-24T23:21Z blocked: Begins once the session has its own unit on main (T1317, area os): the account service answers only the leader of a login session, and only there is that the compositor. The brief is written.
- 2026-12-25T05:16Z unblocked
- 2026-12-25T05:16Z assigned: lock-password
- 2026-12-25T05:16Z The session's own unit is on main (T1317, ab7a8fe60), so this begins. First a design note to the coordinator, then the code, then both outside readers.
- 2026-12-25T05:21Z started
- 2026-12-25T05:23Z The brief, the design page, the account service's contract and the key's way through the compositor are read. The design note is with the coordinator; no code before the answer.
- 2026-12-25T05:24Z The coordinator has read the design note and accepted it. What it settles:
  - What is typed lies in one block, and only the main thread ever holds it. The thread for the connection only connects. This is simpler than the page, which is corrected.
  - The account service is asked to say one line when it admits the compositor, so that the screen is never locked where nothing could open it.
  - The key to lock is Control-Command-Q, as on the classic Mac (D63), the coordinator's pick until the owner says otherwise.
  - A person's own compose file does not count at the lock, as it cannot at the sign-in.
- 2026-12-25T05:31Z The first commit is on the branch and checked on the build machine (225852384).
