---
id: T2742
title: Lock screen: a transparent style for the password field
status: done
owner: Kit design agent (lock screen look)
area: kit
created: 2026-12-30
updated: 2026-12-30T22:54Z
preview: canvas kit/t2743-look: Lock field: clear glass, live
---

## Goal

The owner, 2026-12-29, of the first start of the M1 laptop: the input on the lock screen should use a different, transparent style ("this can have its own task").

A design round: the password field in a few transparent styles, empty, typed in, being checked and refused.

## Thread

- 2026-12-30T09:32Z agent, iteration 1: The password field in transparent styles, each over four backgrounds: the gold, a dark, a bright and a busy picture.
  - A: today's field
  - B: clear glass with a thin outline
  - C: a soft dark tint, no outline
  - D: the same material as the bar at the top right
  - E: only a line under the text
  - My pick is B. It lets the background through, and the text and the edge stay easy to see everywhere. C nearly disappears on a dark picture, D is almost white in the light appearance, and E can not be read on a busy picture.
  - The entries beside this one show each style empty, typed in, being checked and refused. B to E have no yellow ring around the field; today's has one.
  - Which one do you want, and should the yellow ring stay?
- 2026-12-30T22:02Z owner: B clear glass is nice, but let's see an interactive version so that I can see focus/not states.
- 2026-12-30T22:03Z agent, state: seen: making B, clear glass, live: you can click in and out of it, type, and see it checked and refused
- 2026-12-30T22:07Z agent, state: the live clear glass field is drawn, over six pictures; it is being clicked and typed in once before you get it
- 2026-12-30T22:44Z agent, iteration 2: The clear glass field is live: click into it, click beside it, type, press Return. "open" is the right password; anything else is refused.
  - Focused, the glass turns darker with a solid white edge. Not focused, it is lighter with a faint edge.
  - The toolbar changes the picture behind it. It also has a switch for the yellow focus ring, which is off here.
  - Close the preview if it is open, then press Open Preview.
  - Your turn: is focused and not focused clear enough without the yellow ring?
- 2026-12-30T22:53Z owner: A different agent is already working on this in a different task. Let's combine the tasks.
- 2026-12-30T22:53Z agent, state: Yes, combined: everything goes on in the task about the controls at the top right (T2743), the live field too.

## Done when

- [ ] The owner has seen the field in options over dark, bright and busy backgrounds and chosen one
- [ ] The chosen one is in the real locked screen, at sign-in and in kit/design/lock-screen.md

## Log

- 2026-12-30T09:09Z Took over after the earlier agent was cut off. Found: four field looks and their canvas entries written, nothing committed or drawn. Finishing them.
- 2026-12-30T09:28Z Four transparent looks for the field are on the canvas beside today's (kit/t2742-lock-field, cd573ba22a): over the gold, a dark, a bright and a busy picture; empty, typed, checked, refused, with a hint and with more contrast. Contrast measured. With the coordinator for a first look.
- 2026-12-30T09:32Z preview: canvas kit/t2742-lock-field: Lock field: side by side
- 2026-12-30T22:00Z The owner answered in T2743, 2026-12-30: the password field and the controls at the top right get one look of blurred material that works over light and dark pictures alike. The four transparent fields here are not chosen one by one; the round goes on in T2743.
- 2026-12-30T22:03Z started
- 2026-12-30T22:03Z assigned: Kit design agent (lock screen look)
- 2026-12-30T22:03Z The owner, in the thread, 2026-12-30: "B clear glass is nice, but let's see an interactive version so that I can see focus/not states."
  - So B is the field's direction. The live version is drawn first; the one look for the field and the controls (T2743) starts from it.
- 2026-12-30T22:07Z A live field in clear glass is on kit/t2743-look, canvas entry "Lock field: clear glass, live": focused and not focused without the yellow ring, with a switch that puts it back. Drawn off screen; typing and clicking are not yet tried by hand. With the coordinator for a look.
- 2026-12-30T22:43Z The live field was clicked and typed in on Linux. Found and repaired: after a click the focus was not drawn, and the send button took the keys from the field. Still there: one empty Tab stop that comes with the bar at the top.
- 2026-12-30T22:44Z preview: canvas kit/t2743-look: Lock field: clear glass, live
- 2026-12-30T22:54Z done

## Result

Joined with T2743 on the owner's word: "Let's combine the tasks." Nothing of the field is on main yet. The clear glass field (B) goes on there, live and with the controls at the top right.
