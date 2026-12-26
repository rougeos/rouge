---
id: T815
title: Framework: a window's chrome is painted by the compositor, with the wallpaper's tint
status: done
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T16:55Z
parent: T612
---

## Goal

The owner chose, in T612 (2026-12-23): "Whole picture. Strong. Chrome. Material.", and then: "Time to go ahead and ship the tinted and double line."

This is the framework's half (D238), and what turns the tint on for our apps.

An app's window already marks its chrome for the blur (`isWindowMaterial`). The framework tells the compositor the fill of that element with its rectangle, and leaves it unpainted. The compositor paints it, tinted. The app learns nothing of the wallpaper.

The order: T622 (the edge), T810 (the compositor draws the wallpaper), T816 (the compositor's half), then this.

The plan is section 7 of `kit/docs/proposals/wallpaper-tint.md`, on T612's branch.

## Done when

- [x] The marked element's fill is told with its rectangle where the compositor offers version 2 of the material, and painted by the app, untinted, everywhere else
- [x] An element that moves on a curve paints its own fill: no hole for a frame
- [x] No hole on the first frame, while a window is resized, and with the blur off
- [x] The docs say that an app's own picture of its window lacks the chrome's fill; the checks that judged the chrome read the compositor's picture
- [x] Checked on the compositor's picture in light and dark against the note's numbers; green on arm64 and x86_64
- [x] The coordinator has looked at a real desktop with tinted windows before the owner is told

## Log

- 2026-12-23T12:39Z Proposed change of plan, waiting for the coordinator's word: the compositor paints the tinted fill itself, so that no app learns the wallpaper's color.
  - The app tells its fill with its rectangle (`set_fill`, version 2 of the material protocol) and leaves it unpainted.
  - Written in the design note, section 7 (kit/t612-wallpaper-tint, d66a04a71). Nothing of it is built.
  - The first form of this task (the app tints its own fill) was written but never compiled or committed, and is stopped.
- 2026-12-23T12:42Z The coordinator agreed (#5817): this becomes 'the framework tells its fill and leaves it unpainted', and comes after T816. Nothing to do here until then.
- 2026-12-23T14:02Z The framework's half is written, on kit/t815-window-fill (2627e7fb4), on top of T816's branch. Not compiled yet: its first kit run is started.
  - The marked element's background is told with its rectangle and left unpainted, in the translucent form and in the opaque one.
  - The element paints its own when the compositor could not paint the same: not one plain color, a curve or an entrance of its own, between whole points, or while it moves.
  - New checks in material.py: the fill told, the tones on the screen with a wallpaper's color given, the resize in the opaque form, and a panel pushed on a curve.
  - It lands after T816.
- 2026-12-23T14:35Z First run in the kit workflow, 51350640557 at 2627e7fb4: it compiles, and every suite is green but behaviour-2, which fails two lines, material.glide.scale-1.no-hole and scale-2.
  - Everything else of the material passes at both scales: the fill told, the tint on the screen, the opaque forms, the blur off and on again.
  - What fails is the panel pushed on a curve: no picture shows it on its way (0 wrong pixels in 59 pictures). The check pressed first and sampled after, so it may only have looked too late. It did not say what color it saw.
  - Now it samples from before the press, and says when the press was answered, when the fill was told and what each picture showed. That run tells whether the check or the framework is wrong.
  - main with T816 is merged in.
- 2026-12-23T14:51Z On it again after the sessions were stopped at 14:37Z. Nothing was lost: 3993d1172 is pushed, with main (T816, T810, T683) in it.
  - The desktop run on it, 51357692971, is green. The kit run, 51357693177, is in its suites; behaviour-2 has the check of the panel on its way.
- 2026-12-23T15:03Z The panel on its way, read from run 51357693177 at 3993d1172: the framework is right, the check was wrong, twice.
  - It looked too late: the press is answered 0.6 s after it is sent, when the move of 0.5 s is over. Sampled from before the press, the panel is seen all along its way, whole and in its own color.
  - It then failed on 9 single pixels at the panel's two edges, in 164 pictures. Between two pixels the panel's smooth edge meets its neighbor's, and the two let up to 31% of what is behind through. The pixels fit that to about 1 level. main paints a panel on its way the same (read in the code, not run).
  - No app of ours has such a panel: the only element marked in the components is a window's whole frame, which has nothing beside it.
  - The check now judges each picture whole: the panel over its full width, painted once, one computed edge pixel a side at the most. Tried on the recorded pixels and on ten made-up faults, all told apart. A panel painted twice passed before and fails now.
  - All other arm64 suites were green in that run. 888c7e638 has main merged in; its run, 51363557983, is on arm64 and x86_64.
- 2026-12-23T15:05Z The coordinator agrees: the one-pixel line at the edge of a moving panel stays, as a known limit, with no task. It is written in kit/docs/protocol.md, "The window's material", in a commit of its own on top of 888c7e638. That commit changes only this page, and is pushed once run 51363557983 has ended.
- 2026-12-23T15:05Z The coordinator has looked at the pictures of a real window with the tint, light and dark at scale 2 (run 51357693177): the chrome takes the wallpaper's violet and turns warmer at the lower right, the content is untinted, the corners are clean.
- 2026-12-23T15:56Z checked: The marked element's fill is told with its rectangle where the compositor offers version 2 of the material, and painted by the app, untinted, everywhere else
- 2026-12-23T15:56Z checked: An element that moves on a curve paints its own fill: no hole for a frame
- 2026-12-23T15:56Z checked: No hole on the first frame, while a window is resized, and with the blur off
- 2026-12-23T15:56Z checked: The docs say that an app's own picture of its window lacks the chrome's fill; the checks that judged the chrome read the compositor's picture
- 2026-12-23T15:56Z Green: kit run 51363557983 on 888c7e638, arm64 and x86_64, no FAIL line. The panel on its way passes the exact rule at both scales: 167 pictures, none wrong.
  - On x86_64 nothing of the tint itself was judged: the workflow has no compositor of ours there, so the material's and the desktop's checks are skipped as UNJUDGED (19 lines, as for every branch). What x86_64 shows is that the framework builds and nothing else broke.
  - Items 1 to 4 are ticked. Item 5 is left to the coordinator for that reason, and item 6 is theirs.
  - The head to land is ea372a6a0: 888c7e638 and the page with the known limit, Markdown only. It merges with main without a conflict.
- 2026-12-23T16:18Z main moved under the green run: the renderer's new pin, the first frame held and fitted to its content (T668, T766), and the window's double line (T622).
  - Merged in as 74f59cf86. The code merged by itself; only the changelog conflicted, and both sides are kept.
  - Reading shows nothing that clashes, but the tint has never run with these, so the join has a run of its own on arm64: 51379745714. Its pictures are the first with the tint and the double line together.
- 2026-12-23T16:54Z On main as 1cfe30f16. The join's own run, 51379745714 at 74f59cf86 (arm64), is green: no FAIL line, 4 UNJUDGED, all of them launches checks this runner cannot make.
  - The panel on its way: 116 pictures at the two scales, none wrong.
  - The first pictures with the tint and the double line together, light and dark, at scale 1 and 2. The pixels read across the top and bottom edges are the agreed values: outside, black at 22% in light and 90% in dark; inside, white at 90% and 20%.
  - The four corners at ten times their size: both lines follow the curve, and the tint reaches up to them.
  - Not seen by anyone yet: a real screen, and a shipped app's window. These pictures are of the test app, drawn without a GPU.
- 2026-12-23T16:54Z checked: The marked element's fill is told with its rectangle where the compositor offers version 2 of the material, and painted by the app, untinted, everywhere else
- 2026-12-23T16:55Z checked: Checked on the compositor's picture in light and dark against the note's numbers; green on arm64 and x86_64
- 2026-12-23T16:55Z checked: The coordinator has looked at a real desktop with tinted windows before the owner is told
- 2026-12-23T16:55Z done

## Result

On main as 1cfe30f16. The compositor's picture was looked at by the coordinator at scale 2 in light and dark: the chrome tinted, the content untouched, the two lines as chosen. Run 51379745714 green on arm64; x86_64 runs no compositor of ours, so the pictures were judged on arm64 alone. Not seen: a real screen.
