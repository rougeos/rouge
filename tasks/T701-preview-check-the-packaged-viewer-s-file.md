---
id: T701
title: Preview — Check the packaged viewer’s file access and decoder on the image
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T09:31Z
parent: T103
---

## Goal

Preview is the first candidate for the delivery trial in T245. The first version views images and PDFs (D510). Its test id is com.rougeos.Preview.

Check the minimum access on the image before Apps depends on it. The viewer needs a window, graphics, its own state, the selected document and the confined decoder in T675 through Kit T681. It does not need the whole Home folder, network access or editing privileges.

Use a disposable test app and generated files if Preview is still in design review. Coordinate with T661 for repeated launches. T625 separately asks the owner about the policy for Open dialogs.

## Done when

- [ ] Check whether a launch from Files through the exported desktop entry delivers a readable document path.
  - Try a first launch and a second document while the viewer is open.
  - The first window can still read its document after the second launch exits.
- [ ] Report whether each route allows writing the selected test file.
  - Confirm an unselected sibling is inaccessible and record any gap between needed and granted access.
  - Leave the general Open policy to T625.
- [ ] Identify how the confined helper receives the selected image or PDF under the current ceiling.
  - Record missing extension tools and any permissions or architecture choice that would need owner review.
