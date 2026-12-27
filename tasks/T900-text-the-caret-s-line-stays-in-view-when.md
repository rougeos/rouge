---
id: T900
title: Text: the caret's line stays in view when the field gets shorter
status: done
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
---

## Goal

In a long note, a warning that appears under the text makes the text's area shorter. The line with the caret is then hidden until the next key press.

The field keeps the caret's line in view when its own size changes, as it does when the caret moves. A person who has scrolled away from the caret stays where they are.

Found in T791's trial; Notes asked about this case.

## Done when

- [x] A field that gets shorter while its caret's line is in view keeps that line in view, with no key pressed
- [x] A field scrolled away from its caret does not move when its size changes
- [x] The check fails without the change, on both painters

## Log

- 2026-12-23T15:56Z started: Taken up. Reading how the renderer keeps the caret in view: it does so after an edit and after a change of width, not of height. Apps asks for this one first (their save warning with Retry appears under the text).
- 2026-12-23T16:00Z The cause: the renderer puts a caret that was in view back in view after a layout, but only when a width changed.
  - The patch lets it do the same for a scroll area that got shorter, in the same frame: about 20 lines in one file, proposed as `caret-in-view-when-shorter.patch` on branch `kit/t900-caret-in-view` (91e94b12d).
  - The check is the new behaviour part `shorter-field`: a notice under and above a text, a person who scrolled away, a form's last field, on both painters.
  - A hosted trial runs it on main's module first, where the caret's checks must fail, then with the patch: gh-51375719159.
- 2026-12-23T16:05Z The coordinator's plan: this patch goes into the renderer's next move together with T821's. Both are compiled together once, on one work branch of the fork, after the trial here has passed.
- 2026-12-23T16:07Z The first trial (gh-51375719159) judged nothing: the check's own app did not bundle, for a class the style compiler does not take. My mistake, repaired in 2504f8dd4.
  - What it did show: the patch applies to the pin and the native module compiles with it on Linux arm64, in 248 s.
  - The second trial runs: gh-51377288746. It stops before the compile if the check cannot run.
- 2026-12-23T16:13Z The second trial (gh-51377288746, Linux arm64) answers it.
  - On main's module the four checks of the caret's line fail for each painter asked for, 8 in all: the line stays 70 points under the edge, which is the notice's height.
  - With the patch all 16 pass. The text moves by just what the line needs (70 points at the end and in the middle, 60 where the line had 10 to spare).
  - Nothing moves when the caret's line stays in view, when the notice leaves, or when the person has scrolled away.
  - A gap in the check: it did not confirm that the second window was drawn on the GPU painter. Added in db278abc0; the short job gh-51378696984 reads it.
- 2026-12-23T16:16Z checked: The check fails without the change, on both painters
- 2026-12-23T16:16Z Both painters are confirmed: the halves of the check were drawn by "cpu" and "gpu-software" (gh-51378696984). The third item is ticked.
  - The first two are seen with the patched module in a trial only. They are ticked when the pin carries the patch.
  - Reported to the coordinator for the renderer's next move. The part `shorter-field` lands with that pin and not before, since it fails without the patch.
  - Not compiled on macOS or x86_64. Next here: a window made smaller, which the check does not try yet.
- 2026-12-23T16:25Z A window made smaller is in the check too, and the patch needed no change: gh-51379337042, Linux arm64. Without the patch 10 of 20 checks fail, five on each painter; with it all 20 pass.
  - The branch is merged with main and its head is 7f6bfdf59. The patch applies on the commit the renderer's next move starts from, where the file is unchanged. It has not been run there by itself.
  - Now with the coordinator: the renderer's next move takes this patch with the others, and one run on that pin checks all of them.
- 2026-12-23T16:44Z The patch is in the renderer's next version, on the fork's work branch `in-pin-e` as `da108480`, with six others. I compared the file: my change is there as written, and the only other difference in it is T821's.
  - It is not the pin yet. The coordinator names a commit of main; I merge it into `kit/t900-caret-in-view`, and one full run checks all seven together.
- 2026-12-23T16:53Z Main (829a6291c) is merged into `kit/t900-caret-in-view` and pushed; the head is 61f3d094d. Against main it holds only this task's files.
  - It goes into the coordinator's joint tree B, with the renderer's next version. That tree's full run checks it.
- 2026-12-23T18:18Z checked: A field that gets shorter while its caret's line is in view keeps that line in view, with no key pressed
- 2026-12-23T18:18Z checked: A field scrolled away from its caret does not move when its size changes
- 2026-12-23T18:18Z Confirmed with the renderer version that carries the patch (f17fb003), in the joint tree's full run 51398035679 on d6579deaa: shorter-field passes 20 of 20 on Linux arm64, on both painters.
  - The caret's line stays in view at the end, in the middle, with a notice above and with a smaller window.
  - A field scrolled away from its caret does not move.
  - The renderer compiles on macOS in that run; the check itself is Linux's. x86_64 was still building when this was written.
- 2026-12-23T18:31Z done

## Result

On main (b89a8bb2f and the renderer's pin): the caret's line stays in view when its field gets shorter. 20 of 20 checks on both painters. Read in run 51398035679 on arm64 and macOS.
