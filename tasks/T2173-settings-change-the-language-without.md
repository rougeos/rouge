---
id: T2173
title: Settings — Change the language without losing the saved order or formats
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:16Z
parent: T498
---

## Goal

T172 requires a personal language before additional languages. The T2008 trial sends only the main language when returning to the computer default. Try that request with additional languages already saved against the T2170 reader and generated service.

Keep a reset of regional formats separate. A person must be able to review any change to the other languages before sending it. Use generated accounts and a private copy of the form. Leave the design with T372.

## Done when

- [x] Show what the old request does. Exercise returning to the computer language with and without an explicit clear, changing just the order and changing just the formats. Show the saved values, revision and parameters.
- [x] After a stale revision or an uncertain result, keep the newer choice for review for the same account only. Never send an automatic retry. Give a bounded replay and note what remains for the installed session.

## Log

- 2026-12-27T19:08Z started
- 2026-12-27T19:09Z Reproduced the old request at revision 7 with the T2008 draft and Kit b4426fca6. It sent only the revision and an empty language. The generated service refused the language field. The saved language, both alternatives, their order, the separate formats and revision all stayed unchanged.
- 2026-12-27T19:11Z The first bounded run confirmed the explicit clear, separate formats and reorder cases. It reached the 25-second limit after nine cases while creating a new service and file watch for each form. The next replay will share one generated service and watch while isolating each form and its requests.
- 2026-12-27T19:12Z The shared service passed all 16 trials with 19 Change requests. The new model sent nothing without a clear. After explicit review, revision 7 plus an empty language and empty list reached 8 with regional formats intact.
  - A reorder sent just the ordered list and revision. Changing or resetting regional formats sent just formats and revision. A late refusal and two different lost replies preserved a newer edit for review. Changing the account or losing permission retired the form.
- 2026-12-27T19:12Z checked: Show what the old request does. Exercise returning to the computer language with and without an explicit clear, changing just the order and changing just the formats. Show the saved values, revision and parameters.
- 2026-12-27T19:12Z One remaining race is when a person selects the original order again while the previous reorder is still pending. The memory guard deferred that check. Preparing the earlier 27 cases for comparison while local tests are paused.
- 2026-12-27T19:13Z The additional race surfaced a problem in the first private adapter. Restoring the original order while a reorder was in flight left Apply enabled after its success. Comparing the newer draft with the newly saved order now requires review before Apply.
  - The complete replay passed 18 generated service cases, including that comparison, and all 27 earlier form checks. The two slow reads returned after about two seconds while the list still showed the earlier revision.
- 2026-12-27T19:13Z The Mac memory warning recurred during the additional checks. The file event service alone used 4.5 to 5.5 GiB over 25 seconds. Kit and OS have the observations for T2052.
  - The build slot issue OS identified was separate. No stopped job showed up during these checks.
- 2026-12-27T19:14Z Replay with python3 -I -B -S build/t2173/replay.py. The private notes and final trace record 21 generated service requests and 28 earlier in-memory requests. No observation, answer or review sent a write. Only Apply did.
  - The trial checks saved values while the form is open. The Settings interface, restart, installed account service, locale availability and the next sign-in still need separate checks.
- 2026-12-27T19:14Z checked: After a stale revision or an uncertain result, keep the newer choice for review for the same account only. Never send an automatic retry. Give a bounded replay and note what remains for the installed session.
- 2026-12-27T19:16Z The independent replay passed all 18 generated service cases and all 27 earlier form checks. The two runs differed only by 2 ms at one delayed read. An order restored during an earlier save was kept for review.
  - Kit accepted b4426fca6 for OS group 14. Show a saved language as pending until sign-in has applied it. T498 keeps the installed check.
- 2026-12-27T19:16Z done

## Result

The trial kept regional formats when the person explicitly cleared additional languages and returned to the computer language. No change was sent while the choices conflicted. An edit made during an earlier save survived for review.

Only the private form and generated service were exercised. No installed sign-in or Settings screen was changed.
