---
id: T016
title: Messages: a compose field that grows
status: done
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T21:28Z
---

## Goal

The compose field is single-line, so a long draft scrolls sideways. Return sends; Shift+Return makes a new line; the thread's end stays in view as the field grows.

## Done when

- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T05:51Z started
- 2026-12-17T06:10Z started
- 2026-12-17T06:10Z Rebased the compose-field work onto main (branch t016).
  - The one failing check (end in view as the field grows) came from asking the scroll from a layout callback: those run after the frame is laid out, so the list could only be re-pinned a frame later, and it was not re-pinned at all (offset stayed at the old end).
  - Trying the renderer's stick_bottom scroll for following lists, which pins the end during layout; the room it holds closes on the rows' spring, none for a following list.
  - Messages.tsx touches two lines only: the compose row aligns items to the end (the send button stays on the last line) and the field is a TextArea;
  - the coordinator will be told the lines since the prototypes' layout is held.
- 2026-12-17T06:29Z blocked: Waiting on the coordinator: keeping the thread's end in view in the frame the field grows needs the renderer (the field grows inside the renderer before any app commit; a layout callback lands a frame late at best).
  - The renderer's stick_bottom broke opening a conversation (drifts over 4 frames) and two send checks, so it was reverted.
  - Proposed: a small fork change, a scroll view at its end keeps its end when its height changes, for follow_end lists only. Asked which route.
- 2026-12-17T06:29Z For option (a), from reading the renderer: a scroll view's state follows its end through a layout change only in the Pinned mode (runtime/scroll/offset.rs, target_y and the pinned branch near line 586), which only stick_bottom viewports enter (commit/apply/scan.rs:452).
  - The smallest change is a ScrollSpec field that puts a viewport in Pinned while it is at its end, without stick_bottom's slack and growth following (scan.rs:481-499, virtual keeps and resize_proportion).
  - Not built; waiting for the coordinator's choice.
- 2026-12-17T06:30Z Coordinator chose (a): an opt-in ScrollSpec field set only for follow_end lists, the end kept in the same layout pass. Starting it on the fork's patched head.
- 2026-12-17T06:42Z Renderer commit 06ed9043a on the fork's patched head (247f801a5): El::keep_end_in_view, opt-in, a flag in ScrollEdges and a few lines in the frame's scroll step;
  - not a ScrollSpec field, because that struct is built by name in over a thousand places across the renderer's crates. Type-checked only (cargo check -p rune).
  - Kit sets it on follow_end lists in template.rs and drops the WIP's layout handler.
  - New checks on drawn frames: field grows and shrinks at the end (the gap from the last row to the field 11.0 pt in every frame, first included),
  - scrolled up (27 rows, none moved), the window 40 pt shorter and back (gap 11.0 in all 33 frames, through a test-only control in the test app that changes the frame's height).
  - Prototypes suite 53 PASS, 0 FAIL, including open-at-end-first-frame, send-adds-and-reorders and return-sends-lines. Full behaviour suite running.
- 2026-12-17T07:16Z Kit commit 95042f3 on branch t016, rebased on main e5893f5; renderer commit 06ed9043a on the fork's patched 247f801a5, patch file under the worktree's build/comp/rune-t016/.
  - Results with the patched renderer: the whole behaviour suite gave 410 PASS and 9 FAIL under load (8 lists glide-timing cases and settled.files.new-folder, none on a following list);
  - rerun alone, the lists suite gave 111 PASS and 0 FAIL, both settled scripts 33 PASS and 0 FAIL, and the prototypes suite on the rebased tree 53 PASS and 0 FAIL.
  - Baseline at main's pin with keep_end_in_view switched off: field-grows fails (gap -7 against 11), window-resizes fails (gap -29), lists.virt.rekey.glide fails there too, everything else passes.
  - Not run: conformance, style conformance, cargo tests, snapshots. The renderer's tests were not run (type-checked only).
- 2026-12-17T07:16Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T07:17Z coordinator: read the renderer patch (34 lines in four files: an opt-in flag, off by default, applied in the frame's scroll step only to a vertical viewport at rest within a point of its end; a method and not a field on the scroll settings, accepted).
  - Applied on the fork's patched head and pushed: 8816a847e, tag pin-2026-12-17c. The kit commit 95042f3 lands with the pin move once the checks on GitHub Actions are on main, as their first user.
- 2026-12-17T08:09Z CI pictures failure (Text area: growing, one-line field 0.69 pt off): the growing form padded (height - line) / 2 inside the hairlines where a text input pads (height - 2 - line) / 2, so its content box was 2 pt shorter than its line.
  - Fixed to the text input's insets (lowered where the scale says);
  - the entry gains a text input and a one-line growing area side by side at each size, and checks.mjs holds the pair's text at the same height (0.05 pt). Snapshots running.
- 2026-12-17T08:18Z coordinator: the workflow's pictures job fails on this change (run 50002336457, and again in the combined run 50003851623): the growing field's one line of text sits 0.69 pt off center in a 24 pt and a 26 pt box, light and dark.
  - Behaviour is green on both architectures. Back with the components agent (branch kit/t016-fix); not landed.
- 2026-12-17T08:19Z Fix pushed as kit/t016-fix (on kit/land17): f45ccdc the growing area's insets with the pair check; cfe497c the band measure (cap top to baseline, on a material too);
  - d6df13c FAIL lines from checks.mjs. snapshots.sh at both scales passes (components, prototypes, tasks).
  - Found, not fixed here: the growing area at five lines draws its sixth line below the box (it overflowed before this fix too); reported to the coordinator.
- 2026-12-17T10:14Z messages.field-grows failed on the workflow ([24, 42]): it held one line to 26 pt, the height of the growing area before the inset fix, which was 2 pt taller than a text input;
  - the field is now 24 (a text input's height at the scale in use) and a line taller, 42, as it should. The check now holds one line to the search field's height.
  - Restacked on main as kit/t016-b: T016, T017, then the three fix commits (the check change folded into the inset commit); patch notes as on main, without 'until then nothing sets it'.
  - Workflow run pending.
- 2026-12-17T21:28Z done

## Result

On main since 2026-12-17 (landing head 44ec988).

Read by the coordinator before landing: run 50049242223 on the combined branch, all ten jobs green on arm64 and x86_64 (components behaviour 438, the Tasks app 90, conformance 187, pictures 86 at both scales).

After landing, on the Mac: the native module rebuilt, the canvas reopened from main with 122 entries from 26 files and no errors in its log; pictures rendered from main by our renderer and looked at.

The compose field is a growing text area: one line is a text input's height (24 pt), each further line adds 18 pt, and the thread keeps its end in view in the same frame as the field grows, shrinks or the window resizes (held on drawn frames).

A one-line growing area puts its text exactly where a text input does (pair check at every control size).

Known and split out as T077: at its most lines the area draws the next line below its box instead of clipping.
