---
id: T1146
title: Canvas pictures: a large image is in the first off-screen shot
status: done
owner: t369-scroll
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
---

## Goal

An off-screen picture of a canvas entry (`kit-canvas snapshot`) shows a large image, or waits until it can.

Today the first shot of a large image can come out blank on macOS, while the tool says that the entry is settled. It looks like a fault of the design, and it cost two agents time on 2026-12-24 (T1118, T1120).

What is known:
- An entry with one image of 1440 by 960 points, at 2x (decoded at 2880 by 1920), was blank in its first shot in 2 of 3 plain entries with main's native module. The second shot, in the other appearance, had it.
- With an image of 400 by 240 or 640 by 880 points it was never seen.
- A colored box or text in the same place is always drawn.
- Which entry misses varies from run to run. In one variation both shots were blank.
- Seen twice on its own: in the entries of T1118, and by Apps in those of T1120, where drawing the entry again alone brought the image back.
- Hosted Linux, which draws on the processor, had the image each time. On macOS it was seen on the graphics processor and on the processor.

What is supposed, and not shown: `idle` waits until no image is loading, which is when it is decoded, and the shot is taken before the frame that draws it.

The small example:

```tsx
const Big = tiwi.view`w-[1440px] h-[960px] shrink-0`;
const Box = tiwi.view`w-[728px] h-[486px] overflow-hidden`;
export const Large = entry("A large image", () => <Box><Big><Picture source={svg1440x960} label="Hills" /></Big></Box>, { size: "content" });
```

Drawn with `kit-canvas snapshot FOLDER --scale 2`, several times.

## Done when

- [x] The cause is shown, with the example above, on macOS.
- [x] The example has its image in both appearances on macOS: in 20 runs of 20 at 2x, and in 5 of 5 at 1x, where the old code had no blank picture either
- [x] A shot that still lacks an image says so, instead of being told as settled.
- [x] Pictures take no more than a tenth longer than before, measured on the framework's entries.

## Log

- 2026-12-24T01:13Z Two points of the goal, more exactly:
  - The 2 blank entries of 3 were one run with main's module: one image of 1440 by 960 points, and one of 1000 by 667. The third entry, also 1440 by 960, had its image in that run.
  - The processor's case was seen with an image inside the zoom view of T1118 and the renderer asked to start on the processor; that it did was not checked.
- 2026-12-24T01:14Z started: Reading how the picture tool decides that an entry is settled, while T1118 waits for the owner.
- 2026-12-24T01:15Z Read, nothing run yet. What is known from the sources:
  - `idle` waits until no picture is being decoded, then for the renderer's own idle.
  - A large picture gets a texture of its own. We ask the renderer to drop the decoded pixels once they are on the graphics processor; if that texture is not there when a frame is drawn, the picture is left out of the frame and decoded again on another thread.
  - The renderer's idle counts neither that second decode nor an upload that is under way.
  - So a shot can be taken in between, and be told as settled. The second shot has the picture, because the decode has ended by then.
  - Not shown yet: that this is what happens in the blank shots, and why the texture would be missing in the first frame. The sources read are the fork's checkout, which was not compared with the commit the framework pins.
  - If it is so, a window has the same gap for a moment: a large picture would be told as loaded before it is drawn. To be measured with the same trial.
  - Next: a trial on macOS that takes several shots of one entry after `idle`, at 0, 50, 200 and 1000 ms, with the image trace on. It compiles nothing. Asking the coordinator where it may run.
- 2026-12-24T01:25Z The coordinator allows one off-screen run on the owner's Mac, with the module that is there, two minutes at most, once the load is under 15. A script waits for that; the load was 85 when it began to wait.
  - The coordinator's word on the repair: if the supposed cause is right, a window has the gap too and "loaded" is said too early; then that is what is repaired, not the tool's waiting.
  - The trial: four large pictures and a small one to compare with, at 2x, in both appearances. After `idle`, shots one after the other for 1.2 s, with the image trace on the same clock.
  - How it will be read: a picture that appears about one decode's time after it was told as shown points to a second decode; one that appears a frame or two later points to an upload or to the order of the frames. If no shot is blank, the run shows nothing.
- 2026-12-24T01:38Z The allowed run was made (load 13, 6 seconds): no shot was blank, so it shows nothing about the cause. All 8 first shots of the large pictures have the picture, and so do all the later ones.
  - Measured all the same: a picture of 2880 by 1920 is told as shown 59 to 97 ms after it is asked for, and `idle` answers 9 to 16 ms after that.
  - Before, with the same module, the first shot of the picture of 1440 by 960 points was blank 4 times of 4.
  - Four things differed: the load (about 63 then); the image trace was on; each entry had a picture of its own; and a fault of the trial, which asked for the frame count between `idle` and the first shot. The tool asks nothing there, and that question alone may close the gap.
  - The trial's fault is corrected, and the script not run again: the word was for one run.
  - The earlier blank shots of the plain entries were judged by their file size. That holds: three different entries gave the same 10,100 bytes, against 20,534 with the picture. One blank shot of the zoom view's entry was looked at again and is blank.
- 2026-12-24T01:40Z The coordinator allows one hosted macOS run, and after it a stop if no shot is blank. It is started, on the trial branch.
  - The unchanged picture tool on the three plain entries, up to 10 times at rest and up to 10 times under a load made there.
  - Where blanks are seen: the timed shots, 3 times with the image trace and 2 times without.
  - Blank is judged by the pixels now, not by the file size. Tried first on ten shots whose content is known: all ten right.
- 2026-12-24T01:53Z The hosted macOS run (51484552629) shows the fault, and the cause supposed in the goal is wrong: it is not a second decode.
  - How often, with the unchanged tool, 20 runs of 6 shots:
  - 5 blank shots: 2 in the 10 runs at rest, 3 in the 10 under load. All are first shots, in light; each was told as settled. So a load is not needed for it.
  - The timed shots caught 3 more, of 30 first shots, all under load with the image trace on.
  - When: the picture is there again in the very next shot. In one case it was drawn within 227 ms of being told as shown, while its decode had taken 478 ms, so no second decode fits in between. In the 3 blank cases `idle` answered 6, 12 and 28 ms after that; under load, every entry that waited 66 ms or more was fine.
  - The cause, read in the renderer's sources (these files are the same as in the commit the framework pins):
  - A picture with a side over the renderer's limit is put on the graphics processor by a worker thread. The frame that asks for this leaves the picture out; the worker wakes the window when it has ended, and a later frame draws it.
  - We tell a picture as shown, send `onLoad` and let `idle` go when it is decoded, before that upload.
  - Not observed directly: the upload itself. The times agree with it.
  - What it means for an app: docs/images.md says of `onLoad` "The picture is on screen". For a large picture that is said a frame or more too early. In a window this was not measured.
  - Seen in the code only, not measured: when a box has grown and its picture is decoded again, the held picture is let go as soon as the new one is asked for, so the element may draw nothing until the new one is there.
- 2026-12-24T01:53Z The coordinator approves the repair, on `kit/t1146-image-on-screen` from `kit/joint-g0` (b94bf98f0), compiled on hosted machines only, with one macOS run at the end. The terms:
  - A large picture is told as shown, and `idle` goes, only when it can be drawn.
  - When a picture is replaced, the held one goes only when the new one can be drawn. Measured first.
  - An upload that never ends still ends in a word: `idle` never waits for ever, and `onLoad` or `onError` comes once. A small picture is as today.
  - Checks seen to fail without the change: `onLoad` not before the frame that has the picture; the old picture stays while the box grows; a picture removed during its upload.
  - In the page: how much later at 24 megapixels, and whether the frame rate moves. An entry in changes.md.
- 2026-12-24T01:59Z The repair is written on `kit/t1146-image-on-screen` (ec51cdbb9), not compiled yet:
  - An element keeps what it draws until the new picture can be drawn, or has failed: for another file, and for a larger decode when its box grows.
  - On a graphics processor, a picture with a side over 512 pixels is asked for there and told as shown once the renderer says it is there. Drawn on the processor, nothing changes.
  - It is waited for 2 seconds at most, then told all the same, with a line in the log.
  - `idle` now answers with an error when a picture is still loading at its time limit. Before, it answered as if settled.
  - The check (`large-images`, in a window drawn by a software graphics processor) samples the window's frames with files of 24 megapixels. One hosted Linux job runs it with the repair and with the base's own code, where it must fail.
- 2026-12-24T02:10Z The first hosted job (gh-51487304822): the repair compiles, and the checks of images, decoded pixels and the graphics painter pass with it. Two of its results prove nothing and are not counted:
  - The base's own code was not run: the hosted checkout has no history, and the second half measured the repair again.
  - The check of `onLoad` against its frame passed on nothing: its mark was never drawn (a wrong style key), and the check did not ask that it is.
  - Both are corrected: the check fails when the mark never comes, tried on made samples, and the job stops when the base's code is not there. It runs again.
- 2026-12-24T02:14Z The macOS run at the end is prepared on a trial branch, `kit/t1146-mac-trial` (never to land). It builds the module with the repair and without it on the same machine, and then runs, with each:
  - the same 20 runs of the unchanged picture tool, and 5 more at 1x;
  - a window that is given a picture of 24 megapixels twelve times: how much later it is told as shown, and the waits between frames;
  - the picture tool on the framework's own entries, by turns, timed.
  - Its scripts are tried on hosted Linux first, so that the one macOS run is not spent on a mistake in them.
- 2026-12-24T02:21Z The check now fails without the repair and passes with it (hosted Linux arm64, gh-51489032145, a software GPU, six pictures of 6000 by 4000 pixels).
  - Without the repair:
  - `onLoad` came before the frame that has the picture, in 2 of 5 changes of picture.
  - The box was empty between two pictures in all 5 changes, and for a moment while the box grew.
  - A picture taken away on its way was told as loaded before it was drawn.
  - With the repair none of these is seen: 0 early, never an empty box, and nothing is told for the picture taken away.
  - What this job does not prove:
  - `idle-waits-for-it` passes on both, so on this GPU it does not tell the two apart. The macOS run must show that half.
  - `one-that-never-comes` fails without the repair only because its test hook is not in that code.
  - Figures at 24 megapixels:
  - Told as shown 46 to 67 ms after it was decoded.
  - Frames in a second while one arrives: 59 with the repair and 59 without. The longest wait is 75 and 73 ms. One sample each.
- 2026-12-24T02:32Z The macOS trial's scripts were tried on hosted Linux arm64, drawn on a software GPU (gh-51489543116). The blank shot comes there too, so it is not only macOS.
  - Shots without their picture, from the unchanged picture tool, 25 runs of 6 shots each:
  - Without the repair: 3, each told as settled.
  - With the repair: 0.
  - The framework's own entries (84 pictures), the middle of three runs: 19.2 s with the repair and 19.2 s without.
  - All but 2 are the same bytes. Those two are of an entry that always moves.
  - The window part did not run: its session was asked for with a renderer that the hosted machine lacks. Corrected, and that part runs again alone before the macOS run.
- 2026-12-24T02:44Z The window part of the macOS trial failed again on hosted Linux (gh-51492401794), on a mistake in its script: it was started from another folder than its socket's path is from. Nothing was measured.
  - Corrected, and it runs once more alone. The macOS run waits for it.
  - The repair's branch still merges into the joint tree (d2bd2d65c) without a conflict. The two are not compiled together yet.
- 2026-12-24T02:50Z The window part of the trial works now (hosted Linux, gh-51494067531). Both halves of that try used the repaired module, so it says nothing about the difference.
  - With the repair, 24 pictures of 24 megapixels on a software GPU:
  - Each ends in one load.
  - It is told as shown 59 to 76 ms after it was decoded.
  - The one macOS run is started, on `kit/t1146-mac-trial` 4feb4ad5b. Its Rust code is the repair's own, and it builds the base's code beside it for the comparison.
- 2026-12-24T03:10Z The one macOS run (51494797500, hosted, a virtual GPU). The unchanged picture tool, 25 runs of 6 shots with each module, on the same machine:
  - With the repair: 0 shots without their picture. 10 runs at rest and 10 under load at 2x, 5 under load at 1x.
  - Without it: 3, all light and first shots, each told as settled. None of the 3 is at 1x, so the 1x runs do not tell the two apart.
  - The framework's own entries, the middle of three runs: 15.4 s with the repair and 15.1 s without, 2 percent more. All but 2 of the 84 pictures are the same bytes; those two are of an entry that always moves.
  - A picture of 24 megapixels is told as shown 14 to 54 ms after it was decoded (12 pictures).
  - Not measured: the frames in a window on macOS.
  - A frame asked for took about a second on that machine, with either module, and my script stopped where it had no two frames to compare.
  - That is why the run is red. No part of it judged the repair as wrong.
  - The frames are counted on hosted Linux instead, with both modules (gh-51497910924).
- 2026-12-24T03:10Z checked: Pictures take no more than a tenth longer than before, measured on the framework's entries.
- 2026-12-24T03:11Z The repair's branch now has the joint tree (5064ce351) merged in: `kit/t1146-image-on-screen` 2aefb9577. On top of that tree it changes ten files, all of this task.
  - One conflict, in the list of changes: both sides had added entries. Both are kept.
  - New in the check: a wait for `idle` that ends while a picture is on its way must say so. The canvas's pictures then tell that shot as not settled.
  - The pages have the figures, and the entry for apps is written.
  - The last check runs on the merged code (gh-51498039522): the build, the types, and the parts on images.
- 2026-12-24T03:14Z The last check passes on the merged code, 2aefb9577 (hosted Linux arm64, gh-51498039522): it builds, 0 type errors, and 49 checks of images, decoded pixels and the graphics painter with none failed or unjudged.
  - A wait for `idle` that ends after 1 s while a picture is on its way answers "a picture is still loading".
  - One line of the page on images is corrected after it, a range of times. No code changed.
  - One limit stays, as agreed: an upload that never ends is told as loaded after 2 s, with a line in the app's log. A shot taken after that lacks the picture and is told as settled.
- 2026-12-24T03:14Z checked: The cause is shown, with the example above, on macOS.
- 2026-12-24T03:14Z checked: A shot that still lacks an image says so, instead of being told as settled.
- 2026-12-24T03:17Z The frames are counted with both modules (hosted Linux arm64, a software GPU, gh-51497910924), while a picture of 24 megapixels arrives every 0.6 s:
  - With the repair 204 and 204 frames, without it 207 and 206. The middle wait is 32 ms in all four.
  - The longest wait is 64 and 68 ms with it, 63 and 65 ms without.
  - The branch is reported to the coordinator for landing: `kit/t1146-image-on-screen` a8a1d1dd6. Since the last check only the page on images changed.
  - Open, for the coordinator: the item on 1x and 2x is not checked. At 2x it is 20 runs of 20, at 1x only 5, and the old code had no blank shot at 1x either.
  - Not run: x86_64, the full checks, and the frame rate on macOS.
- 2026-12-24T03:27Z The coordinator read the branch and accepted it. It is in the joint tree `kit/joint-g1` (cfc2f06d1), whose full run judges the rest.
  - 5 runs at 1x on macOS are enough, as the old code had no blank shot there either. The coordinator rewords that item.
  - No other macOS run.
- 2026-12-24T03:29Z reworded item 2 of 'Done when'; it was: The example has its image in both appearances, in 20 runs of 20 on macOS, at 1x and 2x.
- 2026-12-24T03:29Z checked: The example has its image in both appearances on macOS: in 20 runs of 20 at 2x, and in 5 of 5 at 1x, where the old code had no blank picture either
- 2026-12-24T03:29Z Read and accepted by the coordinator; in the seventh joint tree (kit/joint-g1). Its full run judges x86_64 and the whole suites.
- 2026-12-24T04:20Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z done

## Result

On main in 315f7c431; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
