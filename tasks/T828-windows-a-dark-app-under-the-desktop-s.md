---
id: T828
title: Windows: a dark app under the desktop's own title bar gets a dark bar
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-27T14:06Z
waiting: the owner
preview: canvas kit/t828-dark-bar: Title bar: a dark app under the desktop's own bar (compare)
---

## Goal

A window that uses the desktop's own title bar gets a light bar, also when the app is dark. With dark windows (T812) the compositor can draw that bar dark; what is missing is that our framework says so for its own windows with such a bar.

It changes a look the owner has not seen, so it starts with a picture for the owner, light and dark side by side.

## Choice

The bar of an app that uses the desktop's title bar: which of our own two should it be?

Open Preview shows both, with the switch at the top of the page. It opens on 1.

In 1 the bar is 44 points high, the controls are at the same place as in our windows, and the title is beside them.

In 2 it is 38 high, as in our windows with only a title, and the title is centered.

The edge, the corners, the shadow and the colors are our windows' own in both.

I would take 1: it is exactly what our windows have.

1. Exactly as our own windows: 44 high, title beside the controls
2. As our windows with only a title: 38 high, title centered
3. Not yet: I say what to change

Lean: 1

## Answer

- 2026-12-27T01:50Z option 3: Not yet: I say what to change

## Thread

- 2026-12-26T09:33Z owner: Yes, we need dark bar + line all around. Also, let's make sure these are the exact same values that we've standardized for our own 1st party windows. Also, there a problem with the border and the rounded corners, this is also something that was already solved in the standard window. These should use the same controls as much as possible. I don't want 2 different versions. The other 1st party window that we've agreed on is the source of truth.
- 2026-12-26T09:33Z agent, state: seen: working on it, the corners first
- 2026-12-26T09:35Z agent, state: found it: the bar drew its line square, so the rounded top corners cut it away. Redrawing the page with the standard window itself
- 2026-12-26T09:38Z agent, iteration 1: One window, not two: the other app's window and ours are now the same component on this page. So the dark bar, the line all round, the shadow and the controls have the same values.
  - The corners: the desktop's bar drew its light line square, and the rounded corner cut it away. The line now follows the curve. The first row shows it four times enlarged, beside ours.
  - The bar grows for every app that uses the desktop's bar, light ones too: from 28 points to 44 (or 38). At the same window size, such an app shows 16 (or 10) points less of its content.
  - Its color becomes our windows' color, and the line under it goes. The wallpaper's tint comes with it, not shown here.
  - The switch at the top of the page has the two bars our own windows have: with a toolbar (1), and with only a title (2).
  - Your turn: which of the two?
- 2026-12-27T01:50Z owner: That's good in terms of styling, but I think we need a shorter version of the title bar when it's a 3rd party app window. Like what macOS does.
- 2026-12-27T01:51Z agent, state: working on it: a shorter bar for other apps' windows, made from the same window
- 2026-12-27T01:53Z agent, iteration 2: Another app's window now has a shorter bar than our own, with its title centered. It is still the same window as ours: same edge, corners, shadow, color and controls.
  - The switch at the top has three heights: 28 (1), 32 (2), and 38 (3), the size our windows have when they hold only a title. Ours, with a toolbar, is 44.
  - The controls keep their size. They move closer to the corner as the bar gets shorter, always as far from the side as from the top.
  - My lean is 28. It is the height the desktop's bar has today, so those apps lose none of their room.
  - Your turn: which height?
- 2026-12-27T14:05Z owner: What does macOS do?
- 2026-12-27T14:05Z agent, state: looking up what macOS does
- 2026-12-27T14:06Z agent: macOS has two heights: 32 for a window with only a title, and 52 for one with a toolbar. In both, the first button sits as far from the side as from the top. We measured this on macOS 27.
  - That is choice 2 on the page: a bar of 32, with the buttons in the same place as on macOS. Our own windows with a toolbar are 44.
  - I leaned toward 28 only because the desktop's bar has that height today. Since you want it like macOS, I now suggest 32. It takes 4 points of height from those apps compared with today.
  - Your turn: shall I build 32?

## Done when

- [ ] A preview entry shows a dark app under the desktop's title bar, as today and with a dark bar, and the owner has chosen
- [ ] The framework says a window is dark or light for windows with the desktop's title bar too

## Log

- 2026-12-23T15:00Z started
- 2026-12-23T15:00Z The picture for the owner is drawn, on branch kit/t828-dark-bar: "Title bar: a dark app under the desktop's own bar (compare)", not shown to the owner yet
  - four scenes: a dark app as today (light bar, light's shadow); A, a dark bar with dark's shadow and lines; B, the same with the light line inside the edge going on around the app's content; a light app, which does not change
  - why B: the light line is part of the bar, so under the bar two dark windows one over the other have nothing between them, black against black; seen in the enlarged pictures at scale 2
  - the bar, its controls and the title are the painter's own pieces at the compositor's sizes
  - looked at in light and dark, at scale 1 and 2
- 2026-12-23T16:18Z The entry is on today's main (1c91abdc1 on kit/t828-dark-bar): the four scenes drawn again, light and dark, and looked at. Nothing in them changed.
  - Waiting for the coordinator to look and set the preview; then A and B go to the owner in the thread.
- 2026-12-23T16:22Z preview: canvas kit/t828-dark-bar: Title bar: a dark app under the desktop's own bar (compare)
- 2026-12-23T16:22Z asked: An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be? Open Preview shows it as it is today and two ways to change it. In A the bar is dark, with the shadow and the edge a dark window has. B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them. I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar. (1: B: dark bar, and the light line all round; 2: A: dark bar only; 3: Leave it light, as today)
- 2026-12-25T07:59Z reworded: An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be? Open Preview shows it as it is today and two ways to change it. In A the bar is dark, with the shadow and the edge a dark window has. B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them. I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar. Some of those apps, such as KDE's calculator, cannot tell the desktop that they are dark: their bar stayed light over a dark window on the test PC. With A or B, the bar of such an app follows your light or dark setting, as on the Mac. (1: B: dark bar, and the light line all round; 2: A: dark bar only; 3: Leave it light, as today)
- 2026-12-25T07:59Z reworded: An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be? Open Preview shows it as it is today and two ways to change it. In A the bar is dark, with the shadow and the edge a dark window has. B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them. I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar. Some of those apps, such as KDE's calculator, go dark but cannot tell the desktop so: on the test PC their bar stayed light over a dark window. With A or B, I would make their bar match the app too. How that is done is a piece of work of its own (T1534). (1: B: dark bar, and the light line all round; 2: A: dark bar only; 3: Leave it light, as today)
- 2026-12-26T09:33Z answered: Wrote feedback.
- 2026-12-26T09:33Z The owner chose B, in the thread, 2026-12-26: "Yes, we need dark bar + line all around."
  - Their conditions, in their words: "let's make sure these are the exact same values that we've standardized for our own 1st party windows. Also, there a problem with the border and the rounded corners, this is also something that was already solved in the standard window. These should use the same controls as much as possible. I don't want 2 different versions. The other 1st party window that we've agreed on is the source of truth."
  - Next: find what is wrong at the corners in the page, then draw it with the standard window's own component, and show it again.
- 2026-12-26T09:36Z The page is redrawn: an app under the desktop's title bar and one of our own windows are now the same component, the library's WindowFrame, in dark and light, each in front once, with the top corners enlarged four times.
  - What was wrong at the corners: the desktop's bar draws its light line as a square, so the rounded cut takes it away along both top curves. The standard window draws one ring round the whole window.
  - What else differs today between the two: the bar is 28 points high, the standard one 38; its controls sit at other places; its color is the older layout's, with a line under it that our windows do not have.
  - Next: the coordinator looks at the pictures, then it goes to the owner.
- 2026-12-26T09:38Z asked: The bar of an app that uses the desktop's title bar: which of our own two should it be? Open Preview shows both, with the switch at the top of the page. It opens on 1. In 1 the bar is 44 points high, the controls are at the same place as in our windows, and the title is beside them. In 2 it is 38 high, as in our windows with only a title, and the title is centered. The edge, the corners, the shadow and the colors are our windows' own in both. I would take 1: it is exactly what our windows have. (1: Exactly as our own windows: 44 high, title beside the controls; 2: As our windows with only a title: 38 high, title centered; 3: Not yet: I say what to change)
- 2026-12-26T09:38Z Iteration 1 and its question are with the owner (kit/t828-dark-bar, 31760f984): the other app's bar exactly as our own windows' (44 high, title beside the controls), or as our windows with only a title (38 high, title centered). The entry opens on the first, and a switch shows the second.
  - Looked at off screen in both positions; the lower edge of the last two scenes is cut in those pictures. The switch itself was not pressed by hand.
  - How it would be built is proposed to the coordinator: one ring over the whole window, placed as the shadow is. Nothing of it is built.
- 2026-12-26T09:51Z The coordinator has read the build proposal. The ring, the shared numbers and the framework's word that a window is dark begin now, from the joint branch kit/joint-dd once it is pushed. The bar's own look and the emergency bar wait for the owner's choice.
  - Their question first: whether the compositor can draw the bar's ground as it draws our own windows' material, so that the wallpaper's tint comes by itself.
- 2026-12-26T09:51Z Read in the code, nothing built: the compositor can draw the bar's ground itself, as it draws our own windows' material. The wallpaper's tint, the blur and the opaque color then come by the same code.
  - The painter's three bar pieces are then not needed: it keeps the controls, the title and the new ring.
  - What has to change for it is sent to the coordinator.
- 2026-12-26T09:52Z The coordinator agrees that the compositor draws the bar's ground, and that it begins before the owner's choice, as it is the same in both.
  - Their rules for it:
  - the ground lies right behind the buttons and in front of the app's surface: an app never paints over the bar
  - the bar's blur leaves out everything of its own window, the surface and the shadow both
  - a bar that gets no blur has the opaque color, never the see-through one over a sharp desktop
  - bars come after the apps' own materials when blurs are given out
  - a frame that changes nothing of a bar costs nothing, and the readings show it
  - a window that leaves takes its bar's ground along: to agree with the agent of T1116's compositor half once T1116 is answered
  - Also asked: a picture of what our own windows show today past the blur's cap.
- 2026-12-26T10:03Z Building on the joint branch (kit/joint-dd), branch kit/t828-one-window.
  - First piece written: the light line on the window's edge is one ring around bar and content.
  - The painter has a piece for it, the window frame's own ring; the compositor lays it around the window with the shadow's code, and makes the same line itself when there is no painter.
  - The bar's pieces lose their square line, which was the fault at the rounded corners.
  - Looked at off screen, enlarged, in light and dark: the line follows the corner. The compositor's build and checks are running.
- 2026-12-26T10:16Z The bar's ground is written, on `kit/t828-one-window` (from the joint branch): what a bar is behind its buttons is now our own windows' material, drawn by the same code as theirs, with the same fill, wallpaper tint and blur.
  - The painter's pieces for the bar and for the corner are gone: it paints the buttons, the title, the shadow and the light line.
  - A bar takes a blur last, after every app's own material, and is opaque in any frame where it has none.
  - Its blur leaves out the window's own content and its shadow; the existing way of leaving things out covers both, nothing was widened.
  - A plain test holds its four colors equal to our windows' (4 of 4 pass). Off-screen pictures of the assembled frame looked at, light and dark.
  - The compositor builds without a warning on a hosted runner. Not known yet: its unit tests, clippy, the rendering checks (a new step `bar_grounds`), the framework's parts; two hosted jobs are running (gh-51933376212, gh-51933466406).
  - The ring alone (first commit): 375 unit tests, clippy and the steps painter, window_frames and dark_fallback passed; 4 failures a renderer in server_frames were two wrong assumptions of my own check, corrected.
- 2026-12-26T10:35Z What the bar's ground costs, measured on a hosted runner (gh-51934170280): whole frames of 2880x1800, ten rounds by turns, both renderers, software drawing only.
  - With the picture kept, as at rest, three windows cost 11.1 ms on the processor's renderer (11.8 before this work) and 48.4 ms on the graphics card's renderer run in software (46.5 before).
  - With everything behind changing in every frame, each window's bar adds a blur: 2.5 to 4.9 ms a window on the processor's renderer, 13 to 21 ms on the other.
  - At rest nothing is blurred: 0 blurs in 20 frames, with one, two, three and eight windows.
  - The light line was drawn clear by the test painter in that run, so its share is being measured again.
  - Our own windows past the 32 blurs a frame may have (pictures of both renderers looked at): the 33rd shows what is behind it sharp, through its see-through color. That is today's behavior, not this branch's; told to the coordinator as a fault of its own.
  - The steps painter, window_frames, server_frames, shapes, dark_fallback, stuck and fills pass on both renderers, with 376 unit tests and clippy clean. The new step had mistakes of its own in 5 places, corrected and running again.
- 2026-12-26T10:41Z The ring, the bar's ground and the word for dark pass their checks on both renderers (gh-51935203079, gh-51933376212; the framework's parts with the real painter in gh-51934535975).
  - The two windows were looked at side by side in the real compositor, light and dark, enlarged at the corners: the same line on the same curve, the same color.
  - Cost again with the light line drawn (gh-51935185672): three windows 11.0 ms against 11.6 before on the processor's renderer, 48.1 against 46.0 on the other in software; nothing blurred at rest.
  - Still running: the other steps with framed windows (gh-51933814746), and four faults put in on purpose to see the new step catch them.
  - Waiting for the owner: the bar's height, buttons and title.
- 2026-12-26T10:49Z The other 23 steps with framed windows, materials and scales pass on both renderers (2,079 checks, gh-51933814746).
  - Four faults put in on purpose were each caught by the new step (gh-51936180399): the window's own content in the bar's blur, a bar served before the apps, one color with and without a blur, square corners.
  - Everything that is the same for both heights is built. Waiting for the owner's choice of the bar's height, then: height, buttons and title from the window frame's own parts, the numbers' test, and the whole workflows once.
- 2026-12-27T01:50Z answered: option 3 (Not yet: I say what to change)
- 2026-12-27T01:51Z The owner in the thread, 2026-12-27, on iteration 1: "That's good in terms of styling, but I think we need a shorter version of the title bar when it's a 3rd party app window. Like what macOS does."
  - Settled: the styling (dark bar, line all round, corners, shadow, controls as our own window's).
  - Changed: the bar of another app's window is shorter than our own. The height is shown next, as iteration 2.
- 2026-12-27T01:53Z Iteration 2 is on the page (kit/t828-dark-bar, 7454135e4): another app's bar at 28, 32 or 38 high, the title centered. Our own stays 44 with a toolbar.
  - One component still: the window frame's title-only bar takes a height, 38 unless told otherwise, and the controls stay on the corner's diagonal.
  - The twelve pictures of the standard windows (light and dark, at scale 2) are the same to the pixel before and after.
  - Waiting for the owner: which height. My lean is 28, the height the desktop's bar has now.
  - After it: buttons and title from the frame's own parts, the numbers' test against the compositor's, the bar with no painter, then the whole workflows once.
- 2026-12-27T01:54Z From the coordinator: once the height is chosen, the window frame gets a named variant for the desktop's bar in place of the number (titleBarHeight), so that an app cannot pick any height it likes.
- 2026-12-27T10:42Z The standard opening and closing of windows (T1116) is on main since 0a5fd4155, so this piece lands second. Taking the title bar's ground and the line around the window into the moving picture is now part of it.
  - The built part, kit/t828-one-window (45018b742), no longer merges with main without conflicts: 17 files, among them render.rs, frames.rs, blur.rs and the desktop's own check.
  - It is merged once, together with the bar's height, when the owner has chosen it. Until then main would only move on again.
- 2026-12-27T14:06Z The owner, in the thread, 2026-12-27T14:05Z: "What does macOS do?"
  - Answered from our own measurements (kit/design/tokens.md, macOS 27.0.1): 32 for a title alone, the close button's center 16 from the top and the side; 52 with a toolbar.
  - The suggestion is now 32 instead of 28. The height is still the owner's to choose.
