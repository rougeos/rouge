---
id: T732
title: Files — Keep Quick Look tied to the selection in each browser and dialog
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:47Z
parent: T709
---

## Goal

Connect the current visible row to the Quick Look source from T709 in a nonvisual controller. Use it with the browser and two independent dialog requests on generated folders. Leave the panel and interaction in T650 and T659.

The other views must keep their own selections and a Save draft when a caller leaves or the selected file changes. Do not launch a viewer, start a decoder or grant access.

## Done when

- [ ] Derive a single item from the current committed selection and visible rows. No item survives dismissal, an empty or hidden selection, a new folder or disposal of the request.
- [ ] Exercise a browser, Open and Save together. Hold a read while the selection or caller changes, replace the entry under its name and confirm the other views remain usable. Preserve exact keys and close every handle once.
- [ ] Review the controller against Kit’s item and cancellation contract. Keep any visual integration in the existing design tasks. Land the checked nonvisual work after the source and navigation changes.

## Log

- 2026-12-23T10:45Z started: Using the reviewed T709 and T720 integration plus T730 in a separate worktree. Checking how each committed view can feed Kit one item and close the prior source without side effects during render.
- 2026-12-23T10:45Z Kit confirmed that each visible panel can read a picture independently. It ends its earlier showing on a change or dismissal. The Files source respects that signal and tracks the committed item per view. The shared two-slot background queue stays separate.
- 2026-12-23T10:46Z Signed local merge 5aef51aea keeps the reviewed T709 source, T720 navigation and T730 prepared rows together. Kit T102 and T690 remain separate in a detached typecheck copy. The first overlay was missing Kit’s command and floating panel declarations. Restoring the exact matching modules before testing.
  - Plan to select only in a layout effect for the committed path, one visible exact key and supplied MIME hint. Ignore speculative renders. Cleanup should close the source on dismissal, unmount or replacement, with Kit owning each handle that was already returned.
- 2026-12-23T10:47Z Typecheck passes against the detached Kit copy using T102 c2c317997 command, panel and React files plus T690 dd484193a file reads. Fourteen applicable prior focused checks passed. Two Linux-specific cases skipped. The hook creates one source for the view and publishes a new item after commit. It withholds the old item as soon as the visible path, row or MIME hint differs.
