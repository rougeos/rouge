---
id: T2573
title: Desktop: a small piece of an app that stays over the other windows, such as a dictation app's
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T19:25Z
---

## Goal

Some apps show a small piece that stays over the other windows: a dictation app's sign that it is listening, a call's controls, a timer.

On our desktop only the desktop's own programs can do that. One dictation app of our catalog does not start at all for that reason (seen on the test computer, 2026-12-29).

To prepare for the owner: which apps need it, what a person would see and allow, and how it can never cover a question of the system or the lock screen.

## Choice

May an app that a person installs keep a small sign on the screen, on top of all other windows?

**An example.** Ana installs a dictation app. While she speaks, it wants to show a small "I'm listening" sign, and the sign should stay visible while she works in her letter. The buttons to mute or end a call, and a running timer, are the same kind of thing.

**Today** no installed app can do this. If she clicks into her letter, the letter covers the sign. One dictation app that we tried does not even start, because it cannot show its sign.

**The choices**

(1) **Yes, but the person is asked first, once for each app.** The first time the app wants to show its sign, the system asks Ana: "May this app show a small sign on top of your other windows?" After a no, the app still runs and the sign is not shown. She can change her answer in Settings at any time.
- What it gains: nothing sits on top of her work that she did not agree to.
- The price: one more question to people. You decided that an app asks for everything in one dialog at its first start, and never again. An app does not tell us beforehand that it will want a sign, so this question would come later, when the sign is first wanted. So it is an exception to that decision. The camera is one already: that question comes when an app first wants to use it.
- It is also the most work, about twice that of choice 2. Neither is large.

(2) **Yes, for every app, without a question.** The sign simply appears.
- What it gains: such apps work from the start, and nobody is asked anything.
- The price: any installed app can put an advertisement or a fake button on top of Ana's work. She can hide it, but only after it was there.

(3) **No.** It stays as it is today.
- What it gains: only the system itself can ever put something on top of her windows. No work.
- The price: the dictation app still does not start, unless its maker changes it. The buttons of a call can be covered by another window.

**Our pick is 1.** Such signs are useful, and what sits on top of everything should be there because the person said so.

**The same with 1 and 2**
- The sign stays small, and never covers a question of the system, a place where the system asks for a password, or the locked screen.
- It cannot take over the keyboard.
- The menu bar says which app the sign belongs to, and can hide it.

**One thing that a yes does not solve.** The dictation app would start and show its sign. But it still could not type the words into Ana's letter, because no installed app may type into another app. That is a question of its own, and I bring it to you separately.

1. Yes, but the person is asked first, once for each app
2. Yes, for every app, without a question
3. No, only the system itself

Lean: 1

## Answer

- 2026-12-30T06:58Z option 2: Yes, for every app, without a question; Owner (2026-12-29): Allow without a per-app prompt (like macOS), but with heavy compositor guardrails so small floating pills like Spokenly are effectively the only possible use case: (1) strict z-order ceiling below lock/sign-in/password/permission dialogs/notifications/menu bar/dock (and hidden while locked or during secure prompts), (2) tight bounding-box size cap AND per-app surface count cap (1-2 max, preventing tiling bypass), (3) exclusive_zone clamped to 0, (4) keyboard_interactivity clamped to non-stealing/none, (5) ignore overlay/background layers (single floating-above-normal-windows layer only), (6) torn down immediately on app quit, and (7) a floating layer surface does NOT satisfy the core requirement that an app must have a real window OR a status icon to stay running.

## Done when

- [x] The owner has chosen whether other makers' apps may show a small piece over the other windows, and how a person allows it
- [ ] What was chosen is built, or the refusal is told to the app so that it can start without the piece

## Log

- 2026-12-29T10:36Z assigned: t2573-owner-page
- 2026-12-29T10:47Z Question drafted for the coordinator (build/kc/handoff/t2573-question.md), not sent. Recommends: allowed per app after the person says yes. The app that gives up appears to be Spokenly (read from its program, not run).
- 2026-12-29T10:48Z assigned: kit-coordinator
- 2026-12-29T10:48Z asked: May an app that a person installs keep a small sign on the screen, on top of all other windows? **An example.** Ana installs a dictation app. While she speaks, it wants to show a small "I'm listening" sign, and the sign should stay visible while she works in her letter. The buttons to mute or end a call, and a running timer, are the same kind of thing. **Today** no installed app can do this. If she clicks into her letter, the letter covers the sign. One dictation app that we tried does not even start, because it cannot show its sign. **The choices** (1) **Yes, but the person is asked first, once for each app.** The first time the app wants to show its sign, the system asks Ana: "May this app show a small sign on top of your other windows?" After a no, the app still runs and the sign is not shown. She can change her answer in Settings at any time. - What it gains: nothing sits on top of her work that she did not agree to. - The price: one more question to people. You decided that an app asks for everything in one dialog at its first start, and never again. An app does not tell us beforehand that it will want a sign, so this question would come later, when the sign is first wanted. So it is an exception to that decision. The camera is one already: that question comes when an app first wants to use it. - It is also the most work, about twice that of choice 2. Neither is large. (2) **Yes, for every app, without a question.** The sign simply appears. - What it gains: such apps work from the start, and nobody is asked anything. - The price: any installed app can put an advertisement or a fake button on top of Ana's work. She can hide it, but only after it was there. (3) **No.** It stays as it is today. - What it gains: only the system itself can ever put something on top of her windows. No work. - The price: the dictation app still does not start, unless its maker changes it. The buttons of a call can be covered by another window. **Our pick is 1.** Such signs are useful, and what sits on top of everything should be there because the person said so. **The same with 1 and 2** - The sign stays small, and never covers a question of the system, a place where the system asks for a password, or the locked screen. - It cannot take over the keyboard. - The menu bar says which app the sign belongs to, and can hide it. **One thing that a yes does not solve.** The dictation app would start and show its sign. But it still could not type the words into Ana's letter, because no installed app may type into another app. That is a question of its own, and I bring it to you separately. (1: Yes, but the person is asked first, once for each app; 2: Yes, for every app, without a question; 3: No, only the system itself)
- 2026-12-30T06:58Z answered: option 2 (Yes, for every app, without a question); Owner (2026-12-29): Allow without a per-app prompt (like macOS), but with heavy compositor guardrails so small floating pills like Spokenly are effectively the only possible use case: (1) strict z-order ceiling below lock/sign-in/password/permission dialogs/notifications/menu bar/dock (and hidden while locked or during secure prompts), (2) tight bounding-box size cap AND per-app surface count cap (1-2 max, preventing tiling bypass), (3) exclusive_zone clamped to 0, (4) keyboard_interactivity clamped to non-stealing/none, (5) ignore overlay/background layers (single floating-above-normal-windows layer only), (6) torn down immediately on app quit, and (7) a floating layer surface does NOT satisfy the core requirement that an app must have a real window OR a status icon to stay running.
- 2026-12-30T06:59Z checked: The owner has chosen whether other makers' apps may show a small piece over the other windows, and how a person allows it
- 2026-12-30T06:59Z The answer is recorded as D484, with the owner's seven limits; it lands with the 80th build. The work waits behind what the M1 needs.
- 2026-12-30T19:25Z A real app to try this with: Spokenly's floating dictation bar uses gtk-layer-shell. Its package now chooses Wayland by itself where the desktop offers the interface, and X11 otherwise (from the app packages' coordinator).
