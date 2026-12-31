---
id: T2595
title: Lock screen — Compare the current top bar with softer controls
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-31T03:47Z
parent: T497
preview: canvas kit/t2595-lock-controls: Lock controls: several people; Lock controls: four ways side by side; Lock controls A: today; Lock controls B: setup's soft controls; Lock controls C: dark smoke; Lock controls D: softer shape; Lock controls: states, dark background; Lock controls: states, bright picture; Lock controls: states, busy picture
priority: high
---

## Goal

Have a separate Kit agent show how the softer system controls from the fourth onboarding preview work on the lock screen. Compare them with the existing bar, including the open menus. Use the soft controls entry on kit/t497-look as a reference.

Owner, 2026-12-29, in T497

“For the soft controls, the look is interesting, but I need to see how it interacts with the lock screen. Get another agent to work on this in a different task and give me options. Not a blocker for you (re-use the existing look for now).”

## Thread

- 2026-12-29T11:28Z agent, iteration 1: Four looks for the lock screen's controls: A today, B setup's soft ones, C dark smoke, D today's color with a softer shape.
  - Start with 'four ways side by side', then open each one: its knobs change the background, the open menu, sign-in, and reduced transparency.
  - B can't be read on a bright picture. I'd pick C: soft like setup's, always readable; D is the smallest change.
  - The first Open Preview may take a few minutes to build.
  - your turn: B as it is anyway, C, D, or keep today's?
- 2026-12-30T03:51Z owner: What is this users icon? If there's only one user there should be no icon at all. Also, show me examples with multiple users, like we had when we were working on the lock screen.
- 2026-12-30T04:01Z agent: It is the button "Sign In as Someone Else". You are right: with one person on the computer it goes, here and on the real locked screen.
  - Next iteration: the four looks for a computer with one person, without the icon, and for one with several people, with their pictures as in our lock screen round (T310). I post here when they are in the preview.
- 2026-12-30T04:13Z agent, iteration 2: With one person the icon is gone; with several, their pictures are the way to somebody else, so there is no icon there either.
  - Open 'Lock controls: several people' (look and number of people are knobs, a press on a picture picks that person); the other tabs have the same number knob, and every bar is now as tall as the pictures, as you settled then.
  - your turn: which look, with one person and with several (I'd still take C for both: the pictures stand the same in all four, and C reads over any background).
- 2026-12-30T04:25Z owner: Let's keep what we have today.
- 2026-12-30T04:35Z agent: Today's look stays. The one change is what you asked for before: with one person on the computer, the users icon goes away. The real lock screen gets that in T2316.

## Done when

- [x] Give the owner lock screen options in Open Preview. Show the existing controls and the softer alternative against both bright and dark backgrounds with a menu open.
- [x] Record the owner’s choice and tell Apps. Setup keeps the current standard bar while the comparison is open.

## Log

- 2026-12-29T11:20Z assigned: t2595-lock-controls
- 2026-12-29T11:28Z started
- 2026-12-29T11:28Z preview: canvas kit/t2595-lock-controls: Lock controls: four ways side by side; Lock controls A: today; Lock controls B: setup's soft controls; Lock controls C: dark smoke; Lock controls D: softer shape; Lock controls: states, dark background; Lock controls: states, bright picture; Lock controls: states, busy picture
- 2026-12-29T11:28Z Four ways on the canvas at 210729e1b4 (kit/t2595-lock-controls): today, setup's soft controls, dark smoke, today's color with a softer shape.
  - Contrast worst case, signs on a white picture with the lock's veil: today light 13.0 / dark 7.5, soft 1.8 (fails), smoke 7.9 (5.0 with no veil), softer shape 14.6 / 10.7.
  - Pictures made off screen with the module of T2575: main has no kept module for its Rust, so Open Preview will compile one first.
- 2026-12-29T11:29Z The coordinator looked at the pictures: B cannot be read over a bright or a busy picture, C and D can in all four backgrounds. The way of its choice is the owner's.
  - Found on the way: the ring of the keyboard's focus is weak on the bar in every way, today's too. It is made stronger in the way that is chosen.
- 2026-12-29T11:29Z assigned: kit-coordinator
- 2026-12-30T00:54Z priority: high
- 2026-12-30T04:01Z The owner, 2026-12-30T03:51Z, in the thread: "What is this users icon? If there's only one user there should be no icon at all. Also, show me examples with multiple users, like we had when we were working on the lock screen."
  - The icon is the way to somebody else from T2316. The examples with several people are those of T310.
- 2026-12-30T04:13Z preview: canvas kit/t2595-lock-controls: Lock controls: several people; Lock controls: four ways side by side; Lock controls A: today; Lock controls B: setup's soft controls; Lock controls C: dark smoke; Lock controls D: softer shape; Lock controls: states, dark background; Lock controls: states, bright picture; Lock controls: states, busy picture
- 2026-12-30T04:13Z Iteration 2 on kit/t2595-lock-controls (6719ccba6e): no icon with one person in all four looks.
  - Several people (2, 3, 5): the pictures of T310 beside the bar (BarPeople, the round's own), ringed, the chosen one in the accent; name, gold color and 'Signed in' follow the person. New entry 'Lock controls: several people'.
  - All four bars are 32 pt tall now (B, C, D were 36), as T310 settled for a bar beside pictures.
  - The lock program itself is unchanged in what it shows: the button with one person is T2316's to mend, as logged there.
  - Drawn off screen at scales 1 and 2, light and dark, types clean; no native build needed for Open Preview. A press on a picture was not tried in a window.
- 2026-12-30T04:35Z The owner, 2026-12-30T04:25Z, in the thread: "Let's keep what we have today."
  - So look A, today's controls, stays; B, C and D are dropped.
  - What the owner said at 03:51Z still holds: with one person on the computer there is no users icon. That is built on the real locked screen in T2316.
- 2026-12-31T03:47Z checked: Give the owner lock screen options in Open Preview. Show the existing controls and the softer alternative against both bright and dark backgrounds with a menu open.
- 2026-12-31T03:47Z checked: Record the owner’s choice and tell Apps. Setup keeps the current standard bar while the comparison is open.
- 2026-12-31T03:47Z done

## Result

The owner, 2026-12-30: "Let's keep what we have today." The controls stay as they are.

What went with it, no icon for others where the computer has one person, is on main with the 83rd build (6d5310e686). Apps is told: Setup keeps the standard bar.
