---
id: T041
title: Icons fitted to whole pixels on a 1x display
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-23T04:17Z
waiting: the owner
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

A page now shows the icons the way a 1x display draws them, on your 2x screen: press Open Preview on this task. Each simulated pixel is a crisp block of 2 by 2 of yours, at about the physical size of a 1x display (keep the browser's zoom at 100%).

The strip at its top has four rows, top to bottom: today's drawing, whole-pixel stroke width only, fitted stems everywhere, fitted where there are stems. Size (16, 14, 12 px), light and dark are switches.

Same question as before: do we fit our icons to whole pixels at scale 1, and how? macOS itself draws its symbols soft at 1x and fits nothing (measured).

1. Fitted where an icon has straight stems, curves as today (recommended): the strip's fourth row
2. Today's drawing: soft at 1x, as macOS draws its own symbols: the first row
3. Whole-pixel stroke width only: the second row
4. Fitted stems everywhere, round shapes included: the third row

Lean: 1

## Answer

- 2026-12-23T04:07Z wrote: I submitted feedback already.

## Thread

- 2026-12-23T04:07Z owner: I asked for changes to the agent directly. Re-open the task when ready.
- 2026-12-23T04:17Z agent: Coordinator: understood. The agent is adding three rows from your remarks (the centered line kept soft, kept at 2 px, and your fitted 2 px lines), with what other systems do beside each. I put the task back in your inbox when the page has all seven.

## Done when

- [x] A note with the measurement of today's icons at 1x and the options, with their costs.
- [x] A canvas compare entry: today's drawing beside each fitted candidate, at 1x, at the sizes in use.
- [ ] The chosen way built for the whole set that ships, outline and filled, with a check on drawn pixels at 1x and no change at 2x.
- [ ] Checked by the coordinator and on main.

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
