---
id: T612
title: Windows tinted by the wallpaper: an exploration for the material
status: done
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
preview: canvas kit/t612-wallpaper-tint: Wallpaper tint: choose; Wallpaper tint: the tones
---

## Goal

The owner, 2026-12-22, to the coordinator:

"have an agent explore the same \"tint windows with wallpaper\" option that macOS has. That would help make our window background material look less grey all the time"

An exploration, designed with the owner in the canvas before anything is verified (a design round):

- what macOS's option does, from its public documentation and from what can be seen from outside: where the tint's color comes from, which surfaces take it, how strong it is in light and in dark, what happens when a window moves or the wallpaper changes;
- candidates for our material (D226), in the desktop example of the canvas, over several wallpapers, light and dark: no tint (today), a tint from the wallpaper's overall color, a tint from the wallpaper under the window, each at a few strengths, on the window's chrome only and on chrome and content;
- with the blur behind windows on (T530) and off, since a tint must also work where the blur is not offered;
- what each candidate asks of the compositor and of the framework, and its cost per frame, said and not yet built.

Clean room: public documentation and behavior observed from outside only; no code, table or asset of another system.

## Thread

- 2026-12-23T04:17Z agent, iteration 1: Two entries, Lab/Materials. In "Wallpaper tint: choose", the panel at the top right switches the wallpaper (six), where the tint comes from, its strength, whether the content takes it, and Material or Opaque windows. Light and dark are the canvas's switch.
  - Try first: None, then Whole picture, then Under the window, at Medium, on Warm and on Gray, in dark then in light. Then pick Under the window and drag a window across the wallpaper: its chrome follows what is under it.
  - My pick: Whole picture, Medium, chrome only. The windows stop being grey over a coloured wallpaper and stay grey over a grey one, for one colour per screen and nothing to do while a window moves.
  - macOS (public sources): it takes the mean colour of the wallpaper under the window, mixed into the grey, and updates it as the window moves. It is shown as a dark-mode feature. Not published: how strong the mix is, how often it updates, and whether light is tinted on today's versions.
  - Caveat: the content tint here is a 3% wash laid over the card, so the card's text takes it too. The numbers in the note show it costs almost nothing. "The tones" entry shows every tone with its text contrast; no candidate breaks it.
  - Your turn.
- 2026-12-23T06:43Z owner: Ok for:
  - Whole picture.
  - Strong.
  - Chrome.
  - Material.
  - Also: I like the style of windows here, with the border. Make sure to let the other agent who's working on window visibility know, their options were really bad.
  - Also: in dark mode there's what looks like a double border, light and dark. I like that effect. Can we try having the same effect in light mode?
- 2026-12-23T06:54Z agent, state: On it: your four choices become the defaults, the border goes to the agent on window visibility first, then the double border in light, beside today's.
- 2026-12-23T07:00Z agent, state: The double line in light is written; my first pictures of it wait for a rebuild of the canvas (the renderer changed on main). I post it once I have looked at it.
- 2026-12-23T07:22Z agent, iteration 2: The double border in light, in a new first entry: "Window edge: light, today and the double line". Today's edge is on the left, the double one on the right: on Warm, on Gray, and over another window.
  - The two lines, in dark: a black one just outside the window (1 pt, 90%) and a white one just inside it (half a point, 20%). In light, today, there is only the inside one, and it is black at 20%.
  - The double line in light: a dark one outside (1 pt, black at 22%) and a white one inside (half a point, 90%). Dark is not changed.
  - What to look at: over another window, the top edge no longer blends. The dark line does that; the white one hardly shows on a near-white window, and shows well on a tinted one. If the outline feels too drawn, the dark line's 22% is the number to lower.
  - Whole picture, Strong, Chrome and Material are now what "Wallpaper tint: choose" opens on, with the double border. Its panel has a "Light edge" switch to go back.
  - The border you like went to the agent on window visibility, with these values. "Today" here is the canvas's window: a real app window has no line at all yet, and that is their task.
  - My pick: the double line, as it is. Your turn.
- 2026-12-23T12:25Z owner: Yes, double line. Make sure you sync with the other agent that's working on that so that you guys don't clash. Let's go to ship the tint.
- 2026-12-23T12:25Z agent, state: seen
- 2026-12-23T12:25Z agent, state: Settled: the double line, and the tint ships. The edge lands first, with the other agent, and the tint goes on top of it, so the two do not clash. I am laying out what the real desktop needs for it now.
- 2026-12-23T12:26Z owner: Wait: one question first: I see the outside line on the light window is very transparent. Not the case in dark mode. Can you provide context?
- 2026-12-23T12:26Z agent, state: seen
- 2026-12-23T12:27Z agent: It is on purpose: the outside line is black at 22% in light and at 90% in dark.
  - Why they differ: the line only has to be darker than what is around it. In light, 22% already is, and a nearly solid black one would look like a drawn outline. In dark, everything around is almost black already, so 22% would disappear between two dark windows.
  - macOS does the same, measured from the outside earlier: its line adds about 16% in light, and is 90 to 98% black in dark.
  - If light's is too faint for you, it can go up. To judge it by eye, open T622's preview: it has a slider for the line in light and one in dark. My advice is to keep dark solid, and to stay under about 35% in light, where it starts to look drawn; that last number is my guess, not a measurement.
  - Tell me or T622 the number you want, and we both use it. The line is built in T622, and the tint does not depend on it. I build nothing before you say go.
- 2026-12-23T12:27Z agent, state: Putting three strengths of light's outside line side by side, so that you can judge it by eye here.
- 2026-12-23T12:27Z owner: Ok ok. Let's ship like this. I'll let you know if it's a problem.
- 2026-12-23T12:27Z agent, state: seen
- 2026-12-23T12:27Z owner: Actually. Wait a sec.
- 2026-12-23T12:28Z owner: Try one version with a less dark color, but less transparency too.
- 2026-12-23T12:28Z agent, state: seen
- 2026-12-23T12:28Z agent, state: On it: the outside line in a lighter gray and less see-through, beside the 22% black.
- 2026-12-23T12:30Z agent, iteration 3: The version you asked for: a gray line outside the window in light, less dark and less see-through. It is on the right in "Window edge: light, today and the double line", beside the black one.
  - Left: black at 22%, as before. Right: a dark gray (#666666) at 60%. The white line inside is the same in both, and dark mode is not changed.
  - What changes: the gray depends less on what is behind it. Over a light window it is firmer, and over a dark wallpaper you see a line where the black one vanishes.
  - Its one cost: over something dark the line is lighter than what is around it, so it reads as a thin gray outline. The new Night row shows that.
  - In "Wallpaper tint: choose", the "Light line" switch has both on whole windows.
  - My pick: the gray. The double line then shows over every wallpaper, which is what you liked in dark. Your turn: the gray, the black, or something between.
- 2026-12-23T12:48Z owner: What does macOS do in light mode?
- 2026-12-23T12:48Z agent, state: seen
- 2026-12-23T12:49Z agent: In light, macOS has one faint, see-through dark line outside the window. It is close to the black one, on the left in the preview.
  - We measured it earlier, from outside, on macOS 27 in the test machine. Below the window's bottom edge, the first pixel is 42% dark and the next one, which is only shadow, is 31%. So the line itself adds about 16%. Ours is 22%.
  - At the top edge it is fainter still: the first pixel is about 20% dark, line and shadow together.
  - In dark, macOS's line is nearly solid black, 90 to 98%. So it has the same difference between light and dark that you noticed in ours.
  - What I can't tell you: whether macOS also has a light line inside the edge in light mode. We only measured that one in dark, where it is there.
  - So the black at 22% is the macOS look. The gray is our own: firmer, and visible over a dark wallpaper, where macOS's line mostly disappears. I still prefer the gray for that reason, but if you want it to feel like macOS, take the black.
  - Your turn: the gray, or the black?
- 2026-12-23T12:51Z owner: Let's go for the 22% option we already had.
- 2026-12-23T12:51Z agent, state: seen
- 2026-12-23T12:51Z owner: Time to go ahead and ship the tinted and double line.
- 2026-12-23T12:52Z agent, state: seen
- 2026-12-23T12:53Z agent, state: Settled: black at 22% in light, as it was. The gray is dropped. The edge lands first, then the tint; I am building the tint's part in the compositor now.
- 2026-12-23T12:53Z agent: Going ahead with both.
  - The double line comes first: it is built, and in its checks now.
  - The tint comes after it, in two pieces. The compositor paints the tinted chrome itself, so no app is ever told your wallpaper's color. That part is written and in its first checks.
  - It then needs the compositor to draw the wallpaper itself, which another agent has designed and not started yet. Until that is in, there is no wallpaper color to tint with, so you will see the double line on the real desktop before the tint.
  - I post here when each one is on the real desktop. Nothing for you to do.
- 2026-12-23T16:55Z agent: The tint and the double line are both on main since tonight, with the values you chose. You see them in the next desktop image built from main; the canvas entry stays as the example to compare with.
  - Checked so far in pictures of our compositor with a test window, light and dark, by me and the coordinator. Nobody has seen it on a real screen yet.
  - Windows of apps not built with our framework keep an untinted gray title bar for now.
  - Nothing to answer.

## Done when

- [x] A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- [x] Compare entries in the canvas: the candidates over several wallpapers, light and dark, with a strength control, looked at by the coordinator
- [x] The owner says which candidate and strength are right, in the task's thread
- [x] What the chosen one asks of the compositor and the framework, as tasks; nothing built before

## Log

- 2026-12-23T04:01Z Branch kit/t612-wallpaper-tint from origin/main (2aa9cba5b), in its own worktree under build/; npm ci done. Next: public research on the macOS option.
- 2026-12-23T04:14Z Research done, public sources only (Apple's 2018 Dark Mode session transcript, Apple's Mac User Guide, press and one third-party developer article).
  - macOS: the mean colour of the desktop under the window, blended with a grey, one colour per window, updated as it moves; window, under-page and content backgrounds; presented as dark only.
  - Not established: the blend's weight, colour space, update rate, displays, light on current versions.
  - Built, canvas only (no library component changed), branch kit/t612-wallpaper-tint at fddd2c383 [skip ci]:
  - 'Wallpaper tint: choose': Files and Messages over six wallpapers, switches for source (none, whole picture, under the window), strength (10/20/30% of the sample's chroma, lightness kept), chrome or chrome and content, material or opaque.
  - 'Wallpaper tint: the tones': each wallpaper's tones light and dark with text contrast.
  - Note: kit/docs/proposals/wallpaper-tint.md, with the contrast numbers (no candidate breaks contrast) and the compositor and framework asks.
  - Looked at off-screen at scale 2, light and dark; first pass done (strong lowered, wash lowered to 3%, headings, smoother thumbnails). Waiting for the coordinator to open the round.
- 2026-12-23T04:14Z checked: A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- 2026-12-23T04:15Z preview: canvas kit/t612-wallpaper-tint: Wallpaper tint: choose; Wallpaper tint: the tones
- 2026-12-23T04:15Z checked: A note on what macOS's wallpaper tinting does, from public sources, with what could not be established
- 2026-12-23T04:15Z The coordinator, 2026-12-23: looked at the agent's pictures (dark over the warm wallpaper with no tint and with a medium tint from under the window; light over the bright wallpaper at the strongest). The tint is plain to see against no tint, the text stays readable, and two windows over different parts of the wallpaper take different tones, as that candidate means to.
  - The agent's own pick: the whole picture's color, medium, chrome only (one color per output, nothing per frame, no window position given to apps).
  - The design round is open for the owner: the preview names the branch and the two entries.
- 2026-12-23T04:18Z Iteration 1 posted in the thread (the coordinator opened the round: preview on kit/t612-wallpaper-tint, both entries). Waiting for the owner.
- 2026-12-23T04:54Z No message from the owner in about 33 minutes after iteration 1. I stopped waiting; the coordinator resumes me when the owner writes.
- 2026-12-23T06:54Z Settled by the owner in the thread, 2026-12-23 06:43Z, in their words: "Ok for: Whole picture. Strong. Chrome. Material."
  - Source: the whole picture's mean colour. Strength: Strong (30%). Surfaces: chrome only. Windows: the material.
  - They become the entry's defaults; the other options stay reachable.
  - Also asked: "I like the style of windows here, with the border. Make sure to let the other agent who's working on window visibility know, their options were really bad." It goes to t622-window-edge and the coordinator.
  - Also asked, open: "in dark mode there's what looks like a double border, light and dark. I like that effect. Can we try having the same effect in light mode?" It is iteration 2.
- 2026-12-23T06:55Z The border the owner likes, found and sent to the window edge agent (T622) and the coordinator.
  - It is the drawn window frame's own, not this entry's: a 0.5 pt line inside the edge (line-2: black 20% in light, white 20% in dark; windowFrame.tsx), and in dark a 1 pt line outside it (black 90%, 85% without focus; the first layer of shadow-window in theme.css).
  - The dark double border is those two: black outside, light inside. In light the outside one is transparent, so there is one line only.
  - Read in pictures at scale 2, not only in the source.
  - origin/main merged into the branch.
- 2026-12-23T07:06Z The candidate for light, from t061-frost's iteration 2 (d5dc9b7bc), not judged by the owner yet: outside the edge 1 pt of black at 22%, inside 0.5 pt of white at 90% in place of today's black 20% line. Dark is unchanged.
- 2026-12-23T07:09Z preview: canvas kit/t612-wallpaper-tint: Window edge: light, today and the double line; Wallpaper tint: choose; Wallpaper tint: the tones
- 2026-12-23T07:09Z Iteration 2 is drawn and pushed ([skip ci]), not yet posted to the owner.
  - The owner's four choices are the first state of "Wallpaper tint: choose". The other options stay in the panel, with a new switch, "Light edge".
  - New entry, "Window edge: light, today and the double line": both edges over Warm, over Gray and over another light window.
  - The double line in light: outside, 1 pt of black at 22%; inside, 0.5 pt of white at 90% in place of today's black 20%. The same with and without focus. Dark is unchanged (at most 1 level of 255 between the two columns).
  - "Today" there is the canvas's window. An app's real window has no line at all, in light or in dark (T622).
  - The values are sent to the agent on T622, as a candidate the owner has not judged.
  - A wait: the renderer's pin moved on main, so every worktree needs a new native module, one at a time behind the Mac's lock. Mine has waited over 15 minutes. The pictures so far come from the module from before the merge; they are taken again with the current one before I post.
- 2026-12-23T07:22Z Iteration 2 posted in the thread, at 1d58d4943.
  - All three entries were drawn again with the current native module, light and dark, at scale 2, and read, but for the tones in dark.
  - The preview's module is current, so Open Preview has no build to wait for.
  - Not checked: scale 1, where half a point is not a whole pixel; and the preview's own window, which only the owner opens.
- 2026-12-23T07:25Z Scale 1, which I had not checked: measured by the agent on T622, on two overlapping light windows with no title bar.
  - Scale 1: the outside line is one full pixel (143), the inside one a pixel (248) on a body of 241. It holds up and is not blurred.
  - Scale 1.5: the outside line is one full pixel and one at half strength (164).
  - The inside line is faint on a window this light; most of what shows is the dark line. The values stay as they are.
- 2026-12-23T07:28Z A correction to the scale 1 numbers, from the agent on T622: the inside line is 254 on a body of 241, not 248.
  - Their entry had mixed the line with what is behind the window; drawn on the window's own body, as the frame does it, it is a little clearer.
  - It is one pixel at scale 1, 1.5 and 2. The outside line's numbers stand.
- 2026-12-23T11:18Z The window's edge is settled, in T622's thread. The owner, 2026-12-23T11:17Z: "Yes, let's double in both light and dark."
  - They also asked that the two tasks do not overwrite each other's changes. Agreed with the agent on T622:
  - T622 owns the edge on the real windows: the window shadows' outer line, the frame's inside ring, the compositor's shadow.
  - T612 owns the window's fill and tint only. This branch changes only the prototype's files and its note.
  - T622 lands first. Then I merge main and take my own drawing of the edge out of the prototype, or the outside line would be drawn twice.
- 2026-12-23T11:31Z The canvas's panning fix from main (T674) is on the branch, at 2e26e5a05. The type check is clean.
  - The preview was not running, so the next Open Preview starts with it.
- 2026-12-23T12:25Z The owner declared the design right, in the thread, 2026-12-23T12:25Z: "Yes, double line. Make sure you sync with the other agent that's working on that so that you guys don't clash. Let's go to ship the tint."
  - Settled with the choices of 2026-12-23T06:43Z: Whole picture, Strong, Chrome, Material, and the double line in light.
  - The edge stays T622's and lands first, as agreed.
  - Next: what the tint asks of the compositor and the framework, as a plan for the coordinator, before anything is built.
- 2026-12-23T12:27Z The owner, in the thread, 2026-12-23T12:26Z: "Wait: one question first: I see the outside line on the light window is very transparent. Not the case in dark mode. Can you provide context?"
  - Answered with the reason for 22% in light and 90% in dark, macOS's own figures as T622 gave them, and T622's sliders to judge by eye. Nothing is built until they answer.
- 2026-12-23T12:30Z Iteration 3 posted. The owner, 2026-12-23T12:27Z: "Ok ok. Let's ship like this. I'll let you know if it's a problem.", then "Actually. Wait a sec.", then at 12:28Z: "Try one version with a less dark color, but less transparency too."
  - The version: the outside line in light in #666666 at 60%, beside black at 22%. The inside line and dark are unchanged.
  - Read in pictures at scale 2: over a light window the gray is firmer; over the Night wallpaper it shows as a thin gray line where black at 22% vanishes.
  - What the tint asks of the framework and the compositor is written in the note, section 7 (56fdcec33). Nothing is built until the owner has chosen the line.
- 2026-12-23T12:39Z The framework's and the compositor's pieces are tasks now: T815 and T816.
  - The design note's section 7 is rewritten: the compositor paints the tinted fill, and no app is told the wallpaper's color (d66a04a71).
  - The light line is still the owner's to choose: the gray, the black, or something between.
- 2026-12-23T12:49Z The owner, 2026-12-23T12:48Z: "What does macOS do in light mode?"
  - Answered from the measurements in kit/design/tokens.md (T142, T155): one faint see-through dark line outside, about 16% on top of the shadow; ours is 22%. Whether it has a light line inside in light was never measured, and the answer says so.
  - The choice, gray or black, is still open.
- 2026-12-23T12:53Z The owner chose the light line, 2026-12-23T12:51Z: "Let's go for the 22% option we already had."
  - Black at 22% outside in light; the white line inside and dark are unchanged. Passed to T622's agent, whose edge has that value already, and to the coordinator for the decision record.
  - Nothing of the look is open now. What is left is T622's edge, T810, T816 and T815.
- 2026-12-23T12:53Z The owner, 2026-12-23T12:51Z: "Time to go ahead and ship the tinted and double line."
  - Told them the order: the double line first (T622, in its checks), then the tint, which waits for the compositor to draw the wallpaper itself (T810).
- 2026-12-23T16:20Z preview: canvas kit/t612-wallpaper-tint: Wallpaper tint: choose; Wallpaper tint: the tones
- 2026-12-23T16:20Z checked: The owner says which candidate and strength are right, in the task's thread
- 2026-12-23T16:20Z checked: What the chosen one asks of the compositor and the framework, as tasks; nothing built before
- 2026-12-23T16:20Z The double line (T622) is on main since 5977a99ae, so the design branch no longer draws its own: main is merged in, and the tried line, its switch and the entry "Window edge: light, today and the double line" are gone. The windows there have the library's edge now.
  - The preview opens the two entries left: "Wallpaper tint: choose" and "Wallpaper tint: the tones". The dragging of its windows moved to Draggable, as main did for all.
  - Head ebb1c5f76, type check clean. Not looked at in a picture yet: main's workflow has not made the Mac module for the new renderer, and nothing is compiled on the Mac tonight. Until it is made, Open Preview would build it first, some minutes.
  - Items 3 and 4 are ticked: the owner chose on 2026-12-23 ("Whole picture. Strong. Chrome. Material.", "Yes, double line", "the 22% option"), and the tasks are T622, T816 and T815.
- 2026-12-23T16:54Z The tint (T815, 1cfe30f16) and the double line (T622) are both on main, and have been seen together in run 51379745714. The coordinator looks at those pictures before the owner is told.
- 2026-12-23T16:55Z The owner is told in the thread, as a note that needs no answer, after the coordinator looked at the pictures: both are on main, and the next image shows them. No image built so far has the tint: the base run going now started before it landed.
  - What is left here: the design branch lands with its two entries and the note, and a third open point asked by the coordinator goes into the note with a picture: in dark, the search field is a neutral opaque gray on the tinted bar.
- 2026-12-23T16:56Z The coordinator's open point, the search field on a tinted bar, is in the note (section 8).
  - The library's field has an opaque form (base) and a see-through one (light). Files and Tasks have the see-through one on their bars already; the test app's window in the pictures, and the Messages prototype, have the opaque one.
  - The question for the round: whether a field on a window's chrome is always the see-through one.
  - Next: the two canvas entries are looked at off-screen once main's Mac module is made, then the branch's head goes to the coordinator to land.
- 2026-12-23T17:02Z The design branch is ready to land: d4cf328c4, main merged in, type check clean. It changes canvas files and the design note only, so it has no workflow run.
  - Both entries were looked at off-screen with main's own Mac module: they draw as in the round, now with the library's double line.
  - In dark, Files' search field takes the tint and Messages' stays gray: the picture for the note's new open point.
  - Not tried since the last merge: dragging the entry's windows.
- 2026-12-23T17:04Z The coordinator has d4cf328c4 in the next landing. The scratch folders of this round are removed; nothing is open on the agent's side.
- 2026-12-23T18:08Z checked: Compare entries in the canvas: the candidates over several wallpapers, light and dark, with a strength control, looked at by the coordinator
- 2026-12-23T18:08Z done

## Result

On main: the chrome is tinted by the wallpaper and a window's edge is a double line (D238). The design note and the canvas entries landed in 6997b4279.
