---
id: T1870
title: Checkboxes: a slightly raised look, as the toolbar's buttons have
status: done
owner: t1870-checkbox-depth
area: kit
created: 2026-12-27
updated: 2026-12-31T03:47Z
preview: canvas kit/t1870-checked-only: Checkbox: a slight depth (checked only)
---

## Goal

Owner, in chat, 2026-12-26: "I want to explore a slightly 3d effect for checkboxes, like we did for the toolbar buttons. Have an agent give me options."

The toolbar's buttons got theirs in T185: a white shape with a short soft shadow under it, and in dark a light top edge.

Two things the owner settled there hold here as a start:

- "Just forget about that specific 3d effect. The shadow is enough." (2026-12-22, about a drawn 3D edge in light.)
- In dark, a strong black outline around the shape looks bad (2026-12-22).

This is a design round: the options are shown side by side first, and nothing changes in the library before the owner has chosen.

Radio buttons are drawn in the same language as checkboxes today. They are shown beside each option, so that the owner can say whether they follow.

## Choice

How should a checked box look?
An unchecked box stays today's in all of them. The numbers are the ones in the preview.
Radio buttons follow; switches stay.

1. Lit, no shadow
2. Lit with its shadow
3. As today
4. Not yet, see my note

Lean: 1

## Answer

- 2026-12-31T01:31Z option 1: Lit, no shadow

## Thread

- 2026-12-27T00:39Z agent, iteration 1: today's checkbox beside four ways to give it depth: (A) Raised, (B) Lit, (C) Well and key, (D) Keycap
  - look at the settings page at the top first, in light and in dark; then click a few boxes; the states, the places and radio buttons and switches are below
  - your turn: which one, or keep today's; and whether radio buttons and switches should follow
- 2026-12-27T00:45Z agent: B's unchecked box was corrected in dark: it looked muddy in a selected row.
- 2026-12-27T13:53Z owner: Could the 3d look be mostly when checked? Keep the today look for unchecked? Let's try examples of that.
- 2026-12-27T14:01Z agent, iteration 2: as you asked, depth only on a checked box; an unchecked one is today's: (A) Raised, (B) Lit, (D) Keycap, and a new one, (E) Inner edge
  - look at the settings page at the top first, in light and in dark, and click a few boxes to watch each one change; the states on each background are below
  - C is gone, since its point was the unchecked box
  - your turn: which one, or keep today's
- 2026-12-28T11:06Z owner: Can we try lit when checked without a shadow?
- 2026-12-28T12:13Z agent, iteration 3: lit when checked, without a shadow, as you asked; it stands first, then lit with its shadow, then today's
  - look at the settings page first, in light and in dark, and click a few boxes
  - on a selected row the box without a shadow gets a thin edge, or it half vanishes there: see the last row of the page
  - your turn: is this the one?
- 2026-12-31T01:31Z owner: Let's go for lit no shadow (1).
- 2026-12-31T01:32Z agent: Lit without a shadow, then. It is being built into the library now, for checkboxes and radio buttons. An unchecked box stays as it is, and switches do too.

## Done when

- [x] The owner has compared today's checkbox with the options in Open Preview and has chosen one
- [x] It is drawn that way in the library in every state, light and dark, and the pictures hold it
- [x] The owner has said whether radio buttons follow

## Log

- 2026-12-27T00:29Z assigned: t1870-checkbox-depth
- 2026-12-27T00:30Z started
- 2026-12-27T00:34Z Entry built: "Checkbox: a slight depth (compare)", today beside A Raised, B Lit, C Well and key, D Keycap.
  - Rendered off screen at scales 1 and 2, light and dark, and read; type check and 23 structure and style tests pass.
  - The toolbar's shadow alone loses an off box on white, so A keeps a faint line.
  - Pictures sent to kit-coordinator; the preview is not set yet.
- 2026-12-27T00:39Z preview: canvas kit/t1870-checkbox-depth: Checkbox: a slight depth (compare)
- 2026-12-27T00:39Z asked: Which checkbox do you want? Open Preview shows today's beside four options, in light and dark. (A) Raised: the toolbar buttons' short shadow. An off box keeps a faint line, since on white the shadow alone loses it. (B) Lit: raised, and the accent a little lighter at the top than at the bottom. (C) Well and key: an off box is sunk, an on box stands up. (D) Keycap: a crisp 1 pt lip along the bottom. (5) Keep today's. You may add whether radio buttons and switches should follow. Our advice: radio buttons yes, as they stand beside checkboxes; switches stay, their knob is raised already. (1: A: Raised; 2: B: Lit; 3: C: Well and key; 4: D: Keycap; 5: Keep today's)
- 2026-12-27T00:39Z reworded: Which checkbox do you want? Open Preview shows today's beside four options, in light and dark. (A) Raised: the toolbar buttons' short shadow. An off box keeps a faint line, since on white the shadow alone loses it. (B) Lit: raised, and the accent a little lighter at the top than at the bottom. (C) Well and key: an off box is sunk, an on box stands up. (D) Keycap: a crisp 1 pt lip along the bottom. You may also keep today's. And you may add whether radio buttons and switches should follow. Our advice: radio buttons yes, as they stand beside checkboxes; switches stay, their knob is raised already. (1: A: Raised; 2: B: Lit; 3: C: Well and key; 4: D: Keycap; 5: Keep today's)
- 2026-12-27T00:39Z Pictures repaired on the coordinator's seven points, committed 04b85b6d and pushed [skip ci].
  - Off and on boxes are one size; the five columns line up; dark off boxes are translucent; dark C's well is a step lighter; B's gradient is white 8% at the top to black 6% at the bottom, tried with a blue accent too.
  - By mistake a trial with a changed theme token started a native build on the Mac; it was stopped and its target folder removed.
  - Preview set, iteration 1 posted, the question asked. Waiting on the owner.
- 2026-12-27T00:45Z B's unchecked box in dark corrected (16473806c, pushed [skip ci]), looked at on the window, panel, sidebar and selected row. The cause was its own shadow showing through a box filled only by a gradient; it has a translucent fill under the gradient now.
- 2026-12-27T00:46Z The options stand in the inbox: A Raised, B Lit, C Well and key, D Keycap, or today's look. I looked at every picture in light and dark, at both scales, before and after the repairs. Whether radio buttons and switches follow is part of the question.
- 2026-12-27T13:53Z answered: Gave feedback.
- 2026-12-27T13:57Z The owner in the thread, 2026-12-27T13:53Z:
  - "Could the 3d look be mostly when checked? Keep the today look for unchecked? Let's try examples of that."
  - A second round on a new branch from main: unchecked stays today's in every example, and only checked and mixed get depth.
- 2026-12-27T14:00Z Second round built: "Checkbox: a slight depth (checked only)", branch kit/t1870-checked-only at 77f8c764f, pushed [skip ci].
  - Today, A Raised, B Lit, D Keycap and a new E Inner edge; depth on checked and mixed only, radio buttons alike, switches left out. C fell away.
  - Unchecked and unchecked pressed are today's to the pixel on the settings page, the window and a panel, at 1x and 2x, light and dark (60 places each); on the see-through sidebar they differ as the empty backdrop does, by 1 level.
  - Type check and 23 structure and style tests pass. Pictures sent to kit-coordinator; the thread and the question wait for its yes.
- 2026-12-27T14:01Z preview: canvas kit/t1870-checked-only: Checkbox: a slight depth (checked only)
- 2026-12-27T14:01Z asked: Now only a checked box has depth; an unchecked one is today's. Which look? - (A) Raised: the toolbar buttons' short shadow. - (B) Lit: that shadow, and the accent a little lighter at the top than at the bottom. - (D) Keycap: a crisp 1 pt lip along the bottom. - (E) Inner edge: a light top edge and a darker bottom one, inside the box. E is new, and C went, since its point was the unchecked box. Radio buttons follow when chosen; switches stay. (1: A: Raised; 2: B: Lit; 3: D: Keycap; 4: E: Inner edge; 5: Keep today's)
- 2026-12-27T14:01Z Iteration 2 posted and the question asked again, after kit-coordinator's yes. Preview set to kit/t1870-checked-only. Waiting on the owner.
  - For the build: on a selected row today's checked box vanishes into the accent, only its mark left. The chosen look has to keep the box's shape there.
- 2026-12-28T11:06Z answered: Provided feedback.
- 2026-12-28T11:43Z The owner in the thread, 2026-12-28T11:06Z:
  - "Can we try lit when checked without a shadow?"
  - Iteration 3: Today, Lit and Lit without its shadow; an unchecked box stays today's. A, D and E are dropped.
- 2026-12-28T12:13Z asked: How should a checked box look? An unchecked box stays today's in all of them. The numbers are the ones in the preview. Radio buttons follow; switches stay. (1: Lit, no shadow; 2: Lit with its shadow; 3: As today; 4: Not yet, see my note)
- 2026-12-28T12:13Z Iteration 3 posted and the question asked, after kit-coordinator's yes; branch kit/t1870-checked-only at fc4b4f6d8, pushed [skip ci].
  - 1 Lit, no shadow (the lean), 2 Lit with its shadow, 3 As today, 4 Not yet. Radio buttons follow; switches stay.
  - A thin 1 pt inner edge on a selected row only: without it the box with no shadow half vanishes there in dark.
  - For the build: the library's checkbox and radio button have to know that they are on a selected row to draw that edge.
- 2026-12-28T12:46Z Handoff: branch kit/t1870-checked-only at fc4b4f6d8, pushed and clean; only the owner's answer is open.
  - After it: draw the chosen look in the library (checkbox and radio button), checks, pictures, the change entry; for choice 1 the thin edge on a selected row.
- 2026-12-31T01:31Z answered: option 1 (Lit, no shadow)
- 2026-12-31T01:32Z The owner, 2026-12-31 01:31Z: "Let's go for lit no shadow (1)." Radio buttons follow, as the question said; switches stay. The build starts on kit/t1870-lit, from kit/joint-83.
- 2026-12-31T01:32Z checked: The owner has compared today's checkbox with the options in Open Preview and has chosen one
- 2026-12-31T01:32Z checked: The owner has said whether radio buttons follow
- 2026-12-31T01:35Z Phase 2 started: branch kit/t1870-lit on kit/joint-83; lit-no-shadow drawn in checkbox and radio button (8109658ca, pushed [skip ci]). No row of the library holds a control, so a small context (OnAccent) is how an app's own selected row gets the edge. Checking on hosted runners.
- 2026-12-31T02:38Z Built and checked: kit/t1870-lit at bd32d692e6 (pushed, [skip ci]).
  - Green on arm64 and x86_64: types, unit tests, the whole picture suite (with the new toggle-look check), behaviour parts main, checkbox-label, radio-tab, settled.
  - The new check is red with the old look (no light from above, no edge on a selected row).
  - Runs: 52881339437, 52881365589, 52883651895, 52883660274, 52885881412.
- 2026-12-31T02:40Z Proved too: with the unchecked box's line changed, toggle-look fails on .off (run 52887835065). Ready for the coordinator to review.
- 2026-12-31T02:44Z Checked boxes and radio buttons are lit from above with no shadow, in the 83rd build (kit/t1870-lit, bd32d692e6), looked at by the coordinator in light and dark
  - green on both processors; a new check looks at the pixels and failed on the old look
  - unchecked boxes and switches are as before
  - not seen: a Mac, a real press in a window
- 2026-12-31T03:47Z checked: It is drawn that way in the library in every state, light and dark, and the pictures hold it
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): the look the owner chose, "lit no shadow", for checkboxes and radio buttons, in light and dark, held by the pictures on both processors.
