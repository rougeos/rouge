---
id: T2017
title: Onboarding — Recognize an undone attempt on the first page after restart
status: done
owner: Setup caller agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:19Z
parent: T497
---

## Goal

Recheck the existing T1850 caller with the T1817 example of restarting after a recovery key appeared. The first ready state must distinguish that outcome from a fresh start. A saved edit cannot submit an account on its own.

Use generated data in a private copy. Leave the design preview, real accounts, system services and the installed check to their existing tasks.

## Done when

- [x] Compare the first ready state with and without a prior key, and an explicit later undo. Count creation requests before any press. Exercise the public example without a real account.
- [x] Review the caller and the progress folder boundary. Record the isolated result and what still needs a check on the installed image.

## Log

- 2026-12-27T09:18Z started: Recheck the first ready value after a restart using the private caller and the updated first-account fake.
- 2026-12-27T09:18Z Kit’s public fake passes the earlier key marker to the operation. The caller exposes the undo object itself, so the comparison can check its identity across a remount and a later Back.
- 2026-12-27T09:18Z Reviewed the T1850 caller. It reads the preceding outcome on every ready state and exposes creation only through a press. In a disposable folder the T1817 function made an empty marker. The T1852 fixture replaced and reopened its 216-byte answer record. Removing just that record in the trial left the marker’s size, identity and modification time unchanged. A completion marker prevented a later write.
  - This used extracted functions, a simulated reset and no account. The installed program, restart, system cleanup and sign-in remain for T1757. OS knows about both image assertions that currently expect only the stand-in’s file.
- 2026-12-27T09:18Z All four generated cases passed with the T1850 caller and Kit fd2e58fe5. The first ready value was fresh by default and already undone with isKeyShownBefore. Both survived remount.
  - Each case sent one state read and no create before any press. A restored edit blocked creation until accepted. An explicit Create then Back gave a new stable undo object and no confirmation, sign-in or computer write.
  - Replay with bash build/t2017/replay. The marker was supplied in memory. An installed restart and progress storage remain separate checks.
- 2026-12-27T09:18Z checked: Compare the first ready state with and without a prior key, and an explicit later undo. Count creation requests before any press. Exercise the public example without a real account.
- 2026-12-27T09:19Z I compared both caller files with T1850 and repeated all four cases. The recorded outcomes matched. I also repeated the separate folder check with the empty marker. Both checks passed.
- 2026-12-27T09:19Z checked: Review the caller and the progress folder boundary. Record the isolated result and what still needs a check on the installed image.
- 2026-12-27T09:19Z done

## Result

In four generated cases the caller recognized a prior undo at the first ready state and made no automatic creation request. Clearing only the answer record preserved the marker in a separate folder trial. T1757 still needs a restart on the installed image.
