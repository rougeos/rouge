---
id: T149
title: Canvas: a scroll fade for a window sidebar, to try
status: done
owner: scroll fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:32Z
---

## Goal

The owner, 2026-12-18: "New thing to try in a new canvas: a scroll-fade effect like we have in [the reference app] for a window sidebar."

In the reference app the sidebar's scrolling content fades out toward the top and bottom edges instead of being cut by a line:

the content itself is masked (it fades to transparent, so it works over a translucent sidebar), the fade is small while the list rests at that end and grows as the list is scrolled away from it.

## Done when

- [x] A new canvas page shows a window sidebar with the scroll fade beside the same sidebar as it is today, with enough rows to scroll, on the opaque and on a translucent sidebar material, light and dark
- [x] The fade matches the reference's behaviour, stated as numbers in the page's notes: an alpha fade of the content (not a color laid over it), at each end as tall as 12% of the scroller up to 40 pt;
  - at rest at an end it is 4 pt; it grows to full over the first 96 pt scrolled away from that end and shrinks again over the last 96 pt before the other end;
  - a keyboard move keeps the focused row clear of the fade
- [x] It is something a developer can ask for on any scroll view (a prop or a class, vertical and horizontal, with the sizes adjustable), with nothing specific to the renderer in what they write;
  - it is not made the default of the Sidebar: the owner chooses after trying it
- [x] It costs nothing while the list is still and is measured while scrolling (frame cost with and without, scale 1 and 2); scrolling and the scroll bar behave exactly as before
- [x] Checks: pictures at the top, the middle and the bottom of the list, and a check of the fade's height against the scroll position; the workflow run read by the coordinator;
  - landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T05:37Z started
- 2026-12-18T05:38Z Brief given: the effect described from the coordinator's reading of the reference (an alpha fade of the content, 12% of the scroller up to 40 pt at each end, 4 pt at rest at an end, growing over the first 96 pt of scrolling), as an opt-in on any scroll view and on the Sidebar, with a compare page;
  - the agent first reports whether the renderer can mask a subtree.
- 2026-12-18T05:41Z Found: the renderer at the pin fades a scroll viewport's content per frame from its scroll offset (ScrollFade, runtime/scroll/edge.rs), as a per-pixel alpha clip in both painters;
  - its two modes do not follow our rule, so a small opt-in renderer patch (a reveal mode) is needed. Plan: classes scroll-fade-* on scroll and lists, Sidebar scrollFade prop.
- 2026-12-18T05:46Z Renderer patch written and handed over for review: kit/patches/rune/proposed/scroll-fade-reveal.patch (ScrollFade::reveal, a third mode; type-checked with the framework against it).
  - Branch kit/t149 pushed with [skip ci]: it builds only against the patched renderer, so every workflow check waits for the pin to move; meanwhile checks run in the build machine with a local override.
- 2026-12-18T05:46Z Core rule kit_core::scroll_fade (tokens --scroll-fade-*), classes scroll-fade-* in both resolvers, backend hook; unit tests of the rule pass.
- 2026-12-18T06:00Z Drawn-frame checks (fade.py, new behaviour part 'fade', shard 1) against the local renderer override, scale 1:
  - the fade's length at 0, 48, 96, middle, end-48, end matches the rule exactly on three scrollers (40 cap, 12% of 250 = 30, a custom end), fits shows 4+4, zero minimum is a hard edge, horizontal 4/36, no frames at rest, the scroll bar unfaded, keyboard reveal clear of the fade in 60 moves.
  - The inset failed: the renderer packs a ramp's origin only outward; reworked the patch to move the clip edge in instead.
- 2026-12-18T06:22Z Patch final (kit/patches/rune/proposed/scroll-fade-reveal.patch, one commit on the fork's 4ea55727, applies cleanly).
  - Inset reworked: it moves the viewport's clip in, so its region is clear; the share is of the length inside the insets. fade.py passes in full at scale 1 and 2 on the merged tree (56 checks).
  - Cost, software painter, glided scroll beside the same list without the fade, CPU per frame: scale 1 1.74 vs 1.55 ms, scale 2 2.38 vs 1.40 ms; 0 frames at rest.
  - Waiting on the fork commit to move the pin; CI waits for it (pushed 9c44a09a with skip ci).
- 2026-12-18T06:22Z blocked: waiting for the fork commit of scroll-fade-reveal.patch to move the pin
- 2026-12-18T06:23Z The agent's final renderer patch read by the coordinator and pushed to the fork as 94b58ee9ad1b8c30c9a85299efe3e9c968b81abf (on 4ea55727): a third fade mode whose length follows the scroll offset, the other two modes and every default unchanged.
  - Proven on drawn frames with the software painter at scale 1 and 2; the GPU painter was not run, so the compare page is rendered with the Mac's renderer and looked at by the coordinator after landing.
  - Measured cost while scrolling: about 0.2 ms a frame at scale 1 and 1 ms at scale 2 on the software painter (a loaded machine); nothing drawn at rest.
  - The agent moves the pin on its branch; T135's pin move lands first.
- 2026-12-18T06:24Z unblocked
- 2026-12-18T06:24Z Fork commit 94b58ee9 (same tree as the tested patch, parent 4ea55727).
  - Pin moved on kit/t149 (nine lines, lockfile checked with cargo metadata --locked), patch note moved to the carried list, Sidebar initialScroll added and the compare page has middle and end entries for off-screen renders.
  - Merged origin/main and pushed c03652bd without skip ci; reading the workflow run.
- 2026-12-18T06:47Z Run 50239738263 (c03652bd): build, behaviour 1 and 2 passed on arm64;
  - unit failed on a type error in the compare page (number values in SegmentedControl) and pictures on the page reaching outside its stage (1202 pt in 1130).
  - Fixed both, tsc clean in the build machine; pushed.
- 2026-12-18T07:00Z Run 50242875296 on 9f296590: every arm64 job passed (build, unit, pictures, conformance, behaviour 1-3, macOS compile);
  - the fade part ran in shard 1 on the runner. x86_64 was still running conformance at the arm64 verdict.
- 2026-12-18T07:10Z Landed on main as 2c7ab5e6 (signed) on run 50242875296, read by the coordinator (arm64 and macOS green; x86_64 green but for conformance, still running then).
  - Two conflicts with the switch check landed since (the behaviour script and its shard list) resolved by the coordinator keeping both parts; the branch's own files equal the tested ones.
  - The renderer pin on main is now 94b58ee9 (tagged on the fork). The Mac module rebuilt (389 s), the owner's canvas, the Tasks app and the reference window reopened: 155 entries, every file loaded.
  - The three entries rendered with the Mac's GPU painter and the middle one looked at in light: the first and last rows fade to nothing in the opaque sidebar, and over the translucent one the backdrop shows through the faded rows.
  - Not measured: the fade's cost on the GPU painter.
- 2026-12-18T07:32Z checked: A new canvas page shows a window sidebar with the scroll fade beside the same sidebar as it is today, with enough rows to scroll, on the opaque and on a translucent sidebar material, light and dark
- 2026-12-18T07:32Z checked: The fade matches the reference's behaviour, stated as numbers in the page's notes: an alpha fade of the content (not a color laid over it), at each end as tall as 12% of the scroller up to 40 pt;
  - at rest at an end it is 4 pt; it grows to full over the first 96 pt scrolled away from that end and shrinks again over the last 96 pt before the other end;
  - a keyboard move keeps the focused row clear of the fade
- 2026-12-18T07:32Z checked: It is something a developer can ask for on any scroll view (a prop or a class, vertical and horizontal, with the sizes adjustable), with nothing specific to the renderer in what they write;
  - it is not made the default of the Sidebar: the owner chooses after trying it
- 2026-12-18T07:32Z checked: It costs nothing while the list is still and is measured while scrolling (frame cost with and without, scale 1 and 2); scrolling and the scroll bar behave exactly as before
- 2026-12-18T07:32Z checked: Checks: pictures at the top, the middle and the bottom of the list, and a check of the fade's height against the scroll position; the workflow run read by the coordinator;
  - landed on main; looked at from the Mac's renderer
- 2026-12-18T07:32Z done

## Result

Landed as 2c7ab5e6; main's run 50244869252 passed (every job, both architectures and macOS), read by the coordinator. Looked at on the Mac's GPU renderer.

The owner's first feedback is T167 (the faded sidebar's edges on the content panel's).
