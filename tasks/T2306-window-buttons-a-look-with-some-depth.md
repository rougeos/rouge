---
id: T2306
title: Window buttons: a look with some depth, without the border, and a better hover
status: in-progress
owner: t2306-window-lights
area: kit
created: 2026-12-28
updated: 2027-01-02T09:59Z
waiting: the owner
preview: canvas kit/t2306-window-lights: Window buttons: gray, see-through
priority: high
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

Which colors should the window buttons have?

You settled the lit look with no hover effect and asked to tweak the colors.

Open Preview shows five sets, each in light and dark on yellow, blue, green and gray.

1. Today's steps: the second button is darker than the first, and the third darker again.
2. Closer: the same, with half the difference, so the three look almost alike.
3. Wider: each button much darker than the one before; on yellow the third is brown.
4. Quieter: today's steps in softer, grayer colors, so the content stands out more.
5. Rich: the second and third button move to a neighboring color (yellow, amber, orange) instead of toward black, so yellow never turns brown. On blue the third is violet, on green it is teal.
6. Not yet, see my note

Lean: 5

## Answer

- 2026-12-31T01:21Z option 5: Rich: the second and third button move to a neighboring color (yellow, amber, orange) instead of toward black, so yellow never turns brown. On blue the third is violet, on green it is teal.

## Thread

- 2026-12-28T11:05Z owner: I like the lit design, but without hover effect.
  - Let's tweak the colors too.
- 2026-12-28T11:07Z agent, state: working on the colors: the lit look, the signs as before, several color sets to compare
- 2026-12-28T11:12Z agent, state: color sets drawn; a last look before they are shown
- 2026-12-28T11:43Z agent, iteration 1: the lit look, with no hover effect, and five color sets to compare
  - The signs still come while the pointer is over the three, as before this round.
  - The five: 1 today's steps, 2 closer, 3 wider, 4 quieter, 5 rich. Each in windows on yellow, blue, green and gray.
  - In every set, today's too, the signs are hard to see on the darkest button; a lighter sign there can follow.
  - your turn: which set?
- 2026-12-31T01:20Z owner: I like the rich approach a lot. Ship it!
- 2026-12-31T01:21Z owner: Oh wait, for the grey signs, that we use for like the Peek feature, we should make it with transparency and test on different window backgrounds (with wallpaper under).
- 2026-12-31T01:25Z agent, state: Rich is settled. Drawing the gray buttons see-through now, on different windows with wallpapers under them, before all of it goes into the library.
- 2026-12-31T01:50Z agent, iteration 2: The gray buttons are see-through now, on different windows with a wallpaper under them. Press Open Preview.
  - Choose the wallpaper at the top: colorful, light or dark. Each row shows a window in front, two behind it, and Peek.
  - The first row is solid gray, to compare. Under it are three strengths: B in the middle, A fainter, C stronger.
  - On a see-through window, solid gray can vanish or look pasted on. The see-through ones take the color of what is under them.
  - Rich stands beside the gray in the front window. A window behind gets its colors back while the pointer is over its buttons, as today.
  - your turn: Which strength? (my pick: B. A gets lost on a see-through window, and in C the signs are hard to read in dark). Then Rich and the gray go into the desktop together.
- 2027-01-01T21:01Z owner: I like A and B. Haven't decided yet but we can restrict the choice.
  - Two issues:
  - 1. On light mode, the grey blends too much into the background at the top. We need a stronger border or stronger top highlight.
  - 2. For the colorful pills, the top highlights is very visible in dark mode (good!) but not at all in light mode. We need to tweak.
- 2027-01-01T21:01Z agent, state: Seen: A and B stay, C goes. Working on a top edge that shows in light mode, on the gray and on the colored buttons
- 2027-01-01T21:01Z agent, state: seen: working on the gray's top edge and the colored buttons' highlight in light
- 2027-01-01T21:04Z agent, state: A first version is drawn. The edge was too thick and too gray on the colors; being made finer before you see it
- 2027-01-01T21:06Z agent, iteration 3: Light mode: the top of the buttons now has a fine darker edge, with a light line just under it, on the gray and on the colored ones (colored: both in the button's own color). Dark is unchanged.
  - Open Preview: the first table is gray, the second the colors, each beside today's; then both in windows.
  - On a screen at 100 percent the lines are half a pixel, so there the difference to today is small.
  - your turn: soft or clear? And B or A, or not yet? (my pick: clear, and B)
- 2027-01-02T07:54Z owner: On the colors, clear is needed otherwise it's almost not visible. On the grey, soft might be better otherwise it stands out too much. A is better than B. Can we try that? (One more round).
- 2027-01-02T07:54Z agent, state: seen: clear on the colors, soft on the gray, with A. One more round, working on it
- 2027-01-02T07:58Z agent, iteration 4: One design now, as you asked: the clear top edge on the colored buttons, and gray A with the soft edge. Close the preview and open it again.
  - Each pair of rows is the new look above today's, on a colorful, a light and a dark wallpaper. In each: a window in front, two behind it, and Peek. Two small tables stand under them, one of them with every accent color.
  - Dark mode is as you saw it last time.
  - One thing to look at in light mode: on a see-through window the gray is fainter than today's, which has a line all round. You see it mostly by its shadow, and its top almost melts into the bar.
  - At 1440x900, the M1 Air's new size, the edge is softer but still there. On a screen at 100 percent, little is left of it.
  - Looked at in pictures, not in a real window. The 1440x900 view is a calculated one.
  - Your turn: is this the one? If the gray is too faint on see-through windows, I would make only its edge a little stronger and keep A. (my pick: as it is)
- 2027-01-02T09:48Z owner: The colorful ones look good. The grey one in between in light mode not so much. It's like it doesn't have the sort of black outlines that the others have. When they're in a row like that, they need to look consistent. Not a problem in dark mode.
- 2027-01-02T09:49Z agent, state: seen: the colored ones are settled; the gray one between them gets a dark outline like theirs in light mode. Working on it
- 2027-01-02T09:59Z agent, iteration 5: The gray button now has a dark outline all the way round in light mode, as strong as the yellow one's beside it. Close the preview and open it again.
  - First on the page is your case: a window in front where the middle button is gray. The new one is on the left, the last one on the right, large and then at real size.
  - The fill of the gray is the same as before. The colored buttons and dark mode have not changed.
  - Below that are the windows in the background, where all three are gray, and Peek. They have the same outline, so they stand out more than last time.
  - Your turn: is this the one? And do you like the outline on background windows too, or should it be softer there? (my pick: the same everywhere, so that a button does not change its edge when its window goes behind)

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
- 2026-12-28T11:05Z answered: option 5 (Something else, see my note)
- 2026-12-28T11:07Z Iteration 2 started: the owner likes look A, without a hover effect, and wants the colors tweaked. Main merged; listeners started again
- 2026-12-28T11:12Z preview: canvas kit/t2306-window-lights: Window buttons: colors (compare)
- 2026-12-28T11:12Z The owner in the thread, 2026-12-28T11:05Z: 'I like the lit design, but without hover effect. Let's tweak the colors too.' Settled: the lit look
- 2026-12-28T11:12Z Iteration 2 drawn: lit look only, today's signs on pointer over the group and no other change, five color sets on windows with four accents. Lowest sign contrast (black 55% on the face, at its middle; always the third button of blue, dark): today's steps 1.81, closer 2.17, wider 1.53, quieter 1.85, rich 1.86. All under 3:1, as today's flat buttons are by the same sum
- 2026-12-28T11:12Z Iteration 2 pushed (head 9195e3778) and sent to kit-coordinator with the sheet's path; not yet posted in the thread
- 2026-12-28T11:43Z asked: Which colors should the window buttons have? You settled the lit look with no hover effect and asked to tweak the colors. Open Preview shows five sets, each in light and dark on yellow, blue, green and gray. (1: Today's steps: the second button is darker than the first, and the third darker again.; 2: Closer: the same, with half the difference, so the three look almost alike.; 3: Wider: each button much darker than the one before; on yellow the third is brown.; 4: Quieter: today's steps in softer, grayer colors, so the content stands out more.; 5: Rich: the second and third button move to a neighboring color (yellow, amber, orange) instead of toward black, so yellow never turns brown. On blue the third is violet, on green it is teal.; 6: Not yet, see my note)
- 2026-12-28T12:47Z Handoff: branch kit/t2306-window-lights, head 9195e3778 (pushed). Nothing open but the owner's answer on the colors.
  - Then: draw the chosen set in the library and the compositor's frames, and record it.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-31T01:21Z answered: option 5 (Rich: the second and third button move to a neighboring color (yellow, amber, orange) instead of toward black, so yellow never turns brown. On blue the third is violet, on green it is teal.)
- 2026-12-31T01:25Z The owner in the thread, 2026-12-31: "I like the rich approach a lot. Ship it!", then "Oh wait, for the grey signs, that we use for like the Peek feature, we should make it with transparency and test on different window backgrounds (with wallpaper under)." Settled: Rich. Next: the gray ones as a round, then both land together.
- 2026-12-31T01:35Z Gray buttons drawn see-through for the owner: entry 'Window buttons: gray, see-through' on kit/t2306-window-lights (kit/apps/prototypes/materials/windowButtonsGray.canvas.tsx); library unchanged.
  - Three strengths beside solid gray (black/white 10/17, 15/22, 22/30 percent in light/dark); pick: the middle one.
  - Lowest sign contrast for the pick 4.94 light, 3.36 dark (pressed 4.11 and 2.60); lowest disc against its ground 1.20 light, 1.79 dark (computed). Pictures looked at off screen; no window opened, no real pointer.
- 2026-12-31T01:49Z Gray round seen in the focused canvas with the thread at 1440 x 900, light and dark, on a hosted runner (gh-52881227383): solid gray and the pick B are both on the first screen; the three wallpapers, the appearance switch, the signs on hover and a held press on Peek's close worked with a real pointer. Head 965614d6b.
- 2026-12-31T01:50Z preview: canvas kit/t2306-window-lights: Window buttons: gray, see-through
- 2026-12-31T01:50Z Iteration 2 of the thread posted at 965614d6bc, looked at by the coordinator in the focused canvas (gh-52881227383).
- 2027-01-01T19:58Z priority: high
- 2027-01-01T21:01Z The owner's words of 2027-01-01T21:01Z, settled: the choice is between A and B. In light mode the gray blends into the background at the top and needs a stronger border or highlight, and the colored buttons' top highlight does not show in light mode at all; in dark mode it is good as it is. With an agent now
- 2027-01-01T21:06Z The owner in the thread, 2027-01-01T21:01Z: 'I like A and B. Haven't decided yet but we can restrict the choice.', then: 'On light mode, the grey blends too much into the background at the top. We need a stronger border or stronger top highlight.' and 'For the colorful pills, the top highlights is very visible in dark mode (good!) but not at all in light mode. We need to tweak.'
  - Drawn on kit/t2306-window-lights (0141093fe0): in light, a fine darker rim at the top with a light line under it, soft and clear beside today's, on gray A and B and on Rich; dark pixel-identical. Top edge against the bar at 2x: gray 1.16 today, 1.38 soft, 1.52 clear; yellow 1.74, 3.24, 4.17. At scale 1 the half-point lines nearly vanish. Stills looked at off screen; sent to the coordinator before posting.
- 2027-01-01T21:19Z Iteration 3 of the thread posted at 0141093fe0. The focused canvas opened on a hosted runner at 1440 x 900 (gh-53200708385): light, 100%, the gray table at the top of the first screen with the colored one under it; dark switches. No pointer driven this time. Waiting for the owner.
- 2027-01-02T07:54Z The owner on iteration 3, in the thread, 2027-01-02 07:54Z: "On the colors, clear is needed otherwise it's almost not visible. On the grey, soft might be better otherwise it stands out too much. A is better than B. Can we try that? (One more round)."
  - Round 4: the rich colors with the clear top edge, the gray at strength A with the soft one, as one design in windows.
- 2027-01-02T07:58Z Round 4 drawn on kit/t2306-window-lights, as one design beside today's: the colors with the clear top edge, the gray at strength A with the soft one; dark as in round 3.
  - Stills off screen, light and dark, also at 100 percent and at 16/9 drawn at 2 and shrunk. On a see-through window in light over the colorful and the light wallpaper the gray is fainter than today's: disc against the bar 1.19 and 1.25 to 1 (today 1.39 and 1.42), top edge 1.23 and 1.26 (today 2.11 and 2.18). It can be seen, by its shadow more than its top. Sent to the coordinator before posting.
- 2027-01-02T07:58Z Round 4 looked at by the coordinator, light and dark, and posted (805b09be3d). Measured on a see-through window in light: gray A soft stands against the bar at 1.19 to 1.25, today's at 1.39 to 1.42. The library's change is being prepared on a branch of its own; it waits for the owner's yes.
- 2027-01-02T08:18Z The library's change is ready on kit/t2306-land, from main, not for landing before the owner's yes: the window controls as in round 4, their colors as theme tokens made from the accent by a rule in the core.
  - At rest and with signs, and pressed on the colored ones, its pixels are those of the design (yellow, light and dark); six accents drawn. One difference: the gray ones do not darken under a press, as today.
  - Run on the Mac and passing: the core's accent and protocol tests, the style resolver's, the component library's and the style package's, the type check. Not run: the Linux session checks (painter, accent.py) and the workflow.
- 2027-01-02T08:18Z The library's change is ready on kit/t2306-land (3af5ba7dc2) and waits for the owner's yes: the window buttons with the new look, their colors made from the accent by one rule.
  - At rest, with their signs and with a colored button pressed, they match the design to the pixel, in light and dark (compared in yellow).
  - One difference: in the design a gray button darkens under a press, in the library it does not yet.
  - Tests of the library and the accent rule pass. Not run: the whole workflow and the desktop's own checks.
- 2027-01-02T09:49Z The owner, in the thread, 2027-01-02 09:48Z, on iteration 4 (805b09be3d): "The colorful ones look good. The grey one in between in light mode not so much. It's like it doesn't have the sort of black outlines that the others have. When they're in a row like that, they need to look consistent. Not a problem in dark mode."
  - Settled: the colored buttons, and dark mode.
  - Open: the gray button's outline in light mode, as strong as its neighbors'.
- 2027-01-02T09:58Z Round 5 drawn, light only: the gray button takes an outline all the way round, measured against the yellow one beside it (top edge against the bar 1.71 to 3.71 on a light wallpaper, yellow 3.87). The colored ones are the same pixels, and dark is the same picture.
  - The library on kit/t2306-land has the same values and darkens the gray under a press; its pictures are identical to the entry's at rest, with signs and pressed, light and dark.
  - Not posted in the thread: the coordinator looks first.
