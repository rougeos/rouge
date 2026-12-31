---
id: T1530
title: The accent color a person chooses is followed by our own apps
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-25
updated: 2026-12-29T06:04Z
blocked: handed in for the 69th (kit/t1530-accent, e4b5691b33); waits for the coordinator's reading
---

## Goal

The accent is the person's to choose: decided in D62 ("a warm yellow accent, configurable by the user"). It is not built for our own apps: the accent and the colors that go with it are fixed values in the theme (kit/design/theme.css).

The setting itself has a place already. The desktop's portal reads it from the appearance file and tells apps of other makers, and a GTK 4 app follows it. Ours read light and dark there, and not the accent.

Found while the steps for T340's check on an image were written.

It waits for the Settings app's design (T372): whether a person picks from a few accents or any color is a question for the owner there. How the other colors are made from the accent can be worked out before.

## Done when

- [x] Our apps and the desktop's own parts follow the accent that the person chose, while they run and from their first frame
- [ ] The colors that come from the accent (pressed, the ink on it, its tint, the focus ring, the caret) are made from it by one written rule, and stay readable in light and dark for every accent offered
- [x] An app of ours that never heard of the setting needs no change; a color written by hand beside the accent is found and listed
- [x] Other makers' apps are told the same accent through the portal, as today
- [ ] Which accents are offered is settled with the owner, in the Settings app's design

## Log

- 2026-12-28T23:19Z assigned: t2386-drawn-icons
- 2026-12-28T23:22Z started: Reading for the plan: where the accent is read, the one rule, the cost of a change, the colors written by hand.
- 2026-12-28T23:25Z The plan is written and with the coordinator.
  - Source: the portal's accent-color, which the renderer already follows; the theme names the chosen color beside ours, so the class compilers keep it and the core fills it in when it draws.
  - One rule in the core makes the dark value, the pressed one, the ink, the ring, the tint and the caret; it gives today's yellow back exactly. By a script over yellow, green, teal, blue, purple and red: ink on the accent 4.6:1 or more, text on selected text 8.1 or more.
  - The marks, the folder icons, the painter's pieces and the list of colors written by hand are in the plan. Building starts now.
- 2026-12-28T23:39Z The rule, the theme and the backend's part are written; the first job compiles and tests them.
  - The theme names each color of the accent as the one a person chose, with ours beside it. Both class compilers keep the name; the core fills it in by one rule (kit/design/accent.md). Plain Node and Python tests pass on the Mac; no Rust was compiled until now.
  - useAccent() is new, for pictures an app draws in code: the folder and file icons take it.
  - The painter names its set by the accent and paces itself: four names in ten seconds are allowed.
  - The renderer needs ten lines, a followed desktop setting may be a color: proposed, not in the pin.
- 2026-12-28T23:48Z The first job: the rule, the theme and both class compilers are right. All their Rust tests pass, and 908 class lists and 84 components give the same in both compilers.
  - It found a fault in the painter's pace: after three accents in a row the fourth name could come a moment too early and be refused, and the last color would never be said. The pause now also waits for room.
  - The behavior check is written (packages/components/test/accent.py): a window, a shell surface, an app behind Flatpak's proxy, the desktop's program, a late portal, none, and the painter's sets. Its first run is going, with the renderer's proposed patch built in.
  - The entry for the owner's later round: Foundations/Color, six accents in light and dark on what carries them.
- 2026-12-29T00:05Z The behavior check's first run (gh-52411422843): 10 of 14 lines pass. Windows, the shell's surface, an app behind Flatpak's proxy and the painter's pieces follow a change; the class colors are there in the first frame.
  - One fault found and repaired: what an app draws in code (folder and file icons) was in our yellow in the first frame, since the app renders before the first view has asked for the accent. It now asks too, and waits no longer than the window does.
  - The fourth line was the check's own fault: with a late portal, light or dark is not known either.
  - The entry was blank in its picture: it now waits for its sheets. A second run is going, and one that measures.
- 2026-12-29T00:15Z What a change of accent costs while an app runs (gh-52413199170; a window with two tables of 10,000 rows and drawn icons, 24 changes each, middle and longest):
  - Another accent: 9.6 ms to the next frame, 12.3 at most; at rest after 27.5.
  - Light to dark: 26.0 ms, 31.6 at most; at rest after 44.2.
  - A frame with no change: 3.6 ms.
  - The other half of that run, a list scrolled before and after, measured nothing: the bench's own stylesheet has no accent. Repaired, started again.
- 2026-12-29T00:24Z The behavior check passes whole: accent 15 of 15 (gh-52413657854), with the renderer's proposed patch. Beside it: shell-appearance 6, drawn-icons 22, first-content 40, Rust tests 742, no red line.
  - From the choice to the pixels: a window 108 to 117 ms, a surface of the shell 33 ms. The painter's own pieces take up to 3.7 s after several changes in a row, since the compositor allows four sets in ten seconds.
  - The entry shows its six accents in light and dark (Foundations/Color). Seen by the agent only; the look is the owner's.
  - Going: the faults (gh-52416434102), a list scrolled before and after (gh-52415319483).
- 2026-12-29T00:47Z A list scrolled, five colors of the accent on each row, five rounds (gh-52417136989): the processor's work of a middle frame was 0.70 ms before, 0.72 after and 0.74 with blue chosen, in the list of the native side; 0.69, 0.78 and 0.73 in the list of React.
  - That does not settle it: the rounds of one version differ by as much as that, and half the frames build no row, so the middle one jumps.
  - A finer run is going (gh-52419760986): the average over all frames, twelve rounds, the order turned each time.
- 2026-12-29T00:51Z The faults (gh-52416434102), each with the lines named beforehand:
  - Red where wanted: subtrees kept from the last accent (follows.*), the first view does not read it (first-frame.*), the app's first render does not ask (first-frame.*), the hook is not told (follows.*).
  - Not red: no pause between the painter's sets. The check ended on the color that was said first, so it could not see it. It ends on another one now.
  - Found while reading that: of several colors tried in a row, each word waited its pause in turn, so one chosen after them could come 14 s late. A word with nothing left to say now waits for nothing; a new line, painter.after, holds it.
  - first-frame.sandboxed was red once in a run whose fault does not touch it. The stand-in for the portal answered only every 50 ms, near the 100 ms that a first frame waits. It answers at once now.
  - Next: these again with their faults, and the renderer as it is pinned. Going: a finer measurement (gh-52419760986) and every entry's picture before and after, byte for byte (gh-52420094337).
- 2026-12-29T01:16Z A list scrolled, before and after: no measurable difference (gh-52419760986). Twelve rounds of each, the order turned, five colors of the accent on each row; the processor's work, an average over all frames.
  - The list of the native side: 0.983 ms before, 0.990 after: 0.006 more, with an error of 0.028.
  - The list of React: 0.998 ms before, 0.989 after: 0.009 less, with an error of 0.015.
  - With blue chosen: 1.002 and 1.025 ms: 0.019 and 0.027 more, with errors of 0.022 and 0.032.
  - Where a row's style is worked out (the view step) it is 0.060 ms in all three, 0.003 more with blue.
- 2026-12-29T01:21Z With nobody's choice, every picture before and after (gh-52420094337): all entries of the components, prototypes, lock, tasks, canvas, the shell's parts and three apps, light and dark, at scale 2, byte for byte.
  - 1,210 pictures, 1,196 the same. The other 14:
  - 10 of entries that move (progress, spinner, the emoji picker, the dock's icon, loops): they differ from one drawing of the base to the next as well, and no color is gone or new in them.
  - 4 of the window frame's pieces: photographed before the pieces were painted, in one version or the other, so they say nothing. Drawn again now, once painted (gh-52424469470).
- 2026-12-29T01:50Z The renderer's patch is final and on the fork: 67c6b71e, branch t1530-accent-setting, on pin-2026-12-28i. T614's agent takes it into the pin for the 69th; the patch file and its note come with that pin, and leave this task's own commits.
- 2026-12-29T01:52Z Read gh-52423683304, and a correction of what I wrote at 00:51Z.
  - As it is: accent 16 of 16, four times in a row; shell-appearance 6, motion-reduced 12, command-key 53, painter 65; no red line.
  - No pause between the painter's sets: painter.many red, as named. The pause is now held by a line.
  - Wrong of me: a color chosen after several others did not come 14 s late. That fault left painter.after green. The renderer hands over only the last of the words that come while one waits, so there was no queue. The repair and that line are out again; the painter's pace is as it was.
  - The renderer as it was pinned: windows follow. A shell surface does not, and the painter stays in our yellow from its start (painter.first, .follows, .many red). So the patch in the pin is needed for both.
- 2026-12-29T01:53Z Pushed: kit/t1530-accent, two commits on kit/pin-69 (461ca9d0e5), head e67b57762c. The types, the interface's lists and the plain tests pass there on the Mac. One whole run is started on it, with x86_64 and macOS: the code has not been compiled for macOS before.
- 2026-12-29T02:02Z The window frame's pieces, drawn once they are painted, are the same byte for byte before and after, all 12 pictures (gh-52425839506). So with nobody's choice no picture changes: 1,210 compared, and the only ones that differ are 10 of entries that move, which differ in the base as well.
  - Found beside it, older than this task: the snapshot tool does not see that an entry still paints pictures of its own, so the framework's run can keep "Painting…" for the window frame's pieces, and a blank page for this task's entry. No line goes red for it.
- 2026-12-29T02:02Z The whole run 52428752491 has one red line so far, this task's own: the linter on a test (style-resolve/tests/accent.rs:23, a needless Some). Repaired on the Mac, being proven in gh-52429930049; pushed once the run has ended, so that its arm64 tests and macOS go to their end. x86_64 is skipped there because of that line, and is started again after the push.
- 2026-12-29T02:33Z The whole run 52428752491 is read: macOS green on both versions, and the part accent whole on the new pin, 15 of 15 on arm64.
  - Two red lines were this task's own, both repaired and pushed (head e4b5691b33): the linter on a test, proven in gh-52429930049; and first-frame.entries for the new entry, which draws after its first frame and now says so.
  - The other red lines are the base's and repaired in kit/joint-68 since: lock.as-approved (T2484) and two of questions (T110).
  - x86_64 was skipped. The accent's parts, first-frame and the Rust tests run there in gh-52433986332.
- 2026-12-29T02:50Z Read by the coordinator (e4b5691b33): one rule in the core gives every color of the accent, and our own yellow comes out of it to the bit; a program has the person's accent in its first frame; nothing waits for the portal. It goes into the desktop's 69th with the renderer's version it needs, once its last job on x86_64 is read.
- 2026-12-29T02:56Z checked: Our apps and the desktop's own parts follow the accent that the person chose, while they run and from their first frame
- 2026-12-29T02:56Z checked: An app of ours that never heard of the setting needs no change; a color written by hand beside the accent is found and listed
- 2026-12-29T02:56Z checked: Other makers' apps are told the same accent through the portal, as today
- 2026-12-29T02:56Z Handed in for the 69th: kit/t1530-accent, base 461ca9d0e5, head e4b5691b33. On x86_64 all green (gh-52433986332): accent 15, drawn-icons 22, shell-appearance 6, painter 65, first-frame with 317 entries, Rust tests 739.
  - Colors written by hand that do not follow: the cursor files for other makers' apps (built into the image); the defaults in desktop/portal/src/appearance.rs and design/cursors/ours/draw.mjs, which are what there is before a choice; the web site's two stylesheets; one choice in the lock screen's prototype.
  - The second item is left for the coordinator: words stay at 4.5:1 or more for any color, but white marks (1.9:1) and the focus ring (1.3:1) are as light as the owner chose them for the yellow.
  - The last item is the owner's, with T372. The entry "Six accents, on what carries them" is there for that round.
  - Not proven: the first frame at the session's start on an installed image, where the portal starts beside the desktop.
- 2026-12-29T02:56Z blocked: handed in for the 69th (kit/t1530-accent, e4b5691b33); waits for the coordinator's reading
- 2026-12-29T02:58Z Joined into the desktop's 69th build. Item 2 stays open: words read at 4.5:1 or more on every color, while white marks (1.9:1) and the focus ring (1.3:1) stay as light as the owner chose them for our yellow. Whether that is right for the other accents is settled with the accents that are offered (T372). The rule becomes D279 at the landing.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
