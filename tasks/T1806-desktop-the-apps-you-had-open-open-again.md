---
id: T1806
title: Desktop: the apps you had open open again after a sign-in, and are offered after a fault
status: in-progress
owner: t1806-apps-again
area: kit
created: 2026-12-26
updated: 2026-12-30T06:52Z
parent: T426
preview: canvas kit/t1806-offer: Desktop: the apps you had open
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

## Choice

After a crash or a power cut, the desktop does not open your apps again by itself: it offers to. How should the offer look? Open Preview shows the three ways, and also the box in the Restart window and the setting.

1. 3: the notice, with its answers in sight
2. 2: our usual notice
3. 1: an item in the menu bar
4. Not yet, see my note

Lean: 1

## Answer

- 2026-12-28T10:30Z option 2: 2: our usual notice

## Thread

- 2026-12-27T01:45Z agent, iteration 1: How the desktop offers your apps when it did not open them again: three ways in one view, light and dark.
  - Look at Show: 1 (menu bar), 2 (our notice), 3 (with its answers in sight); Apps: one, five, one removed, nine. The app icons are stand-ins.
  - I would take 3, because a question should show its answers without the pointer. It takes more room than our other notices. With 3, a mistaken Not Now still leaves it in the column for 7 days; with 1 and 2 it is gone.
  - With short words 2 reads well too, so 3 leads by less than it might.
  - Also in the view: Restart, Sign Out (the box) and Setting.
  - your turn: 1, 2 or 3? And the box and the setting: good as drawn?
- 2026-12-28T08:52Z owner: I can't open the preview (no worktree on this machine).
- 2026-12-28T09:00Z agent: The preview opens again. Its folder had been cleared from this Mac; it is back, and up to date.
  - Your turn, as before: which way should the desktop offer your apps when it could not open them again? 1 is an item in the menu bar, 2 our usual notice, 3 the notice with its answers in sight. I would take 3.
- 2026-12-28T13:09Z agent: A correction to the question you answered on 28 December: it said that after a crash or a power cut the desktop does not open your apps again by itself. That was wrong.
  - They do come back after a crash and a power cut, as you decided in D242.
  - The notice you chose is for the rarer cases: when bringing the apps back took the desktop down with it, when memory was too short to open them all, or when you held Shift at the sign-in to keep them closed.
  - Your choice, our usual notice, stands. Nothing to do, unless this changes your mind.

## Done when

- [x] After a sign-in the desktop's program starts the apps that were open, in the order the compositor gives, and says of each whether it runs; its own end in the middle loses none and starts none twice
- [ ] What was set aside after a fault is offered as Open the Apps You Had, and can be taken or dismissed; its look is settled with the owner first
- [x] The setting that turns it off, and the box Open These Apps Again in the question before a restart or a sign-out, both reach the compositor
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
- 2026-12-27T01:43Z Part 2, the design: one canvas entry, 'Desktop: the apps you had open', on kit/t1806-offer; pictures read in light and dark, types pass. Waiting for the coordinator to look before anything goes to the owner.
- 2026-12-27T01:45Z preview: canvas kit/t1806-offer: Desktop: the apps you had open
- 2026-12-28T09:00Z asked: After a crash or a power cut, the desktop does not open your apps again by itself: it offers to. How should the offer look? Open Preview shows the three ways, and also the box in the Restart window and the setting. (1: 3: the notice, with its answers in sight; 2: 2: our usual notice; 3: 1: an item in the menu bar; 4: Not yet, see my note)
- 2026-12-28T10:30Z answered: option 2 (2: our usual notice)
- 2026-12-28T10:44Z The owner chose option 2 (our usual notice). Plan sent to kit-coordinator; no compositor change is needed, as the feed already has the offer and its two answers. Waiting for a go before writing.
- 2026-12-28T10:51Z Built on kit/t1806-notice (ab50fab24): the offer as a notification (no compositor change). Rules tests 49 pass, each new one seen red with its fault; types pass. The compositor check of Open, Not Now and the counts, with four faults, runs hosted (gh-52279565240).
- 2026-12-28T11:34Z Hosted gh-52283022973: apps-again 17 of 17, and each of four faults turns its own check red. main merged (dc77c41fa); the full kit run is on.
- 2026-12-28T11:55Z The offer is handed in: kit/t1806-notice dc77c41fa, run 52286575180 passed, hosted check 17 of 17 with four faults seen red. Left: the box and the setting.
- 2026-12-28T12:47Z Handoff: kit/t1806-notice dc77c41fa is pushed and handed in (run 52286575180 passed), waiting to land.
  - Left: the box in Restart and Sign Out (check T2200's closing order first), then the setting. No job running.
- 2026-12-28T13:19Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T15:24Z blocked: Waits for T2200's closing order on main (the 63rd build): the box Open These Apps Again in the question before a restart or a sign-out comes next, then the setting. The offer after a fault is on main.
- 2026-12-30T02:55Z unblocked
- 2026-12-30T02:55Z Taken up again: the order of closing that it waited for (T2200) is on main since the 59th and 64th builds. What is left is the box in the question, the setting and the trials.
- 2026-12-30T03:03Z The box (question before a restart or a sign-out) and the setting (Settings, General) built on kit/t1806-setting; no compositor change. Node tests and types pass, each new rule seen red. Pushed; hosted checks next.
- 2026-12-30T04:04Z Box and setting, hosted checks on kit/t1806-setting: apps-again all pass (gh-52674116966); each new step seen red with its fault (answer unsaid, inverted, setting ignored, setting never told). Found and fixed on the way: a word of the setting said to a compositor that asked for nothing of it stopped it hearing the desktop (typing-item red); now gated, typing-item 8 of 8 clean (gh-52674097447). Full run 52674088673 running.
- 2026-12-30T04:16Z checked: The setting that turns it off, and the box Open These Apps Again in the question before a restart or a sign-out, both reach the compositor
- 2026-12-30T04:16Z Result for kit-coordinator: the box and the setting are on kit/t1806-setting at 65c09abcf3, run 52674088673 passed (arm64; x86_64 not run). Not merged. Done-when 4 on an image is still to do, and whether the box and the setting are good as drawn was never answered.
- 2026-12-30T04:54Z Joined the 79th build at 65c09abcf3.
- 2026-12-30T06:34Z Nobody is at work on it: the box and the setting are in the 79th build, which is in its last checks. After it lands, what is left is the trial on an image, and the owner's look at the box and the setting.
- 2026-12-30T06:52Z On main with the 79th build (1aee2b5fa9). Left: the trial on an image, and the owner's look at the box, the switch and the offer after a fault.
