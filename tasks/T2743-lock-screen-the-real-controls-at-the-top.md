---
id: T2743
title: Lock screen: the real controls at the top right look as agreed
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

The owner, 2026-12-29, of the first start of the M1 laptop (image 28, the desktop's 72nd build): "The controls top right of lock screen don't have the look we agreed on."

What was agreed: the look of T310, and on 2026-12-30 in T2595 "Let's keep what we have today", with no users icon where one person has an account.

## Choice

The controls at the top right of the locked screen: what still looked wrong to you?

We compared the real screen with the look you agreed to. The button for other people is now gone when the computer has one account; that comes with the next build but one. The bar's size and place are as agreed.

Three things still differ:
- There is no accessibility button, because there is no menu behind it yet.
- The keyboard layout is shown only when you have more than one.
- The bar and the password field are light, because the laptop is in the light appearance. The design was drawn in both.

1. Those are fine: it was the extra button
2. The bar should be dark, also in the light appearance
3. Show the keyboard layout always
4. Something else (I write it)

## Done when

- [ ] The real locked screen and sign-in are drawn beside the approved look, and each difference is named with its cause
- [ ] The differences are gone, or the owner has said that they may stay
- [ ] Seen on the M1 laptop

## Log

- 2026-12-30T07:15Z Kit design agent: comparing the real lock and sign-in programs with the approved canvas, off screen
- 2026-12-30T09:09Z Took over after the earlier agent was cut off. Found: the one-person fix written and not committed, real pictures made (hosted job) and canvas comparisons. Finishing: proof, pictures, the list of differences.
- 2026-12-30T09:28Z With one account the locked screen no longer shows the button for somebody else (kit/t2743-lock-controls, 1cc29ba5c8).
  - Seen on the real program under our compositor, before and after; the new check is red without the change (hosted job gh-52718474760; the between, sign-in and lock parts green with it).
  - Pictures and the list of the other differences from the agreed look are with the coordinator.
- 2026-12-30T09:32Z Read by the coordinator at 1cc29ba5c8, with the pictures: right. In Build 81.
  - The bar's place and size are those of the agreed look.
  - Still different from it: no accessibility button (there is no menu for it yet), and the keyboard layout is shown only where there is more than one.
- 2026-12-30T09:32Z asked: The controls at the top right of the locked screen: what still looked wrong to you? We compared the real screen with the look you agreed to. The button for other people is now gone when the computer has one account; that comes with the next build but one. The bar's size and place are as agreed. Three things still differ: - There is no accessibility button, because there is no menu behind it yet. - The keyboard layout is shown only when you have more than one. - The bar and the password field are light, because the laptop is in the light appearance. The design was drawn in both. (1: Those are fine: it was the extra button; 2: The bar should be dark, also in the light appearance; 3: Show the keyboard layout always; 4: Something else (I write it))
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
