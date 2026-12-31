---
id: T2743
title: Lock screen: the real controls at the top right look as agreed
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T20:32Z
blocked: waiting for the owner's answer
waiting: the owner
preview: canvas kit/t2743-look: Lock screen controls: which bar?
---

## Goal

The owner, 2026-12-29, of the first start of the M1 laptop (image 28, the desktop's 72nd build): "The controls top right of lock screen don't have the look we agreed on."

What was agreed: the look of T310, and on 2026-12-30 in T2595 "Let's keep what we have today", with no users icon where one person has an account.

## Choice

Which bar did you agree to? Open Preview shows all of them, numbered, in light and dark.

If it is none of them, write what you remember: its color, its icons, or where you saw it.

1. 2 or 3: the bar of December 23
2. 4: setup's soft controls
3. 5: dark smoke
4. 6: softer shape
5. None of these (I write it)

## Thread

- 2026-12-30T19:49Z agent, iteration 1: Open Preview shows the lock screen as it is now, and the look we agreed on, each in light and dark.
  - Set side by side, the bar has the same place, size, shape and colors. Two buttons are missing today:
  - Accessibility: its menu is not built yet.
  - The keyboard layout: it shows only when you have more than one.
  - The laptop also had a button for other people. With one account it is gone from image 33 on.
- 2026-12-30T20:28Z owner: No, that's not the control bar that I agreed to.
- 2026-12-30T20:29Z agent: You are right: what I labelled "as agreed" is not what you agreed to. I am going back through the lock screen's earlier rounds to find the right one, and will show it here.
- 2026-12-30T20:31Z agent, state: looking up the bar you mean: putting the one you approved on 23 December and the four of the comparison side by side
- 2026-12-30T20:32Z agent, iteration 2: You are right: my "as agreed" picture used the wrong bar. Open Preview now shows every bar we have had, numbered, in light and dark.
  - 2 and 3 are the bar as it was on December 23, when you said "Ship it". A later merge changed its material without asking you.
  - 4, 5 and 6 are from the comparison of December 29.
  - If yours is not there, tell me what you remember of it.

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
- 2026-12-30T19:47Z answered: Show me the current look in a preview.
- 2026-12-30T19:49Z preview: canvas kit/t2743-look: Lock screen controls: today, light; Lock screen controls: as agreed, light; Lock screen controls: today, dark; Lock screen controls: as agreed, dark
- 2026-12-30T19:49Z asked: The preview is ready: press Open Preview. What should change in the controls at the top right? Today's bar and the agreed one are the same but for two buttons: accessibility and the keyboard layout. I would build the accessibility menu and leave the rest: the layout button says nothing new to a person with one layout. (1: Build the accessibility menu, leave the rest; 2: Both buttons, always; 3: It is fine as it is today; 4: The bar should be dark, also in the light appearance)
- 2026-12-30T20:32Z preview: canvas kit/t2743-look: Lock screen controls: which bar?
- 2026-12-30T20:32Z The coordinator's comparison was wrong: its "as agreed" picture was drawn with today's material. The owner approved the bar on 2026-12-23 at 14:01Z with the old popup material (white or #262626 at 80% over a plain blur); the merge right after it brought the present one. All bars so far are numbered on one sheet for the owner to choose from.
- 2026-12-30T20:32Z reworded: Which bar did you agree to? Open Preview shows all of them, numbered, in light and dark. If it is none of them, write what you remember: its color, its icons, or where you saw it. (1: 2 or 3: the bar of December 23; 2: 4: setup's soft controls; 3: 5: dark smoke; 4: 6: softer shape; 5: None of these (I write it))
