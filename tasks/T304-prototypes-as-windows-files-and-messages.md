---
id: T304
title: Prototypes as windows: Files and Messages startable on their own, for the first image
status: in-progress
owner: prototype windows agent
area: kit
created: 2026-12-21
updated: 2026-12-21T05:55Z
---

## Goal

For the first image the owner plays with (T299): the Files and Messages prototypes exist only as canvas entries, and the canvas runs only in dev mode, which is not on the image.

Each becomes startable as a window of its own, over the fake data it already uses, so that the dev image can open real windows that look like our apps: moved, resized, maximized and closed under our compositor.

They stay prototypes: nothing is added to what they do, their canvas entries stay as they are and render the same component, and they are not the apps the apps' coordinator will write.

## Done when

- [ ] kit-react build and start open the Files prototype and the Messages prototype each as a window of its own, on Linux under our compositor and on macOS; the canvas entries unchanged (pictures identical)
- [ ] A behaviour check opens each and reads its tree; resizing the window re-lays out without a fault
- [ ] What the image needs to install them stated for the image agent (T299); landed on main on a run the coordinator has read

## Log

- 2026-12-21T05:36Z started
- 2026-12-21T05:43Z Shape chosen and a first cut pushed to kit/t304-prototype-windows ([skip ci]):
  - each prototype folder (apps/prototypes/files, apps/prototypes/messages) gains a package.json (kit.id io.rouge.prototypes.Files / .Messages, names 'Files (prototype)' and 'Messages (prototype)', hasWindow true) and a main.tsx over its fixture; one app.css for both in apps/prototypes;
  - the screens stay in files.tsx and messages.tsx, which gain isAppWindow (passed to WindowFrame), so the canvas and the window draw the same component;
  - a minimum size needs the framework: kit-react start and dev gain --min-size WxH (KIT_MIN_SIZE), handed to the renderer's own minimum (its default is 420x400).
  - Next: a first look at the windows at several sizes on the remote machine.
- 2026-12-21T05:51Z Pushed 6b79dbe6 to kit/t304-prototype-windows (the workflow's run is started):
  - the check, part prototype-windows in shard 2 (apps/prototypes/test/windows.py): each window started as its start script says, its minimum read back from the Wayland client's own log (set_min_size), its app id and title from the compositor, then made its minimum, 1280x800 and full screen by sway; at each, the frame fills the window, nothing outside a list is drawn outside the window, nothing in a list across it, the named controls all drawn and apart, the title and named parts keep their room;
  - on the remote machine: 28 PASS, 0 failures; npm test and the typecheck pass; cargo test of the new size parser passes.
  - Layout fault found and fixed in the prototype's own file: below a 452-point thread, Messages' bubbles kept their 420 and ran past the window (7 faults at 640 wide, the check seen failing without the fix); a bubble now narrows with the thread (min-w-0, shrink), which changes nothing where it fits.
  - Files' Name column fell to 67 points at 720 wide, so its minimum is 840x420 (Name 187); Messages' is 640x420.
- 2026-12-21T05:54Z Minimum size moved into the declaration at the coordinator's ruling (9911244f): kit.minSize [width, height], whole numbers 1 to 10000, only with a window, checked at build; the launcher hands it on through KIT_MIN_SIZE (cleared when absent); --min-size is gone. Documented in docs/shell-surfaces.md ('The app's id'). On the remote machine: npm test passes (declaration tests added), typecheck passes, the check reads set_min_size 840x420 and 640x420 back. Workflow started by hand on the branch (the head commit is [skip ci]).
- 2026-12-21T05:55Z Seen on the remote machine (pictures through the inspect interface's snapshot, and a probe):
  - both windows look like their canvas entries without the drawn frame: on Linux today the bar starts 12 in with no lights (the platform's frame is above it);
  - a fault in the library's list, reported and not changed: Messages' thread, at its end, keeps the end in view when the window changes only its height (980x640 to 980x420) or only its width (to 640x640), but not when both change in one step (to 640x420): the last message is left at 520 in a thread that ends at 367. The existing check messages.end-in-view-as-window-resizes covers a height change only.
