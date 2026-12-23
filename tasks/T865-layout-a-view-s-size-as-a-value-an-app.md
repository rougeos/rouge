---
id: T865
title: Layout: a view's size as a value an app can follow
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T20:41Z
---

## Goal

An app can know the size of its window's content, or of one view, while it changes.

Preview needs it (T849): an 800 x 500 viewport that is made 1200 x 750 with the picture at Fit must ask the picture helper for a picture of the new size. Today an app gets a view's size only inside an event it handles.

A hook that gives the size in points and changes when the layout does, at most once a frame, and only when the size is another one. A view that is hidden keeps its last size.

## Done when

- [x] The hook gives the right size on the first frame, after a resize, after a change of the display's scale and in a second view beside the first
- [x] An app that does not use it pays nothing; one that does draws no extra frame while its size stands still
- [x] An example in the docs: a picture asked for again only when the drag of the window's edge has ended
- [x] Green on arm64, x86_64 and macOS; Preview's author told

## Log

- 2026-12-23T14:52Z Design sent to the kit coordinator: useViewSize(ref), undefined until the first layout, with a "settled" form that changes once the size has stood still for 200 ms.
  - Three points wait for the coordinator's ruling. No code before that.
- 2026-12-23T14:53Z The coordinator ruled on the design:
  - undefined until the first layout; "settled" is part of the hook, 200 ms, the first size at once; the right size on the first shown frame of a window that says it is loading, and a view added to an open window does not hold its frame.
  - Two additions: the docs say an off-screen picture gives undefined; a check that a second view beside the first costs no frame while both stand still.
  - The code is written on main once T762 has landed; the first-frame part after the renderer's pin has moved.
- 2026-12-23T15:09Z started
- 2026-12-23T15:09Z T762 is on main. Branch kit/t865-view-size.
- 2026-12-23T15:15Z Written and pushed as da317a0db; first compile and all checks on one hosted run (arm64, x86_64, macOS).
  - The hook, the event `size`, one layout observer on a followed element only, tests, docs with the settled picture example.
  - One change from the design: the wish to follow is a property (`follows_size`), as `handle_of` is, not a bit in `ev`, which the element's next update would clear.
  - A box of 0 by 0 is never sent: that is what a hidden element is laid out as.
  - Type check of the whole kit is clean. Nothing compiled or run yet.
- 2026-12-23T15:19Z Docs: undefined means 'not laid out yet' only, and a hidden element keeps its last size (24c7fbd97, pushed once the run has ended).
- 2026-12-23T15:45Z Run 51366211001 on da317a0db: arm64 and macOS all green; x86_64 still going.
  - In a window, arm64 and macOS alike: undefined, then the right size in one more render; 8 sizes asked one after the other gave a settled reader 1 render; no render for a move or for hiding; 0 frames in 1 s with three followed views at rest.
  - One check was hollow: the scale's could be read before the app had the new scale. It now waits for the app to have it (local, pushed once this run has ended).
- 2026-12-23T16:05Z Run 51366211001 on da317a0db passed whole, x86_64 included. Pushed the docs and the stricter scale check (fcc9e3bc7) and started its run.
- 2026-12-23T16:32Z checked: An app that does not use it pays nothing; one that does draws no extra frame while its size stands still
- 2026-12-23T16:32Z checked: An example in the docs: a picture asked for again only when the drag of the window's edge has ended
- 2026-12-23T16:32Z Run 51376948658 on fcc9e3bc7: arm64 and macOS all green, x86_64 still going. The stricter scale check passes: with the app at 1.5 and then at 2, each size still matches its box and no reader rendered.
  - Item 1 stays open for its first part: the size comes one render after the first, so the first frame is drawn without it. That part waits for the renderer pin that has T668.
  - Merged with main 107c9540d locally, pushed once x86_64 has ended.
- 2026-12-23T16:33Z Second step begun on its own branch, kit/t865-first-frame: the right size on the first frame shown. T668 and its pin are on main.
- 2026-12-23T16:34Z The first frame shown needs a small change in the renderer. While a window is held its layout does not run, and T668's undrawn layout runs only as part of the release.
  - Proposed to the coordinator: the same choice of size, run while the window stays held. No code before the answer. The first step does not wait for it.
- 2026-12-23T16:34Z The coordinator accepted the renderer change for the first frame. It goes with a later pin than T843's. First: is a fractional display scale known on Wayland before the first frame.
- 2026-12-23T16:39Z First frame: the renderer change is written (kit/patches/rune/proposed/held-present-fitted.patch, on the pin; it also applies after T843's), with kit's side and a check, first-size, on kit/t865-first-frame at 7b3775dfd.
  - The display's scale: our compositor says it, fractional or not, before the window's first configure, by its code. The check judges it at 1.5 and 2.
  - Found on the way: a window that takes its document's size is laid out at its earlier size first, and an app would have been told both. It is now told only the last.
  - Compiling and checking on a hosted runner, gh-51384360600, with two faults put in on purpose. No result yet.
- 2026-12-23T16:42Z The apps side asked for one decode at the fitted size, with the facts read while the window loads (T910). That is this step. Their order, the facts first and then the followed view, is now a case of the check (late), not run yet.
- 2026-12-23T16:43Z On the coordinator's word, the part that tells an app only the last size goes to the first step, as a commit of its own (b6e9b38eb, on kit/t865-last-size for its trial). It needs no renderer change.
  - Compiling and checking on a hosted runner, gh-51385177820, with the fault put back at the end.
  - It joins kit/t865-view-size once that passes and the x86_64 jobs there have ended, merged with the commit of main the coordinator names.
- 2026-12-23T16:52Z The first step's run passed whole, both Linux targets and macOS: run 51376948658 on fcc9e3bc7.
  - What is on kit/t865-view-size after it, the merge with main and the commit that tells only the last size, is not in that run. The joint tree's run covers them.
- 2026-12-23T16:56Z The first step is ready for the joint tree: kit/t865-view-size at 42498dc91, with the commit that tells only the last size and main's 829a6291c.
  - The hosted trial of that commit passed (gh-51385177820, arm64): first-size, view-size, content-size. With the fault put back, nine checks of first-size fail.
  - Not compiled since the merge with main; that commit has not run on x86_64 or macOS yet.
- 2026-12-23T16:57Z The second step works on arm64 Linux, in a hosted trial with the proposed renderer patch (gh-51384360600).
  - The first frame holds the picture in all 14 cases, made once at the right size. The app has its size about 7 ms after its first render, about 160 before.
  - With the call made to do nothing, all 14 fail.
  - A display's fractional scale is known before the first frame on our compositor, seen at 1.5 and 2.
  - Not run: x86_64, macOS, and a document whose size is read late. That last one is running on the renderer's next version (gh-51388070684).
  - kit/t865-first-frame, 6acf32199, waits for the pin after the next one.
- 2026-12-23T17:09Z A document whose size is read late also gets its picture in the first frame, made once at the fitted size: gh-51388070684, arm64, on the renderer's next version with the proposed patch. The picture is a stand-in of 20 ms, not a real decode.
  - The second step now waits for a pin with the patch, then for the full run on arm64, x86_64 and macOS.
- 2026-12-23T18:02Z The first step (useViewSize) is on main, with the joint tree 171946f81. The second, the first frame at the followed size, waits for a pin with its renderer patch.
- 2026-12-23T18:08Z Landed on main in 171946f81's train. What the open items name is left.
- 2026-12-23T18:44Z On kit/d-first-frame at 797a9e7a8, two commits over kit/base-d (1e7f0da11): the held window's layout (T865) and the kept size (T565), without their patches, which are in the pin.
  - Where they meet, a loading window is laid out at the size the person left it: new case first-size.*.kept.
  - Types and the plain tests pass. A hosted trial runs (gh-51410083616).
- 2026-12-23T18:57Z Hosted trial of kit/d-first-frame at 797a9e7a8 (gh-51410083616, arm64, the pin's own build): 0 failures in kept-size, first-size, view-size, content-size, first-content, min-prop, min-size, template and the protocol tests.
  - Three breaks fail as expected:
  - the next window takes the dragged size: kept-size.not-kept;
  - a held window laid out without the kept size: first-size.told.kept and .made.kept;
  - every size told: first-size.told for a document.
  - Not run: macOS and x86_64. The head is with the coordinator for tree D.
- 2026-12-23T20:09Z Step 2 is on main in 05f486fcf: a loading window is laid out at its size before its first frame. Its author reads the macOS lines and closes the task.
- 2026-12-23T20:09Z checked: The hook gives the right size on the first frame, after a resize, after a change of the display's scale and in a second view beside the first
- 2026-12-23T20:09Z On main in tree D (8297f3d5e). Read in its run (51420238207), 0 failures:
  - Linux arm64: first-size and view-size, a change of the display's scale among them;
  - macOS: both, each of the five windows with its picture in its first frame.
  - x86_64 still to read.
- 2026-12-23T20:40Z The x86_64 half of tree D's run (51420238207): first-size and view-size have no failure (view-size 14 of 14 and first-size 4 of 4 of the lines read).
- 2026-12-23T20:40Z checked: Green on arm64, x86_64 and macOS; Preview's author told
- 2026-12-23T20:40Z Item 4: green on arm64 and macOS (read earlier) and on x86_64 (51420238207). On x86_64 first-size.ours is UNJUDGED, for want of our compositor on that runner; arm64 judges it. Preview's side was told through the apps coordinator (#7784).
- 2026-12-23T20:41Z done

## Result

A view's size is a value an app can follow, and a window that makes a picture at its shown size has it in its first frame. On main (8297f3d5e), read on arm64, x86_64 and macOS.
