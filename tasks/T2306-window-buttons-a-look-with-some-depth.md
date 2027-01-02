---
id: T2306
title: Window buttons: a look with some depth, without the border, and a better hover
status: in-progress
owner: t2306-window-lights
area: kit
created: 2026-12-28
updated: 2027-01-02T11:22Z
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
- 2027-01-02T10:02Z owner: Very good!
  - One last problem: the pressed state for the peek button isn't consistent with the pressed state for the color buttons.
- 2027-01-02T10:03Z agent, state: seen: the gray outline is settled. Now the pressed Peek button sinks in like the colored ones. Working on it
- 2027-01-02T10:09Z agent, iteration 6: The gray button now presses like the colored ones: it sinks in, with the same shadow under its top edge. Close the preview and open it again.
  - It is first on the page: Peek's cross, a yellow one and an orange one, each at rest and pressed. The new ones are on the left, the last ones on the right, large and then at real size.
  - You can press any of them there.
  - In a window in the background, the buttons turn colored as soon as the pointer is on them. So a press there is a colored one.
  - In dark mode the pressed gray is faint against the bar, but you can still see it.
  - Your turn: is this the one? If so, the buttons go into the desktop.
- 2027-01-02T10:23Z owner: Ok much better.
  - Can we try the black outline half as strong on the grey icons?
- 2027-01-02T10:24Z agent, state: seen: the press is settled. Trying the gray outline half as strong
- 2027-01-02T10:30Z agent, iteration 7: The black outline on the gray buttons is now half as strong, in light mode. Close the preview and open it again.
  - First is the gray between yellow and orange, then three grays and Peek, each large and at real size. The new one is beside the last one.
  - Nothing else changed: the press, the colored buttons and dark mode are as you approved them.
  - Three grays in a row look calmer now. Between yellow and orange, the gray is visibly softer than its neighbors again.
  - Your turn: is half the one? If so, the buttons go into the desktop. (my pick: yes, half everywhere; if it is too soft between the colored ones, three quarters)
- 2027-01-02T10:43Z owner: Too light. Maybe 80% of iteration 6?
  - And just for peek, try another variant with 0 3d effect (not by default, and not on press).
- 2027-01-02T10:44Z agent, state: seen: the gray outline at 80 percent, and a flat Peek button to compare. Working on it
- 2027-01-02T10:52Z agent, iteration 8: Two things to look at. Close the preview and open it again.
  - First is Peek with two versions of its button: "With depth", as now, and "Flat", with no 3D effect at rest or pressed. You can press both at real size.
  - Below that, the black outline on the gray buttons is at 80% of iteration 6, shown next to iteration 6.
  - Pressed, the two Peek buttons look almost the same. The difference is at rest: the flat one is quieter, and quite faint on a light bar.
  - Your turn: which Peek button, and is the outline right now? (my pick: with depth, so Peek matches the other buttons)
- 2027-01-02T10:56Z owner: The new iteration is perfect. That's the right one for normal windows.
  - For peek: let's try inverted colors. Black in light mode, white in dark mode (not full opacity in either case). With the shape inside as a cutout
- 2027-01-02T10:58Z agent, state: seen: the buttons of normal windows are settled and go into the desktop. Trying Peek's with inverted colors and the cross cut out
- 2027-01-02T11:01Z agent, iteration 9: Peek's button with inverted colors: a black disc in light and a white one in dark, both see-through, with the cross cut out so you see the bar through it. Close the preview and open it again.
  - It is first on the page at three strengths, 40, 50 and 60%, next to the one with depth from before. Pressed, each gets stronger. You can press the ones in the upper row.
  - The buttons of normal windows are settled and on their way into the desktop.
  - Your turn: inverted or with depth? And if inverted, which strength? (my pick: inverted at 50%; it reads on every background without being the heaviest thing in Peek's header)
- 2027-01-02T11:06Z owner: Can you add pressed states to the inverted option?
- 2027-01-02T11:07Z agent, state: seen: looking at why the press does not show, and making it clearer
- 2027-01-02T11:14Z agent, iteration 10: Peek's inverted button now has a clearer press, two ways. Close the preview and open it again.
  - "Stronger": the disc goes from half to three quarters. "Pushed in": the same, with a soft shadow under its top edge, like the other window buttons.
  - It is first on the page, next to the one with depth. In each pair the first is at rest and the second is pressed, and you can press the first one yourself.
  - Last round's press did change the disc when we filmed it, so the step was probably too small to notice. We filmed it with a newer drawing engine than your preview has: if nothing changes when you press, tell me, then it is a fault and not the design.
  - Your turn: stronger or pushed in, or stay with the one with depth? (my pick: pushed in, so that it presses like the other window buttons)
- 2027-01-02T11:19Z owner: I see no notable difference between stronger and pushed in. What's the diff?
- 2027-01-02T11:20Z agent: You are right, there is next to none. "Pushed in" only adds a soft shadow along the inside of the top edge. On a black disc this small it cannot be seen, and on the white one in dark mode barely. The color change is the same in both.
  - So I would drop "pushed in" and keep "stronger": flat at rest, and the disc goes from half to three quarters when pressed.
  - Your turn: is that the one for Peek? If so, it goes into the desktop. If you want the press to stand out more, I can go to 90% or let the button shrink a little as you press.
- 2027-01-02T11:21Z owner: Yeah, inverted stronger is good.
- 2027-01-02T11:22Z agent, state: settled: Peek's button is inverted, 50% at rest and 75% pressed. Both are on their way into the desktop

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
- 2027-01-02T10:03Z The owner, in the thread, 2027-01-02 10:02Z, on iteration 5 (00f070ceb1): "Very good! One last problem: the pressed state for the peek button isn't consistent with the pressed state for the color buttons."
  - Settled: the gray button's outline in light mode, the same on windows in front, windows behind and Peek.
  - Open: the gray button under a press. A colored one sinks in, with a shadow inside its upper edge; the gray one only turns a flat darker gray.
- 2027-01-02T10:09Z Round 6 drawn, the gray button under a press: it now sinks in exactly as the colored ones, same darkening and inner shadow, no values of its own. Entry on kit/t2306-window-lights (f99158ecce), first on the page, beside iteration 5.
  - Lightness steps, rest to pressed, gray beside yellow and orange: light -16 to -17 against -15 and -12; dark -10 to -11 against -14 and -11. The cross reads better than the signs on the colors (4.2 to 8.4 to 1). In dark the pressed gray is faint against the bar (1.36 to 1.42 to 1) but visible.
  - Library on kit/t2306-land has the same, pictures identical to the entry's; tests of the library, style, accent and protocol pass. Decision D287 drafted and the change note brought up to date; tools/decisions and check-sources pass. Not run: the workflow and the desktop's own checks. No real pointer used. Not posted in the thread.
- 2027-01-02T10:24Z The owner, in the thread, 2027-01-02 10:23Z, on iteration 6 (f99158ecce): "Ok much better. Can we try the black outline half as strong on the grey icons?"
  - Settled: the gray button's press.
  - Open: the gray button's outline in light mode, half as strong as in iteration 6.
- 2027-01-02T10:30Z Round 7 drawn, light only: the gray button's black outline at half its strength (rim 0.4 to 0.2, shade 0.25 to 0.125, ring 0.16 to 0.08), nothing else changed. Entry on kit/t2306-window-lights (215ab8947b), beside iteration 6.
  - On a light bar the gray's top edge now stands at 1.5 to 1.8 to 1 (iteration 6: 3.1 to 3.7; yellow: 3.0 to 3.9). Dark is the same picture.
  - Library on kit/t2306-land has the same values, pictures identical to the entry's; D287 and the change note say the outline is fainter than the colored ones'. Tests, tools/decisions and check-sources pass. Not run: the workflow and the desktop's own checks. Not posted in the thread.
- 2027-01-02T10:44Z The owner, in the thread, 2027-01-02 10:43Z, on iteration 7 (215ab8947b): "Too light. Maybe 80% of iteration 6? And just for peek, try another variant with 0 3d effect (not by default, and not on press)."
  - Open: the gray outline in light mode at 80 percent of iteration 6.
  - Open: for Peek's button alone, a flat variant, at rest and pressed, beside the one with depth.
- 2027-01-02T10:51Z Round 8 drawn. The gray's black outline in light is at four fifths of iteration 6 (rim 0.32, shade 0.2, ring 0.128). Peek's button also has a flat variant, beside the one with depth: one even fill at rest, evenly darker under a press.
  - The flat fill is the button's usual see-through gray, not strengthened (1.25 to 1 against a light bar). Its press is black at 20% in light and 28% in dark, so that it steps as far as the other press (lightness -12 to -15 light, -8 to -12 dark).
  - Entry on kit/t2306-window-lights (0c1ccdef25). Library on kit/t2306-land has the four fifths, pictures identical to the entry's; the flat variant is not in the library. Tests, tools/decisions and check-sources pass. Not run: the workflow and the desktop's own checks. No real pointer used. Not posted in the thread.
- 2027-01-02T10:52Z Iteration 8 is with the owner (0c1ccdef25): the gray outline at 80 percent of iteration 6, and Peek's button with depth and flat. The stills were looked at in light and dark by the coordinator.
  - The library has the 80 percent already (kit/t2306-land, 99e5e3eb2b). The flat Peek button is built only if the owner picks it.
  - The workflow has not run on it yet.
- 2027-01-02T10:58Z The owner, in the thread, 2027-01-02 10:56Z, on iteration 8 (0c1ccdef25): "The new iteration is perfect. That's the right one for normal windows. For peek: let's try inverted colors. Black in light mode, white in dark mode (not full opacity in either case). With the shape inside as a cutout"
  - Settled: the buttons of normal windows, with the gray's outline at 80 percent in light. They go into the desktop now (desktop 101), without waiting for Peek's.
  - Open: Peek's button, a see-through black disc in light and a white one in dark, with the cross cut out of it.
- 2027-01-02T11:01Z Round 9 drawn, first on the page: Peek's button inverted (black in light, white in dark, see-through), the cross cut out of the disc as one shape; at 40, 50 and 60%, pressed 20 points stronger, beside the one with depth. Entry on kit/t2306-window-lights.
  - Cross against disc at 50%: 3.7 to 3.9 to 1 in light, 4.3 to 5.1 in dark at rest; 6.8 to 8.7 pressed. Edges clean at 1.75x and 2x; at 1x the thin cross is soft, as today's is. Not posted in the thread.
- 2027-01-02T11:01Z Iteration 9 is with the owner (398ef9c7c5): Peek's button inverted at 40, 50 and 60 percent, the cross cut out of the disc, beside the one with depth. Looked at in light and dark by the coordinator.
  - If it is picked it becomes a component of its own for Peek, used by T650.
- 2027-01-02T11:07Z The owner, in the thread, 2027-01-02 11:06Z, on iteration 9 (398ef9c7c5): "Can you add pressed states to the inverted option?"
  - They were drawn in the stills, but no real press was ever tried on it. That is checked now, and a clearer press is drawn.
- 2027-01-02T11:14Z Round 10 drawn: two presses for Peek's inverted button at 50% at rest, stronger (75%) and pushed in (75% and an inner shadow from the top), beside the one with depth. Canvas commit 776000bf9f.
  - A filmed press on round 9's button, on main's renderer, did darken it at both sizes, so no fault was found; the pictures did not say which disc was the pressed one, and the step was 50 to 70%. The design branch's own renderer is too old to be filmed and was not checked that way.
  - Both new presses filmed at rest, down and released, large and real, light and dark. Frames: build/t2306/r10/ in the landing worktree.
- 2027-01-02T11:14Z Iteration 10 is with the owner (776000bf9f): two presses for Peek's inverted button at 50 percent, stronger and pushed in. A real press was filmed this time, in light and dark, large and at real size, on main's renderer; the frames were looked at by the coordinator.
- 2027-01-02T11:15Z Part A: kit/t2306-land has main merged in (95dd43aad1), with D287 in its final form and the D62 bullet of specs/13 updated. Before the push, on the merge: library, style, accent and protocol tests, type check, tools/decisions and check-sources (55 passed) green.
  - Runs: kit 53289468601 (push, with x86_64), desktop 53289552880 (started by hand with x86_64).
- 2027-01-02T11:20Z The owner, in the thread, 2027-01-02 11:19Z, on iteration 10 (776000bf9f): "I see no notable difference between stronger and pushed in. What's the diff?"
  - Answered: only a soft inner shadow at the top edge, which does not show on so small a dark disc. "Pushed in" is dropped; proposed is "stronger", 50 percent at rest and 75 pressed.
- 2027-01-02T11:22Z The owner, in the thread, 2027-01-02 11:21Z: "Yeah, inverted stronger is good."
  - Settled for Peek's button: a see-through disc, black in light and white in dark, 50 percent at rest and 75 pressed, flat, the cross cut out.
  - With the buttons of normal windows (10:56Z) the design of this task is settled as a whole. What is left is the library, its checks and the landing.
