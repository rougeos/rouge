---
id: T181
title: Text selection: the highlight as tall as the caret
status: in-progress
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T10:05Z
parent: T048
---

## Goal

The owner, 2026-12-18: "I see that we've decreased the caret size, but not the text selection size. They should be the same size. Let me know if that's a problem for multi-line selection." Since T048 the caret stands from the font's ascender to its descender, hung from the baseline, as AppKit's does (about 15.7 pt for 13 pt text); the selection's highlight is still the whole line box (18 pt at that size), so in a field the highlight is taller than the caret beside it. Wanted: one height for both. The coordinator's answer on several lines, to be confirmed by measurement: a highlight only as tall as the caret on every line would leave an unpainted stripe between two selected lines (about 2 pt at 13 on 18); proposed instead: the highlight's top edge on the first selected line and its bottom edge on the last are the caret's, and between lines the highlight is continuous, so that a selection on one line is exactly as tall as the caret and a selection over several lines has no stripes.

## Done when

- [ ] Measured first: the caret's and the highlight's top and bottom in a text input and a text area at each control size, ours, and what macOS draws for a selection over one line and over several (the macOS test VM), in a field and in a text view
- [ ] The highlight on one line is exactly as tall as the caret and at the same place, at every control size, in light and dark; a highlight over several lines has no stripe between lines, its first line's top and last line's bottom the caret's; a check holds both (the caret part's neighbors), and wrapped lines, an empty selected line and a selection ending at a line's start are shown
- [ ] If the renderer needs a change, a patch file for the coordinator against the fork's tip, small, with what was built and measured; nothing renderer-specific outside the backend
- [ ] The workflow run read by the coordinator; landed on main; looked at magnified from the Mac's GPU renderer

## Log

- 2026-12-18T09:11Z started
- 2026-12-18T09:13Z macOS measured (VM, macOS 27.0.1, scale 1, tests/bench/appkit/selection.swift; the selection line views' frames and the window's pixels down a column): in a field (system 11/13, Inter 12/13/14) the highlight is the line fragment, which is exactly the caret: 11+3, 13+3, 12+3, 13+3, 14+3 pt about the baseline. In a text view at the font's own line height the caret and each line's highlight are 13 above, 3 below; at line height 18 both 15 above, 3 below; at 24 both 21 above, 3 below (the extra goes above). Over several lines AppKit draws one rectangle for the middle lines and the pixels are one run with no stripe (0..64, 0..72, 0..96). So the highlight always has the caret's height and place, and lines join. Also seen: a line whose selection runs past its end is highlighted to the container's right edge (not in scope).
- 2026-12-18T09:22Z Fork patch committed on a local branch from 950b7f0a4 (kit/patches/rune/proposed/selection-follows-caret.patch): CaretStyle::selection_follows(), default off; each line's highlight takes the caret's span on that line (caret_line_span, the caret's own rounding), joined upward to the line above's bottom. Kit: backend asks for it through a stand-in trait method that changes nothing until the pin has it; inspect op features reports selectionFollowsCaret; caret_height.py judges the highlight against the caret per field (light and dark) and selections over several lines in a new 4-line text area (all, ending at a line's start, from the blank line), else holds the old line-box values. WIP pushed to kit/t181 [skip ci]. Building kit against the patched renderer locally; remote run 20261218-092150-8b48 checks the caret part at today's pin.
- 2026-12-18T09:43Z Kit built against the patched renderer (local build machine, 7m48s). caret_height.py with it, scales 1 and 2, light and dark: 44 pass, 0 fail. Every field's highlight is the caret's (12/13/14 pt fields and the text area: 12+3, 13+3, 14+3, 13+3 pt; caret measured 0.01-0.02 pt off). Over several lines: highlighted rows run from the first line's caret top to the last line's caret bottom with no unpainted row, for select-all, a selection ending at a line's start, one from a blank line, and a mixed Latin/Hebrew line whose selection is two boxes on one line (counted in the picture). At today's pin the same check holds the old line-box values (remote, 0 failures). input.sh now takes several modifiers (shift+ctrl+Home failed before). A select-text label showed no selection under a pointer drag or a double click in the headless session, so it is not pictured; by code its highlight (push_selection) is unchanged by the patch: the line box.
- 2026-12-18T09:50Z Patched renderer, local: behaviour parts main, caret, inline-text 191 pass 0 fail. Today's pin, remote (run 20261218-094011-c858): core inspect test, behaviour parts caret and main at scale 1 and caret_height at scale 2, 191 pass 0 fail, highlight held on the line box. Workflow run 50269893914 on kit/t181 at 03a21af1 (started by hand with the macOS job, as the head commit is marked [skip ci]).
- 2026-12-18T10:04Z Workflow run 50269893914 on kit/t181 (03a21af1) passed: build, unit-pictures, conformance, behaviour-1 and -2, the shard check, macOS. Notches where two lines' rounded rectangles meet are today's (same radius, touching line boxes), left as they are; squaring the facing corners estimated at about 20 lines, offered to the owner as a follow-up.
- 2026-12-18T10:05Z Run 50269893914 read (arm64 and macOS green, at today's pin). The renderer patch, read by the coordinator against the fork's tip, is committed to the fork as 30d8d9a9 and pushed. The agent now moves kit's pin to it on the branch, drops the stand-in, and pushes for the run to land on. The corner notches between joined lines are today's and are left; squaring them is offered to the owner.
