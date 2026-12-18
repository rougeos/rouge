---
id: T199
title: Overlay compare entry: the picture changes after the first frame, now and then
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-18
updated: 2026-12-18T15:42Z
parent: T194
---

## Goal

The entry 'Desktop: system change overlay (compare)' sometimes changes after its first frame. Seen in main's run 50322059254 (on c43eb7b0, arm64 conformance, the only failure of the run): first-frame.entries, 1 bad sample of 3, at 275 ms (frame 3) nearly the whole 1280 by 800 picture differs from the frame before (894,046 pixels, largest difference 231) with nothing reported as animating. The same check passed for this entry on its branch and in four runs on main before, so it depends on timing. The owner's rule is that the first frame is the content: find what arrives late in this entry (something measured and then laid out again, a picture or a material that is not ready, a state set in an effect) and make the first frame complete, without weakening the check.

## Done when

- [ ] The cause is named, with the frame that shows it
- [ ] The entry's first frame is its content: first-frame.entries passes for it 20 times in a row on a runner, and the other overlay entries with it

## Log

- 2026-12-18T15:42Z started
