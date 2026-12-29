---
id: T2352
title: Dev mode: the switch
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T05:19Z
parent: T826
---

## Goal

An administrator turns dev mode on for their own account, with their password. With it off, nothing changes.

It is the first piece of the dev environments (T826, D432, D457).

## Done when

- [x] The mark belongs to the system and is written by the account service; no program of the person can set it
- [x] The words of the call are with Apps and Kit before it is built
- [x] An account that stops being an administrator loses it

## Log

- 2026-12-28T10:05Z started
- 2026-12-28T10:05Z Reading T826's design and the account service as it is on main. First come the words of the call and half a page for the coordinator; no code before Apps and Kit have them.
- 2026-12-28T10:06Z The coordinator put T1813's stage 4 and T2341 before this. The words and the half page are nearly ready and still go out first; nothing is built.
- 2026-12-28T10:11Z The words and the half page are with the coordinator, for Kit and Apps: a field in the person's own row, a call with their password to switch it on, none to switch it off. It waits behind T1813's stage 4 and T2341.
- 2026-12-28T15:51Z The page is brought up to T2341's code, with the words for Kit and Apps as a page of their own. Both are with the coordinator; no code before Kit and Apps agree.
  - The field, the word and the call are as before. New: the examples, the image tests from AC19, and who asks for dev mode and where each reads the answer.
  - The service that answers for host commands (T2355) reads no dev mode yet, and no app reaches it. Hearing it only with dev mode on is T2356's.
- 2026-12-28T15:53Z The words of dev mode's switch are sent to Kit and Apps: a field and a word in the administrator's own row, and one call. Turning on takes the password, turning off does not. It goes off by itself when the account stops being an administrator's.
- 2026-12-28T15:55Z Kit and Apps agree to the words as they are. The code comes after the new password from an administrator (T2341), on top of it.
- 2026-12-28T16:40Z Kit and Apps agreed to the words of the interface as they are. The code comes after T2341's push, on a branch of its own.
- 2026-12-28T19:50Z The code is at work on a branch of its own, on top of T2341: the call, the field and the word in the administrator's own row, and the image tests AC19 and AC20. Local, nothing pushed.
- 2026-12-28T20:07Z Built, local, with the coordinator to be read: the call, the field and the word, and what takes it away with an administrator's right. Unit tests and check-sources pass; the image tests AC19 and AC20 have not run yet.
- 2026-12-28T20:15Z The code is read and approved by the coordinator. Outside readings are under way; the points of the first are repaired, and the commit waits for the second.
- 2026-12-28T20:27Z Review points repaired, with their tests; local, with the coordinator to be read. It is pushed once T2341's run on an image is right.
- 2026-12-28T20:27Z checked: The words of the call are with Apps and Kit before it is built
- 2026-12-28T20:27Z checked: An account that stops being an administrator loses it
- 2026-12-28T20:27Z The coordinator has read and approved the repairs. The push waits for T2341's run and for the image of the twenty-second joint branch. Unit tests show that the mark goes with the right; the first item stays open until AC19 and AC20 have run on an image.
- 2026-12-28T21:00Z The twenty-second joint branch and T2341's test repair are merged into base/dev-mode, without a conflict; the source checks pass on the merged tree. The push waits for the twenty-second's image.
- 2026-12-28T21:00Z Unit tests on the merged tree: 371 passed without the searches, 77 of the searches passed with 0 violations; the same 371 pass as the image build runs them. The three longest searches were not repeated on the merged tree.
- 2026-12-28T21:37Z Pushed: base/dev-mode at 31aa5e16c, with the repaired twenty-second joint branch merged in. Run 52390791627 builds the image and runs its lint and the accounts tests; run 52390791498 has the tests that need root.
  - AC19 and AC20 run on an image for the first time there.
- 2026-12-28T22:24Z Run 52390791498 (the tests that need root, on 31aa5e16c) read: red in the one known test alone, which needs a newer OpenSSL than that runner has. 66 and 21 tests passed, and the two parts with a job of their own.
- 2026-12-28T23:36Z The branch's image run (52390791627) is green but for its two new account tests, AC19 and AC20: three checks of about twenty.
  - Whether the service or the tests are wrong is looked at now, before the twenty-third joint branch's second run.
- 2026-12-28T23:43Z The image of 31aa5e16c7: every row is green but AC19 and AC20. The faults are in the two rows, and the service does what its interface says.
  - AC19: the password with "off" was never sent, and a restart of the service signs everybody out, so nobody had a file.
  - AC20: the change that was to have the files written anew changed nothing.
  - Repaired on base/dev-mode, not pushed; both rows are still to run on the image, and the part of AC19 after the restart has never run.
- 2026-12-28T23:43Z The three red checks were the tests' own, and the service does what its interface says: from the moment a change of the right is written down it refuses that person.
  - Repaired (a5f20d52f3), and the account rows (AC) run by hand on the same image.
- 2026-12-29T00:04Z Dev mode's rows are green on an image (run 52410689808), the part after a restart of the computer too. It goes in with the twenty-third.
- 2026-12-29T01:42Z checked: The mark belongs to the system and is written by the account service; no program of the person can set it
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589: every row passed. main's own full run is 52455504048.
- 2026-12-29T05:19Z done
