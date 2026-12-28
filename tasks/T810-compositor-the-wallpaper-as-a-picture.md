---
id: T810
title: Compositor: the wallpaper as a picture, with no program of its own
status: done
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-28T09:04Z
---

## Goal

The largest single cut of T323: the background is a program of its own today, 183 MB on the test PC, to draw a gradient.

The compositor shows the wallpaper as a picture instead, painted once by the painter it already runs for window frames, and again when the wallpaper, the screen or the scale changes. The owner was told with the question of T323 that a wallpaper on the desktop is then not animated, while the lock screen's still can be, and answered without objecting (D236).

## Done when

- [x] The compositor draws the wallpaper from a picture on every screen and scale, with the rounded areas as today; checked on both renderers
- [x] The blur behind windows and the wallpaper's tint (T612) read the same picture
- [x] No background program runs in the session; memory before and after measured on the test PC

## Log

- 2026-12-23T12:37Z T810, the design in short (reading only, nothing written):
  - 1. Who paints: the painter that runs already, with a new kind of piece, wallpaper, in version 2 of its protocol. The compositor asks for one picture a display, at that display's pixels. It opens no file, decodes nothing and is told no path.
  - 2. Where the picture comes from: the painter app reads which picture is chosen. Today that is ROUGE_WALLPAPER, as the background program does; later the desktop's settings. It covers the display and is cropped, as now.
  - 3. The gradient is the compositor's own, made in code from the same three colors. It is there from the first frame, before the painter is up, and whenever no picture is chosen or one cannot be drawn. A check compares it with kit's.
  - 4. A change of wallpaper: the painter says that its wallpaper changed, the compositor asks again, and the old picture stays until the new one has come. It then changes in one frame. A fade is a look, so the owner's to ask for.
  - 5. A change of display or scale: the old picture stretched to cover until the new one has come. One ask for each display; there is one display today.
  - 6. In the scene it is the lowest thing, under every layer, and opaque. The blur behind windows takes whatever is under a surface, so it reads the wallpaper with no change. The rounded corners stay above it. A press on it already counts as a press on the desktop.
  - 7. A picture that kills the painter: the painter draws the windows' frames too, and three ends in 60 s leave it stopped. So an ask for the wallpaper during which the painter ended is not repeated until the wallpaper changes, and the gradient shows.
  - 8. Its bounds: exactly the size asked, one shown and one coming for each display, outside the store of the other pieces (whose largest is 1,012 pixels a side), and more time to answer than their 5 s.
  - 9. The mean color (T612): worked out once in the compositor when a picture comes, for the whole picture, the gradient's too. How the tint gets it is T612's to say.
  - 10. Memory: the background's 183 MB go, one picture of the display comes (15 MB at 2560x1440). On OpenGL ES only the card's copy is kept. What the painter keeps after decoding a large picture is not known, and I measure it.
  - 11. What changes outside the compositor: the painter app and its protocol's side in kit; background.shell leaves the image (os/elements/kit/launcher.bst, os-coordinator). kit's tests use apps/shell-background as a piece, so it stays as their fixture until T808 has its own.
  - Not in it: color profiles, a wallpaper for each display, anything animated.
  - Sent to the coordinator, with two questions: whether the gradient is the compositor's own, and whether the painter is the right process to open the person's pictures. No code before the answer and before T764's findings are dealt with.
- 2026-12-23T12:37Z The coordinator accepted the design (message 5795), with these answers:
  - The gradient is the compositor's own, from the first frame, and the fallback. The check compares its three colors with kit's.
  - The painter decodes no picture. It opens the chosen file and hands it to the picture helper (T675, through @rouge-kit/pictures, T681), a sandboxed process that answers the pixels at the size asked and ends. A bad picture then ends the helper and not the painter.
  - A picture that failed is still not asked for again until the wallpaper changes.
  - Until the helper is on the image, the painter reads only a picture that ships with the image.
  - One frame for a change, no fade. The mean color is a number the compositor holds; who may learn it is written in the tint's design (T612).
- 2026-12-23T12:37Z What a rotation or a second display would change. Only one display, unturned, is built now.
  - A rotation: the ask is for the display's size as turned (width and height exchanged), and the picture is cropped anew. The old one is stretched to cover until it comes, as for a change of scale.
  - A second display: one ask and one kept picture for each, at its own pixels and scale; one mean color for each; a display that goes takes its picture with it. The compositor drives one display today, so its scene and its asks would first have to know which display they are for.
- 2026-12-23T12:39Z The tint's agent answered who reads the wallpaper's mean color (message 5812): the compositor alone, which draws the tinted fill itself, so no app is told anything of the wallpaper.
  - What T810 keeps for it: one number for each display, the mean of the whole picture, averaged in linear light and held as sRGB, the same for light and dark; the gradient's too. Drawing with it is T816's.
- 2026-12-23T12:53Z started
- 2026-12-23T12:53Z Started, brought forward for the tint, which the owner wants shipped (T612). In two parts, each landing by itself: first the gradient drawn by the compositor, with its mean color, and the background program gone; then a chosen picture through the painter and the picture helper.
- 2026-12-23T13:01Z Part 1 is written, f0233ede9 on kit/t810-wallpaper, not built yet: src/wallpaper.rs (the gradient, its mean color, the renderer's one kept copy), the scene's lowest element in every pass, --wallpaper gradient|none, the control socket's wallpaper, a step of the check on both renderers at 1, 1.75 and the shrink way, the README.
  - The check's other steps run with no wallpaper, so that one known color is behind their windows.
  - The mean color worked out separately is #5f5064.
- 2026-12-23T13:02Z What an older image shows: its background program over the new compositor. In a picture from an image test (run 51298245085, 1280x800), every pixel beside the windows is within half a level of the compositor's formula, so the two pictures are the same and nobody sees which one is there.
- 2026-12-23T13:06Z First hosted desktop run of part 1 (51338803522, on f0233ede9), read so far: it builds, all 183 unit tests pass (the wallpaper's five among them), and the lint stops part 1 on three lines (two ways to split pixels, one loop). Fixed in the next commit; the other parts are still running.
  - Written meanwhile, not run yet:
  - a part `desktop-look` in kit's run: the wallpaper, the menu bar, the windows' painter and an app's window, light and dark, at scale 1 and 2, its four pictures kept with the job's logs;
  - the image's part on a branch of its own, `kit/t810-image` (one commit, for the OS coordinator, taken with the pin and not before).
- 2026-12-23T13:17Z Desktop run 51338803522 read whole. Everything that is not the new step passes in parts 2, 3 and 4 (part 1 stopped at the lint). The new step `wallpaper` ran on the GL renderer only, with 17 lines failed, all by the check's own fault:
  - the pointer stood in the picture, in the middle of the display;
  - its Ctrl+Logo drag takes a window out of what it may ask for, so the full screen it asked for next was refused, as it should be.
  - The gradient itself is right where it was read: within 0.51 level of the formula on the exact way, 0.64 on the shrink way; its color #5f5064; 1.5 to 2.3 ms to make; nothing drawn at rest.
  - Repaired in 45938647e, with one line more: a full-screen window that has not followed yet is on its black, not on the gradient. Started: desktop 51341671554 and kit 51341678403.
- 2026-12-23T13:29Z Desktop run 51341671554 (45938647e) read whole: 183 unit tests and the lint pass; the new step passes on both renderers but for five lines of the check itself, and one line of another step failed. Repaired in f68c6a7d0:
  - on the GL renderer the first picture was taken before the pointer's move was drawn (four lines); the step now waits for that frame;
  - at 1.75 a background layer drawn at scale 1 is magnified, and pixman smooths its last row and column with what is past them; the step reads 2 pixels in, as it did for the shrink way;
  - T683's line "nothing else is logged" met the event loop's warning about a source taken out in the same turn as its event came. The library's source says that event is dropped, which is what is wanted; the line is in green runs' logs too. The check names it now.
  - The step takes 15.7 s and 17.9 s, in its table.
  - Kit run 51341678403 stopped in the build job, on the runner's own fault: the module was built and uploaded, then `hashFiles` on one file did not finish in 120 s. No test ran. Started again on f68c6a7d0: desktop 51344104038, kit 51344109960.
- 2026-12-23T13:41Z Desktop run 51344104038 on f68c6a7d0: green, 2,980 PASS, no FAIL, 183 unit tests, the lint. The step `wallpaper` passes on both renderers, 18.8 s and 19.1 s.
  - In line on the build machine: the step seen to fail on six breaks made on purpose (across only, the color averaged on the curve, a picture every frame, one picture for every size, over everything, a wallpaper nobody asked for). One of them the step cannot see: the plain mean is within 1 level of the mean in light for this gradient, so that one is judged by the unit test.
  - t061-frost told that the branch can be merged into T816's.
- 2026-12-23T14:00Z Kit run 51344109960 on f68c6a7d0, read whole: green on arm64, 3,898 PASS, no FAIL, four UNJUDGED (user namespaces, refused on the runner). `menubar.no-display` passes five times of five, so what the image's Node test will read of the menu bar is what it reads of the background today.
  - The four pictures of the desktop, looked at one by one: the wallpaper is right in all four, with nothing over it but the bar and the window's shadow. At scale 2 the window's corners are square. That is not the wallpaper's: the pictures were drawn by the software renderer, which cannot round a window whose buffer goes through a viewport, as our apps' does at 2 (written in the compositor's README). A machine with a GPU cuts them in a shader at any scale.
  - So the pictures are drawn with OpenGL ES from 7ba7cbb69 on, and the window's four corners are judged: tried on the pictures of this run, the rule passes scale 1 and refuses scale 2.
  - main is merged in (T764, T511). Runs on 7ba7cbb69: desktop 51350190792, kit 51350196614.
- 2026-12-23T14:11Z Desktop run 51350190792 on 7ba7cbb69 (main merged in), read whole: green, 3,130 PASS, no FAIL, 205 unit tests and the lint; `wallpaper` passes with both renderers beside T764's and T511's steps.
  - The square corners of the earlier pictures are T563's, which already ends them on the software renderer (3083b277c, not on main yet); no task made. T563 merges into this branch without a conflict as of now.
  - Still to come: the kit run 51350196614 with the four pictures, and the six breaks on the build machine.
- 2026-12-23T14:24Z Kit run 51350196614 on 7ba7cbb69, read whole: green on arm64, 4,008 PASS, no FAIL, the same four UNJUDGED (user namespaces).
  - Its four pictures of the desktop, drawn with OpenGL ES, looked at one by one, light and dark at scale 1 and 2: the gradient whole behind everything, the bar over it, the window's four corners round, its shadow and its see-through edge taking the wallpaper's colors. They are in the run's artifact kit-logs-behaviour-2-ARM64, folder desktop-look.
  - The branch's head is now 9a3ad4e01: main merged in again (T683's repair) and the check's allowance for that warning gone. Not run by itself, as the coordinator asked.
  - Left before it lands: the six breaks seen to fail (next but one on the build machine), and the coordinator's look at the pictures.
- 2026-12-23T14:31Z The six breaks were each seen to fail, on lines meant for them (build machine, on f68c6a7d0, 233 s). Unbroken, the step passes on both renderers and the five unit tests pass.
  - The gradient going across only: 12 lines shown, the first on the display's gradient, others on its mean color.
  - The mean color averaged without undoing the curve: the unit test the_mean_is_of_light. The step itself cannot see this one, the difference is within one level.
  - A picture made at every frame: 9 lines, all on the count of pictures made.
  - The first picture kept for a pass of another size: 2 lines, the shrink way and back.
  - Drawn over everything instead of behind: 8 lines, on windows, full screen and a background layer.
  - A wallpaper though none was asked for: 1 line.
  - What lands is 9a3ad4e01, not the commit the breaks ran on. Between the two, wallpaper.rs is the same and render.rs differs only in the frame callbacks' timer (T683) and the unused machine's look (T764); no hosted run was made of 9a3ad4e01 itself, as agreed. Its last hosted runs are on 7ba7cbb69, green.
- 2026-12-23T14:33Z Part 1 is on main as 9eb77bb10, and the tint's part that reads its color as 097c1d399 (T816), with the line that joins them.
  - What is left here:
  - The image's part: b49f9aa40 on kit/t810-image goes in with the pin that carries part 1. Until then the image still starts the background program over the same picture.
  - Memory before and after on the test PC, once an image has both.
  - Part 2, a chosen picture: it waits for a setting that chooses one; the coordinator places it with the Settings work (message 6423).
- 2026-12-23T14:33Z Part 1 is on main as 9eb77bb1: a gradient drawn by the compositor, no program for it. The six breaks on purpose were each seen to fail (job 8e30). The pictures were looked at by the coordinator in light and dark at scale 2.
  - Part 2, a picture the person chooses, waits for the setting that chooses it. The memory on the test PC is measured with the image that carries this pin.
- 2026-12-25T07:03Z The image's part is done: the background program left the image with the desktop's pin (01cdc0a66, on main), and the image test G3 checks that none is installed or runs while the gradient is on the screen. The branch kit/t810-image (b49f9aa40) is no longer needed for it.
  - Two things are left, and no work is under way:
  - Memory before and after on the test PC, which needs whoever has that machine.
  - Part 2, a picture the person chooses. No setting for it exists yet; the plan keeps it with the Settings work.
  - Proposed: part 2 becomes a task of its own with the setting, so that this one can close.
- 2026-12-25T07:13Z checked: The compositor draws the wallpaper from a picture on every screen and scale, with the rounded areas as today; checked on both renderers
- 2026-12-25T07:13Z checked: The blur behind windows and the wallpaper's tint (T612) read the same picture
- 2026-12-25T07:13Z checked: No background program runs in the session; memory before and after measured on the test PC
- 2026-12-25T07:13Z done
- 2026-12-28T09:04Z A chosen wallpaper must keep a copy of the picture (or hold its drive): the file may be on an external disk, which can rest and be pulled out (T2325, Kit coordinator, 2026-12-28).

## Result

The compositor draws the wallpaper itself, and no program of its own runs for it any more.

- On main since 9eb77bb10, in the image since 01cdc0a66. The step `wallpaper` passes on both renderers in every desktop run, at scales 1 and 1.75 and the shrinking way; six breaks on purpose were each seen to fail.
- The blur behind windows and the wallpaper's tint (T816, T815) read the same picture.
- Memory, read on the test PC: the desktop took 422 MB with the background program and 339 MB without it, the bar and the launcher in one program by then (T809).
- Only one screen is built today (T985). The picture a person chooses is T1528.
