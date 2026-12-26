---
id: T1806
title: Desktop: the apps you had open open again after a sign-in, and are offered after a fault
status: in-progress
owner: t1806-apps-again
area: kit
created: 2026-12-26
updated: 2026-12-26T22:30Z
parent: T426
---

## Goal

After a sign-in the apps that were open are to come back by themselves (D242). The compositor's half and the framework's half are on main. The desktop's program does not do its part yet: it starts none of the apps.

Example: a person has Files and a browser open and restarts. Files comes back with its window, because the base system starts Files at every sign-in and it asks for its windows itself. The browser stays closed. Its window is at its old place once the person opens it.

Seen on the test PC on 2026-12-26: after an end that nobody told the desktop, in the middle of a restore, the apps are only offered. Nothing on the screen shows that offer, so a person would see their windows gone without a word.

This is step 5 of the page kit/docs/proposals/restoring-apps.md:

- the starts, which need no design;
- the offer, which the menu bar shows (D242);
- the setting, and the box in the question before a restart or a sign-out.

The pictures of the windows (step 6) are not part of it.

## Done when

- [ ] After a sign-in the desktop's program starts the apps that were open, in the order the compositor gives, and says of each whether it runs; its own end in the middle loses none and starts none twice
- [ ] What was set aside after a fault is offered as Open the Apps You Had, and can be taken or dismissed; its look is settled with the owner first
- [ ] The setting that turns it off, and the box Open These Apps Again in the question before a restart or a sign-out, both reach the compositor
- [ ] Checked with real apps under our compositor, each check seen red, and seen on the image after a restart, a sign-out and a power cut

## Log

- 2026-12-26T22:08Z assigned: t1806-apps-again
- 2026-12-26T22:08Z started
- 2026-12-26T22:11Z Read the design and the code. Part 1 plan sent to kit-coordinator; writing it on kit/t1806-apps-again.
- 2026-12-26T22:16Z reworded the goal; it was:
  - After a sign-in the apps that were open are to come back by themselves (D242). The compositor's half and the framework's half are on main. The desktop's program does not do its part yet: nobody starts the apps.
  - Example: a person has Files and a browser open and restarts. Today both stay closed. Files has its window back at its old place once the person opens it.
  - Seen on the test PC on 2026-12-26: after an end that nobody told the desktop, in the middle of a restore, the apps are only offered. Nothing on the screen shows that offer, so a person would see their windows gone without a word.
  - This is step 5 of the page kit/docs/proposals/restoring-apps.md:
  - the starts, which need no design;
  - the offer, which the menu bar shows (D242);
  - the setting, and the box in the question before a restart or a sign-out.
  - The pictures of the windows (step 6) are not part of it.
- 2026-12-26T22:18Z c65c49998 on kit/t1806-apps-again: the starts of part 1 and their check (554-apps-again). Plain Node tests pass on the Mac. Hosted job gh-52016988449 builds and runs it.
- 2026-12-26T22:30Z First job (gh-52016988449): typecheck and kit-core's apps tests passed; npm test had the interface lists stale (fixed); the parts did not run (my call of behaviour.sh was wrong). Second job: gh-52018452322.
