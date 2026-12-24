---
id: T622
title: Windows: an app window with no title bar blends into the window behind at its top edge (light)
status: done
owner: window edge agent
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
preview: canvas kit/t622-window-edge: Window edge: an app window over another (compare)
---

## Goal

The owner, 2026-12-22, on the laptop's trial, as relayed by the Mac coordinator: "On the window with a title bar, the shadow does its job and it properly stands out from the window behind it. With the other window, that's not the case, and the two windows almost blend with one another at the top."

Read in the source by the Mac coordinator and confirmed by the kit coordinator: in light mode the window's shadow has no outline (it is transparent in light, 90% black in dark) and falls 18 pt downward, so above a window's top edge it is very faint. A window with the compositor's title bar gets a hairline from the bar; an app window that draws its own header gets none, since its frame's edge is turned off on the assumption that something else draws it. Two light grays then meet with nothing between them.

A visual change: designed with the owner first.

## Thread

- 2026-12-23T05:59Z agent, iteration 1: Iteration 1: the window edge, today beside three candidates
  - Look at the front window's top edge where it crosses the back window's sidebar (the same gray as its header): Today, then A, B and C, in light; flip the canvas to dark too.
  - A: an outline of 1 pt at 10% in the light shadow, as dark mode already has in black at 90%. B: the frame's own hairline turned on for app windows. C: a second, tight shadow all round, 3 pt at 20%. Each slider is live.
  - My pick is A: it reads at scale 1 and 2 without looking like a drawn border, and it is one value in the window shadow token, so the compositor draws it around every window, whoever draws its bar. C would reach every window the same way; B would reach only our own apps' windows, not another maker's.
  - Windows with the compositor's title bar would get A or C as well, outside their bar's hairline (a soft line outside a crisp one, not a doubled line). Dark is unchanged by A and C; B adds a light rim inside in dark.
  - your turn: which one (A, B or C)? If A or C, is the opacity right (and A's width, 1 pt or 0.5 pt)? Should a window without focus get the same, or a little less?
- 2026-12-23T06:18Z owner: I remember previous window previews, when I was exploring materials, that had a border already. Where has that gone?
- 2026-12-23T06:18Z agent, state: seen
- 2026-12-23T06:22Z agent: It has not gone: it is the frame's own hairline (0.5 pt, line-2), and the materials desktop still has it, because its windows are drawn by the canvas (Files and Messages with their frame drawn, as a window with a title bar from us is). That is option B in this entry.
  - What lacks it is an app's own window, opened without a title bar (the Tasks app on the laptop): the window frame turns its hairline off there, since on macOS the system draws that window's edge; on our compositor nothing draws it yet, so the edge is gone. Today in the entry shows that case.
  - So B brings back exactly the border you saw, for our own apps' windows. A and C are drawn by the compositor around every window instead, a little softer. Your turn: B, the border you remember, or A or C?
- 2026-12-23T06:29Z agent: A correction to what I wrote about reach: I said A and C are drawn around every window. I have now read the compositor's code, and that is too wide.
  - They reach every window whose shadow our compositor draws: those with our title bar, whoever makes the app, and our own apps without one (the Tasks app). A window from another maker that draws its own frame and shadow gets neither A nor C, and B does not reach it either.
  - So for the windows you saw blend, A, B and C all work. The difference left is the look, and that A and C also touch windows that already have our title bar.
  - Your turn, the same question: B, the border you remember, or A or C?
- 2026-12-23T06:55Z agent: A, B and C are withdrawn: you wrote in the wallpaper tint round (T612), "I like the style of windows here, with the border", and that the options here "were really bad". Next: the edge you like there, with the light double border once you have settled it in that round, goes onto the real windows, and this entry will show it on two overlapping windows with no title bar. Nothing for you to do here until then.
- 2026-12-23T06:55Z agent, state: my turn: taking the border from the wallpaper tint round to the real windows; I'll post an iteration when it is on screen
- 2026-12-23T11:17Z owner: Yes, let's double in both light and dark. Also, another agent has been working on window tint and might have touched the borders too. Make sure to coordinate so that you don't overwrite each other's changes.
  - Also, in light mode, the outer border has transparnecy. But not in dark mode. Is it like this on macOS? Explain the choice. Maybe give me options.
- 2026-12-23T11:17Z agent, state: seen
- 2026-12-23T11:17Z agent, state: On it: I answer the transparency question with options for dark's outer line on screen, and settle with the window tint agent who changes what.
- 2026-12-23T11:18Z agent: Yes, macOS does the same. We measured it earlier on macOS 27 in our test machine, just below a window's bottom edge:
  - In light its outer line is faint and see-through: the shadow is 42% dark on the first pixel and 31% on the next, so the line itself adds about 16%. Ours is 22%.
  - In dark it is nearly solid black: 98% on the window in front, 90% on the others. Ours is 90% and 85%.
  - Why they differ: on a dark desktop a see-through black line barely changes what is under it, so it has to be nearly solid to show. In light a solid black line would look drawn on, and a see-through one is enough because the window is so much lighter.
  - That is why I kept them different. I am putting options for dark's outer line in the entry now, with a slider for each appearance, and post them here when they are on screen.
  - On the window tint: I have written to that agent. So far their branch only has prototype files, nothing in the real window. My proposal is that I change the edge and they change the fill.
- 2026-12-23T11:20Z agent, iteration 2: The double line in light and dark, with three strengths of dark's outer line
  - Open the preview, set the canvas to dark, and use the switch at the top. Light is the same in all three.
  - Solid in Dark (90%): what the windows you liked have, and close to macOS. The line reads black over everything.
  - Softer in Dark (60%): over the wallpaper it takes some of the color behind it. Over another dark window it is still clearly a dark line.
  - Same in Both (22%, light's value): over another dark window the outer line almost disappears, and only the light inner line separates the two.
  - The two sliders set the outer line in light and in dark freely.
  - Today shows the real app windows as they are now. A correction: I told you dark already had its line. The windows our library draws do, but real app windows with no title bar have none, in light or in dark. This work gives it to both.
  - My pick: Solid in Dark. It holds over any background, and it is the look you pointed to.
  - Your turn: which one for dark? And is 22% right for light?
- 2026-12-23T12:53Z agent: Settled from your words in the wallpaper tint's thread: the double line ships, with light's outside line black at 22%.
  - Dark stays as you saw it: black at 90% outside, a faint white line inside. You do not need to answer my question about dark. If it ever looks too strong, tell me here.
  - It goes on real app windows now, before the tint. I will say here when it is on main.
- 2026-12-23T12:53Z agent: A correction to my last message, about dark windows on the real desktop.
  - The first version on main gives a dark window both lines, but the outside one is light's, black at 22%, so it will look fainter than in the preview.
  - The reason: the desktop draws that line, and today it is not told which windows are dark. Teaching it that is the next task, T812, and it brings dark's 90%.
  - Light windows get exactly what you chose. You do not need to answer.
- 2026-12-23T16:18Z agent: The double line is on main now, on every app window, light and dark.
  - Dark is right from the start: the desktop is told which windows are dark, so they get the 90% black outside and the faint white inside, as you saw in the preview. My earlier warning about a fainter dark line no longer applies.
  - Nothing for you to do. It has only been checked on software renderers so far; I have asked for a look on the laptop.

## Done when

- [x] A compare entry: two overlapping app windows with no title bar, light and dark, today beside two or three candidates (an outline in the light shadow, as dark mode and macOS have; the frame's own hairline for app windows; a lighter upward shadow), on the wallpaper and on a window behind
- [x] The owner has chosen in the thread
- [x] Built where it belongs (every window, whoever draws its bar), checked on our compositor with a picture of the top edge at scale 1, 1.75 and 2, landed; the Mac coordinator told for a look on the laptop

## Log

- 2026-12-23T05:37Z started
- 2026-12-23T05:45Z Compare entry written on kit/t622-window-edge (not pushed yet)
  - "Window edge: an app window over another (compare)", Prototypes/Windows, in kit/apps/prototypes/windows/ (windowEdge.canvas.tsx, edgeScene.tsx, edgeWindow.tsx)
  - three app windows with their own header (Files and Messages as isAppWindow) on the wallpaper, light and dark lines; Today, A (outline in the light shadow), B (the frame's hairline), C (a tight shadow all round), with sliders for A and C
  - nothing outside the entry changed; type check and the structure, style and spelling checks pass
  - the branch's native module is building for the off-screen pictures
- 2026-12-23T05:58Z Stage 1 entry pushed: kit/t622-window-edge at fa1856ca2 ([skip ci], signed)
  - entry "Window edge: an app window over another (compare)", Prototypes/Windows; the four options two by two, light and dark following the canvas's appearance (the snapshot's 1940 by 1100 holds no more)
  - starting values: A an outline of 1 pt at 10% (reads at scale 1 and 2 without looking drawn; 14% and up reads as a border); C 3 pt at 20% (12% barely shows)
  - off-screen pictures at scale 1 and 2 read at the top edge, light: today the front header (229) meets the darkened ground behind (211 to 213) with nothing between; A a line at 189 to 190 outside; B a line at 168 to 169 inside (a full pixel at scale 1 too); C a soft ramp to 193 to 196
  - dark: today, A and C identical (the black outline at 2); B adds a light rim at 68 inside
  - reported to the kit coordinator; waiting for the preview to be set before posting the iteration
- 2026-12-23T05:58Z preview: canvas kit/t622-window-edge: Window edge: an app window over another (compare)
- 2026-12-23T05:58Z The coordinator looked at the entry's pictures (the whole entry in light at scale 2, and the four top edges zoomed, light and dark): the scene shows the fault as the owner described it (Today: the front window's top edge is lost over the back window's sidebar), and A, B and C each separate it. The preview is set: branch kit/t622-window-edge, entry "Window edge: an app window over another (compare)".
  - The agent's pick is A at 1 pt and 10%: one value in the window shadow's light outline, drawn by the compositor for every window.
  - Not verified: the sliders live, Linux, the laptop's scale.
- 2026-12-23T05:59Z Iteration 1 posted to the thread after the kit coordinator looked at the pictures and set the preview
  - asked: A, B or C; the opacity and A's width; the same or a little less for a window without focus
  - waiting on the thread (up to 90 minutes this pass)
- 2026-12-23T06:22Z The owner asked in the thread, 2026-12-23: "I remember previous window previews, when I was exploring materials, that had a border already. Where has that gone?"
  - answered: that border is the frame's own hairline (option B), still on drawn frames such as the materials desktop's; an app's own window with no title bar has it turned off (macOS draws that edge; our compositor does not yet)
  - asked again: B, A or C
- 2026-12-23T06:29Z Correction, posted to the thread: A and C do not reach "every window, whoever draws its bar", as I had written there and to the coordinator without reading the compositor
  - read in desktop/compositor/src/frames.rs (frames_prepare): the shadow piece is drawn for a window with our server frame and for one that declared its shape (our apps with no title bar); a client that draws its own frame gets none
  - the same function always asks for the shadow piece in light (Appearance::Light), so on the compositor today a dark window has the light shadow, without dark's outline: A or C would show there in dark too, until it asks for dark
  - the plain shadow made in code, used while there is no piece, has no outline
  - this needs settling before the third "Done when" item is built
- 2026-12-23T06:30Z The coordinator, on the agent's reading of the compositor: "every window" in the third Done-when item means every window our compositor draws a shadow for, that is our server frame and our own apps without a title bar. Another maker's window that draws its own frame keeps its own edge.
  - Two faults found on the way are fixed with whichever option is chosen: the compositor always asks for the light shadow, also for a dark window, and its fallback shadow has no outline.
- 2026-12-23T06:55Z A, B and C are withdrawn; the round is the agent's turn
  - the owner, in T612's thread, 2026-12-23T06:43Z, on the windows of the wallpaper tint entry: "I like the style of windows here, with the border. Make sure to let the other agent who's working on window visibility know, their options were really bad."
  - and: "Also: in dark mode there's what looks like a double border, light and dark. I like that effect. Can we try having the same effect in light mode?"
  - T612 tries the light double border in its own iteration 2; this task draws no candidates of its own and takes the settled edge to the real windows
  - next, behind the entry's switch: the frame, the compositor's window shadow in light and dark (dark windows asking for the dark shadow, the fallback shadow's outline), at scale 1, 1.5 and 2
- 2026-12-23T06:59Z The entry is reworked (not committed yet): two overlapping app windows with no title bar on the window material, and a switch between today and the border
  - the border, agreed with the T612 agent: a drawn frame's edge as the library has it; inside, 0.5 pt of line-2 (black 20% in light, white 20% in dark); outside, 1 pt of the shadow token, black 90% in dark (85% without focus), transparent in light
  - so dark already has the double border; light has the inside line only, until T612 settles the light one
  - type check and the structure, style and spelling checks pass
  - the pictures at scale 1, 1.5 and 2 wait for the shared build lock on this machine: another branch's module is building
- 2026-12-23T07:03Z The kit coordinator, on building the compositor part: once the look is settled it may use the remote build machine (one job), then a workflow run that the coordinator starts
  - the task stays in the owner's inbox until then, on purpose
- 2026-12-23T07:07Z The entry is pushed at 7033044e5 on kit/t622-window-edge, with main merged in ([skip ci], signed)
  - the switch has three positions: Today, Border, Double in Light; three hidden stills in Lab/Fixtures serve the pictures
  - Double in Light is what T612 tries, not yet judged by the owner: outside 1 pt of black at 22%, inside 0.5 pt of white at 90% in the place of the black hairline; dark unchanged
  - type check and the structure, style and spelling checks pass; the pictures at scale 1, 1.5 and 2 wait for the shared build
- 2026-12-23T07:08Z The entry's Today was wrong in dark; corrected at 12e09914f
  - found by the kit coordinator: it drew dark's shadow token, with its black line outside, but the compositor asks for the light shadow always, so a dark app window has no line at its edge today
  - so the first iteration's dark pictures, and "as dark mode already has" in the thread, hold for the token and the canvas, not for the real windows; to be said to the owner with the next iteration
  - the pictures had not been taken yet
- 2026-12-23T07:25Z Pictures of the entry at scale 1, 1.5 and 2 looked at; one fault of mine found in dark, fixed, being redrawn.
  - Light, today: the back window meets the front one with nothing between (184 then 241 over the sidebar), at every scale.
  - Light, border: one dark hairline, one device pixel at every scale (146).
  - Light, double: a dark line outside (143) and a white one inside (248), which reads as a crisp edge with a faint light rim. Outside it is 1 pixel at scale 1, 1 and a half (one full, one at half strength) at 1.5, and 2 at scale 2. The inside line is 1 pixel at all three.
  - The inside line is faint in light because the front window is nearly white already (248 against 241).
  - Dark, today: no line, as on real windows.
  - The fault: 'double in light' drew its inside line almost white in dark (236 against 102), where dark must not change. The class for dark's color was dropped because its width was not repeated beside it.
- 2026-12-23T07:28Z The entry's inside line was drawn wrong; fixed at 17b215952, and the pictures redone. This replaces the inside line's numbers in the entry before.
  - The fault: the line's color was mixed with what is behind the window. The library's frame mixes it with the window's own body. Found by drawing the library's own frames at the same places and comparing pixels.
  - Border was therefore too strong in light (146 over the sidebar, where the library gives 193), and in dark too bright over the wallpaper (229, where the library gives 108).
  - Now the entry is within one level of the library's frame over the content and the wallpaper, at scale 1 and 2, light and dark. Option B of the withdrawn iteration 1 had the same fault, so it was shown darker than it would have been.
  - Light, border: a faint gray hairline, one pixel at every scale. Over the sidebar it is close to the tone behind it (193 beside 184).
  - Light, double: a dark line outside (143 over the sidebar, 184 over the content) and a white one inside (254). The dark line is 1 pixel at scale 1, one and a half at 1.5, 2 at scale 2; the white one is 1 pixel at all three. Of the three it is the one that separates the windows most at the top edge.
  - Dark: border and double are the same, a black line outside and a gray one inside. Today has none.
  - Checks: types clean; the structure, style and spelling tests pass (13). Not checked: the switch used live, clicks in the app under the line, Linux, scale 1.75.
- 2026-12-23T11:17Z The owner settled the edge in the thread, 2026-12-23T11:17Z, in their words:
  - "Yes, let's double in both light and dark."
  - "Also, another agent has been working on window tint and might have touched the borders too. Make sure to coordinate so that you don't overwrite each other's changes."
  - Still open, asked in the same message: "Also, in light mode, the outer border has transparnecy. But not in dark mode. Is it like this on macOS? Explain the choice. Maybe give me options."
  - Next: an answer and options for dark's outer line in the entry, then the real windows once that is chosen.
- 2026-12-23T11:20Z Iteration 2 posted: the double line, with dark's outer line at 90%, 60% or 22%, and a slider for each appearance.
  - Dark, front window's top edge over the sidebar behind it (65): the line is 6 at 90%, 26 at 60%, 50 at 22%. Over the wallpaper (226): 22, 90 and 175.
  - Pictures looked at in dark and light at scale 1 and 2; pixels read in dark at 1, 1.5 and 2.
  - The macOS answer given in the thread is from the measurements in kit/design/tokens.md (T142): below a window's bottom edge only; the top edge was not measured.
  - Agreed with the window tint agent (T612): this task changes the real edge (shadow tokens, the frame's ring, the bar and shadow pieces, the compositor's shadow), theirs the fill and tint. This one lands first; they then remove their prototype's own edge.
  - Checks: types clean, the structure, style and spelling tests pass (13).
- 2026-12-23T11:31Z The canvas fix for panning when zoomed (T674) is on this branch, at fe0325b75, for the owner's reviews. The preview was closed, so it shows at the next Open Preview.
- 2026-12-23T12:26Z The owner on the light line, in T612's thread, 2026-12-23T12:25Z: "Yes, double line. Make sure you sync with the other agent that's working on that so that you guys don't clash. Let's go to ship the tint."
  - That is the line shown there in light: outside 1 pt black at 22%, inside half a point white at 90%.
  - Still open with the owner, in this task's thread: how solid dark's outer line is (90%, 60% or 22%).
  - Read for the real build, nothing changed yet: the compositor has no way to know that a window is dark. Neither the window shape protocol nor the material protocol carries it, and every bar and shadow piece is asked for in light.
  - So light can be built with what exists; dark's outer line on real windows needs the window to say its appearance first. Asked the coordinator how to split it.
- 2026-12-23T12:29Z Part 1 (the light line on real windows) started, with the coordinator's word; nothing lands before the owner has settled the strength, which is kept in one token.
  - Dark windows are a task of their own, T812, after this one. Until then a dark window has light's outer line, at light's strength.
  - Main is merged into the branch at ff33fd271.
  - How the inside line knows where to show: a new window state for styles, beside the one that says the blur is drawn. It is on when our compositor cuts the window's corners, and off when the window is maximized or full screen, on macOS and on other compositors.
- 2026-12-23T12:35Z The real build is on a branch of its own, kit/t622-edge-real, cut from the design branch, so that the owner's preview of the design branch opens without a compile. The design branch stays as it is.
  - The light line is open again (T612, 12:28Z): black at 22%, or a gray at 60% that is less dark and less see-through. It is one color in one token here, and nothing lands before the owner has chosen.
- 2026-12-23T12:41Z Part 1, the two lines on real windows, is written on a branch of its own, kit/t622-edge-real at 5e8eb8d7f. None of its Rust has been compiled yet.
  - The dark line outside is in the two window shadow tokens. Light's color is one variable, still black at 22% until the owner chooses it.
  - The light line inside replaces the black hairline in the drawn frame and in the compositor's title bar.
  - An app's own window gets the inside line from the framework, over its content, only while our compositor frames it and it does not fill the screen. This replaces the planned style state: less code, and every app gets it.
  - The compositor's own fallback shadow has the outside line too; a test keeps its color equal to the token's.
  - Checks passed on the Mac: types, and the components' 74 Node tests. New checks for the lines, the zoomed window and a press through the line are written and have not run.
  - The build machine refused the job: 14 GB free where a run needs 15. It is tried again as soon as there is room, for an hour.
- 2026-12-23T12:45Z Part 1 is being compiled and checked by the workflows on kit/t622-edge-real at e1e61a4f8, started by the coordinator, who also agreed to the framework drawing the inside line.
  - The job on the build machine is not started. The machine is kept for pictures at scale 1.5 and 1.75 if the runs give none.
- 2026-12-23T12:53Z The owner chose the light line and said to ship, in T612's thread (2026-12-23).
  - 12:51Z, owner: "Let's go for the 22% option we already had."
  - 12:51Z, owner: "Time to go ahead and ship the tinted and double line."
  - So light's outside line is black at 22%, which kit/t622-edge-real already has. A gray at 60%, tried there, is dropped.
  - Dark's strength was asked in this task's thread and has no answer of its own. It stays as the owner has seen it in every version, black at 90%, and 85% on a window that is not selected.
  - The Rust compiles in the workflow. Its behavior checks are still running.
- 2026-12-23T12:53Z checked: A compare entry: two overlapping app windows with no title bar, light and dark, today beside two or three candidates (an outline in the light shadow, as dark mode and macOS have; the frame's own hairline for app windows; a lighter upward shadow), on the wallpaper and on a window behind
- 2026-12-23T12:53Z checked: The owner has chosen in the thread
- 2026-12-23T12:57Z The owner, 2026-12-23T12:51Z, in T612's thread: "Let's go for the 22% option we already had." and "Time to go ahead and ship the tinted and double line."
  - Nothing waits on the owner here any more. Dark ships with light's outside line until T812.
  - The desktop run 51335509365 failed one check that has nothing to do with the edge (a notice of the event loop library in the log); that part runs again.
- 2026-12-23T12:57Z The desktop run on e1e61a4f8 passed but for one check, and that one is not this change's.
  - Part 3 failed in the popup keyboard check on the OpenGL renderer: the event loop library logged a warning about a source that no longer exists. The coordinator saw the same line in three other runs today and started the part again.
  - The picture job is first in line on the build machine: the front app window selected and not, and one with our title bar, light and dark, at scale 1, 1.5, 1.75 and 2.
  - Dark lands with light's outside line for now, by the coordinator's word; T812 brings dark's own.
- 2026-12-23T13:02Z First pictures of real app windows on our compositor, with the desktop's painter, at scale 1, 1.5, 1.75 and 2. Drawn by the software renderer.
  - Light, app window over another: one row at 191 outside the edge, then a white row at 255, against 246 around it and 254 inside. At 1.75 the outside line is two rows, 212 and 199.
  - Dark: the inside line reads 71 over 25. The outside line is light's, as agreed until T812.
  - At scale 1 the corners are round with both lines. Above it the software renderer leaves an app window's corners square, which is T563 and not this change. The round inside line now shows inside that square corner.
  - Real machines draw with OpenGL, which rounds them, so the pictures are being taken again with it.
- 2026-12-23T13:08Z Results of the two runs on e1e61a4f8.
  - Desktop run: green on the second attempt of its part 3.
  - Framework run: build, macOS, conformance and three of the four behavior parts pass. The fourth, which has the new checks of the edge on our compositor, is still running.
  - Its pictures job failed on 50 text checks, all in this task's own four hidden stills of the compare entry, where the front window covers the rows being measured. The shadow, corner and token checks in the same job pass.
  - The stills are gone at 1ad4ee5b5, and the entry now says what was settled. No code of the edge itself changed, so the pictures job has to run once more before landing.
- 2026-12-23T13:16Z The OpenGL pictures show a fault at the corners; the edge is not ready to land.
  - Straight edges are right at scale 1, 1.5, 1.75 and 2, light and dark.
  - At each corner, in light, a gray wedge of about 1 pt lies between the outside line and the white inside line.
  - Cause: the compositor asks the shadow piece with room for the radius only; the continuous corner runs 1.25 times the radius and is squashed. The clear outline hid it until now. The canvas is not affected.
  - Being fixed in the compositor (frames.rs), with a check.
- 2026-12-23T13:18Z The corner is fixed at 3d17afcc9 (signed, pushed, [skip ci]); not compiled or checked yet.
  - The shadow piece, and the shadow the compositor makes itself, have room for the whole curve of the corner (23 pt at radius 18, 18 before).
  - A model of the piece gives exactly the pixels the pictures showed before the fix, and the line on the edge after it.
  - Two checks added: a unit test in the compositor, and one with the real painter in the painter part.
  - One effect to look at: the wider box also casts a stronger soft shadow, nearer to the design. Measured with the new pictures.
  - A job is waiting on the build machine: the checks, the pictures again, and the reopened window (material.kept) 72 times.
  - material.kept.scale-1.reopened failed once in run 51335503462: the reopened window had declared no shape. Whether it is of this change is not known yet.
- 2026-12-23T13:27Z The corners are right (job 20261223-131818-0cc4 on 3d17afcc9): at scale 1 and 2 the outside line meets the inside line all round, in the OpenGL pictures and in the new checks.
  - The same job showed a second fault, at fractional scales only. The selected window's outside line was blurred: at 1.75 over three rows and half a pixel off the window, at 1.5 one row at half strength.
  - Cause: the shadow's picture was placed in whole points, so 144 pixels were drawn into 143.
  - Fixed at 015b883a7 (signed, pushed, [skip ci]), not compiled yet: the picture is placed by the pixel from the window's edge.
  - The soft shadow of the selected window is stronger with the wider piece. By a model of the token, under the window: about half of the design before, about 70% now.
  - material.kept failed once in 72 runs there, with two processors: it is intermittent. The next job (20261223-132715-3cf9) runs it 120 times on this change and 120 times on the base.
- 2026-12-23T13:44Z The edge is sharp at every scale (job 20261223-132715-3cf9 on 015b883a7, OpenGL pictures, looked at whole and zoomed): 1, 1.5, 1.75 and 2, light and dark, selected and not, along the sides and round the corners.
  - At 1.75, light, selected window, from outside in: 243, 203, 189 (the outside line), 255 (the inside line), 254 (the window).
  - Two things that job showed, both fixed since:
  - a lint error in the new code;
  - one check of the blur failed, because the test's stand-in painter drew its shadow under the window too, which the real one does not.
  - material.kept: 15 failures in 120 on this change, 1 in 120 on the base. So the fault was there before, and this change made it more frequent. Main has the fix since (T668, T766): a new window at a closed window's address was taken for it. This change draws one more element, which moves addresses.
  - Main is merged at 0c2049d4f (one conflict, the change log, both kept). Job 20261223-134407-fdda checks the merge on both renderers and runs material.kept 240 times.
- 2026-12-23T13:48Z The coordinator looked at the pictures at 1, 1.75 and 2, light and dark, whole and zoomed: the edge is right, and the soft shadow's small change is fine.
  - Next: job 20261223-134407-fdda on the merge with main; if it is clean the coordinator starts both workflows.
  - It lands after the renderer pin that carries the rest of the closed-window fix (T766), which the coordinator makes next.
- 2026-12-23T13:55Z Ready for the full runs: 0c2049d4f, the merge with main. Job 20261223-134407-fdda is clean.
  - The compositor: lint clean; its four shadow tests; the shadow, corner, blur and alignment steps, 140 checks on the software renderer and 90 on OpenGL, 0 failed.
  - The framework: the shape, painter and material parts, 148 passed, 0 failed.
  - material.kept: 240 of 240 passed, with two processors; it was 15 failures in 120 before main's fix.
  - The pictures at 1, 1.5, 1.75 and 2 read the same as those the coordinator looked at.
  - Not verified: x86_64 with the two fixes, real hardware, live use.
- 2026-12-23T14:01Z Both full runs are started by the coordinator on 0c2049d4f: the framework 51350372713 and the desktop 51350379182. I read them as they end.
- 2026-12-23T14:11Z The desktop run on 0c2049d4f (51350379182): one failure, known and not of this change.
  - popup_keyboard, on the software renderer: the event loop's warning "Received an event for non-existent source". The first desktop run had it on OpenGL, and the coordinator has seen it in other runs.
  - Everything else passed: 194 unit tests, lint with the test code, and the four parts' other steps on both renderers.
  - The framework run is still going.
- 2026-12-23T14:12Z The desktop part is read and accepted by the coordinator: no second run. The one failing line was a fault of its own (T683), fixed on main since (ed812eda8).
  - Left before landing: the framework run 51350372713, then the renderer pin; it lands joined with main.
- 2026-12-23T14:17Z T812's desktop run (51351679783) is green in all four parts and holds this change whole (0c2049d4f), so the compositor part has a full green run as well.
- 2026-12-23T14:51Z The framework run on the pushed head (0c2049d4f) is green: 51350372713
  - it lands with the renderer pin; nothing more to do on the branch before that
- 2026-12-23T14:52Z More exactly on that framework run: every required part is green; one x86_64 part failed on a check that is not ours
  - decoded-pixels.many.gone, the memory left after pictures are closed (behaviour-1 on x86_64); nothing of a window's edge is in it
- 2026-12-23T16:18Z On main as 5977a99ae (dark windows' own line and shadow with T812, 8a63d4ffe). The Mac coordinator is told, for a look on the laptop at 1.75; the frosted material's agent has the commit; the owner is told in the thread.
- 2026-12-23T16:18Z checked: Built where it belongs (every window, whoever draws its bar), checked on our compositor with a picture of the top edge at scale 1, 1.75 and 2, landed; the Mac coordinator told for a look on the laptop
- 2026-12-23T16:32Z done

## Result

A window's edge is a double line in both themes, as the owner chose. On main as 5977a99ae. T828 (a dark bar) and T832 (the shadow's strength) are with the owner.
