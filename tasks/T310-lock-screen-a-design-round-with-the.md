---
id: T310
title: Lock screen: a design round with the owner, in the focused canvas
status: in-progress
owner: lock screen design agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:07Z
waiting: the owner
preview: canvas kit/t310-lock: Lock screen (compare)
---

## Goal

The owner, 2026-12-21:

"The lock screen is trending in the right direction, but I still want to make more changes. Let's get an agent to start work and create a task blocked with the isolated canvas so that I can give rapid fire feedback before we start merging/testing."

A design round on the lock screen (the way of working is in kit/docs/design-rounds.md). The owner opens the focused canvas from this task's Open Preview and answers in this task's thread; the agent shows each change there, and nothing is pushed, run or landed until the owner says the design is right.

It starts from the lock screen as it is on main (T232: the gold scene in the chosen person's color, one account in the middle, the bar at the top right, the time lit by the scene).

## Thread

- 2026-12-21T08:46Z agent, iteration 1: The lock screen as it is on main, ready for your remarks
  - press Open Preview on this task; the password is letmein
  - waiting for: what to change
- 2026-12-21T08:53Z agent: the preview window's layout and dragging are fixed: close it and open it again
- 2026-12-21T08:59Z owner: Feedback for this round:
  - Time text is still too white, we don't see enough the interaction with the elements.
  - I don't like the sizes of items in the top right. We should pull the avatars out, so that the bar can be smaller (and match avatars), and have the controls have the same y margin as they have x margin.
  - The center control (avatar, name, password box) are too high. They should be centered within the space under the time.
  - Also, in the case when the person is not "signed in", the white space where that text should be is weird. Let's either reclaim that space when it's not there, or let's try having it under the input.
- 2026-12-21T08:59Z agent, state: seen
- 2026-12-21T08:59Z agent, state: working on it: the person's place and the 'Signed in' line first, then the bar, then the time (the time is lit in the shader, so it needs a rebuild)
- 2026-12-21T09:01Z agent, iteration 2: The person, name and field are now centered in the space under the time; 'Signed in' has a switch in the panel: under the field (shown now) or under the name, with its space taken back when nobody is signed in
  - choose Tomás (TR) in the bar to see a person with no session; the bar and the time are still to come
  - waiting for: which place for 'Signed in', and whether the height is right
- 2026-12-21T09:02Z agent, iteration 3: The other people are out of the bar, to its left; the bar is 32 pt tall (it was 37) and the pictures 32 pt to match (they were 28)
  - inside the bar the icons are now as far from its ends as from its top and bottom (the bar's distance from the screen's top and right edges was already equal, 24 pt)
  - waiting for: the bar; the time is next (a shader change, so a rebuild)
- 2026-12-21T09:03Z owner: Much better for the layout. Wifi is probably going to be an icon, so users can click an have a menu to pick a network. So it might be only the battery to the left of the buttons.
- 2026-12-21T09:03Z agent, state: seen
- 2026-12-21T09:03Z agent, state: working on it: wifi as a button with a menu of networks; the time's lighting is being made tunable (a rebuild, after this)
- 2026-12-21T09:05Z agent, iteration 4: Wi-Fi is now a button with a menu of networks (Home, Home 5G, Corner Café, Library); the battery alone is left of the buttons
  - waiting for: the bar; the time's lighting comes next, after a rebuild
- 2026-12-21T09:07Z agent, iteration 5: The time is now part of the scene: tinted toward the person's color, darker between the shafts, brighter where a shaft crosses it, and the flakes' glow shows on it (it was held at a 4.5:1 contrast, which lifted it to near white)
  - close the preview and open it again (the scene was rebuilt); five new knobs tune it live: timeTint, timeShade, timeLight, timeGlow, timeContrast (the old look was 0.28 / 0.3 / 0.95 / 0.6 / 4.5)
  - waiting for: the time, and anything else

## Done when

- [ ] The focused canvas opens from this task with the lock screen's entry, and the first iteration is in the owner's inbox
- [ ] The owner's remarks are answered one by one in the thread, each settled remark copied into the log in the owner's words
- [ ] The owner has said the design is right; the entry, the commit and the values chosen are in the log
- [ ] Only then: checks, a workflow run, and the work reported for landing

## Log

- 2026-12-21T08:42Z preview: canvas kit/t310-lock: Lock screen (compare)
- 2026-12-21T08:43Z Created at the owner's request; the preview names the branch kit/t310-lock and the entry 'Lock screen (compare)'. An agent is setting up: its worktree on that branch, the first iteration in the thread. The main checkout's native module is being rebuilt at main's head so that the first press needs no build. A change to the scene's Rust or shader is a rebuild of a few minutes; the agent is asked to turn values the owner tunes into live controls.
- 2026-12-21T08:43Z started
- 2026-12-21T08:46Z Set up the round: branch kit/t310-lock from origin/main (eac9896d) in the agent's worktree.
  - The worktree's native module is cloned from the main checkout's (same Rust inputs), so a press on Open Preview needs no build.
  - The entry 'Lock screen (compare)' drawn off screen from the worktree at scale 2: layout D over the gold in the chosen person's color, as on main.
  - Iteration 1 posted: the lock screen as it is on main.
- 2026-12-21T09:07Z Owner, 2026-12-21 08:59Z, in the thread (four remarks):
  - 'Time text is still too white, we don't see enough the interaction with the elements.'
  - 'I don't like the sizes of items in the top right. We should pull the avatars out, so that the bar can be smaller (and match avatars), and have the controls have the same y margin as they have x margin.'
  - 'The center control (avatar, name, password box) are too high. They should be centered within the space under the time.'
  - 'Also, in the case when the person is not "signed in", the white space where that text should be is weird. Let's either reclaim that space when it's not there, or let's try having it under the input.'
  - Done: iteration 2 (18aca62c) the person and field centered under the time, and a switch for 'Signed in' (under the field, or under the name with its space taken back); iteration 3 (39d3a071) the other people outside the bar, bar and pictures 32 pt, icons as far from the bar's ends as from its top and bottom; iteration 5 (0db0b23d) the time's lighting (below).
- 2026-12-21T09:07Z Owner, 2026-12-21 09:03Z, in the thread: 'Much better for the layout. Wifi is probably going to be an icon, so users can click an have a menu to pick a network. So it might be only the battery to the left of the buttons.'
  - Layout (centering, the bar) settled by that remark. Wi-Fi done in iteration 4 (b088a8ae): a button with a menu of networks, the battery alone before the buttons.
- 2026-12-21T09:07Z Iteration 5 (0db0b23d): the gold's lighting of its shape is now five scene parameters (timeTint, timeShade, timeLight, timeGlow, timeContrast; Rust defaults are T232's 0.28 / 0.3 / 0.95 / 0.6 / 4.5, so nothing else changes), exposed as knobs in the live entry.
  - The entry now uses 0.6 / 0.1 / 0.7 / 2 / 1.5: the 4.5:1 contrast floor was what lifted the time to near white.
  - One native build in the worktree (its own target folder); the owner is asked to reopen the preview. Still to do in phase 2: docs/scenes.md lists the five parameters.
