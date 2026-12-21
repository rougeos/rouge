---
id: T048
title: Text caret: the accent color, and the height macOS draws
status: done
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:51Z
parent: T030
---

## Goal

The owner (T030, 2026-12-16) chose the accent color for the caret and wrote: "Let's match macos for the behavior, and let's also match macOS for height. Or caret might be a little too tall right now."

Today the caret is the text color over the whole line box (--caret-extent: 1).

Measure again on the macOS test VM what height and vertical position AppKit gives the caret for the same font and size as each of our field sizes (against the text's ascent and descent, not a line box), and match it;

the caret's ink becomes the accent.

Whether it fades in on focus is asked again on T030; build nothing for that until it is answered.

## Done when

- [x] Measured on the macOS test VM: caret height and offset for our field text at each control size, written in kit/docs/caret.md.
- [x] Ours matches within half a point at 1x and 2x, in fields of every size and in a text area; the caret is the accent in both appearances; pictures looked at.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:49Z the owner's second answer on T030: the caret appears at once on focus ("Are you sure macOS fades the first appear on focus? That's not what it looks like to me.").
  - Measure the first appearance on focus again on recorded frames in the test VM and correct kit/docs/caret.md if the 250 ms fade was wrong; if ours fades in on focus today, remove that
- 2026-12-17T05:11Z started
- 2026-12-17T05:20Z Measured in the macOS test VM (macOS 27.0.1, tests/bench/appkit/caret.swift): AppKit's caret is a 2 pt bar as tall as the text's own line, not a taller line box.
  - NSTextField with Inter at 12, 13 and 14 pt: 15, 16 and 17 pt tall, from 12/13/14 pt above the baseline to 3 pt below (round(ascender) above, round(descender) below); system font the same.
  - NSTextView at the natural line height: 13 above, 3 below; only when the paragraph sets an 18 pt line height does it span all 18 (15 above, 3 below).
  - Its layers drawn at 1x and 2x give the same geometry in whole points. Ours spans the whole line box (18 pt for 13 pt text): the 2 pt too tall the owner saw.
  - Plan: the caret token becomes the font's ascender to descender (1.21em for Inter), centred on the line box, ink the accent; a picture check per field size and the text area at scale 1 and 2.
- 2026-12-17T05:29Z Parked for T066 (owner's priority).
  - Branch t048-caret, commit 6948fb8: caret token 1.21em (font ascender to descender, centred on the line box), accent ink, core test updated (passes), backend sizes the caret per field, AppKit probe and test/caret_height.py (per field size and text area, light and dark; run at scale 1 and 2).
  - Not yet: the picture check's first real result (a rerun was in flight), docs/caret.md Height section, tokens.md line.
- 2026-12-17T05:30Z First run of test/caret_height.py (scale 1 and 2, light and dark):
  - caret heights are as intended (14.6, 15.8, 17.1 pt for 12, 13, 14 pt text), but the check's own baseline reading is not yet trustworthy (the H's cap height reads 8.8 pt where Inter's is 9.45 at 13 pt), so the top/bottom against AppKit (now 0.5 to 1 pt off) cannot be judged yet.
  - Next when resumed: fix the baseline reading, then judge. The behaviour suite's caret checks pass with the accent and the new height (7 of 7).
- 2026-12-17T08:30Z Resumed after T071. The caret commit is alone on main (branch t048-caret2).
  - Fixing the picture check's baseline reading: a full stem row is now the median of the H's inner rows, not a quantile of rows above half the crossbar's ink (which counted the crossbar as full, read edge rows short and the cap height 0.6 pt low).
- 2026-12-17T08:32Z Picture check fixed: the H's cap height now reads within 0.07 pt of Inter's (8.73/9.46/10.18 against 8.72/9.45/10.18).
  - Result against AppKit (top above / bottom below the baseline; AppKit 12/3, 13/3, 14/3): scale 1: 11.82/2.82, 12.91/2.91, 13.57/3.57 (text area as regular); scale 2: 11.26/3.26, 12.38/3.38, 13.49/3.49.
  - Our heights are right within 0.3 (14.65/15.81/17.14 against 15/16/17), but the caret sits 0.1 to 0.6 pt low and its offset from the baseline changes with the scale: the renderer centres it in the line box (caret_vertical_span), the baseline is snapped to the device pixel and the caret is not.
  - AppKit puts its top round(ascender) above the baseline and its bottom 3 below, whole points at both scales.
  - Matching within half a point needs the caret anchored to the drawn baseline (a renderer change); reported to the coordinator before building it.
- 2026-12-17T21:27Z started
- 2026-12-17T21:31Z Taken over by a new agent.
  - Kit branch kit/t048 made from today's main with the caret work cherry-picked (one conflict in behaviour.sh: the caret check placed before the blur check, which must stay last);
  - the cap-height reading fix kept as its own commit. Renderer commit 60fcdbb90 reviewed: default (baseline None) takes the old centred path unchanged;
  - both callers of caret_pixel_rect (a field's primary caret and its secondary carets) pass the baseline; kit uses neither app-laid-out fields nor positioned text, the two paths left centred;
  - no renderer test literal breaks (all use ..DEFAULT).
  - One gap found by reading: on a blank paragraph (an empty line in a text area) the flow returns no baseline, so the caret falls back to centred there.
  - The picture check gains an empty field and a caret on a blank line, each compared with the same field with text; building against the branch now.
- 2026-12-17T21:35Z Built kit against the renderer branch (local path patches, nothing committed; with one fix of mine on the renderer: a caret on a blank line takes the base font's baseline, blank_box, as first_baseline does).
  - Core caret test 3 of 3. caret_height.py, light and dark: caret top/bottom against the baseline at 12, 13, 14 pt and in the text area (lines 1 and 2): scale 1 12.01/3.01, 13.01/3.01, 14.01/3.01;
  - scale 2 12.02/3.02, 13.02/3.02, 14.02/3.02 (AppKit 12/3, 13/3, 14/3). An empty field and a caret on a blank line land on the same rows as with text, at both scales.
  - Width 2.00 everywhere.
- 2026-12-17T21:48Z Renderer patch ready for the fork: the commit reviewed and amended (blank line takes the base font's baseline), as a format-patch file in the agent's worktree under build/scratch/t048/patch/ (path given to the coordinator);
  - its patch note is in kit/patches/rune/README.md on kit/t048 ('Text caret: hung from the drawn baseline').
  - Verified against it locally: caret_height.py 0 failures at scale 1 and 2 (12.01/3.01, 13.01/3.01, 14.01/3.01; 12.02/3.02, 13.02/3.02, 14.02/3.02 against AppKit 12/3, 13/3, 14/3);
  - with the old centred theme on the same build it fails as before (11.82/2.82 ... 13.49/3.49), caret x identical (19/22/25 px at 1x, 39/45/51 at 2x), selection identical (16/18/20 pt line boxes).
  - Behaviour main suite caret.* 7 of 7, 0 failures; snapshots.sh both scales 93 entries 0 failed. kit/t048 is committed locally, not pushed: it needs the new pin to build.
  - Waiting on the coordinator for the pin.
- 2026-12-17T21:48Z checked: Measured on the macOS test VM: caret height and offset for our field text at each control size, written in kit/docs/caret.md.
- 2026-12-17T21:48Z checked: Ours matches within half a point at 1x and 2x, in fields of every size and in a text area; the caret is the accent in both appearances; pictures looked at.
- 2026-12-17T21:49Z coordinator: the caret patch reviewed (opt-in, the default path unchanged; both callers pass the baseline; a blank line takes the base font's baseline) and pushed to the fork's patched branch as fe37b7e24 (tag pin-2026-12-17e), one commit on the current pin.
  - The agent moves the pin on kit/t048 and reads the run; the coordinator lands it and rebuilds the canvas.
- 2026-12-17T21:50Z Pin moved on kit/t048 to fe37b7e24 (tag pin-2026-12-17e): Cargo.toml's eight lines and only the revision in Cargo.lock (cargo update -p rune also re-resolved unrelated windows-sys entries, so the lock was edited by revision alone; cargo metadata --locked accepts it).
  - Patch note gains 'In the pin since'. Pushed kit/t048 (head 6678d63); workflow run 50166039982 running.
- 2026-12-17T22:19Z Workflow run 50166039982 on kit/t048 (6678d63) passed: build, unit, behaviour, pictures, conformance on arm64 and x86_64.
  - In CI's behaviour log every caret-height, caret-rows, caret-width and caret.* check passes (regular field 13.01 above / 3.01 below at scale 1).
  - Behaviour took 15m03s, the same as main's latest run (14m27s): the 7 minutes in docs/ci.md is out of date. Ready for the coordinator to land.
- 2026-12-17T22:19Z coordinator: the agent's run 50166039982 green on both architectures.
  - Stacked on the text area fix (T077) as kit/land21 for one run on the combined tree (both change the backend's view and paint code; they merged without conflict), to land both with one restart of the canvas.
- 2026-12-17T22:51Z checked: Measured on the macOS test VM: caret height and offset for our field text at each control size, written in kit/docs/caret.md.
- 2026-12-17T22:51Z checked: Ours matches within half a point at 1x and 2x, in fields of every size and in a text area; the caret is the accent in both appearances; pictures looked at.
- 2026-12-17T22:51Z checked: Checked by the coordinator and on main.
- 2026-12-17T22:51Z done

## Result

On main since 2026-12-17 (bc07c52).

Read by the coordinator before landing: run 50171532904 on the combined tree, all ten jobs green on arm64 and x86_64 (components behaviour 468, Tasks 90, worker 11).

After landing, on the Mac:
- the native module rebuilt at the new renderer pin in 137 s, the canvas reopened from main on the GPU painter with 122 entries from 26 files and no errors in its log;
- the entries rendered from main off screen and looked at.

The caret hangs from the text's baseline as AppKit draws it:
- measured from drawn pixels 12.01/3.01,
- 13.01/3.01 and 14.01/3.01 pt above/below the baseline at the three sizes,
- at scales 1 and 2,
- light and dark,
- in fields and on both lines of a text area,
- against AppKit's 12/3,
- 13/3,
- 14/3 (before: up to 0.74 pt off and different at each scale).

Renderer patch fe37b7e24 on our fork (an opt-in caret span from the drawn baseline).

Left open: kit/docs/caret.md still says macOS fades the caret in on focus, which the owner disputed (T030); to be re-measured or corrected.
