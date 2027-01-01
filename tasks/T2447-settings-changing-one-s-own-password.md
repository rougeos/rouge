---
id: T2447
title: Settings: changing one's own password, tried on an installed image
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T23:17Z
parent: T2446
---

## Goal

Apps builds the page where a person changes their own password (T2446). This is its test on a real image, beside the other rows of Settings in G7.

The steps, as Apps gave them on 28 December:

- open Settings, press `settings-area-password`, wait for `settings-password`
- fill `settings-password-current`, `settings-password-new` and `settings-password-repeat`, then Return or `settings-password-submit`
- a wrong repeat or a wrong current password shows at its own field, and nothing changes
- when it is right, `settings-password-note` says "Your password has been changed." and the fields are empty
- sign out, and try both passwords

The account is made for the test and goes with the machine. The page comes with the Kit batch after the 65th.

## Done when

- [x] On the TEST image, a person made for the test changes their password in the installed Settings; after a sign-out the new one opens the account and its folder, and the old one does not.
- [x] A wrong current password changes nothing and says so at its field; two new ones that differ send nothing.
- [x] The row was seen red with a build that has no password page, and green with the one that has it.

## Log

- 2026-12-28T18:26Z The names are confirmed by Apps in the small and the full window (trial kit/t2446-settings a98120246, on the 64th). What the row reads:
  - two new passwords that differ: settings-password-repeat has the focus, is invalid and empty
  - a wrong current password: the same three on settings-password-current
  - the reason itself is in a bubble for the person; the window's tree leaves a private field's description out, so the row does not look for it
  - success: settings-password-note, role status, with "Your password has been changed.", and all three fields empty
  - the service is not there: settings-password-status-label
  - The row runs on the first image with the desktop's 66th version.
- 2026-12-28T18:42Z started
- 2026-12-28T18:46Z The row is written, on the local branch base/t2447 (893b3223b amended, on top of T515's 7bdde4675), not pushed. Parsed and check-sources passed; not run in a machine. It runs after the Settings rows of G7 and needs the page (66th).
- 2026-12-28T18:46Z The test is written and has not run yet: in the installed Settings, two different new passwords, a wrong current one, then a right change; sign out, the old one is refused and the new one opens the account and its folder.
  - It waits for the page, which comes with the desktop's sixty-sixth version.
- 2026-12-28T20:16Z Settings' own password page is finished on the apps' side (T2446, green on arm64 and x86_64) and goes into the desktop's sixty-sixth version. This task's rows are written against that version, for the twenty-third joint branch, and run in a throw-away test machine only.
- 2026-12-28T21:56Z Waits for the twenty-second joint version, whose final run is under way (base run 52393649404). The desktop's group with the packed programs runs by hand on its image beside it (integrity run 52393862984).
- 2026-12-28T22:20Z base/t2447 now holds Task Manager's checks too: the password row runs after them, as its sign-out ends their session. Local only; parsed, check-sources passed before this last merge, not run in a machine.
- 2026-12-29T00:06Z Finished and read; waits for the twenty-third joint branch, whose second round takes the desktop's sixty-seventh version. Nobody works on it until then.
- 2026-12-29T01:46Z The test of a password changed in the installed Settings is in the twenty-third joint branch's second full run (52427324947), which tests an image with the desktop's sixty-seventh version. Its result is read when that run ends.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The work is done and in the twenty-third joint branch, whose full run is 52448023589. The coordinator reads it and lands it.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
- 2026-12-29T07:22Z Done by hand on the test PC with image 23: a person made for it changed their password in the installed Settings.
  - A wrong repeat and a wrong current password were each named at their own field, and nothing changed.
  - After a sign-out the old password was refused and the new one opened the account and its folder. The account was removed.
  - Left: the same as rows of the image tests, seen red without the page.
- 2026-12-29T07:22Z checked: A wrong current password changes nothing and says so at its field; two new ones that differ send nothing.
- 2026-12-29T17:28Z Taken up to close what is open: the row in the image tests gets a recovery key, pointer clicks and a picture of each step, and is to be seen red on an image without the page.
- 2026-12-29T17:31Z The fuller row and its red run (on an earlier image with no password page) are running on hosted runners.
- 2026-12-29T18:14Z On a hosted x86_64 machine, G7 passed whole on the image of base run 52553532420 (run 52575573550), with the fuller password row in 36 s: pointer and keyboard, the recovery key made with the account, the file from before, a picture of each step.
  - The same row on the image of base run 52393649404, which has no password page, was red (run 52579215181). These are trials; the row is on a local branch, not landed.
- 2026-12-29T18:14Z checked: On the TEST image, a person made for the test changes their password in the installed Settings; after a sign-out the new one opens the account and its folder, and the old one does not.
- 2026-12-29T18:14Z checked: The row was seen red with a build that has no password page, and green with the one that has it.
- 2026-12-29T18:15Z Read and in image 29: the row changes the password with pointer and keyboard, signs out, and shows that the old password opens nothing while the new one and the recovery key open the account and its files. 36 seconds. It closes when image 29's run is green.
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
- 2026-12-29T23:17Z done

## Result

On main with image 29: a person changes their own password in the installed Settings, by pointer and by keyboard, and signs in with the new one.
