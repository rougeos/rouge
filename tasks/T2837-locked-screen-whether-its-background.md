---
id: T2837
title: Locked screen: whether its background moves on battery
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T02:57Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

The owner, 2026-12-31, on the M1 laptop, through the Mac coordinator: "why is the lock screen animation not animating?"

On battery the background of the locked screen and of the sign-in screen stands still, by a rule in the program that draws it. On the charger it moves, and rests a minute after the last thing that was done. The rule was the builders' choice to spare the battery, and was never put to the owner.

## Choice

Should the background of the locked screen move on battery too?

On battery it stands still today, to save power. That is very likely why you saw no movement on your laptop. Plug in the charger and lock again: it should move.

My pick is that it moves on battery as well. It already rests a minute after you last did anything, so it only costs power while you are there. The cost is not measured yet; I would measure it on the laptop and tell you.

1. Yes, move on battery too, and rest after a minute (my pick)
2. On battery, move only for a few seconds after the screen lights up
3. No, stand still on battery

## Done when

- [ ] The owner has said when the background of the locked screen moves on battery
- [ ] It does so on the M1 laptop, seen by the owner, on battery and on the charger
- [ ] What it costs on battery is measured: watts with it moving and standing still
- [ ] Nothing is drawn on battery once nobody has done anything for a minute

## Log

- 2026-12-31T01:00Z asked: Should the background of the locked screen move on battery too? On battery it stands still today, to save power. That is very likely why you saw no movement on your laptop. Plug in the charger and lock again: it should move. My pick is that it moves on battery as well. It already rests a minute after you last did anything, so it only costs power while you are there. The cost is not measured yet; I would measure it on the laptop and tell you. (1: Yes, move on battery too, and rest after a minute (my pick); 2: On battery, move only for a few seconds after the screen lights up; 3: No, stand still on battery)
- 2026-12-31T02:57Z started: The owner, 2026-12-31, through the Mac coordinator: "And yes, I still want to animate it on battery." The change is made for the 84th build; what it costs on battery is measured on the laptop afterwards
