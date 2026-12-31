---
id: T2452
title: Start-up: a word on the screen when no desktop has come after 25 seconds
status: in-progress
owner: t2452-slow-start
area: os
created: 2026-12-28
updated: 2026-12-31T04:53Z
parent: T1540
---

## Goal

On a product image the start-up picture stands still while the sign-in screen is tried again: up to two minutes, without a word.

A person cannot tell that from a computer that hangs, and may hold the power button in the middle of it. After 25 seconds the screen should say that it is still starting. A usual start is over by then.

Asked for by Kit for the start without a black moment (T1631). The screen of a computer that cannot start (T1540) stays what comes at the end.

## Choice

When a start takes longer than 25 seconds, the screen says one line until the sign-in screen comes. A usual start is over long before and shows nothing.

Today it says: "This computer is still starting. It can take a few minutes." It is there so that nobody holds the power button in the middle of a repair.

Which words do you want?

1. Keep it: This computer is still starting. It can take a few minutes.
2. Shorter: Still starting…
3. With the warning: Still starting. Please do not turn off this computer.

Lean: 1

## Answer

- 2026-12-31T04:52Z option 1: Keep it: This computer is still starting. It can take a few minutes.; Text is fine. I'll want to review the design at some point when we decide on the actual appearance of the boot screen.

## Done when

- [ ] On a product image a word stands on the screen when neither the sign-in screen nor the setup has come 25 s after the kernel's first line, and goes when one of them comes
- [ ] It never comes over a sign-in screen, a setup or a person's session that is there
- [x] An image test holds it: a first attempt that fails, one that comes late, and a usual start that shows no word
- [x] The owner has chosen the words

## Log

- 2026-12-28T19:18Z It takes one more line with it: the setup of a new computer gives way to the screen of a computer that cannot start after 5 ends within 10 minutes (today 8 within 5). Kit's setup ends itself after 60 s without a picture, and would never reach today's limit (T1631).
- 2026-12-28T19:26Z assigned: t2452-slow-start
- 2026-12-28T19:26Z started
- 2026-12-28T19:27Z A design page is written and waits for the coordinator's reading; nothing is built yet.
- 2026-12-28T19:52Z Built and tried in a virtual machine: after 25 s without a sign-in screen one large line says the computer is still starting, and it goes when the screen comes. A usual start shows nothing. Not pushed; the image test is written and has not run.
- 2026-12-28T19:52Z A setup that never drew a picture counts as shown (accepted by the coordinator); its limit is now 5 ends in 10 minutes.
- 2026-12-28T19:53Z Built: 25 s after the start, with no sign-in screen or setup yet, one line says "This computer is still starting. It can take a few minutes." It goes when a screen comes. An image with a sign-in screen and no text login shows no status lines of systemd.
- 2026-12-28T19:53Z Measured in a virtual machine: no word on a usual start; the word at 25 s when the screen fails or comes late, in large letters. The image test has not run yet.
- 2026-12-28T19:53Z Follow-up, not to be done now: rouge-screen-late.service fails after 60 s while the first run holds the lock, seen only in the journal.
- 2026-12-28T20:24Z A limit, from reading: while an attempt holds the screen without finishing a picture, the word is not seen; it shows only between attempts. Raised with the coordinator.
- 2026-12-28T21:06Z The image test of the slow start is green. A further change for a start that fails is committed locally and not tried yet; notes written for who goes on.
- 2026-12-28T21:26Z Tried on a virtual machine: the local changes are not yet enough for a start that fails; one more piece is proposed to the coordinator, not built.
- 2026-12-28T22:16Z Committed: the initramfs's service manager writes no status line. dracut run with the module places all the new files; boot checks next.
- 2026-12-28T22:29Z Tried on a virtual machine with the new files in the initramfs: a failed start counts and restarts, four runs out of four where the check's condition held.
- 2026-12-28T22:40Z Both other branches are merged and the source checks pass. Committed locally, waiting for the coordinator's reading before the push.
- 2026-12-29T00:06Z The image with the slow start's word is built and its lint is green (run 52401185246). The two update groups that judge it run by hand (52413837357).
- 2026-12-29T00:36Z checked: An image test holds it: a first attempt that fails, one that comes late, and a usual start that shows no word
- 2026-12-29T00:36Z Green on an image (run 52413837357): with a failed first attempt and a late one the word is shown, a usual start shows none, and none is left behind a sign-in screen that came late. It is in the twenty-third joint branch.
  - Left: the same seen on a product image, and the owner's words.
- 2026-12-29T00:36Z asked: When a start takes longer than 25 seconds, the screen says one line until the sign-in screen comes. A usual start is over long before and shows nothing. Today it says: "This computer is still starting. It can take a few minutes." It is there so that nobody holds the power button in the middle of a repair. Which words do you want? (1: Keep it: This computer is still starting. It can take a few minutes.; 2: Shorter: Still starting…; 3: With the warning: Still starting. Please do not turn off this computer.)
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
- 2026-12-31T04:52Z answered: option 1 (Keep it: This computer is still starting. It can take a few minutes.); Text is fine. I'll want to review the design at some point when we decide on the actual appearance of the boot screen.
- 2026-12-31T04:53Z checked: The owner has chosen the words
- 2026-12-31T04:53Z Coordinator: the words stay as they are. The owner wants to see the design when the look of the start-up screen is decided; that is a design task of its own now, with the desktop's coordinator. Left here: the word seen on a product image, and that it never comes over a screen that is there.
