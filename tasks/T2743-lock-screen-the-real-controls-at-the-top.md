---
id: T2743
title: Lock screen: the real controls at the top right look as agreed
status: in-progress
owner: Kit design agent (lock screen look)
area: kit
created: 2026-12-30
updated: 2027-01-01T19:30Z
waiting: the owner
preview: canvas kit/t2743-look: Lock screen: the texts over bright pictures; Lock screen: live; Lock screen: one look for every picture; Lock screen: one look, the states close up; Lock screen: one look, the states close up, clear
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

## Answer

- 2026-12-30T22:02Z option 5: None of these (I write it)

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
- 2026-12-30T21:59Z owner: Let's work on a new look, and also have that look available for the input that will be visible on the page.
  - Instead of being light or dark, this would be a sort of universal look that works on light background and dark backgrounds alike, based on a blurred material background like we use for windows.
- 2026-12-30T22:00Z agent, state: seen: drawing one new look of blurred material, the same for the controls and the password field, over light, dark and busy pictures
- 2026-12-30T22:44Z agent, iteration 3: One look for the controls and the password field, over light and dark pictures alike: dark blurred glass, white text, a thin light edge. It is the same in light and dark mode.
  - Press Open Preview. In "one look for every picture", change the picture, the state and the version in the toolbar.
  - Dense is my pick: its text stays readable on every picture, white too. Clear is nearer to the glass you liked, but on a white picture its text is hard to read.
  - Menus opened from the bar are dark now too, in both modes.
  - Not touched: the clock, the date and the name are still hard to read on very light pictures.
  - Your turn: Dense or Clear?
- 2026-12-30T22:52Z owner: - Why was the appearance of "signed in" changed? I didn't ask for this. But more generally, we're going to need a solution to text on very bright background. Maybe detect what's under the text and switch between light or dark or something.
  - I don't have any controls to change the version + change the picture. Something is missing.
- 2026-12-30T22:53Z agent, state: Read. "Signed in" goes back to how it was. I am finding out why the controls are missing in your preview, and working on text that turns light or dark by what is behind it.
- 2026-12-30T22:54Z agent: You are right on both, and both were my mistakes.
  - "Signed in" should not have changed. It goes back to how it was.
  - The preview window has no controls yet; I told you of controls that you could not see. They are being added to the window. Until then the entry will show all pictures side by side.
  - Text over bright pictures: your idea is being drawn. The clock, the date, the name and the status lines turn light or dark by what is under them.
  - The password field from the other task goes on here.
- 2026-12-30T23:40Z agent, state: The controls, the text that turns light or dark, and "Signed in" are done. The live one still had the old bar at the top; that is being put right, then you get it all.
- 2026-12-31T00:03Z agent, iteration 4: The lock screen is ready to try, with your remarks in. Close the preview if it is open, then press Open Preview.
  - "Signed in" looks as it did before.
  - The controls are in the window now, above the picture: glass version, picture and the rest.
  - Text over bright pictures: the clock, date, name and status line turn dark on a bright picture and light on a dark one. See "the texts over bright pictures".
  - "live" is a lock screen you can use: click in and out of the password field, type, press Return. "open" is the right password, anything else is refused. The bar at the top right opens its menus.
  - Two questions:
  - 1. Should all the text change together, or each text by what is right under it? I would change it together: it is calmer.
  - 2. Dense or Clear glass? I would take Dense: on a white picture the words in Clear are hard to read.

## Done when

- [ ] The real locked screen and sign-in are drawn beside the approved look, and each difference is named with its cause
- [ ] The differences are gone, or the owner has said that they may stay
- [ ] The password field in clear glass (from T2742) is chosen by the owner, and is in the real locked screen, at sign-in and in kit/design/lock-screen.md
- [ ] The date, the time and all other text on the locked screen can be read over very bright pictures too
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
- 2026-12-30T22:00Z The owner, in the thread, 2026-12-30: "Let's work on a new look, and also have that look available for the input that will be visible on the page. Instead of being light or dark, this would be a sort of universal look that works on light background and dark backgrounds alike, based on a blurred material background like we use for windows."
  - So the search for the earlier bar ends here. One look is designed for the controls and the password field together; T2742's transparent field goes into this round.
- 2026-12-30T22:00Z started
- 2026-12-30T22:00Z assigned: Kit design agent (lock screen look)
- 2026-12-30T22:00Z unblocked
- 2026-12-30T22:02Z answered: option 5 (None of these (I write it))
- 2026-12-30T22:43Z One clear-glass look for the bar, the field, the line under it and the button for somebody else is on kit/t2743-look: entries "Lock screen: one look for every picture" and "Lock screen: one look, the states close up", in a denser version and in the clear one first shown. Drawn off screen; with the coordinator for a first look.
- 2026-12-30T22:44Z preview: canvas kit/t2743-look: Lock screen: one look for every picture; Lock screen: one look, the states close up
- 2026-12-30T22:44Z Iteration 3 is with the owner: one look for the bar and the field, dense and clear (kit/t2743-look, ee7a441b9a).
  - Read on six pictures: with dense every text is at 4.3 to 1 or better, the lowest being the placeholder over white; clear falls to 2.2 there.
  - Still on the old material: the people at sign-in, the question before a restart, the volume and brightness sign, the password question over the desktop. They follow once the look is chosen.
- 2026-12-30T22:48Z The owner, in T372, 2026-12-30T22:48Z: "The lock screen date/time needs to be in a font material that also works on very bright images. Pass this to the task currently tracking the new transparent controls on lock screen."
  - It joins this round.
- 2026-12-30T22:53Z The owner, 2026-12-30T22:52Z, on iteration 3:
  - "Why was the appearance of "signed in" changed? I didn't ask for this. But more generally, we're going to need a solution to text on very bright background. Maybe detect what's under the text and switch between light or dark or something."
  - "I don't have any controls to change the version + change the picture. Something is missing."
  - And at 22:53Z in T2742: "A different agent is already working on this in a different task. Let's combine the tasks."
  - T2742 ends and goes on here: the password field in clear glass, with its live entry.
  - The coordinator's mistake: the message named controls in a toolbar. The window that Open Preview opens shows no entry's controls, and that was not looked at before posting. The window gets them now (T2818).
- 2026-12-30T23:04Z Status lines (Signed in, Checking, Incorrect password, Caps Lock) are back to how they look on main, checked pixel for pixel (bd29a2f767).
  - The time, date, name and that line now turn light or dark by what is under them, settled once per picture, with a soft shade only where one tone is not enough. New entry: "Lock screen: the texts over bright pictures". "One look for every picture" now shows the six pictures, dense beside clear, with no controls needed.
- 2026-12-30T23:39Z preview: canvas kit/t2743-look: Lock screen: the texts over bright pictures; Lock screen: one look for every picture; Lock screen: one look, the states close up; Lock screen: one look, the states close up, clear; Lock field: clear glass, live
- 2026-12-30T23:39Z The preview now holds five entries, starting with the texts over bright pictures.
  - Each has plain controls in the window, glass version and picture first, fits beside the thread without sideways scrolling at 100%, and shows one large screen for one picture and one version.
  - Tried in the focused canvas drawn off screen at 1440x900, not in a window.
- 2026-12-31T00:02Z preview: canvas kit/t2743-look: Lock screen: the texts over bright pictures; Lock screen: live; Lock screen: one look for every picture; Lock screen: one look, the states close up; Lock screen: one look, the states close up, clear
- 2026-12-31T00:02Z The live entry is now "Lock screen: live", second in the preview, with the bar in the same new glass as the field and the gold drawing the time as the lock screen does.
  - Tried on a hosted Linux runner with a real pointer and keys, in the focused canvas: clicking into the field, a wrong word refused, "open" passes, clicking beside, Tab, both bar menus, the ring's switch, and the version and picture menus.
  - The empty Tab stop seen before was the prototype's own ground beside the field, not the bar. It is gone.
  - The sheet of texts over bright pictures keeps its gold still now; the moving gold is in the large single screen and the live entry.
- 2026-12-31T00:03Z Iteration 4 posted at af717fe107 (kit/t2743-look), looked at by the coordinator: the live entry in Dense over white and over the moving drawing, and in Clear over white.
  - Driven with real input on hosted Linux: typing, a refused and a right password, leaving the field, Tab, both menus.
  - Not seen: a real Mac window. Before it lands: the trial variants in the shared text field are decided.
- 2026-12-31T22:31Z priority: high
- 2027-01-01T19:30Z priority: cleared
