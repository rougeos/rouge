---
id: T212
title: Text: macOS's line heights at each size, as a switch for the whole canvas
status: done
owner: type scale agent
area: kit
created: 2026-12-18
updated: 2026-12-21T03:08Z
---

## Goal

The owner, 2026-12-18, after a table showing our text lines taller than macOS's at every size (12 on 16 against 15, 13 on 18 against 16, 14 on 20 against 17, 16 on 24 against about 20, 20 on 28 against about 24): "Could we match the macOS line heights at a same given font size?"

The coordinator's proposal, since it changes nearly every screen the owner has reviewed: a switch for the whole canvas, like light and dark, between our line heights and macOS's, so that the owner can walk through the apps and the component pages in both before anything becomes the default.

Text inputs and text areas take the font's own line already (T207).

## Choice

The window header's title and subtitle: twelve options are in your canvas, as you asked (more space, and a smaller subtitle).
Patterns / Toolbar, 'Toolbar title: gap and subtitle size (options)'.
Across: the space between the title and the subtitle, from today's 2.5 pt to 4.5, 5.5 and 6.5 pt.
Down: the subtitle at 13 pt (today), 12 pt and 11 pt (macOS's size).
Each cell has a name (B3 is a 12 pt subtitle 5.5 pt under the title).
Pick one below, or write any cell's name.
My pick is B2: a little more space and a slightly smaller subtitle; the 11 pt one reads as fine print beside a 13 pt title.

The earlier entry ('Toolbar title: under macOS's lines (compare)') showed A2 and C2 of this grid and is superseded by it.

1. B2: subtitle 12 pt, 4.5 pt under the title
2. B3: subtitle 12 pt, 5.5 pt under the title
3. C2: subtitle 11 pt (macOS), 4.5 pt under the title
4. A2: subtitle stays 13 pt, 4.5 pt under the title

## Answer

- 2026-12-21T02:46Z option 3: C2: subtitle 11 pt (macOS), 4.5 pt under the title; For the previous question of the multi-line link focus: would it be tricky to merge the area when there's overlap so that it's just one big area?

## Done when

- [x] macOS's line height measured for Inter at every size we use (the macOS test VM's AppKit, as T181 did for 12, 13 and 14), and the scale written down beside ours
- [x] A switch in the canvas that flips all text between the two scales, live; fixed-height controls keep their height and their text does not go soft or move by a half pixel at scale 1;
  - the list of what changes height
- [x] The owner's choice; the chosen scale the default, in the tokens, the docs and D62

## Log

- 2026-12-18T22:42Z assigned: type scale agent
- 2026-12-18T22:42Z started
- 2026-12-18T22:45Z Measured in the macOS test VM (macOS 27.0.1, scale 1). The probe is kit/tests/bench/appkit/lines.swift, run in ~/rouge-test/t212 in its own rex session, type-scale.
  - It reads four values for each font and size: NSLayoutManager's defaultLineHeight, the baseline pitch of a three-line TextKit 2 NSTextView, the first line fragment's height, and an NSTextField cell's height.
  - All four agree to the point, except the system font's field at 11/16/20, which is 1 pt taller.
  - Inter (the variable file, sha 4989b125) gives size/line: 10/12, 11/14, 12/15, 13/16, 14/17, 15/19, 16/20, 18/21, 20/24, 24/29, 28/34, 36/44.
  - That is round(ascender) + round(descender) in every case (for example 18: 17.44 -> 17, 4.34 -> 4, 21). Fira Code 6.2 (sha 04149681) gives 11/13, 12/15, 13/16, 14/17.
  - The system monospace gives 11/13, 12/15, 13/16, 14/17.
  - So ours against macOS: 12/16 vs 15, 13/18 vs 16, 14/20 vs 17, 16/24 vs 20, 18/28 vs 21, 20/28 vs 24, code 12/18 vs 15 and 13/20 vs 16. Sizes in use, from a search of the library and the apps:
  - tokens xs/sm/base/lg/xl (13/14/16/18/20) and code-xs/sm (12/13), the control scale's 12/16, 13/18 and 14/20, and arbitrary sizes text-[11px], [12px] with leading-4, [13px], [15px] and text-4xl (36), plus 11/14 in the Messages prototype.
- 2026-12-18T22:47Z DESIGN (for the coordinator, before the large part).
  - Where a line height is resolved today: Tiwi classes compile to numbers when the app is built (packages/style, nothing parses a class at run time; tiwi! does the same at Rust compile time through style-resolve).
  - The control scale's 12/16, 13/18 and 14/20 are numbers that scale.ts gives to the components at render time, and some components compute paddings from them in JS: TextInput's pads, TextArea's min_h/max_h, Tooltip's py, the menu's group pad.
  - All of these reach the core as {size, lh} on an element, and the core resolves the text's style after inheritance (kit_core Inherited::text_style, called by the backend's view).
  - So the core is the one place that sees every text's final size, font (mono or not) and line, whatever wrote it. The switch has two parts, both live, each flipped as dark and light are.
  - (1) Core: Env gains the line scale. Like dark, it comes from the host, set by a request op ('lines'), and it is part of Env's bucket, so cached subtrees rebuild.
  - Under 'macos', text_style maps every absolute line height (lh in points; ratios such as leading-none and leading-snug, and the normal 1.25, are left alone) to macOS's line for that size and font: Inter round(0.96875 s) + round(0.24121 s), Fira Code round(0.92308 s) + round(0.30769 s).
  - Those are the two fonts' ascender and descender, and a unit test holds the formula to every measured value.
  - This re-runs the view only, with no JS render, exactly like the appearance; it covers tokens, prototypes, the Rust examples and anything else.
  - (2) JS: the controls whose paddings are computed from the line must compute them from the line in effect, otherwise a 15 pt line in a box padded for 16 sits 0.5 pt high.
  - So scale.ts gets a LineScale context: useMetrics returns line = macOS's line for its text (15/16/17, which is T207's fieldLine, so under 'macos' line and fieldLine are one), and the canvas provides it from its settings and re-renders, as it does for its other settings.
  - Default 'ours': the core maps nothing and the JS context returns today's numbers, so nothing changes, byte for byte.
  - Glyphs in fixed controls: a single line centered in a fixed box puts its baseline at box/2 - (asc+desc)/2 + asc whatever the line height, so in theory they do not move.
  - I will measure each control at scales 1 and 2 in both settings, and where the renderer's rounding moves one (for example 4.5 pt pads at large), round the pads in scale.ts the way T207 does for fields (its fieldLine is the same number) and the scale's 'lower' does today.
  - Canvas: a segmented control 'Line heights: Ours / macOS' beside Appearance; settings.lines; kit-canvas stage --lines ours|macos and stage's reply reads it.
  - Why not the alternatives: a second theme.css chosen when the canvas starts is not live;
  - re-resolving classes in JS at run time does not exist (classes are compiled) and would miss tiwi! and the computed paddings; doing it in JS alone would miss every compiled class.
  - Cost: a field in Env, a mapping in the core (about 40 lines with tests), the backend passing Env where it resolves text (view.rs and paragraph.rs), a context in scale.ts, and the canvas control, its state and the CLI option.
  - The Tasks app would follow by providing the same context and sending the same op (one toggle and two lines); not built.
- 2026-12-18T22:56Z Built on kit/t212 (4343bd99 and the next commit, [skip ci]).
  - The core maps the lines, as designed. kit_core::style::LineScale and macos_line_height, an Env field in the bucket, and Inherited carries the scale from the root, so every text_style and the memo hash follow it.
  - Request op 'lines' ({scale} sets it, without scale reads it back), handled like the appearance. scale.ts has LineScaleContext and macosLineHeight;
  - list and table now read their metrics through useMetrics.
  - The canvas gets settings.lines (default ours), a 'Line heights' segmented control (Ours / macOS) beside Appearance, the request, the context around the whole canvas (the agent canvas too), and kit-canvas stage --lines ours|macos, shown in stage's reply.
  - Tests: the core's macos_line_heights_as_measured and macos_line_scale_maps_lines_in_points_only, and the JS line-scale.test.mjs, against the measured table.
  - Remote run 20261218-225314-fc8a ran the unit suite and passed.
  - New apps/canvas/test/line-scale.mjs, a stage in the pictures job: the switch read back on the buttons, every fixed control's text in both settings at scales 1 and 2, what changes height entry by entry, and pictures of the flowing-text entries in both settings into ci-pictures/line-scale.
  - First run on the remote machine: 20261218-225321-c56e. design/tokens.md has the two scales side by side ('macOS's line heights').
- 2026-12-18T23:11Z Fixed controls, measured on the remote machine (20261218-225853-9cbf, all 158 entries in both settings at scales 1 and 2). Scale 2: no control's text moved.
  - Scale 1: the regular size (16 pt line in 24) is unchanged. Small (15 in 20) and large (17 in 28) put the line box on a half point.
  - The renderer rounds a text's box to the device pixel half up, so the large size's label would draw a pixel lower (laid-out baseline 19 -> 19.5).
  - Small's layout moves 0.5 but rounds to the pixel it had.
  - The fix is T207's rule for fields (its fieldInset): under macOS's scale only, a size whose centred line would start on a half point is raised an eighth of a point.
  - That is large: lower -0.125, and labelStyle grows the label at the bottom for a negative lower. It rounds to the old pixel at both scales.
  - Ours is not touched (the nudge is computed only for the macOS sizes). line-scale.mjs now compares each fixed control's pixels between the two settings (shots of the control, diffed), so that 'did not move and did not go soft' is read from the pixels, not from layout numbers.
  - Full run on the remote machine: 20261218-231103-55b6. The full scan takes about 15 minutes, so it is behind --measure; the workflow's pictures job runs only the switch check and the pictures.
  - Workflow run started with the macOS job ('ci macos'), for the default-unchanged proof.
  - Heights from the first scan (lowest text, pt higher under macOS):
  - Code examples / Overview 185, Icons:
  - folder and share 95, the Tasks prototype 70, Icon twins 47, Materials 41, Type / Text 34, Menu:
  - submenu 32, Desktop: system change overlay 31, Text:
  - inline runs 30, Type specimen 26, Colors 23, Table 23, Sidebar:
  - scroll fade 22, the code examples 17 to 22, Control sizes 17, Text area:
  - growing 17, Messages 17, Select:
  - open 16, Files 11, Tooltip 8, Popover 5, Dialog:
  - destructive 5, Code view 4. The full list is in the run's log.
- 2026-12-18T23:28Z Pixel comparison of the fixed controls (remote run 20261218-231103-55b6, 719 s, Foundations/Layout, Components, Patterns and Prototypes entries, up to 4 controls of each role, both settings, scales 1 and 2).
  - Real text moves under macOS's scale:
  - the table header at scale 1 (it lowered its 12 pt title with its own pt-px, so the half point it now sits on rounded a pixel down), and the code view's small copy button at scale 1 (the button sits on a half point there, so small's 0.5 lower rounded the other way).
  - Other differences were not the text: menus, the select's list and the toolbar's segments differ by at most 3 levels (the translucent backdrop behind them moved), and the dialog's buttons moved because the centered dialog changed height by a fraction.
  - Fix: under macOS the label's lower per size is the middle of the range that keeps the text on its old device pixel at scales 1 and 2,
  - with the control on a whole or a half point (computed from the renderer's two roundings: small 0.375, regular 0.125, large -0.125; T207's fieldInset takes -0.125 for the 17 pt field line, the same number).
  - The table header uses the small size's labelStyle. The script now sorts each difference: text, off-grid (moved with its container) or backdrop.
  - Rerun: 20261218-232507-fedd. Workflow run 50408105912 on b580b3e7 (switch at its default) passed, arm64 and the macOS compile.
  - Its 586 pictures are byte-identical to main's latest green run (50407233740).
  - Main's 88 others are the app grid launcher entries, which landed after the branch was cut, so main is merged in (0b81f6f6) and the run on the merge is the proof.
- 2026-12-18T23:49Z Result. Remote run 20261218-232507-fedd (pixel comparison, 139 entries x scales 1 and 2): every fixed control that stayed in place draws identically under both line scales.
  - That covers buttons of all three sizes, segments, menu rows, select options, table rows and headers, sidebar rows, tooltips and fields. 38 differ only by their translucent backdrop (at most 3 levels).
  - 8 moved with their container: the dialogs' buttons and field, because the centered dialog is 3.5 to 5.5 pt shorter, so at scale 1 they land on a half point; the new-task title field (half a point);
  - the magnified caret field, which is flowing text. None has its text moved within it.
  - The switch check passes: ours 16/18/20, macOS 15/16/17, back to ours.
  - Workflow run 50410541173 on 0b81f6f6 (main merged; switch at its default) passed: build, unit and pictures, conformance, both behaviour shards, the macOS compile.
  - Its 702 pictures are byte-identical (SHA-256) to main's run 50409206757 on e7848ce9, the kit content of the merge base. 150 new pictures in line-scale/.
  - Pictures looked at, light and dark: Tasks, Messages, Dialog. Under macOS the text is tighter as expected.
  - The Tasks detail is about 50 pt shorter, and the window's title and subtitle nearly touch.
  - Tasks app (not built): it would need LineScaleContext at its root, a request({op:'lines'}) when the setting changes, and a place for the toggle.
  - The VM keeps ~/rouge-test/t212 (1.2 MB: lines.swift, the lines binary, lines.out, Inter.ttf, FiraCode-VF.ttf). Work finished on kit/t212 (7e832ab0); ready for review.
- 2026-12-19T00:00Z Landed on main as fa4e2897 (branch run 50410541173 read: 8 jobs green with the macOS compile; the commit after it changes only the measuring script; merged tree type-checked, structure and the line-scale unit test 5/5).
  - The owner's canvas and Tasks app stopped, the Mac module rebuilt (314 s), both reopened in the background;
  - the canvas is healthy (202 entries) and its toolbar's tree holds the radio group 'Line heights' with 'Ours' checked.
  - Default unchanged on the Mac, by the coordinator: all 202 entries rendered before and after at scale 1, light and dark, 604 of 606 pictures and trees identical (the two that differ are the motion loops entry, which moves).
  - The coordinator did not flip the owner's switch. The canvas now also records the stage's scroll offsets (build/scroll/rec-57.jsonl), for T220.
- 2026-12-19T00:00Z checked: macOS's line height measured for Inter at every size we use (the macOS test VM's AppKit, as T181 did for 12, 13 and 14), and the scale written down beside ours
- 2026-12-19T00:00Z checked: A switch in the canvas that flips all text between the two scales, live; fixed-height controls keep their height and their text does not go soft or move by a half pixel at scale 1;
  - the list of what changes height
- 2026-12-19T00:00Z asked: Which line heights do we keep? The canvas toolbar now has 'Line heights: Ours / macOS' beside Appearance: it flips every text in every entry live, so you can compare any screen.
  - Ours is 12/16, 13/18, 14/20, 16/24, 20/28; macOS's for the same sizes of our font is 12/15, 13/16, 14/17, 16/20, 20/24.
  - Under macOS's, fixed-height controls keep their height and their text stays on the same pixels;
  - flowing text gets tighter (the Tasks prototype is 70 pt shorter, Messages 17, a dialog 5; in Tasks the window's title and its subtitle nearly touch).
  - Text inputs and text areas already move to the font's own line in T207, whatever you answer here.
  - (1: Keep ours everywhere (inputs excepted, T207); 2: macOS's everywhere; 3: macOS's for controls and dense lists, ours for flowing text (say where in a note))
- 2026-12-19T00:03Z answered: option 2 (macOS's everywhere); Given in conversation with the coordinator, 2026-12-18: "Yeah the new line heights are good. We'll need indeed to tweak the window header." Recorded as D98.
- 2026-12-19T00:03Z The owner chose macOS's line heights everywhere (D98, decisions/D098-text-lines-as-tall-as-macos.md; spec 13 and the tracker updated).
  - Next, by the same agent on a new branch: the tokens and the control scale take the new numbers as the default, the switch and the core's mapping are removed, and candidates for a window's title and subtitle under the new lines are shown in a compare entry.
- 2026-12-19T00:05Z Next stage (D98): branch kit/t212b from origin/main. Part A: macOS's lines become the tokens' and the control scale's own numbers, and the switch machinery goes.
  - Part B: window header candidates. Proof method: entry-hashes.mjs hashes a picture of every entry (light and dark, scales 1 and 2).
  - Baseline: main with --lines macos, remote run 20261219-000504-ba93. The same script runs on the branch without the switch.
- 2026-12-19T00:11Z kit/t212b: efa8ffbb makes macOS's lines the scale's own numbers. Tokens: text-xs 13/16, sm 14/17, base 16/20, lg 18/21, xl 20/24; code 12/15 and 13/16.
  - Control scale: 12/15, 13/16, 14/17, with lower 0.375, 0.125, -0.125 as its own numbers. Every absolute line in kit/ goes to macOS's for its size, as the switch drew it.
  - List and table 12 pt rows: 16 -> 15. Badges at 11 pt: 16 -> 14. Toolbar subtitles: 12/16 -> 15, 11/16 -> 14. Files' small text: 16 -> 15. Tasks' list: 13/18 -> 16, 12/16 -> 15. Launcher field: 22/28 -> 26. Launcher's section label: 13/24 -> the token's 16 (that line was a layout device; flagged).
  - Lock screen: name 22/28 -> 26, clock 128/136 -> 155 and 96/104 -> 116, day 24/32 -> 29 and 20/28 -> 24, avatar initials size*1.2 -> macOS's (59/44/33/25/16).
  - Removed: the core's LineScale and its mapping, the lines request, LineScaleContext and macosLineHeight, the canvas control and stage --lines, line-scale.mjs and its stage,
  - and their docs. line-heights.test.mjs holds the theme's tokens and the control scale to the measured AppKit table. cap-centring.mjs keeps holding the labels on the controls' center at scales 1 and 2. 6ac97ae2 (Part B):
  - ToolbarTitle gains a trial 'spacing' prop and a compare entry 'Toolbar title:
  - under macOS's lines (compare)': today's pair;
  - A, the gap restored (13 over 13, subtitle margin -2); B, macOS's pair (13 over 11, margin -1.5);
  - C, the pair on its earlier 18 pt lines. The default is untouched.
  - Remote run 20261219-001115-9c44: typecheck, unit tests, the candidates' measure, the desktop behaviour part, then the entry hashes.
  - It is queued behind other agents' jobs on the remote machine (2 slots); the baseline run is in one of them.
- 2026-12-19T00:25Z The owner, 2026-12-18, in conversation: "Also, no need to keep the line height toggle."
  - Confirms the stage in progress on kit/t212b: macOS's lines become the only ones and the switch (the toolbar control, the request, the context) is removed.
- 2026-12-19T00:26Z Merged origin/main (T207 at ad772754, the combined launcher) into kit/t212b as 79e5645d.
  - One rule for labels and fields: under D98 a field's line is the size's line (15/16/17, the font's own), so fieldLine goes. fieldInset centers the line and moves it by the size's lower, as labelStyle does.
  - T207's eighth-of-a-point nudge is now the large size's lower (-0.125).
  - On main with the switch on macOS, fieldInset gave the same numbers (small pt 1.875, regular 3.125, large 4.375): the same fieldLine, the same lower values, no nudge. caret_height.py now reads line and the negative lower;
  - its number parser dropped the sign before.
  - Audit of every text in every entry (remote 20261219-002427-054a, before the merge): every line is macOS's for its size, or a kept ratio (text-4xl 36/40, and candidate C's deliberate 18 pt lines).
  - First identity run against main at fa4e2897 with the switch on macOS: 189 of 198 entries draw identically at both scales. Differences: the two motion loops (Layout, Loops; they change with time);
  - Control sizes and the type specimen, whose text prints the scale's numbers (13/18 -> 13/16, '18 px lines' -> '16 px lines'); the lock screen compare (to read against the new baseline).
  - Toolbar title candidates measured (scale 1 / 2): today, ink gap 1.0 / 1.5, centered 0.5 / 0.0. A, gap restored: 3.0 / 3.5, the same as before D98, centered 0.5 / 0.0.
  - B, 13 over 11 with the same 2 pt margin: 3.0 / 3.5, centered 0.5 / 0.25. C, the earlier 18 pt lines: 3.0 / 3.5, centered 0.5 / 0.0.
  - The behaviour check toolbar.title-gap now holds today's 2 pt until the owner picks.
  - New identity runs: baseline main ad772754 with the switch on macOS (20261219-002601-85b8); branch at 79e5645d (20261219-002605-8087).
- 2026-12-19T00:40Z Identity proof against main at ad772754 with the switch on macOS (baseline remote 20261219-002601-85b8; branch at 79e5645d, 20261219-002605-8087).
  - 211 entries at scales 1 and 2, light and dark in each picture: 422 pictures, 409 identical.
  - The 13 that differ, each with its reason: (a) the motion entries Layout, Loops, Popup in and out and Springs at one scale or both.
  - Taken twice in one run (20261219-003611-f1a7), Loops and Springs differ from themselves, and Layout and Popup differ only between runs:
  - timing. (b) Lock screen (compare) is a live entry and differs from itself between two pictures in one run. (c) Control sizes prints the scale's numbers ('13/18' -> '13/16': it reads SCALE).
  - The type specimen's sentence says '16 px lines'. (d) 'Text area: line height, before and now' (T207's compare): its Before side read SCALE.line, which is now the new line, so it now carries the earlier lines (16/18/20) explicitly;
  - a difference on purpose.
  - The lock screen's miniature field is large: main's default (T207's nudge) and the one rule give it the same numbers (line 17, top 4.375, bottom 4.625), so it does not move again.
  - Branch: typecheck and the components' unit tests pass. Workflow run started with the macOS job (ci macos) on 6b5339ad.
- 2026-12-19T00:58Z Workflow run 50419264180 on 6b5339ad failed on two checks, both reading the new lines; the drawing is unchanged from the switch.
  - (1) cap-centring at scale 1, small and regular: the check read measure's laid-out baseline, the text box's unrounded top plus an offset the renderer rounds.
  - The renderer draws from the box top rounded to the device pixel (half up).
  - Drawn cap centers are now read through measure's new drawnBaseline (documented in docs/canvas-control.md): regular +0.27, large -0.09 at scale 1, within tolerance.
  - Small at scale 1 is +0.64, the same pixel as before D98 (pictures identical); the layout number hid it before.
  - A whole pixel allows only +0.64 or -0.36, and -0.36 would put it 0.37 high at scale 2, so it is KNOWN at 0.65 for every small control, as T207 had it for the small field.
  - (2) inline-text focus-ring-per-line: on 17 pt lines the rings around a wrapped link's two lines now touch, sharing an edge, so the 'two bands with clear rows between' test saw one band.
  - It now counts rings by their horizontal edges. The touching rings are a look to show the owner.
  - The temporary scripts (entry-hashes, toolbar-spacing) are removed; they stay in history at 6b5339ad. Run 50421925411 on ea704a72.
- 2026-12-19T01:51Z blur-scroll.changes failed on 27b96b21, and again on a rerun. Remote, side by side: main at ad772754 passes it by one color level (148 at scroll 0 against 149 at 20).
  - The branch gives 149 at both. At 0 and 20 pt the bar sees only stripes and the checker, which average to the same gray; every per-place check passes with a 0/255 difference on both trees.
  - The test is fragile, not the blur. The second place is now 60 pt (checker and text) in the test and in the entry's knob; the knob defaults to the end, so the entry's picture is unchanged.
  - Remote check 20261219-015123-be03; workflow run on 392327f5.
- 2026-12-19T02:05Z Merged origin/main again (T225, T223, T094, the renderer's pin) as 9fb0ac64. One conflict, components/index.ts: the commands package's shortcut exports kept, the switch's exports dropped.
  - Main's new files bring no absolute lines of their own.
  - Identity against main at ea882f13 with the switch on macOS (remote 20261219-015347-2a0e; branch 20261219-015349-213b): 222 entries at 2 scales (444 pictures), 433 identical, including the eight T225 entries, the two T223 lock screen entries and the T094 pages.
  - The 11 that differ are the explained ones: the motion entries (timing), Control sizes and the specimen (the printed numbers), and the text area's before-and-now (the earlier lines on purpose).
  - The audit flags only that entry's Before lines (text-4xl and candidate C as before). blur-scroll on the branch passes with six different means (remote 20261219-015123-be03).
  - Workflow run on 9fb0ac64 in progress.
- 2026-12-19T02:13Z Workflow run 50428158881 on 9fb0ac64 (arm64, macOS job): build, macOS compile, unit and pictures, both behaviour shards and the behaviour roll-up pass.
  - Conformance fails one check, first-frame.entries on 'Lock screen: A, B and C over each background (compare)' (frames still changing at 350 ms).
  - That entry came with T223, and main's own run on T223 (50424148142, e7b0d3e8) fails the same check on the same entry on arm64 and x86_64; main's run on ea882f13 was still in progress.
  - Not this branch's: the entry draws the same as on main. kit/t212b is ready for review at 9fb0ac64.
  - Looks for the owner, pictures in that run's kit-pictures-ARM64: the small controls' cap height at scale 1 (scale-1/foundations-layout--control-sizes.*.png; 0.63 pt low, as before D98);
  - the touching focus rings on a wrapped link (scale-1 and scale-2/components-text--text-inline-runs.*.png);
  - the toolbar title candidates (scale-1/patterns-toolbar--toolbar-title-under-macos-s-lines-compare.*.png).
- 2026-12-19T02:17Z The second stage landed on main as bf935292:
  - macOS's lines are the scale and the switch is gone (branch run 50428158881 read: everything green but one conformance check, first-frame on the lock screen's backgrounds grid, which fails the same way on main since the dust landed and is being fixed under T226's rule for scenes without a real GPU; not this branch's).
  - The agent's identity proof against main with the switch on macOS: 433 of 444 pictures identical, the 11 explained. Merged tree type-checked, structure and style tests 10/10.
  - Mac module rebuilt (67 s), the owner's canvas and Tasks app reopened (healthy, 227 entries; the toolbar no longer holds the line heights control; recording rec-62).
  - On the Mac 48 of 452 pictures equal the ones from before, as expected when every line changes.
  - The coordinator looked at the header candidates entry and at the inline runs (the two rings of a wrapped link now touch). D62's record carries a refinement pointing at D98.
  - The header's question is in the owner's inbox.
- 2026-12-19T02:17Z asked: macOS's line heights are now the only ones (the toggle is gone from the canvas toolbar), live in your canvas and the Tasks app.
  - As you said, the window header needs a tweak: under the shorter lines the title and the subtitle nearly touch (1 pt of clear space; it was 3).
  - Patterns / Toolbar, 'Toolbar title: under macOS's lines (compare)' shows today's and three candidates.
  - A: the gap restored (13 over 13 pt, the subtitle 2 pt lower: the spacing you approved before, both on macOS's lines). B: macOS's own pair, a 13 pt title over an 11 pt subtitle, the same gap.
  - C: the pair back on its earlier 18 pt lines (draws like A, but is an exception to the new rule). The agent's pick is A.
  - Also to look at, no answer needed unless it bothers you: on a link that wraps, the keyboard focus rings of its two lines now touch (Components / Text, 'inline runs').
  - (1: A: the gap restored, both lines 13 pt; 2: B: macOS's pair, 13 over 11 pt; 3: Leave the header as it is today)
- 2026-12-21T02:07Z reworded: macOS's line heights are now the only ones (the toggle is gone from the canvas toolbar), live in your canvas and the Tasks app.
  - As you said, the window header needs a tweak: under the shorter lines the title and the subtitle nearly touch (1 pt of clear space; it was 3).
  - Patterns / Toolbar, 'Toolbar title: under macOS's lines (compare)' shows today's and three candidates.
  - A: the gap restored (13 over 13 pt, the subtitle 2 pt lower: the spacing you approved before, both on macOS's lines). B: macOS's own pair, a 13 pt title over an 11 pt subtitle, the same gap.
  - C: the pair back on its earlier 18 pt lines (draws like A, but is an exception to the new rule). The agent's pick is A.
  - Also to look at, no answer needed unless it bothers you: on a link that wraps, the keyboard focus rings of its two lines now touch (Components / Text, 'inline runs').
  - (1: A: the gap restored, both lines 13 pt; 2: B: macOS's pair, 13 over 11 pt; 3: Leave the header as it is today)
- 2026-12-21T02:43Z reworded: The window header's title and subtitle: twelve options are in your canvas, as you asked (more space, and a smaller subtitle).
  - Patterns / Toolbar, 'Toolbar title: gap and subtitle size (options)'. Across: the space between the title and the subtitle, from today's 2.5 pt to 4.5, 5.5 and 6.5 pt.
  - Down: the subtitle at 13 pt (today), 12 pt and 11 pt (macOS's size). Each cell has a name (B3 is a 12 pt subtitle 5.5 pt under the title).
  - Pick one below, or write any cell's name. My pick is B2: a little more space and a slightly smaller subtitle; the 11 pt one reads as fine print beside a 13 pt title.
  - The earlier entry ('Toolbar title: under macOS's lines (compare)') showed A2 and C2 of this grid and is superseded by it.
  - (1: B2: subtitle 12 pt, 4.5 pt under the title; 2: B3: subtitle 12 pt, 5.5 pt under the title; 3: C2: subtitle 11 pt (macOS), 4.5 pt under the title; 4: A2: subtitle stays 13 pt, 4.5 pt under the title)
- 2026-12-21T02:43Z Owner, 2026-12-21: 'On the standard app window, the title and subtitle are too close (Like Tasks and X tasks).
  - Let's add a little bit of space, and maybe try with the subtitle between a little smaller. Give me a canvas with options.'
  - Built: a canvas entry with twelve options on one window bar, four gaps (the distance from the title's baseline to the subtitle's capitals: 2.5 pt today, 4.5, 5.5, 6.5) by three subtitle sizes (13, 12, 11 pt), through a trial top margin on the title's subtitle;
  - nothing changes by default. Rendered off screen and read; in the owner's canvas, reopened (242 entries, every file loaded).
  - On branch kit/t212-title-gaps (961eb982, run 50716145716).
- 2026-12-21T02:46Z answered: option 3 (C2: subtitle 11 pt (macOS), 4.5 pt under the title);
  - For the previous question of the multi-line link focus: would it be tricky to merge the area when there's overlap so that it's just one big area?
- 2026-12-21T03:08Z checked: The owner's choice; the chosen scale the default, in the tokens, the docs and D62
- 2026-12-21T03:08Z done

## Result

The owner chose C2: the subtitle at 11 pt, 4 pt from the title's baseline to its capitals (measured from the pixels; macOS's own pair).

On main as 92157d85 (branch run 50716768649 green on arm64); the trial entries and props are removed.
