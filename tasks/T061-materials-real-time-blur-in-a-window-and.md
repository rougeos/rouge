---
id: T061
title: Materials: real-time blur, in a window and behind it
status: in-progress
owner: materials agent
area: kit
created: 2026-12-17
updated: 2026-12-17T23:43Z
---

## Goal

The owner (2026-12-16): "we will need some realtime blurring." Raised by the unified window layout (T015): in the reference its bar and sidebar sit on a translucent material. Blur of a window's own content behind an element exists (backdrop-blur classes, frosted tokens). First: measure what that costs per frame while content scrolls under a bar and behind a popup (the lab's graphics are not available to us yet: on the owner's Mac natively, in the Linux VM with and without a GPU, and with the CPU renderer), and show a bar and a popup with it in the canvas. Second: write what blur behind the window needs: how a window asks the compositor on our OS (existing Wayland protocols and what our compositor would implement), the system material on macOS, and what a desktop without a GPU shows instead (Q96). Queued behind the window design tasks.

## Done when

- [ ] Frame cost of in-window blur measured in the four setups, with a canvas entry (a bar over scrolling content, a popup).
- [ ] A design note for blur behind the window: the protocol, the compositor's part, the fallback; Q96 updated.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:31Z coordinator: the owner, 2026-12-17: "One thing I don't see at all in the canvas is blurring. We'll need it for some effects (background and such) so let's make sure it works." Looked at the desktop prototype's picture from main: the dock and the menu bar carry the backdrop blur class, but their fill is close to opaque and what is behind them is a smooth gradient, so nothing shows whether the blur draws at all. Started now, first part reshaped: prove in pictures that blur draws (behind an element and of an element), on the CPU renderer and on the Mac's GPU path, fix it if it does not, and show it plainly in the canvas; the frame cost and the behind-the-window design follow as written.
- 2026-12-17T22:31Z assigned: materials agent
- 2026-12-17T22:32Z started
- 2026-12-17T22:36Z Branch kit/t061: three test entries (Materials/Blur test) over sharp black-and-white detail, pushed for the workflow's pictures. Renderer read: backdrop_blur takes a Gaussian sigma in points (as CSS), our compiler passes the class's px as sigma (right); the renderer's GPU path is a dual-filter pyramid, it says blurs stop growing past about 78 pt at 2x; it has saturate/contrast/brightness stages on the backdrop that the framework does not expose.
- 2026-12-17T22:43Z Part 1 answered: backdrop-blur draws on Linux CPU and Mac GPU, Gaussian within 3% of profile, sigma 4/8/20/30/60 measured 4.0/7.7/20.1/28.2/56.6 (both paths); sharp edges, no drawing past rounded corners, popup layer, nesting, fractions, clipped parent all right. Two renderer gaps on the CPU painter: blur-* (element blur) draws nothing, and backdrop blur inside a layer (an ancestor with opacity < 1) draws unblurred. Runs: remote 20261217-224143-608c and 20261217-224314-9baa; Mac pictures off screen with main's module. Next: a renderer patch for both, Part 2 in parallel.
- 2026-12-17T22:44Z coordinator: Part 1's answer read: backdrop blur draws correctly on the CPU painter and on the Mac's GPU (a sharp edge spreads by the radius: 4 to 4.02/3.88, 8 to 7.75/7.69, 20 to 20.06/20.09; edges sharp, nothing past the rounded corners). Two gaps, both in the renderer's CPU painter only: an element's own blur draws unblurred, and so does a backdrop blur under an ancestor drawn as one layer (opacity, rotation, a cache). The agent goes on with the canvas entries; the renderer patch is written only if it is small, otherwise it comes back as a proposal.
- 2026-12-17T22:53Z Part 2 on kit/t061: group Materials (a bar over scrolling content, a popup menu over an image, a sidebar over content, the desktop's menu bar and dock over windows and a wallpaper, frost today and candidates) with knobs for radius, fill opacity and saturation; backdrop saturation added through compiler, core and backend (backdrop-saturate-*; style conformance 602/602 match). macOS's in-window materials measured in the macOS test VM: menu shows 19% (light) / 31% (dark) of the backdrop over #e3e3e3 / #3d3d3d, saturation about 1.7 / 1.85, sigma about 23 / 25 pt. Checks: test/blur.mjs in snapshots.sh at both scales and appearances; test/blur-scroll.mjs (bar over a scroller moved to six places: frame of the scroll equals a frame drawn whole, 0/255; remote run 20261217-225254-3ff2).
- 2026-12-17T23:06Z Renderer gap assessed: the CPU painter already paints a quarter-turned layer through a buffer of its own (raster/turn.rs); a layer's own blur and a backdrop blur's backdrop root use the same path upright, and the buffer is blurred with the backdrop blur's pyramid (backdrop.rs). Patch written, about 100 lines in 4 files, no new dependency, GPU path untouched: kit/patches/rune/proposed/cpu-layer-blur.patch (on bb1be3717, applies to main's pin fe37b7e2 too). Being proved on the remote machine (run 20261217-230649-38f5). Branch merged with main (pin fe37b7e2); blur checks print KNOWN for the two CPU gaps until the patch lands. Remote runs use the remote tool from branch kit/t078 (not on main yet).
- 2026-12-17T23:21Z Coordinator: Parts 1 and 2 reported. The proposed CPU-painter patch (a layer's own blur, and a backdrop blur inside a layer drawn as one layer) was read and is carried on our fork: commit e969bf634 on patched, tag pin-2026-12-17g. The agent now stacks the branch on the combined landing, moves the pin, removes the KNOWN marks and reads the run and its pictures; then the owner gets the Materials entries and the frost candidates to choose from.
- 2026-12-17T23:25Z Merged origin/kit/land25; renderer pin moved to e969bf634 (pin-2026-12-17g, the CPU blur patch carried by the coordinator): nine lines in Cargo.toml, lock revisions in place; patch note in kit/patches/rune/README.md; KNOWN marks removed from blur.mjs. Remote run 20261217-232132-fdb8: all blur checks PASS at both scales and appearances (10 entries).
- 2026-12-17T23:43Z CI run 50182212392 at the new pin: pictures green on both architectures; only the blur-test entries' pictures changed (element blur and the layer case now blurred). conformance failed on first-frame.entries: the frame-cost entry never came to rest (its sliding loop); fixed by a moving knob, off by default, that the bench turns on. Pushed; new run pending.
