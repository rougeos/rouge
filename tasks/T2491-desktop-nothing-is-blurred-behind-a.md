---
id: T2491
title: Desktop: nothing is blurred behind a banner, a question and the app switcher
status: done
owner: t1118-zoom
area: kit
created: 2026-12-28
updated: 2026-12-29T03:19Z
parent: T203
---

## Goal

On the desktop a banner is a tint and nothing else: about a sixth of what is behind it shows through it sharp, text included.

The design shows the desktop blurred behind it. On the canvas it is, since there the banner and what is behind it are in one window.

On the real desktop the banner has a surface of its own, and the blur has to be asked of the compositor (`isWindowMaterial`, kit/docs/shell-surfaces.md, "The material"). The dock and the launcher ask for it. The banner, the question's card and the app switcher do not.

Found on 2026-12-28 while T1598 was looked at, in a picture of the desktop's own check: the banner had exactly the tint's color over its ground, and the dock beside it the material's.

## Done when

- [x] A banner, the desktop's question and the app switcher's plate have the desktop blurred behind them, as the dock has, in light and dark
- [x] The blur comes and goes with the element: no sharp plate, no blur without a plate, and no jump at the start or the end of the fade; with Reduce Motion too
- [x] Several banners at once each have their own, and one that is swiped or pushed takes its blur along
- [x] Where the compositor's blur is off, each is opaque and its text readable
- [x] A check that is red with today's code, on both renderers, and the frame's cost of three banners is measured

## Log

- 2026-12-28T22:43Z started
- 2026-12-28T22:45Z Read first, at kit/joint-67.
  - The app switcher's plate and the desktop's question do not fade, scale or move: they come and go at once. For them it is the same two words the dock has.
  - Only the banner fades, scales, blurs and is pushed on a curve.
  - By reading, today's blur has no strength: a part is told by its place and its corners alone, and the compositor draws it whole. A leaving element is no longer in the tree the parts are read from.
  - Being measured in the real compositor, on both of its renderers, with a fade slowed to 3 s (hosted job gh-52401854893, trial branch kit/t2491-trial).
- 2026-12-28T22:57Z Measured in the real compositor, on both of its renderers, a fade slowed to 3 s over stripes (hosted job gh-52401854893).
  - Coming: the blur is whole from the first picture, 40 ms in, behind a plate that is hardly there. The stripes go from 255 to 0 at once.
  - Scale and place are followed, one frame late, in whole points.
  - Leaving: the blur is gone in the first picture of the exit; the stripes jump from 0 to 41 of 255 under a plate still nearly whole.
  - So the same words the dock has would make the banner look worse than today.
  - Proposed to the coordinator for the banner: the compositor gives the blur, at each pixel, as much strength as the surface's own pixel has of its tint. Fade, scale, soft edge and exit then follow in the same frame, with no patch to the renderer. It needs one new request in the material's protocol. Not built yet; its cost is not known.
  - Next: the app switcher and the question, which come and go at once, as one commit with their check. The banner waits for the coordinator's word.
- 2026-12-28T23:01Z The coordinator: yes to the switcher and the question as one commit for the 68th, and yes to the banner's blur by the surface's own pixels, as version 3 of the material's protocol.
  - Only for a surface of the shell, and the protocol says so. The tint's strength is told once and bounded where it enters, with a unit test.
  - The software renderer is measured first: three banners over a film, today against new. If it costs more than the frame has, the banner keeps today's look there and says so in one line.
  - Pictures of a fade in, at rest and half out, light and dark, beside today's; one of the color beside the dock over a colorful wallpaper.
  - Two faults the check must catch: the strength ignored, and the alpha read from another frame's picture.
- 2026-12-28T23:04Z The banner, first the cost where a computer draws in software: a trial (kit/t2491-cost, not for main) reads a frame with three banners over a film, without the blur, with it behind the three cards, and behind the whole of their surface; three sizes of screen, both processors. Jobs gh-52404863045 and gh-52404882286.
- 2026-12-28T23:12Z What the blur costs where a computer draws in software, three banners over a film that redraws at every refresh, pixman on hosted runners, ms of a frame of 16.7 (gh-52404863045 arm64, gh-52404882286 x86_64):
  - 1920x1080 at 1, film in the whole screen: 2.4 today, 3.8 with the blur (arm64); 1.2 and 2.7 (x86_64).
  - 2560x1600 at 2: 9.4 and 13.9; 6.8 and 11.6.
  - 3840x2160 at 2: 17.5 and 22.1 (30 frames a second both ways); 12.5 and 17.6 (60 frames a second falls to 30).
  - One plain rectangle round all three is cheaper than three cards with corners (1.4 against 1.8 at scale 1, 5.0 against 6.3 at 2). The step that cuts the blur by the surface's own pixels comes on top and is measured next.
  - First form of version 3 written (kit/t2491-banner 026b512d2f): protocol, compositor on both renderers, unit tests, a step of the compositor's check. gh-52406002742 (arm64) and gh-52406026445 (x86_64) run it, with two faults.
- 2026-12-28T23:20Z gh-52404076941 failed by the two new checks, not by the change: each took for granted where the window behind the plate opens. Repaired in 4d2a35f8ad: blocks of color behind the plate and a row of it read from end to end; the change's note is in it. gh-52407230793 (arm64) and gh-52407257616 (x86_64) run both parts with the change and as it was.
- 2026-12-28T23:25Z The banner's branch takes kit/joint-68 (504ff6d846): both changed the material's file and the notice's card; both sides kept. The types of the changed files are clean.
  - The cost trial has a third form, the blur that follows, on kit/t2491-cost-2 (not for main).
  - Seen on the way: the list of words of the input methods (shell-words) has the same missing blur as the three pieces of this task.
- 2026-12-28T23:26Z The list of words for input methods has the same missing blur and is taken into this task, as its own commit.
- 2026-12-28T23:28Z The list of words of the typing methods (shell-words) is taken in, as the coordinator asked: 0beef77a3e on kit/t2491-blur, its own commit after the switcher's, with the check typing-item.blurred-behind. Not run yet. What a move of it costs where the computer draws is read by a trial on kit/t2491-cost-2.
- 2026-12-28T23:31Z The followed blur's first runs (gh-52406002742, gh-52406026445): on pixman right to 2 of 255 at every strength; on OpenGL ES the blur was whole everywhere, as a change of the renderer's filter puts the library's blending back. Repaired in 4dbd4b7449.
  - Both faults were seen on pixman; on OpenGL ES they say nothing yet, since the check was red there without them. The 382 checks of the other materials passed.
  - Running: gh-52408831981, gh-52408853868 (compositor), gh-52408875220 (framework, pictures), and the cost.
- 2026-12-28T23:40Z Cost where the computer draws (gh-52408905692 arm64, gh-52408923714 x86_64), ms of a frame of 16.7:
  - A letter typed or a move of the list of words makes one blur of it: 1.3 and 0.8 ms at 1920x1080, 4.5 and 3.4 at 2560x1600 and 3840x2160 at 2; with the rest of the frame about 6 at the most.
  - Three banners over a film in the whole screen, with the blur that follows: 1920x1080 4.8 and 2.6; 2560x1600 at 2, 19.3 (so 30 of 60 frames) and 13.3; 3840x2160 at 2, 27.6 and 18.8 (30 frames; without the blur 30 and 60).
  - The cut was half of it. 6da3cf9769 keeps what it is made from between frames; read again on both, as a release build.
- 2026-12-28T23:40Z gh-52408831981 (arm64): the blur that follows is right on OpenGL ES too, 19 of 19; both faults (strength ignored, an earlier picture's opacity) are seen on both renderers; the 382 checks of the other materials pass. Clippy had three lines, repaired. The head with the cheaper cut runs again on both.
- 2026-12-28T23:44Z The list of words: right on both processors (gh-52408515744, gh-52408537241), blurred and opaque as it should be. Its check was red as no block of color ended behind so narrow a list; repaired in 2cd2433cc5, and run again as gh-52410679956 and gh-52410701892.
- 2026-12-28T23:48Z gh-52407230793 (arm64), gh-52407257616 (x86_64): switcher.desktop-blurred-behind passes with the change and fails without it, on both. The question's was red on one number of the check, which expected a radius of 16: the design's rounded-2xl is 14, and that is what the card tells. The picture is right (blurred, no step along the row; one opaque color with the blur off). Repaired; that part runs alone on both.
- 2026-12-28T23:50Z Cost, second reading, release build, the cut made cheaper (gh-52410229600 arm64, gh-52410255037 x86_64). Three banners over a film in the whole screen, ms without and with the blur: 1920x1080 2.4 and 3.6, 1.9 and 4.2; 2560x1600 at 2 7.3 and 12.0, 9.1 and 17.2 (30 frames); 3840x2160 at 2 13.4 and 18.1 (60 to 30), 17.4 and 25.1 (30 both ways).
  - So on pixman a blur that follows, takes over 4 ms and has something that plays behind it goes for as long as its surface is there: today's look. Checked in the step followed_blur; running on both, with the costs.
- 2026-12-28T23:50Z The banner: where the computer draws in software and the last blurs took more than 4 ms, with something playing behind it, the banner has today's look. Three banners over a film in the whole screen then keep 60 pictures a second at 1920x1080, and mostly at 2560x1600.
- 2026-12-28T23:55Z The banner, first run of its framework half (gh-52408875220, arm64, on 4dbd4b7449): the blur follows the fade on both renderers, and with the fault put in (it does not follow) 4 of 4 lines are red.
  - Five lines were red by the check itself: the plate was read before it was at rest, and the material check did not know the new tint in the answer. Both repaired, runs gh-52412368132 and gh-52412384679.
  - The rule for a computer that draws in software has a second form: no banner changes while it is there. Once a blur was slow over a film, the banners that come after have today's look, for the session. Its checks and its own fault: gh-52411972249, gh-52411992567.
- 2026-12-29T00:06Z The switcher, the question and the input methods' list are ready for the 68th: kit/t2491-blur 3b571701fe.
  - Each check passes with the change and fails without it, on both processors: switcher gh-52407230793 and gh-52407257616, question gh-52411396924 and gh-52411413730, list gh-52410679956 and gh-52410701892. The pictures before and after were looked at.
  - Left: the banner, whose runs are going.
- 2026-12-29T00:07Z The switcher, the question about the microphone and the list of words are read by the coordinator and in the 68th's joint tree. The banner is its own piece and still runs.
- 2026-12-29T00:11Z The rule for a computer that draws in software, on both processors (gh-52411972249, gh-52411992567, on 1874bf09a3): 24 of 24, the other materials 382 of 382, unit tests and clippy clean, the two earlier faults seen on both renderers.
  - Its own fault was not seen, and both runs are red for that alone. The fault was put in wrongly: the cut picture stayed, so nothing changed on the screen. Put in right it runs again: gh-52414756435, gh-52414771073.
- 2026-12-29T00:20Z The rule's own fault is seen on both processors: gh-52414756435, gh-52414771073 (a banner that stands and loses its blur differs by 30 of 255; the check is red, green without the fault).
  - The banner's framework half (gh-52412368132, arm64): the blur follows the fade on both renderers, notices and the material check green. One line of the new check read the plate's color before it was at rest; repaired in e4203e838f, runs gh-52415900134, gh-52415919801.
  - Found in the pictures, with and without this change: with motion slowed, a second banner begins to come 1.5 s after the first has made room for it. Measured at normal speed now (gh-52415891751) before anything is handed over.
- 2026-12-29T00:41Z The banner's framework half is green on both processors: gh-52415900134 (arm64), gh-52415919801 (x86_64). The blur follows the fade on both renderers; with the fault put in 4 of 4 lines are red. Notices and the material check: gh-52412368132, gh-52412384679.
  - The late second banner is no fault of this change, nor of the app-quit banner: the first fade of its kind after a start takes 1.2 to 1.8 s on the hosted machine, which draws in software, with and without the blur (gh-52415891751, gh-52417077482, gh-52417806870). Those after it begin at once.
  - Left: the pictures of the fade (gh-52418650562) and one repeat of the slowed cold start (gh-52418620507).
- 2026-12-29T00:45Z The banner is ready for the 68th: kit/t2491-banner 6780c6d0d3.
  - Pictures at normal speed (gh-52418650562): the blur comes in with the card, step by step, light and dark; over an app in full screen too.
  - The slowed cold start, repeated twice (gh-52418620507): 1545 and 1532 ms with the blur, 1573 and 1497 without. It is not the blur's.
- 2026-12-29T00:46Z The banners' blur is in the 68th joint tree, read by the coordinator, its pictures looked at. The protocol's new request goes to both outside readers before it lands on main.
- 2026-12-29T00:54Z The film's rate with the rule, three banners over a full-screen film, drawn in software, release build, read twice (gh-52419744756 x86_64, gh-52419751708 arm64).
  - 2560x1600@2 on x86_64: today's look 60 pictures a second at 9.5 ms a frame; the first blurred banners 51 at 16.3 ms; all after them 60 at 9.5 ms, with no blur made. On arm64 60 throughout.
  - 3840x2160@2: 30 throughout, today's look too. 1920x1080: 60 throughout, and the blur stays on.
  - The banner is in kit/joint-68 (b9cecfbb20).
- 2026-12-29T00:55Z Both outside readings received, judged: small repairs asked before the landing, none about what an app may do.
- 2026-12-29T00:59Z Both outside readings are in; six small repairs on kit/t2491-readers, from kit/joint-68 000bc64257. The one that a person could have seen: where a blur failed, or the tint was told again later, the notice showed a piece of an older backdrop. Its checks run on both processors, with the state before the repairs.
- 2026-12-29T01:22Z The readers' six repairs are done: kit/t2491-readers 8dfd976f2e, word given for the 68th.
  - Green on both processors (gh-52422671448 arm64, gh-52422700933 x86_64): followed_blur 32 of 32, unit tests 32 of 32, clippy. As it was before, 8 lines of the step and 2 unit tests are red on both.
  - Two of the six have no check and are read only: a bar that never follows (no client can reach it today), and the time of the cut in pixman's record.
- 2026-12-29T01:23Z The six repairs after both outside readings are read by the coordinator and joined into the desktop's 68th build (branch head 8dfd976f2e). With them the task can land.
- 2026-12-29T03:08Z checked: A banner, the desktop's question and the app switcher's plate have the desktop blurred behind them, as the dock has, in light and dark
- 2026-12-29T03:08Z checked: The blur comes and goes with the element: no sharp plate, no blur without a plate, and no jump at the start or the end of the fade; with Reduce Motion too
- 2026-12-29T03:08Z checked: Several banners at once each have their own, and one that is swiped or pushed takes its blur along
- 2026-12-29T03:08Z checked: Where the compositor's blur is off, each is opaque and its text readable
- 2026-12-29T03:08Z checked: A check that is red with today's code, on both renderers, and the frame's cost of three banners is measured
- 2026-12-29T03:19Z done

## Result

The app switcher, the desktop's questions, an input method's list and every banner have the desktop blurred behind them, and the blur comes and goes with them. Where the compositor's blur is off they are opaque.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
