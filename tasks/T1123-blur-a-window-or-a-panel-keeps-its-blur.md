---
id: T1123
title: Blur: a window or a panel keeps its blur while it fades, tilts or grows (lost at the renderer's move)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-27T23:20Z
parent: T146
---

## Goal

What is behind a see-through window is not blurred while that window fades, tilts or grows. The wallpaper shows sharp through it until the motion ends.

The owner, 2026-12-18, on the window animation page: "Window animation: the blur isn't active during the animation. That's a problem."

T182 repaired it that day. The repair was set aside when the renderer was moved to its new version on 2026-12-21, "checked by hand", and no task was made to bring it back. T1116's agent found it on 2026-12-24 while drawing the page again.

The change (`752c5e70` on our fork) is about 900 lines in the renderer's layers. Upstream has rewritten that part since, so it is read again first, and written anew if that is simpler.

The software painter never had it. On our desktop the blur behind a window is the compositor's, so this is about what an app blurs inside its own surfaces, and about macOS.

## Done when

- [x] The renderer's change is on today's pin as a patch under kit/patches/rune/proposed, with its cost measured on a card and without one
- [x] A check fails without it: part way through a fade, a tilt and a scale, what is behind is blurred, in light and dark, on macOS where the hosted runner has a GPU
- [x] Every other place of ours that fades with a blur in it is named and looked at: menus, popovers, the notification column, the launcher, Quick Look
- [ ] The canvas page of T1116 shows the window as the compositor will draw it: one picture, with the blur of its place at rest (the page copies the compositor on purpose, so its stand-in stays)

## Log

- 2026-12-24T00:03Z assigned: t530-blur
- 2026-12-24T00:04Z started
- 2026-12-24T00:08Z Step 1, what upstream does now, read at today's pin: still by design. A blur inside a layer drawn off screen (an ancestor's opacity below 1, a tilt, a scale along one axis) reads only what that layer has drawn so far. Their split into two crates moved the code; it did not change this.
  - Port or write anew: anew. The old change (752c5e70) held the whole layer back until the frame's own pass, copied what is behind into a texture of its own and drew it under the layer; most of its 900 lines, and every fault its reviews found, come from holding layers back.
  - The new way leaves the layers as they are. Just before a layer is laid down in the frame, the blur of what is behind it is drawn there first, in the blur's own shape and through the layer's own tilt. Its strength at each pixel is worked out from the layer's finished picture, so that the two together give the same colors as a blur inside the window would: with opacity a and the layer's own coverage t, a(1-t)/(1-at).
  - What that buys: no layer is ever held back, so none can be missing for a frame; no extra texture; if the pass cannot be split, the picture is today's. It uses the blur's own steps, one more round of them for each such layer.
  - Not in it, as before: the software painter.
- 2026-12-24T00:21Z Written, not yet compiled: the new form, drawn as the layer is laid down (kit/patches/rune/proposed/backdrop-blur-behind-layers.patch on kit/t1123-blur-through, about 760 lines, most of them one new file).
  - The two cases asked about, thought through before writing:
  - Two such layers over each other: the blur is drawn at the upper layer's own place in the pass, after the lower one was laid down, so it reads the lower one as it stands in that frame.
  - A blur in a layer in a layer: one blur is drawn for each layer around it, in the pass that layer is laid down in. An inner one is skipped when the outer layer has drawn nothing behind it.
  - Started: two hosted Linux trials with the GPU painter over the software driver, as main draws it and with the patch, and one hosted macOS trial that builds the module with the patch and tries that runner's GPU once.
- 2026-12-24T00:28Z Seen to fail at today's pin, on both kinds of GPU:
  - Hosted Linux, the GPU painter over the software driver (gh-51472218790): all eight window-motion.blurred-* checks fail. For example, 17% of the sharp wallpaper's detail shows through the sidebar part way through a fade, where 9% is the most when blurred.
  - A real card, off screen (main's kept module, main's page held at five points): the wallpaper's squares show through the sidebar with sharp edges.
  - window-motion.tilt-drawn fails there too (the bottom edge 40.0 points narrower, 45.6 expected, 4 allowed). It is about the tilt's shape and not about the blur, and no run had this check on the GPU painter before. I look at it after the blur.
  - The patch's first build had two errors, both mended; its second trials are running, with a check of its own that compares held groups pixel by pixel (blur-layers).
- 2026-12-24T00:37Z The patch builds on Linux and macOS (gh-51473102708; run 51473109053), but its first form changed no picture: it refused a layer whose own clip has rounded corners, and the page's desktop has them.
  - Mended: the layer's clip is part of its strength, as it is where the layer is laid down, and clips met on the way out are carried. Second trials are running.
  - A finding on the hosted macOS runner: with RUNE_CPU_FIRST=off, kit-canvas snapshot draws there with the GPU painter (the held window is tilted, which the software painter never draws), and it shows the fault. So kit/docs/ci.md's line, that its GPU refuses the renderer's shaders, does not hold for off-screen pictures. I correct it with the check.
- 2026-12-24T00:49Z The blur is there now while a window moves, on both kinds of GPU:
  - Hosted Linux, the GPU painter over the software driver (gh-51474693107, exit 0): all eight window-motion.blurred-* pass, which failed before. For example 1% of the sharp wallpaper's detail is left in the tilt, where 11% was, and 7% in the fade, where 17% was.
  - A real card, off screen: the same held points as before, light and dark (tilt, fade, stretch). The squares behind the sidebar are gone, the rest of the picture is as it was.
  - tilt-drawn was the check's own fault: it reads the widths 12 points in from the edges and compared them with the widths at the edges. Mended in window-motion.mjs, and it passes.
  - My stricter check (blur-layers, which asks that a group at half opacity is halfway between without and at rest, at every pixel) still found 16 pixels up to 7 levels of 255 off, all in the rounded corners. The formula was not exact at soft edges; the exact one is in, and its trials are running.
- 2026-12-24T00:57Z The last form passes everything, on hosted Linux with the GPU painter over the software driver (gh-51476400750, exit 0):
  - blur-layers: at half opacity, in a group within a group, and over another fading panel, every one of 23,040 pixels is within 1.5 levels of 255 of the exact mean; tilted and stretched, the stripes behind the panel are as faint as at rest (0.3 where 117 is without a panel). Light, dark, and after a part of the window was drawn again.
  - window-motion: all pass, the eight blurred-* among them.
  - The coordinator looked at the tilt's and the fade's pictures and takes them. What still shows faintly in the fade is the fade: at 94% opacity, 6% of what is behind shows as it is.
  - Running now: what a frame costs without and with the patch, the draws and the bytes, on hosted Linux and on the hosted Mac's own GPU, and blur-layers on that GPU.
- 2026-12-24T01:11Z Step 4, every place of ours that could fade with a blur in it, read on today's main. Only one does so today: the page of the window animations.
  - Drawn by our framework, inside one window:
  - Menus, context menus, a select's list and the menu bar's menus have the blurred material. They come and go at once inside a window (no entrance and no exit, by design), so nothing fades.
  - Popovers, dialogs and Quick Look are opaque: no blur in them.
  - The notification column fades in with a small scale, but the settled design draws it on black, without the material. The cards and the other designs have the material and do not fade.
  - The launcher's panel and the app grid's have the material and no fade yet. If they get the standard entrance inside a window, they need this change.
  - The lock screen fades and grows as it leaves, and takes its frosted panels out for that time. That stays right: a frosted panel would have the whole screen drawn again at every size.
  - Drawn by the compositor, behind a surface:
  - A menu or a popover in a popup of its own leaves as a picture that holds its blur (T769). A window that opens or closes will be the compositor's too (T1116). The renderer's change touches neither.
  - So today the change shows on the window animations' page, and in any app that fades, tilts or stretches something frosted.
  - A fault in my own check, found on the hosted Mac: GitHub's runner has Reduce Transparency on, under which the renderer draws no blur in a window at all. The tilt and stretch checks compared two unblurred panels there and passed.
  - The check now asks first that the panel is blurred at rest, and the job turns that setting off on the hosted runner, as it does Reduce Motion.
  - The pictures of the window were not touched by it: a snapshot does not follow that setting.
- 2026-12-24T01:22Z The cost, first half (hosted Linux, the software driver, a window of 1,200 by 800 at scale 2; gh-51479693665):
  - A frame with no such layer costs the same: the same draws, passes and bytes to the last one, with no blur (9 draws, 1 pass, 766,004 bytes) and with one at rest (2 draws, 2 passes, 36,751,168 bytes).
  - A tilted window: the same 4 draws and 3 passes, 1 KB more memory, 296 ms a frame where 278 was. The software driver is slow, so the 6% is what counts.
  - The fade was measured wrongly (the sheet faded itself, which always worked) and runs again, on the hosted Mac's GPU too.
- 2026-12-24T01:39Z On the hosted Mac's own GPU, with Reduce Transparency off (run 51481784641):
  - main's module fails every held case of blur-layers, light, dark and after a partial redraw (up to 56 of 255 off, 5,258 to 5,907 pixels of 23,040; the stripes as strong as with no blur). The patched one passes them all, within 1 of 255.
  - The cost of a frame there, a window of 1,200 by 800 at scale 2: the fade 5.6 ms on the GPU before and 6.0 after, the tilt 5.6 and 5.7, the same on the CPU, 1 KB more memory. No blur or a blur at rest: the same draws, passes and bytes.
  - Hosted Linux, the software driver: 245 to 258 ms for the fade, 260 to 275 for the tilt (gh-51481780505), so 6%.
  - My line that asks for a blur at rest was too strict in one case (it read the edge of the panel below, 5.1 where 4 is allowed). Mended.
  - Measured next: the first frame of a motion after a rest, where the renderer compiles what the motion needs.
- 2026-12-24T02:00Z The check is right on the hosted Mac now (run 51484421105): main's module fails the 15 held cases and passes the 3 at rest, the patched one passes all 19 checks, light, dark and after a partial redraw, in 3 s.
  - A cost I had not seen: the first frame of the first motion compiles what the change needs.
  - On the hosted Linux runner that frame takes 91 ms of processor time, in every run, where main takes 0.4 (gh-51484416700).
  - On the hosted Mac it is 214 ms in the very first run and 3 to 7 after it, as the system keeps compiled shaders. The whole frame is then no slower than main's, which takes about 100 ms there itself.
  - Frames after the first are not touched.
  - A job is running that splits those 91 ms into their parts, beside what main's own first blur costs. Then I decide: fewer pieces compiled, or compiled before the motion.
- 2026-12-24T02:10Z Where the 91 ms go (gh-51487426276): the shader's own translation is 0.6, and each of three pipelines about 30. A motion over an opaque window draws with one of them, over a transparent one with two.
  - For scale: main's own first blur costs 40 ms in the same run, in the frame that first draws one.
  - Changed: each pipeline is made when it is first drawn, not all three together. It adds no thread and nothing at rest, and the patch is 14 lines shorter. Its checks, the cost and the hosted Mac are running on that form.
- 2026-12-24T02:40Z Ready, on kit/t1123-blur-through 4e24601ac, with main and pin h merged in.
  - The patch is the same to the byte on pin h, as that pin touches none of its files. Built there: blur-layers 19 of 19, the windows' page 29 of 29 (gh-51492373158).
  - On the hosted Mac's GPU, 19 of 19, and main's module fails the 15 held cases (run 51488983904; that was on pin g).
  - Making each pipeline at its first draw brought the first frame of a motion from 91 ms to 31 on Linux (gh-51488977826). Main's own first blur takes 40.
  - On the Mac it did not help the very first run after an install: 266 ms, and 214 in the form before, one reading each. The shader is compiled from source once there. Later runs take 3 to 5.
  - The 43 held pictures are the same to the byte as in the form the coordinator looked at.
  - A figure of mine corrected: the tilt on that GPU was 5.4 ms before and is 5.7 now, not 5.6 and 5.7.
  - Not done: the cost on a physical card (that GPU is a paravirtual one), the new step inside the real macOS job, which needs the pin with the patch, and the page of T1116, whose stand-in is on its own branch.
- 2026-12-24T02:41Z checked: A check fails without it: part way through a fade, a tilt and a scale, what is behind is blurred, in light and dark, on macOS where the hosted runner has a GPU
- 2026-12-24T02:49Z checked: Every other place of ours that fades with a blur in it is named and looked at: menus, popovers, the notification column, the launcher, Quick Look
- 2026-12-24T02:49Z The coordinator's answers (#9217, an agent's):
  - The patch, its notes and the windows' check land now. The new check waits for the pin after the next one.
  - The hosted Mac's GPU is enough to land. The item about a card stays open until the test PC has read it.
  - Reading the source is enough for step 4, as nothing else fades with a blur in it today: ticked, and its list goes into the patch's notes.
  - The stand-in on T1116's page stays.
  - Now: the list into the notes, and a program for the test PC with one command.
- 2026-12-24T02:50Z reworded item 4 of 'Done when'; it was: The canvas page of T1116 draws the blur in the window again, and its stand-in is gone
- 2026-12-24T03:12Z Step 4's list is in the patch's notes, on kit/t1123-blur-through 95cc436b5. Writing it, I found my earlier list wrong in one place.
  - Two of our pages fade with a blur in them, not one: the window animations, and the lock screen when it leaves on a spring or is held part way.
  - The lock screen's settled move, on a curve, takes its frosted panels out, as I had said.
  - The web demo's popover is frosted itself and has an entrance. That is another case than the patch's, and I did not look at it.
  - For the reading on a card: the two programs, with the renderer as on main and with the patch, are built for x86_64 with a script that runs them (gh-51494999330).
  - They ran on the hosted runner over the software driver. There the script's own limit of two minutes a run cut the last scene, the tilt; the tilt ran in the same program on the other two systems.
  - They need glibc 2.43 and the image has 2.44. Not tried on our image or on a card.
- 2026-12-24T03:54Z The coordinator (#9329, an agent's): the patch file and its notes are in the seventh tree. The patch itself and blur-layers go into pin j.
  - The reading for the test PC now ends by itself after 8 minutes at most, as the owner allows ten for one test there.
  - What decides comes first and is printed as a result: the fade and the tilt on main and with the patch, on a card that is named. It stops at once when no card did the drawing.
  - Sent to the OS coordinator and to Kit's. The script was tried on stand-in programs only, and nothing was measured again.
- 2026-12-24T03:55Z The reading on the test PC is on the OS coordinator's list for about 06:30Z tonight, after a memory reading (#9334). The whole output comes to me. Until then nothing here waits for my work.
- 2026-12-24T05:05Z The notes and the proposed patch are on main in 77fd4899d; it joins the renderer's next pin.
- 2026-12-24T06:31Z checked: The renderer's change is on today's pin as a patch under kit/patches/rune/proposed, with its cost measured on a card and without one
- 2026-12-24T06:31Z Read on a graphics card, on the test PC with our image, by the OS coordinator (#9543): the script ended by itself after 9 s, exit 0.
  - A frame of a window that fades or tilts takes 3% more time on the GPU than on main, the middle of three runs.
  - A window with no such layer has the same draws, passes and bytes.
  - The first moving frame is the weak point. With no shaders kept, it takes a fifth longer than the frame of the renderer's own first blur, and main has no such wait. With them kept, about a millisecond.
  - Nothing compiles that pipeline ahead. Whether something should is for the coordinator, beside T1046.
  - The notes have all this, on kit/t1123-blur-through b0603796d, with main and the pin of 2026-12-24 merged in. That pin changes none of the patch's files; the patch was not built on it.
- 2026-12-24T06:33Z Read on the test PC's graphics card: a frame of the fade 0.265 ms before and 0.274 after, of the tilt 0.270 and 0.279; with no such layer nothing changes. The first moving frame with no kept programs takes 78 ms once, with them 1.5.
  - The coordinator's word: it lands as it is, in pin j. The wait of the first frame goes to T1046, with the renderer's own first blur, which has the same kind (66 ms there).
- 2026-12-24T06:34Z The coordinator decided (#9549, an agent's): the patch lands in pin j as it is, with blur-layers. Nothing is compiled ahead now.
  - The first frame's wait is on T1046, with the renderer's own first blur. The shader goes on T465's list for the renderer's next move.
  - The two programs for the test PC are deleted. The worktrees stay until pin j is on main.
  - The notes of the reading on the card are in fe4d874fc and b0603796d, which the joint branches pushed so far do not have. The coordinator knows.
- 2026-12-24T07:44Z On main in 5d0c820cd and with the renderer's pin fab519eed; kit run 51534947132 and desktop run 51534951840, read job by job. Left: the canvas page of T1116, which waits for the owner.
- 2026-12-24T09:25Z Looked at main after the landing. The pin be2f9afa has the patch in it, and the notes with the card's reading are there.
  - In kit run 51534947132, blur-layers passes 19 of 19 in the macOS job and 19 of 19 in the job on macOS 27, each on the runner's own GPU. It had never run on macOS 27 before.
  - My worktrees for this task and for T455 are removed, with their scratch. Kept: the comparison sheets, until this task is closed, and all branches.
- 2026-12-24T09:25Z blocked: T1116's canvas page, the last item here, which waits for the owner's word on the look of a window that leaves
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: windows' entrance is settled (D254). Left: item 4, the design's page held against what is built.
- 2026-12-27T23:20Z assigned: kit-coordinator
- 2026-12-27T23:20Z Back in the queue: it can go on since today, and nobody is at work on it yet.
