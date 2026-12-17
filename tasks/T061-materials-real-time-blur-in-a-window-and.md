---
id: T061
title: Materials: real-time blur, in a window and behind it
status: in-progress
owner: materials agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:36Z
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
