---
id: T207
title: Text selection over several lines: how macOS does it, and options
status: done
owner: selection agent
area: kit
created: 2026-12-18
updated: 2026-12-22T11:19Z
---

## Goal

The owner, 2026-12-18, on the change of T181: "You've fixed the text selection height so that it matches the cursor, but now multi line selection looks weird. I explicitely called that out.

Can you first analyze how macOS does it (cursor size vs selection size vs. multiple selection) and present options? Also, is it a line height problem?"

Analysis first, options to the owner, then the chosen one built.

## Choice

A selection over several lines is now one shape, as you asked: rounded only at its first and last lines, and every line but the last runs to the edge.

To try: Components / Text area / "Text area: selection over several lines".

Two cases to confirm:

- one whole line selected with its line break runs to the edge
- two selections that do not touch are two shapes, each with four rounded corners

1. Right as it is
2. Change something (say what)

Lean: 1

## Answer

- 2026-12-22T09:02Z option 2: Change something (say what); Let's not round text selection. (Said to the coordinator in chat, 2026-12-22.)

## Done when

- [x] The analysis and the options given to the owner (macOS: caret, highlight and line are one height on every line; ours: a 16 pt caret on 18 pt lines)
- [x] The owner's choice built, shown first as a compare in the canvas if it changes what they have seen, and proven on main's run

## Log

- 2026-12-18T22:25Z started
- 2026-12-18T22:25Z Analysis, from T181's measurements in the macOS test VM (kit/docs/caret.md, 'Selection'): in AppKit the caret, a line's highlight and the line itself are one height, always.
  - A field or a text view at the font's own line height: 13 above and 3 below the baseline for 13 pt, 16 pt, for all three.
  - A text view with 18 pt lines: the caret is 18 pt too (15 above, 3 below), and every line's highlight is 18. Several lines: equal bands, one rectangle for the middle lines, no gap, and a line whose selection goes on past its end is highlighted to the container's edge.
  - Ours since T181: a 16 pt caret on 18 pt lines;
  - the first selected line's highlight is 16 pt and each later one 18 pt (its own 16 plus the 2 pt above it), so the bands are unequal and the text sits at the bottom of each later band;
  - each line's highlight is a rounded rectangle, which leaves notches where two meet; and a highlight ends at the line's last character.
  - So yes, it is a line height matter: macOS has nothing left over between caret and line, we have 2 pt. Options put to the owner: (1) the caret as tall as the line, as AppKit at that line height;
  - (2) text areas at the font's own 16 pt line;
  - (3) keep caret and lines, highlight the whole line box once a selection spans lines; and, with any of them, square joins and highlighting to the edge.
- 2026-12-18T22:25Z checked: The analysis and the options given to the owner (macOS: caret, highlight and line are one height on every line; ours: a 16 pt caret on 18 pt lines)
- 2026-12-18T22:35Z The owner, 2026-12-18, on the options: "Yes so I think we need to match carret + selection + line height.
  - The question then is whether we should lower the line height on inputs, including textareas, right? Let's try it and see how it feels."
  - Given to an agent on kit/t207: a field's line becomes the font's own (15, 16, 17 pt for 12, 13, 14 pt text), in text inputs and text areas only; single-line fields must not move at rest;
  - a compare of 13 on 18 against 13 on 16 in the fields entry.
- 2026-12-18T22:35Z assigned: selection agent
- 2026-12-18T22:40Z Started (selection agent). Branch kit/t207. A field's line goes in the control scale as fieldLine (15, 16, 17 pt at 12, 13, 14 pt text);
  - buttons, labels and menus keep line. caret_height.py extended first, on the old line, to read each text area line's box against its caret and the selection's bands, with four- and five-line areas at small and large too;
  - remote run 20261218-224019-3d4a measures the old line at scales 1 and 2 before the change.
- 2026-12-18T22:42Z Change of plan from the owner (via the coordinator): 'Could we match the macOS line heights at a same given font size?' and 'ANd revert the carret/selection changes, so that they again match line height.'
  - Now: fields' line 15/16/17 (scale fieldLine, kept);
  - in kit, the caret is again the line box (T048's baseline hanging off) and a line's highlight is again its line box (selection_follows no longer asked for);
  - renderer untouched. caret_height.py to hold caret and highlight against the line box.
- 2026-12-18T22:42Z The owner, 2026-12-18, after the table of our line heights against macOS: "Could we match the macOS line heights at a same given font size?" and "ANd revert the carret/selection changes, so that they again match line height."
  - So the caret and the highlight go back to being the line box (what T048 and T181 turned on is turned off in the backend; the renderer keeps the abilities, unused), and the fields' line is the font's own.
  - The agent has the change. Matching macOS's line heights for all text is T208.
- 2026-12-18T22:43Z Built per the new plan on kit/t207 (9eaa0492, [skip ci]): scale.ts gains one field, fieldLine (small 15, regular 16, large 17); TextInput, TextArea (and so SearchField) use it;
  - --caret-extent is 1 (the whole line box; 'font' still works); the backend no longer asks for selection_follows;
  - renderer untouched. caret_height.py now judges the caret against the line box (it held it to AppKit's 12/13/14 + 3 about the baseline, within half a point, before) and gains per-line checks in four/five-line areas at all three sizes.
  - Remote run 20261218-224336-08bc measures at scales 1 and 2.
- 2026-12-18T22:51Z Measured (remote, scales 1 and 2, light and dark). Before (main): text areas fail the new checks as expected, e.g. regular 13 on 18: caret 16 pt, 1 pt below the box top and 1 above its bottom;
  - bands 7..78 against boxes 7..79 at scale 1. Fields' line 15/16/17 with the caret and highlight as the line box (9eaa0492): every text area at every size: caret on each line's box within 0.04 px, all-selected bands exactly the boxes, no unpainted or double row.
  - Single-line fields: small and regular text stays on the same pixel at both scales (baseline 15/17 px at scale 1, 29/33 at 2).
  - Large: line box 5.5..22.5 pt; the renderer rounds the text's box to the device pixel half up, so at scale 1 its baseline went from 19 to 20 px (scale 2 unchanged, 38).
  - Fix for T212 to know: scale.ts fieldInset() puts a line box that would start on a half point an eighth of a point higher (5.375), which rounds to the pixel the text had at scales 1 and 2;
  - the growing text area uses the same. Run 20261218-225103-fae6 checks it.
- 2026-12-18T22:56Z Remote run 20261218-225103-fae6 (e4c6513d): typecheck clean, style-rules test pass, kit-core caret test 3/3, caret part 0 failures at scale 1 and 0 at scale 2 (136 PASS lines).
  - Large text input with fieldInset: baseline 19 px at scale 1 and 38 at scale 2, as on main;
  - its line box 5.375..22.375 pt, so its caret's ends fall between pixels (5.38..22.38 px at 1, 10.75..44.75 at 2) while the highlight's rows are whole.
  - Small and regular inputs: caret = line box on whole pixels at both scales. Pushing for a workflow run.
- 2026-12-18T22:56Z Workflow run 50405908488 on kit/t207 at d18e9290 (started by hand: the earlier pushes were marked [skip ci]); arm64 and the macOS job.
- 2026-12-18T23:15Z Run 50405908488 (d18e9290): build, macOS, conformance, behaviour-2 green;
  - failed: messages.field-grows/-again/caret-in-view (the checks assumed an 18 pt line: now read fieldLine),
  - and cap-centring @1 size-small-field +0.63 pt (the canvas's laid-out baseline was 90.5, between pixels, and read +0.13; with the 15 pt line it is 91, the pixel the text was always drawn on: the pictures are identical; held as KNOWN with that reason).
  - Pictures against main's run 50404873890 (same kit tree): 32 of 586 differ, all holding a text area (text area entries, the text caret entry, the focus ring entry, Tasks' new-task dialog, choice and question panels);
  - every single-line field picture is byte-identical; Messages unchanged at rest.
  - Selections over several lines looked at magnified: equal bands that touch. Fixes pushed as 565381aa.
- 2026-12-18T23:35Z Run 50408768292 (565381aa): build, macOS, conformance, behaviour-1 and -2 green (messages checks pass with fieldLine);
  - unit-pictures failed only on the structure test (caret test app's Constants section after Props); cap-centring 44 measured, 0 failures.
  - Fixed in 05cb3a6b, pushed; its run is the one to land on.
- 2026-12-18T23:36Z Merged origin/main (with a4d5aa6b's onEmptyArrow in textInput.tsx and the four exploration entries) into kit/t207 as e532b994, no conflict; pushed.
  - Its run (replacing 05cb3a6b's) is the one to land on.
- 2026-12-18T23:56Z Run 50411550668 on the merge e532b994: all 8 arm64 jobs and macOS green.
  - Then main gained T212 (fa4e2897, macOS line heights as a canvas switch), which conflicted in scale.ts (both added after controlStyle: fieldInset here, labelStyle's raise there): kept both;
  - under T212's macOS lines a field's metrics give the same padding as T212's own (its MACOS_LOWER never puts a field line on a half point, so fieldInset's nudge does not apply).
  - Merged as b0918c0f and pushed; its run is the one to land on.
- 2026-12-19T00:17Z Final run 50414166278 on b0918c0f (the branch merged with main at fa4e2897, T212 and the lock screen's a4d5aa6b included): all arm64 jobs and macOS green.
  - Pictures against main's run 50411385555 (a4d5aa6b):
  - every picture of a single-line field at rest is identical (text inputs, search fields, toolbars, sidebar filters, Messages, the notification's reply field, app grid, lock screen), except three explained:
  - the quick launcher compare (its focused field's caret, now the line box: a 2 px column, 8 px at scale 1, 28 at 2)
  - and the lock screen compare at scale 1 (the 'Password' placeholder in its nine miniatures, drawn at about 0.4 of size, moves by under a pixel: 5 rows of each, at most 83 levels; the full-size lock screen entry is identical).
  - The rest that changed hold a text area (text area entries, text caret, focus ring, Tasks' dialog and panels). Done on the branch; ready for the coordinator.
- 2026-12-19T00:23Z Landed on main as ad772754 (branch run 50414166278 read: 7 arm64 jobs and the macOS compile green; merged tree type-checked, structure and style tests 10/10).
  - Mac module rebuilt (96 s) and the owner's canvas and Tasks app reopened (healthy, 215 entries; recording rec-58). All 214 entries rendered on the Mac before and after: 404 of 428 pictures identical;
  - what differs is what holds a text area or a focused field's caret (text area entries, text caret, focus ring, the Tasks dialogs and panels, the two launcher compare entries' carets, the lock screen's miniatures) and the motion loops.
  - The coordinator looked at the compare entry (old and new line at the three sizes) and at the Tasks new-task dialog (Goal area shorter, dialog still centered, labels aligned).
  - Question to the owner in the inbox.
- 2026-12-19T00:23Z asked: Text inputs and text areas now set their text on the font's own line (12 on 15, 13 on 16, 14 on 17, as macOS at the same size), and the caret and the selection are the line box again, so the three are one height.
  - It is live in your canvas and in the Tasks app. To see it: Components / Text area, 'Text area: line height, before and now' (click a field, Command-A), and any text area (the Tasks new-task Goal).
  - Single-line fields kept their heights; text areas got a little shorter (three lines: 68 to 62 pt).
  - Two differences from macOS remain and are not built: a selection over several lines has rounded corners on every line (macOS squares the joins), and a selected line's highlight stops at its last character (macOS runs it to the field's edge).
  - (1: Good as it is; 2: Good, and also square the joins and run the highlight to the edge as macOS; 3: The lines in text areas are too tight: go back to the taller line there, single-line fields as now)
- 2026-12-19T00:51Z Main's run 50417256922 on ad772754 read: 12 jobs green (arm64 and x86_64 build, unit and pictures, conformance, both behaviour shards, the shard check, the macOS compile).
  - It also covers the combined launcher (2f90fa1c), whose own main run was replaced by this one.
- 2026-12-21T02:07Z reworded: Text inputs and text areas now set their text on the font's own line (12 on 15, 13 on 16, 14 on 17, as macOS at the same size), and the caret and the selection are the line box again, so the three are one height.
  - It is live in your canvas and in the Tasks app. To see it: Components / Text area, 'Text area: line height, before and now' (click a field, Command-A), and any text area (the Tasks new-task Goal).
  - Single-line fields kept their heights; text areas got a little shorter (three lines: 68 to 62 pt).
  - Two differences from macOS remain and are not built: a selection over several lines has rounded corners on every line (macOS squares the joins), and a selected line's highlight stops at its last character (macOS runs it to the field's edge).
  - (1: Good as it is; 2: Good, and also square the joins and run the highlight to the edge as macOS; 3: The lines in text areas are too tight: go back to the taller line there, single-line fields as now)
- 2026-12-21T02:35Z answered: Round only at first and last line. Extend hightlights to end of line.
- 2026-12-21T02:36Z started: The owner's answer: round only at the first and last line, and extend highlights to the end of the line. Built as the default, since asked directly.
- 2026-12-21T02:36Z The coordinator's reading of the answer, to be confirmed by the owner on the result: a selection over several lines is one shape, with rounded corners only at its outer ends (the top of its first line, the bottom of its last) and square joins between lines;
  - every line of the selection but the last runs its highlight to the field's edge, an empty line included; the last line stops at the last selected character;
  - a selection within one line keeps its four rounded corners.
- 2026-12-21T02:39Z Building the owner's choice (agent). Where the highlight is drawn: in the renderer.
  - A field's selection (text inputs, text areas, every multi-line editable field) is runtime/selection/selectable/runs.rs push_field_selection, called from runtime/paint/content/text/field.rs: one rounded rect (radius 2 pt) per box that range_boxes gives, a line break shown as a space's width.
  - Selectable read-only text (select-text, inline-text paragraphs) is a different function, push_selection, which joins words flowed as separate texts (extend_run) and only falls back to push_field_selection for multi-column text;
  - the code view is not selectable at all (codeView.tsx).
  - So: the change goes in push_field_selection behind an opt-in CaretStyle setting (beside T181's selection_follows; off by default, the backend turns it on for every field);
  - selectable read-only text is left as it is and reported. Patch worked on in a clone of the fork under the worktree's gitignored build/t207/.
- 2026-12-21T02:53Z Checks first: packages/components/test/selection_shape.py (new, in the caret part; its app test/app/selection.tsx):
  - text areas of three lines with a selection from mid-line to mid-line over three lines, over a blank line, within one line, in right-to-left paragraphs, over a paragraph that wraps onto three rows, and Select All over text ending in a line break.
  - Read from inspect-interface pictures: each line's highlight ends on glyph-free rows, the outer corners' and the joins' pixels, and every pixel across each join.
  - Seen failing on the current build on the remote machine (run 20261221-024606-c2fd), scale 1 and 2, light and dark: 10 of 12 fail at each scale (every multi-line case: first line not to the edge, middle line stops at its text, joins rounded);
  - the one-line case passes, as it must.
- 2026-12-21T03:14Z Renderer patch written: CaretStyle::selection_one_shape (opt-in, off by default), in push_field_selection:
  - lines the selection runs past the end of go to the text's edge on the side they end (left for right-to-left paragraphs), lines after the first from the edge they start on,
  - only the outer corners rounded (a box's top corners when nothing on the line above meets it, bottom ones likewise), joins square. kit/patches/rune/proposed/selection-one-shape.patch (format-patch against the pin 51400f37), note in kit/patches/rune/README.md;
  - backend asks for it in paint::caret_style.
  - Proved on the remote machine with an uncommitted override (the fork's pin plus the patch, as a local git source in the run's container): run 20261221-030633-9004, selection_shape.py 0 failures at scale 1 and 2, light and dark (12 cases each);
  - caret_height.py 0 failures at both scales (run 20261221-025537-0093);
  - the one-line selection's pictures byte-identical to the run before the change (sha1 e733e9a4, db02ac18 at scale 1; aae2475d, 86ee0669 at scale 2).
  - Selectable read-only text (push_selection) is a separate function and stays as it was. Canvas entry 'Text area: selection over several lines' added; docs/caret.md updated.
  - The branch does not build until the pin moves: waiting on the coordinator to push the patch to the fork.
- 2026-12-21T03:23Z Ready for the coordinator: the patch kit/patches/rune/proposed/selection-one-shape.patch (16.8 KB, one commit on the pin 51400f37: 5 files, 133 lines in, 10 out) to review and push to the fork;
  - then the twelve pin lines and cargo update -p rune on kit/t207-selection (f8a8cde4), whose backend already asks for the setting and so does not build before the pin.
  - Canvas entry 'Text area: selection over several lines' rendered on the remote machine with the patch (0 failed, light and dark); typecheck and the structure and style-rules tests pass (10/10).
  - No workflow run yet: CI cannot build the branch until the pin moves.
  - Questions for the owner noted in the report: a line whose break is selected runs to the edge (Select All over a trailing break, and one whole line with its break), and two lines that do not meet are two shapes, each with four rounded corners.
- 2026-12-21T03:24Z The renderer patch (CaretStyle::selection_one_shape, opt-in, 5 files, +133 -10) was read by the coordinator and is on the fork as 64c5dbfc, tag pin-2026-12-21b, on 51400f37.
  - A tag pin-2026-12-21a was pushed by the coordinator's mistake on the old tip (a failed apply was not noticed before tagging); it is left in place, since pushed tags are not moved, and is not used.
  - The agent moves the pin on kit/t207-selection and pushes for the workflow run;
  - shown on the remote machine before: 10 of 12 checks failing at the old pin, none with the patch, the one-line pictures byte-identical.
- 2026-12-21T03:25Z Coordinator pushed the patch to the fork (64c5dbfc, tag pin-2026-12-21b).
  - On kit/t207-selection: merged main, pin moved to 64c5dbfc (twelve lines; Cargo.lock's 34 source lines moved to the new revision, nothing else changed: the patch touches no manifest), the patch note now 'in the pin', proposed/selection-one-shape.patch removed.
  - Added: a check of one whole line selected with its break (s-line: to the edge, four rounded corners) and of two lines whose parts do not meet (s-apart: two shapes, four rounded corners each), and that case in the canvas entry.
  - Pushed 7a8fd291 without skip: workflow run 50721069752; a remote run of the new checks at scale 1 and 2 beside it (20261221-032536-7f1a).
- 2026-12-21T03:52Z Run 50721069752 on 7a8fd291 (pin 64c5dbfc): every arm64 job and the macOS compile green;
  - x86_64 build, unit-pictures, conformance and behaviour-1 green, behaviour-2 (x86_64) still running when read. selection_shape.py in behaviour-2 (arm64): 16 PASS, 0 FAIL (8 cases, light and dark, scale 1).
  - Remote run 20261221-032536-7f1a on the pinned build: 0 failures at scale 1 and 2. Pictures against main's run 50719030714 (92157d85): 866 of 866 common pictures byte-identical;
  - the only new ones are the four of 'Text area: selection over several lines' (scale 1 and 2, light and dark). Ready for the coordinator; not marked done.
- 2026-12-21T03:54Z Landed on main as 891dfa5a (signed) on run 50721069752: every arm64 job, the macOS compile and five x86_64 jobs green (the sixth x86_64 job still running when read; it does not decide a run).
  - Main's renderer pin is 64c5dbfc. 866 shared pictures unchanged; four new.
  - Not yet in the owner's canvas: the Mac module is rebuilt once, together with the scrolling change (T220), then the three points go to the owner.
- 2026-12-22T00:23Z asked: A selection over several lines is now one shape, as you asked: rounded only at its first and last lines, and every line but the last runs to the edge. To try: Components / Text area / "Text area: selection over several lines". Two cases to confirm: - one whole line selected with its line break runs to the edge - two selections that do not touch are two shapes, each with four rounded corners (1: Right as it is; 2: Change something (say what))
- 2026-12-22T09:02Z answered: option 2 (Change something (say what)); Let's not round text selection. (Said to the coordinator in chat, 2026-12-22.)
- 2026-12-22T09:02Z The owner, 2026-12-22, to the coordinator: 'Let's not round text selection.'
  - So: a selection's highlight has square corners everywhere, within one line and over several. The rest stays as built: one shape over several lines, each line run to the edge.
  - Given to an agent: the renderer's highlight radius goes to zero for fields and for selectable text, the pictures and caret.md follow, and the compare entry's note says it.
- 2026-12-22T09:04Z started
- 2026-12-22T09:07Z Where the radius lives: a 2 pt constant in the renderer, written four times
  - runs.rs push_selection and push_field_selection, positioned.rs, the paint snapshot's field.rs
  - No setting reaches it: a renderer patch is needed. Plan: one process-wide setting, default 2 pt, our backend sets 0
- 2026-12-22T09:12Z Branch kit/t207-square-selection. Renderer patch written (in a clone of the fork at pin-2026-12-22f, under the worktree's build/):
  - SelectionStyle::set_corner_radius(pt) / corner_radius(), one relaxed atomic, default 2 pt unchanged
  - read by all four places that drew 2 pt: push_field_selection, push_selection, positioned text, the frame snapshot's boxes
  - selection_shape.py now asserts square corners (1ce5c505); remote run 20261222-091241-ab86 on main's renderer, to see it fail
- 2026-12-22T09:16Z Seen failing on main's renderer (remote run 20261222-091241-ab86, 1ce5c505): 16 of 16 at scale 1 and 16 of 16 at scale 2, light and dark
  - each fails only its corner property (outer ends, one line's four, the two shapes' four); edges, joins and seams hold
- 2026-12-22T09:18Z Patch handed to the coordinator: kit/patches/rune/proposed/selection-corner-radius.patch (on pin-2026-12-22f, 4 files +32 -5), note in kit/patches/rune/README.md
  - Kit side on 21b32aef: token --selection-radius 0px, theme::selection_radius, paint::selection_look before each runtime is made; docs caret.md, changes.md, tokens.md, the compare entry's note
  - The one-shape code stays: with the default 2 pt it keeps others' joins square; its edge extension is what kit uses
  - Remote run 20261222-091729-f37c: the check on the tag plus the patch (path overrides in its container)
- 2026-12-22T09:22Z Remote 20261222-091729-f37c (tag pin-2026-12-22f + the patch): selection_shape 16 PASS, 0 FAIL at scale 1 and at scale 2, light and dark
  - Pictures looked at: the check's 2x pictures (three lines light and dark, one line, two shapes apart), every corner square
  - Coordinator pushed the patch: fork 9944ebd3, tag pin-2026-12-22g; main's pin reaches it with T457's h. Landing waits on that
- 2026-12-22T09:22Z The renderer's change is on our fork (9944ebd3, tag pin-2026-12-22g): one setting for every selection highlight's corner radius, 2 pt by default, set to 0 by our backend. Read by the coordinator before the push: 32 lines in four files.
  - The check (selection_shape, corners of eight cases, light and dark): 16 of 16 fail on main's renderer at scale 1 and at 2, on the corners alone; 16 of 16 pass with the patch (the agent's remote runs).
  - The value is a named constant on the Rust side, not a theme token: the owner's word is that selections are not rounded.
  - It lands after the macOS scrolling fix (T457), whose pin will contain this patch.
- 2026-12-22T09:26Z The coordinator looked at the check's 2x pictures from the patched build: a selection over three lines and one over a line's end and the next line. Every corner is square; each line still runs to the edge and the joins are as before.
- 2026-12-22T09:32Z Coordinator's decision: square corners are a constant of the core (theme::SELECTION_RADIUS = 0), not a token (150c30e5)
  - Pictures that change: 0 of 772 (remote 20261222-092227-807b: snapshots.sh at scale 2 with radius 0 and 2 on one patched build, sha1 compare); no canvas entry starts with a selection
  - Waiting for main's pin to reach the patch (T457's pin h) before the landing run
- 2026-12-22T09:32Z blocked: waiting for the coordinator's word that main's renderer pin holds the patch (T457 first)
- 2026-12-22T09:43Z Handed back to the coordinator before the landing run: branch kit/t207-square-selection at 150c30e5
  - Left: after main's pin holds 9944ebd3, merge main, move the patch out of proposed/ (note 'In the pin'), one unmarked commit, push with [x86_64], read the run
- 2026-12-22T10:43Z Merged kit/t347-pill-ends (cd6f209e; renderer pin-2026-12-22i, which holds the patch as 9944ebd3, tag g) and pushed 3ab3d6e6 with [x86_64]
  - Patch file moved out of proposed/, note 'In the pin'; selection_shape.py runs in part caret (parts/060-caret.sh), shard 4
- 2026-12-22T10:50Z Remote 20261222-104359-b3f4 on 3ab3d6e6 (pinned renderer i): selection_shape 16 PASS, 0 FAIL at scale 1 and at scale 2
  - Each picture's sha1 the same as in the override run before (20261222-091729-f37c): the pinned build draws exactly what was checked
- 2026-12-22T11:18Z Run 51037216132 on 3ab3d6e6 passed, 19 jobs (arm64, x86_64, macOS)
  - selection-shape: 16 PASS, 0 FAIL in behaviour-4 on arm64 and on x86_64 (scale 1); scale 2 on arm64 from the remote machine, 16 PASS
  - Pictures against T347's run 51036927004: 4 of 782 differ, all the compare entry's note text (scale 1 and 2, light and dark); no picture draws a selection
  - Ready for the coordinator to land
- 2026-12-22T11:19Z checked: The owner's choice built, shown first as a compare in the canvas if it changes what they have seen, and proven on main's run
- 2026-12-22T11:19Z done

## Result

A text selection has square corners, on main as 3842c447.

The owner, 2026-12-22: "Let's not round text selection."

A selection over several lines is one shape with square corners, its lines running to the field's edge. Read by the coordinator in the landing run (19 jobs green on both architectures, macOS's build included): the 16 selection-shape lines on each, at scale 1. At scale 2 the same 16 passed on the remote machine on arm64 (the agent's run); the workflow runs that part at scale 1 only. The coordinator looked at the pictures at scale 2 before the run.

Main's tree is the landing run's, but for three tool files no check runs.

Not covered: selectable text that is not a field has no check, since a headless session cannot select it (T181). The owner sees it in their canvas after its next rebuild.
