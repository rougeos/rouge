---
id: T1806
title: Desktop: the apps you had open open again after a sign-in, and are offered after a fault
status: in-progress
owner: t1806-apps-again
area: kit
created: 2026-12-26
updated: 2026-12-27T01:32Z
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

- [x] After a sign-in the desktop's program starts the apps that were open, in the order the compositor gives, and says of each whether it runs; its own end in the middle loses none and starts none twice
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
- 2026-12-26T23:02Z Faults (gh-52020449556, before the merge): clean 10/0 twice; each of seven faults turned its own check red; the Rust unit test red with the core rule removed. Coordinator's two repairs done and T1781's branch merged (2810d59cd). Running: merged branch gh-52020971276, one more fault gh-52022043706.
- 2026-12-26T23:09Z The base's side sees no reason to wait. Two things come from it. A reading of a sign-in with ten apps on a computer with 8 GB before people get it: the apps are started one, then two at a time, but nothing looks at the free memory. And once the start of an app can wait for the person's first answers (T1733), a start after a sign-in puts no question in front of anybody: such an app is not started, and asks at the next press.
- 2026-12-26T23:13Z Race with an app that asks by itself (Apps' review): confirmed from the code, our Activate was an ordinary launch. Repair pushed (ea42ca79e); checks and two faults in job gh-52023244276. notices.open-again red: 10 runs each on the head and on 77451d153, jobs gh-52023070651 and gh-52023085211.
- 2026-12-26T23:16Z Apps' question (#12127): a restore can reach an app while an Open is unanswered (offer taken, or our second call; also after the 3 s first question at sign-in). Answered by agentcom with the lines and the smallest rule; nothing built.
- 2026-12-27T00:08Z Part 1 at 91fcf6bde. Hosted: apps-again and window-restore 32 of 32 on arm64 (52028331022) and x86_64 (52028343343); the deliberate fault turns again.a-call-after-it-has-its-windows-is-nothing red (52028355405). notices.open-again was the check's own, repaired by the coordinator in their tree. Reported to kit-coordinator.
- 2026-12-27T00:10Z Each never-red line gets its own fault (job gh-52029602474). The killed check never met its case (the start is said within milliseconds); changed at 9055f26f4.
- 2026-12-27T00:58Z Every line of the new checks has now been seen red (52029602474, 52033026440). Clean at dc17fe9d9: x86_64 apps-again and window-restore 32 of 32 (52033038672), arm64 apps-again 13 of 13 (52033026440).
- 2026-12-27T01:31Z checked: After a sign-in the desktop's program starts the apps that were open, in the order the compositor gives, and says of each whether it runs; its own end in the middle loses none and starts none twice
- 2026-12-27T01:31Z On main (bdbc2b254), its first part. The apps that were open start again after a sign-in. 13 checks ran on both processor types.
  - Next is the offer after a fault, as a design round. On an image it is not seen yet.
- 2026-12-27T01:32Z Part 2 begun on kit/t1806-offer: the design of the offer, the box and the setting, one canvas entry.
