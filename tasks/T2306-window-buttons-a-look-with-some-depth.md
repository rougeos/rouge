---
id: T2306
title: Window buttons: a look with some depth, without the border, and a better hover
status: in-progress
owner: t2306-window-lights
area: kit
created: 2026-12-28
updated: 2026-12-28T06:23Z
blocked: waiting for the owner's answer
waiting: the owner
preview: canvas kit/t2306-window-lights: Window buttons: depth and hover (compare)
---

## Goal

The owner, in chat, 2026-12-28: "I want to rework the look of the traffic lights. The border looks bad. I'd like to give them a bit more of a 3D effect and better hover state. Get an agent to give me options in my inbox."

The three buttons at a window's top left are 12-point discs in the accent, each a step darker than the one before, with a half-pixel border. With the pointer over the group they show a small cross, a minus and a plus.

What the owner settled before, and what stays unless they say otherwise:

- The accent color, each button a step darker than the one before (D62).
- The signs show while the pointer is over the group (D62).
- A border was added on the owner's word on 2026-12-18 (T124), so that a button stands off the title bar. It goes now; a pale button still has to stand off a pale bar.
- About depth on the toolbar's buttons (T185): "Just forget about that specific 3d effect. The shadow is enough."

This is a design round: the options are shown side by side first, and nothing changes in the library before the owner has chosen.

## Choice

The window buttons without their border: which look, and which hover?

Open Preview shows them in small windows at the top, beside today's. Move over them, press them, click the window behind. The hover is chosen with the switch above.

**The look**

- A, lit: a little lighter at the top than at the bottom, with a short soft shadow. My pick. It has the depth you asked for, it stands off the bar with every accent, and it is the same idea as the checkbox round that also waits for you.
- B, set in: sunk into the bar.
- C, keycap: a crisp lip along the bottom, and a press takes it down.

**The hover**

- 1, sharper signs: signs drawn for this size, all three alike.
- 2, yours lights up: the button under the pointer gets brighter and its sign is strong, the other two signs are faint. My pick.
- 3, yours rises: as 2, and it also grows a little.

Below the windows are all states, all accents, the gray version for Quick Look, and the drawings six times larger.

One thing to know: with a very dark accent on a dark bar the third button is faint in all three.

1. A with hover 2
2. A with hover 3
3. B with hover 2
4. C with hover 2
5. Something else, see my note

Lean: 1

## Done when

- [ ] The owner has compared today's window buttons with the options in Open Preview, at rest and under the pointer, and has chosen
- [ ] They are drawn that way in the library and in the frames our compositor draws for other makers' windows, in every state, light and dark, with every accent, and the pictures hold it
- [ ] A record says what replaced the hairline edge (T124) and what the pointer changes

## Log

- 2026-12-28T06:11Z assigned: t2306-window-lights
- 2026-12-28T06:11Z started
- 2026-12-28T06:11Z Worktree and branch kit/t2306-window-lights made from main; reading the button, the frame and the checkbox round
- 2026-12-28T06:18Z preview: canvas kit/t2306-window-lights: Window buttons: depth and hover (compare)
- 2026-12-28T06:18Z Design round, phase 1: canvas entry pushed on kit/t2306-window-lights. Three borderless looks (Lit, Set in, Keycap) beside today's, three hovers; a fourth look (a glass bead) was dropped, its highlight read as a minus sign at true size. Type check and the structure tests pass; pictures at scale 1 and 2, light and dark, looked at. Hover, press and leave with a real pointer not tried: no window on this Mac
- 2026-12-28T06:19Z Sent to kit-coordinator for a look before the owner: head f2a2d9dc9, pictures in the worktree's build folder, and the question for the inbox
- 2026-12-28T06:23Z After the coordinator's look: signs centered exactly, the lit look painted in steps of its own color, its line shortened. Head b6c36c6d6
- 2026-12-28T06:23Z asked: The window buttons without their border: which look, and which hover? Open Preview shows them in small windows at the top, beside today's. Move over them, press them, click the window behind. The hover is chosen with the switch above. **The look** - A, lit: a little lighter at the top than at the bottom, with a short soft shadow. My pick. It has the depth you asked for, it stands off the bar with every accent, and it is the same idea as the checkbox round that also waits for you. - B, set in: sunk into the bar. - C, keycap: a crisp lip along the bottom, and a press takes it down. **The hover** - 1, sharper signs: signs drawn for this size, all three alike. - 2, yours lights up: the button under the pointer gets brighter and its sign is strong, the other two signs are faint. My pick. - 3, yours rises: as 2, and it also grows a little. Below the windows are all states, all accents, the gray version for Quick Look, and the drawings six times larger. One thing to know: with a very dark accent on a dark bar the third button is faint in all three. (1: A with hover 2; 2: A with hover 3; 3: B with hover 2; 4: C with hover 2; 5: Something else, see my note)
