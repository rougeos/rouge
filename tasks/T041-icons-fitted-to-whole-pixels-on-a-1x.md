---
id: T041
title: Icons fitted to whole pixels on a 1x display
status: done
owner: t317-spell
area: kit
created: 2026-12-17
updated: 2026-12-24T05:05Z
parent: T034
preview: page Icons as a 1x display shows them
---

## Goal

The owner chose (T034, 2026-12-16): "Fit them: crisper than the reference".

On a display at scale 1 an icon's stems and edges land on whole pixels; displays at scale 2 and above are not changed.

First step:
- measure today's icons at 1x at the sizes the components use,
- set out the ways to fit them (fitted drawings for the small sizes; fitting when the icon is drawn; others) with what each costs,
- and show them side by side in a canvas compare entry.

Nothing becomes the default before the coordinator has looked and the owner has seen the entry (D68, refinement).

## Choice

Icons on a 1x display: the page now has seven rows, with the three from your remarks. Press Open Preview. Which way do we draw small icons at scale 1?

Look at the second strip first: each icon sits in a box of its button's height with a faint cross on the center. A centered line covers the cross evenly; a line off center leaves one column showing.

The rows:

(1) Today: soft, as macOS draws its own symbols.

(2) Whole-pixel stroke width only: measured no crisper than today.

(3) Fitted everywhere: sharp, the plus half a pixel off center (what Windows' icon font and KDE do).

(4) Fitted where an icon has straight stems, curves as today: the same half pixel.

(5) Centered lines kept, soft: everything fitted as in (4), but a line on the icon's center stays where it is and stays soft. Plus, minus, menu and arrow shafts look as today; folders, calendars, panels are sharp.

(6) Centered lines kept, 2 px: the same, with the centered line drawn 2 px wide and sharp.

(7) Fitted, 2 px lines everywhere: your idea. Sharp, centered, one weight; about twice as heavy as the same icon on a 2x display, and trash, server, document, grid and card close up.

What I see in the pictures: (6) is uneven. The plus and minus are bold beside a thin x and check, and an arrow has a 2 px shaft under a 1 px head. (7) is even but heavy. (5) is even and centered, at the price that the plus and minus stay as soft as they are today.

The agent who built them would take (6) at 16 and 14 px and (5) at 12 px.

The page's Dark setting now shows light icons on the dark surface (it showed black on white before).

1. Centered lines kept, soft (5) (the coordinator's lean)
2. Centered lines kept, 2 px (6) at 16 and 14 px, soft (5) at 12 px (the agent's view)
3. Fitted, 2 px lines everywhere (7)
4. Something else: I say which row at which size, or what is still wrong

Lean: 1

## Answer

- 2026-12-24T00:20Z option 1: Centered lines kept, soft (5) (the coordinator's lean); Yes for centered lines kept, soft. But let's schedule some testing on a real 1x screen at some point so that I can confirm that it's really the best approach. We can always switch to option 1 later if it turns out not to be amazing.

## Thread

- 2026-12-23T04:07Z owner: I asked for changes to the agent directly. Re-open the task when ready.
- 2026-12-23T04:17Z agent: Coordinator: understood. The agent is adding three rows from your remarks (the centered line kept soft, kept at 2 px, and your fitted 2 px lines), with what other systems do beside each. I put the task back in your inbox when the page has all seven.

## Done when

- [x] A note with the measurement of today's icons at 1x and the options, with their costs.
- [x] A canvas compare entry: today's drawing beside each fitted candidate, at 1x, at the sizes in use.
- [x] The chosen way built for the whole set that ships, outline and filled, with a check on drawn pixels at 1x and no change at 2x.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:08Z started
- 2026-12-17T01:16Z paused by the coordinator: the owner asked for the window design first; the motion agent takes T014, T015 and T013
- 2026-12-17T01:16Z Measured today's icons at 1x with a model of the drawing (pixel coverage from 8x8 samples; to be checked against the renderer's own pixels).
  - Whole set (2197 outlines, 92 filled twins), median share of touched pixels that are fully opaque: outline 16 px / 1.75 units 0.13, 14 px 0.11, 12 px 0.07; filled 0.63, 0.54, 0.59.
  - No straight stem edge lands on a pixel edge at 14 or 16 px.
  - Candidates: whole-pixel stroke alone (worse: 0.09 / 0.08 / 0.18) and fitted stems (stroke rounded to 1 px, stems moved onto the grid, the rest interpolated per axis): 0.51 / 0.53 / 0.53 outline, 0.81 / 0.80 / 0.77 filled;
  - diagonals and circles barely change. Work saved locally on branch t041-icons (model, measurement script, three canvas entries, a drawn-pixel check); entries not yet seen rendered.
- 2026-12-17T01:16Z paused by the coordinator: the window design comes first
- 2026-12-17T01:21Z Note for resuming: the type check passes;
  - the first snapshot of the new entries matched none (the --only pattern 'icons-at-1x' is not the entries' slug form), so the entries and the drawn-pixel check have not run yet.
- 2026-12-17T01:26Z started
- 2026-12-17T01:26Z moved to the scrolling agent, which finished T019; the motion agent stays on the window design
- 2026-12-17T21:48Z started
- 2026-12-17T21:49Z Resumed by a new agent. Branch kit/t041 from today's main with the saved work cherry-picked.
  - Rendering the 'Icons at 1x' entries at scale 1 and 2 and running the check of the model against the renderer's own pixels (never run before), and the measurement over the whole set.
- 2026-12-17T21:56Z Note and compare entry done on local branch kit/t041 (not pushed).
  - Rendered the 'Icons at 1x' entries at scale 1 and 2 and read the renderer's own pixels for the first time (test/icons-at-1x-drawn.mjs):
  - model and renderer agree pixel by pixel (mean difference 0.014), but the renderer draws stroke ends and round corners lighter, so the model's crisp shares for fitted outlines are 0.1 to 0.2 high;
  - the check's tolerances (written before it ever ran) fail on that, recorded in the note, not changed.
  - Drawn, median crisp today -> fitted: 16 px outline 0.25 -> 0.35, filled 0.73 -> 0.91; 14 px 0.06 -> 0.39, 0.67 -> 0.92; 12 px 0.00 -> 0.36, 0.69 -> 0.93.
  - Stems gain (plus 0.00 -> 0.83, calendar 0.05 -> 0.71 at 16 px), round outlines lose (circle 0.27 -> 0.00, star 0.27 -> 0.00), so a fourth candidate was added: mixed (fitted where an outline has a straight stem, 1872 of 2197, and every filled twin; curves as today).
  - Whole-pixel stroke alone is no crisper. Costs of fitting ahead vs at the renderer's icon atlas in docs/icons-at-1x.md. snapshots.sh both scales: 96 entries, 0 failed.
  - Stopped for the coordinator: the choice between candidates is the owner's.
- 2026-12-17T21:56Z checked: A note with the measurement of today's icons at 1x and the options, with their costs.
- 2026-12-17T21:56Z checked: A canvas compare entry: today's drawing beside each fitted candidate, at 1x, at the sizes in use.
- 2026-12-17T22:20Z coordinator: the agent's branch (the note, a fourth candidate "mixed", the three compare entries; TSX and docs only) pushed as kit/t041 for a run;
  - once read it lands and the choice between the four candidates goes to the owner's inbox.
- 2026-12-17T23:47Z asked: The icon comparison is in your canvas: Components / Foundations / "Icons at 1x: 12 px", "14 px" and "16 px", best judged on a display at scale 1. macOS itself draws its symbols soft at 1x and fits nothing (measured).
  - Do we fit our icons to whole pixels at scale 1, and how?
  - (1: Fitted where an icon has straight stems, curves as today (recommended): plus, folder, calendar, trash and the like turn crisp, round shapes stay as they are; 1872 of the 2197 outline icons qualify, plus all the filled ones;
  - 2: Today's drawing: soft at 1x, as macOS draws its own symbols;
  - 3: Whole-pixel stroke width only: a little crisper, edges still between pixels;
  - 4: Fitted stems everywhere, round shapes included: crispest, but circles and stars change shape slightly)
- 2026-12-21T02:07Z reworded: The icon comparison is in your canvas: Components / Foundations / "Icons at 1x: 12 px", "14 px" and "16 px", best judged on a display at scale 1. macOS itself draws its symbols soft at 1x and fits nothing (measured).
  - Do we fit our icons to whole pixels at scale 1, and how?
  - (1: Fitted where an icon has straight stems, curves as today (recommended): plus, folder, calendar, trash and the like turn crisp, round shapes stay as they are; 1872 of the 2197 outline icons qualify, plus all the filled ones;
  - 2: Today's drawing: soft at 1x, as macOS draws its own symbols;
  - 3: Whole-pixel stroke width only: a little crisper, edges still between pixels;
  - 4: Fitted stems everywhere, round shapes included: crispest, but circles and stars change shape slightly)
- 2026-12-22T07:28Z answered: Is there something you can do to help me make a decision while looking at them on a x2 screen? Maybe simulate a 1x screen or something?
- 2026-12-22T07:33Z preview: page Icons as a 1x display shows them
- 2026-12-22T07:33Z Owner, 2026-12-22, in this task's answer: 'Is there something you can do to help me make a decision while looking at them on a x2 screen? Maybe simulate a 1x screen or something?'
  - Done by the coordinator: the three compare entries drawn off-screen by our renderer at scale 1, and put on a private page that shows them without smoothing, one picture pixel to one point. On a 2x screen each pixel becomes a crisp block of 2 by 2, which is what a 1x display shows at about the same physical size.
  - The page has the icon size (16, 14, 12), light and dark, and an enlarged view; the four rows of its strip are the four options of the question. It opens from this task's Open Preview.
- 2026-12-22T07:33Z asked: A page now shows the icons the way a 1x display draws them, on your 2x screen: press Open Preview on this task. Each simulated pixel is a crisp block of 2 by 2 of yours, at about the physical size of a 1x display (keep the browser's zoom at 100%). The strip at its top has four rows, top to bottom: today's drawing, whole-pixel stroke width only, fitted stems everywhere, fitted where there are stems. Size (16, 14, 12 px), light and dark are switches. Same question as before: do we fit our icons to whole pixels at scale 1, and how? macOS itself draws its symbols soft at 1x and fits nothing (measured). (1: Fitted where an icon has straight stems, curves as today (recommended): the strip's fourth row; 2: Today's drawing: soft at 1x, as macOS draws its own symbols: the first row; 3: Whole-pixel stroke width only: the second row; 4: Fitted stems everywhere, round shapes included: the third row)
- 2026-12-23T03:56Z The owner, 2026-12-22, to the coordinator, on the simulated page: "A problem of the fitted appraoch is that for icons like the + button that are centered, the fitted version is off of center."
  - Confirmed in the fitting's rule (icon-fit.ts): a 1 px line is put with its center on a half pixel, and an icon's center line is on a whole pixel at 16, 14 and 12 px alike, so the fitted plus sits half a pixel to the right and down. The note never looked at centering: a miss of the comparison.
  - It is a matter of parity, not of the rule's detail: a 1 px line cannot be centered in a box of an even number of pixels.
  - Next: candidates for the lines on an icon's center, shown on the same page (left centered and soft as today; or two pixels wide and centered), before the owner chooses.
- 2026-12-23T04:00Z Started the centered-lines candidates on branch kit/t041-center (worktree, from origin/main).
  - Plan: two variants of mixed in icon-fit.ts (center stem kept soft; kept at 2 px), with symmetric rounding of ties so mirror symmetry holds; a measurement of symmetry and center shift over the whole set; two rows and a boxed strip in the canvas entries; pictures at scale 1.
- 2026-12-23T04:00Z The owner, 2026-12-22, to the coordinator, on centered lines: "What do other systems do?"
  - The coordinator answers from what it knows and has it verified from the makers' public guidelines by a research agent, whose findings go into the note beside the candidates.
- 2026-12-23T04:04Z The owner, 2026-12-22, to the coordinator: "Could we try an option where we fit the icons but add a 2px stroke? Also, what does Apple do for Apple Symbols? What are their stroke sizes? Are they fitted to Retina pixels?"
  - A third new candidate goes to the agent: every stroke two pixels wide at scale 1 and fitted. A line of an even width sits on whole pixels, so a line on the icon's center stays centered and sharp, and the whole icon has one weight.
  - Apple's symbols, from this repository's own measurement (kit/docs/icons-at-1x.md): regular weight about 1.1 pt at 14 pt and 1.2 pt at 16 pt, against ours at 1.02 and 1.17; and no fitting at scale 2 either (the plus at 16 pt has none of its straight edges on a device pixel at 2x).
- 2026-12-23T04:07Z answered: I submitted feedback already.
- 2026-12-23T04:08Z Model built: centerSoft, center2px and (asked by the coordinator) fitted2px in icon-fit.ts; symmetry and center-shift measured over the whole set (test/icons-at-1x-center.ts).
  - Centered candidates: stems placed symmetrically (ties away from the center, from the center outward), a subpath cut where a center run starts and ends so only the run changes width.
  - Model, 16 px outline: of 599 icons symmetric left-right today, fitted keeps 108, mixed 166, centered soft 588, centered 2 px 587, fitted 2 px 576. Rendering the entries at scale 1 next.
- 2026-12-23T04:09Z What other systems do with a line on an icon's center at scale 1, from a research agent's reading of the makers' guidelines and of the drawings themselves (2026-12-22).
  - A 2 px line, sharp and centered, heavier: GNOME's symbolic icons at 16 px; Material Icons, Lucide, Feather and Tabler at their own 24 px.
  - A 1 px line shifted half a pixel, sharp and off center: Windows' Segoe Fluent Icons (the plus's bar in column 7 of 16), VS Code's Codicons, KDE's Breeze. Not applied evenly even within one set: the plus is shifted and the chevron is not.
  - Centered and left soft: Microsoft's Fluent System Icons (seven drawn sizes, still centered on a half pixel), Material Symbols at 20 px, Phosphor, and macOS's symbols by our own measurement.
  - A 1.5 px line with one edge on the grid, a quarter pixel off center: GitHub's Octicons.
  - Fitting when drawn is rare (Haiku's icon format, an opt-in in WPF). Windows' icon font carries no hinting at all: it is fitted when designed.
  - Not confirmed: Segoe MDL2 Assets, and what Apple's own text says (its guidelines say nothing on the pixel grid).
  - The table goes into the note beside the candidates.
- 2026-12-23T04:11Z The agent's finding on the 2 px candidate, 2026-12-23: built literally with the fitting's rule it keeps a line on the center exactly centered (the plus's two columns fully lit at 16, 14 and 12 px), but the rule rounds a coordinate exactly between two pixels always one way, so at 12 px only 222 of 591 symmetric icons stay symmetric (the minus sits half a pixel right).
  - With a symmetric placement (ties away from the center, placed from the center outward) 582 of 591 stay symmetric at 12 px, and fewer icons have lines closer than one clear pixel.
  - The coordinator's ruling: the 2 px row uses the symmetric placement; the two rows the owner has already seen stay as drawn.
- 2026-12-23T04:13Z Commit 93f292be5 on kit/t041-center (signed, [skip ci]): the three candidates in the model, the measurement, the canvas entries.
  - Entries are now two a size: 'Icons at 1x: N px' (the renderer's strips, plain and each icon in a control-sized box with a faint 2 px center cross) and 'Icons at 1x, enlarged: N px' (the model's magnified pictures); one snapshot is at most 1100 points tall.
  - The 2 px row switched to symmetric placement at the coordinator's word; fitted and mixed unchanged.
  - Drawn, the plus: fitted and mixed light one column right of center at 16, 14 and 12 px (center of mass 0.24, 0.24, 0.50 px off); centered soft and both 2 px rows are centered (0.00 to 0.04 px).
- 2026-12-23T04:20Z Done for the coordinator: branch kit/t041-center at b6b03d1a4 (two signed commits, [skip ci]); note section 'Centered lines' in kit/docs/icons-at-1x.md; page with 12 pictures in the worktree's build/t041/page (not published).
  - Model, outline, icons symmetric left-right today that stay so, 16 / 14 / 12 px: fitted 108/599, 341/601, 89/591; mixed 166, 369, 166; centered soft 588, 588, 584; centered 2 px 587, 585, 582; fitted 2 px 589, 589, 582. Worst center shift: mixed 0.85 / 0.50 / 0.58 px, the three new rows 0.01 to 0.16 px.
  - Drawn plus: fitted and mixed one column at 100% right of center at every size; centered soft as today (two columns 58 / 51 / 44%); centered 2 px and fitted 2 px two columns at 100%.
  - Fitted with 2 px lines crowds 299 / 500 / 632 icons (stems less than one clear pixel apart), against 10 / 10 / 8 today.
  - Checks: tsc, the measurement scripts, the snapshot (6 entries, 0 failed), the drawn-pixel check (mean difference 0.011 to 0.018; its old tolerances fail as documented).
- 2026-12-23T04:22Z The page has seven rows, 2026-12-23 (branch kit/t041-center at b6b03d1a; the owner's page updated by the coordinator after reading its text and looking at its twelve pictures).
  - New rows: centered lines kept soft (the rest fitted); centered lines kept at 2 px (the rest fitted at 1 px); fitted with 2 px lines everywhere. A second strip shows each icon in a box of its button's height with a faint cross on the center.
  - The plus, read from the drawn pixels: fitted rows light one column only (half a pixel off); the two centered rows and the 2 px row are within 0.04 px of the center.
  - Symmetric icons that stay symmetric at 16 px, of 599: fitted 108, fitted where there are stems 166, centered soft 588, centered 2 px 587, fitted 2 px 589.
  - Lines closer than one clear pixel, icons at 16 / 14 / 12 px: today 10 / 10 / 8; centered rows 1 / 10 / 12; fitted 2 px 299 / 500 / 632 (trash, server, document, grid and card close up).
  - The agent's view: centered 2 px at 16 and 14 px, centered soft at 12 px.
  - The coordinator's view from the pictures: centered soft. In the centered 2 px row the plus and minus are bold beside a thin x and check, and an arrow has a 2 px shaft under a 1 px head; the weight is uneven within the set and within one icon.
  - A fault of the page, old and new: the Dark setting darkens the page but the icons stay black on white, so light icons on a dark surface are not shown. The agent adds them next.
- 2026-12-23T04:22Z asked: Icons on a 1x display: the page now has seven rows, with the three from your remarks. Press Open Preview. Which way do we draw small icons at scale 1? Look at the second strip first: each icon sits in a box of its button's height with a faint cross on the center. A centered line covers the cross evenly; a line off center leaves one column showing. The rows: (1) Today: soft, as macOS draws its own symbols. (2) Whole-pixel stroke width only: measured no crisper than today. (3) Fitted everywhere: sharp, the plus half a pixel off center (what Windows' icon font and KDE do). (4) Fitted where an icon has straight stems, curves as today: the same half pixel. (5) Centered lines kept, soft: everything fitted as in (4), but a line on the icon's center stays where it is and stays soft. Plus, minus, menu and arrow shafts look as today; folders, calendars, panels are sharp. (6) Centered lines kept, 2 px: the same, with the centered line drawn 2 px wide and sharp. (7) Fitted, 2 px lines everywhere: your idea. Sharp, centered, one weight; about twice as heavy as the same icon on a 2x display, and trash, server, document, grid and card close up. What I see in the pictures: (6) is uneven. The plus and minus are bold beside a thin x and check, and an arrow has a 2 px shaft under a 1 px head. (7) is even but heavy. (5) is even and centered, at the price that the plus and minus stay as soft as they are today. The agent who built them would take (6) at 16 and 14 px and (5) at 12 px. One thing the page still does not show: light icons on a dark surface. Its Dark setting darkens the page only. That is being added; say if you want to wait for it. (1: Centered lines kept, soft (5) (the coordinator's lean); 2: Centered lines kept, 2 px (6) at 16 and 14 px, soft (5) at 12 px (the agent's view); 3: Fitted, 2 px lines everywhere (7); 4: Something else: I say which row at which size, or what is still wrong)
- 2026-12-23T04:23Z Dark pictures redone (commit on kit/t041-center, signed, [skip ci]): in dark the strips draw icons in the theme's text color on surface-1, box edge and cross in white; light unchanged; the enlarged model sheet stays black on white and says so.
  - Dark plus, drawn: same columns as in light, full ink at 90% (text-primary is translucent); fitted and mixed one column right of center, the two centered rows and the 2 px row centered.
  - Drawn-pixel check on light unchanged (mean difference 0.011 to 0.018); package Node tests 61 pass.
- 2026-12-23T04:25Z The page's Dark setting now shows light icons on the dark theme's own surface (branch at ae09ee4e; all twelve pictures looked at by the coordinator; the owner's page updated). In dark the plus lights the same columns as in light: fitted rows one column right of the center, the centered rows and the 2 px row centered.
- 2026-12-23T04:25Z reworded: Icons on a 1x display: the page now has seven rows, with the three from your remarks. Press Open Preview. Which way do we draw small icons at scale 1? Look at the second strip first: each icon sits in a box of its button's height with a faint cross on the center. A centered line covers the cross evenly; a line off center leaves one column showing. The rows: (1) Today: soft, as macOS draws its own symbols. (2) Whole-pixel stroke width only: measured no crisper than today. (3) Fitted everywhere: sharp, the plus half a pixel off center (what Windows' icon font and KDE do). (4) Fitted where an icon has straight stems, curves as today: the same half pixel. (5) Centered lines kept, soft: everything fitted as in (4), but a line on the icon's center stays where it is and stays soft. Plus, minus, menu and arrow shafts look as today; folders, calendars, panels are sharp. (6) Centered lines kept, 2 px: the same, with the centered line drawn 2 px wide and sharp. (7) Fitted, 2 px lines everywhere: your idea. Sharp, centered, one weight; about twice as heavy as the same icon on a 2x display, and trash, server, document, grid and card close up. What I see in the pictures: (6) is uneven. The plus and minus are bold beside a thin x and check, and an arrow has a 2 px shaft under a 1 px head. (7) is even but heavy. (5) is even and centered, at the price that the plus and minus stay as soft as they are today. The agent who built them would take (6) at 16 and 14 px and (5) at 12 px. The page's Dark setting now shows light icons on the dark surface (it showed black on white before). (1: Centered lines kept, soft (5) (the coordinator's lean); 2: Centered lines kept, 2 px (6) at 16 and 14 px, soft (5) at 12 px (the agent's view); 3: Fitted, 2 px lines everywhere (7); 4: Something else: I say which row at which size, or what is still wrong)
- 2026-12-24T00:20Z answered: option 1 (Centered lines kept, soft (5) (the coordinator's lean)); Yes for centered lines kept, soft. But let's schedule some testing on a real 1x screen at some point so that I can confirm that it's really the best approach. We can always switch to option 1 later if it turns out not to be amazing.
- 2026-12-24T00:20Z assigned: t317-spell
- 2026-12-24T00:20Z -
- 2026-12-24T00:24Z Building the owner's choice, 'Centered lines kept, soft' (T041, option 1). The plan:
  - The renderer's patch stays small: an icon may bring a drawing of its own for a display at scale 1, asked for once per icon and size and then kept in the atlas. An icon that brings none is drawn as today.
  - The rule itself is ours, in the framework's core, ported from the model that made the owner's pictures. So our own tests run it, and a move to a newer renderer does not touch it.
  - Only the icon element asks for it: no text, app icon or picture.
  - A switch, KIT_ICON_FIT=0, draws as before, for the comparison on a real 1x screen that the owner asked for.
  - Next: the patch, the rule, then the whole icon set compared with the model on a hosted runner.
- 2026-12-24T00:33Z Written, and on a hosted runner now: the renderer's patch (an icon may bring its own drawing for scale 1), the rule in the core with its tests, the switch, and an entry of 22 icons with a check on its pixels at scales 1, 1.25, 1.5 and 2. The rule is compared with the model over the whole set there.
- 2026-12-24T00:51Z First trial on a hosted runner: the renderer's patch builds, and the pictures at scales 1.25, 1.5 and 2 are the same with and without it, pixel for pixel.
  - At scale 1 the calendar, folder, panel, server and trash are sharp; the plus, circle, check, star and x are as before.
  - The rule agrees with the model on 33,641 of 34,294 drawings. The rest is a fault of the model: a curve whose turning point was written twice was not fitted there. Mended in both. Of the icons the owner compared, only the house changes: the tip of its roof.
  - The renderer draws a stroke of one pixel or less as a hairline: a circle looked grey, and a server's two lights were gone. A fitted pixel is now drawn as a stroke, which is also closer to the enlarged pictures.
  - Next: every picture before and after, the pictures' part whole, and the cost of a first frame of 200 icons.
- 2026-12-24T01:20Z Third trial on a hosted arm64 runner, against pin h with the patch: what was asked for holds.
  - At scale 1.25, 1.5 and 2 all 224 component pictures are the same as with the module before, byte for byte. At scale 1, 104 of 224 change; in the three looked at (a toolbar, a sidebar, a table) only icons change.
  - The plus is centered (two equal columns, two equal rows). The calendar's and the folder's stems are on whole columns. Circle, star, check, x and chevron have the pixels they had. A server's two lights are drawn again.
  - The pictures' part whole: 965 checks pass, 2 failed. Both were my own new check of the plus's balance, with a limit tighter than today's drawing meets. The limit is now a twentieth of a pixel, and the same pictures pass.
  - Cost: a first frame of 200 different new icons is 27 ms, against 10 ms before. The next frame is 4.6 ms either way. With the switch off it is as before.
  - The rule and the mended model differ on 17 of 34,294 drawings; 4 are at a size in use (folder-search and guitar at 14 px, receipt-cent and receipt-euro at 12 px).
  - Running now: four deliberate breaks, each of which the check has to catch.
- 2026-12-24T01:34Z The check catches each of four deliberate breaks, and passes without one (51 checks at scale 1, 2 at scale 2).
  - The fit asked for at every scale: the pictures at scale 2 differ, seen.
  - Stems placed without regard to their stroke's width: the calendar's and the folder's stems on two columns, seen.
  - The center line placed like any other stem: the plus off center, seen.
  - A stroke of one pixel drawn as a hairline: a server's lights gone, seen.
  - The renderer's patch, our side of it, the check and the documents are on kit/t041-trial (64ffbb07b), which does not land. The landing branch is made from main once the sixth tree is there.
  - Not run: x86_64, macOS, a graphics card, and a real display at scale 1, which the owner asked to see.
- 2026-12-24T01:41Z The coordinator accepted the patch: it goes into the next pin, and our side follows on its own.
  - kit/t041-fit (76514a946) is made from the seventh tree: the patch and its note, the fit, the old comparison removed, and the decision's text (D068, Q91, the plan). It compiles once the tree has the pin with the patch.
  - One gap closed on the way: an outline with faint parts would have lost them when fitted. No icon has both today; such a one is now left as it is, with a test.
  - Running: the branch's content on the seventh tree with the patched renderer, on a hosted runner.
  - Left before it lands: the pin, then one full run with x86_64 and the macOS module, and the coordinator's look at the 104 pictures that change at scale 1.
- 2026-12-24T01:47Z The fit stops at 16 px, on the coordinator's word: the owner chose from icons of 12, 14 and 16, and above them a line's width jumps between 20 and 22.
  - kit/t041-fit (74fc04048): one constant in the rule, with its reason; its tests; a check that every icon at 20 px is drawn as without the fit, byte for byte, light and dark; the documents, D068, Q91 and the plan say the same limit.
  - The first trial on the seventh tree stopped early, on two faults of the trial's own files: a renderer crate missing from its patch list, and a measuring page that breaks the component rules. Neither is on the landing branch. Types, the rule's tests and the plain tests passed there.
  - Running again, with the limit and a deliberate break of it.
- 2026-12-24T02:08Z The branch's content holds on the seventh tree, with the patched renderer, on a hosted arm64 runner.
  - The pictures' part whole: 1,179 checks pass, none fails. Types, the rule's tests and the plain tests of the components and the icons pass.
  - Scale 1: 100 of 220 component pictures change with the fit. Scale 2: none.
  - Every icon at 20 px is as before, byte for byte. With the limit taken out on purpose, the check fails, as it must.
  - Since then KIT_ICON_FIT is the largest size that is fitted (0 for none, 16 unless set), so that one build shows 18 to 24 px both ways for T1131. It is on kit/t041-fit (0bb0b5034); a short run that compiles it is going.
- 2026-12-24T02:15Z KIT_ICON_FIT as the largest size that is fitted compiles and does what it says, on a hosted runner.
  - Not set, it is the same as 16. With 0, every icon is as before. With 24, the icons of 20 px are fitted too, and those of 12 to 16 px do not change.
  - Left before it lands: the pin with the renderer's patch in the seventh tree, then one full run with x86_64 and the macOS module.
- 2026-12-24T02:39Z Merged the seventh joint tree into kit/t041-fit: one conflict, in the list of changes for app authors, where both had an entry for today; both are kept. Nothing else of the branch changed. It still waits for the pin with the renderer's patch.
- 2026-12-24T04:20Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z checked: The chosen way built for the whole set that ships, outline and filled, with a check on drawn pixels at 1x and no change at 2x.
- 2026-12-24T05:05Z checked: Checked by the coordinator and on main.
- 2026-12-24T05:05Z done

## Result

On main in 71207bdd4: icons of up to 16 px are fitted to whole pixels at scale 1, a line on the center stays centered; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). The owner's look at a real 1x display is T1131.
