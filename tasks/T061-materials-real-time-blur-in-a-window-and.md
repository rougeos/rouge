---
id: T061
title: Materials: real-time blur, in a window and behind it
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T02:33Z
---

## Goal

The owner (2026-12-16): "we will need some realtime blurring." Raised by the unified window layout (T015): in the reference its bar and sidebar sit on a translucent material. Blur of a window's own content behind an element exists (backdrop-blur classes, frosted tokens). First: measure what that costs per frame while content scrolls under a bar and behind a popup (the lab's graphics are not available to us yet: on the owner's Mac natively, in the Linux VM with and without a GPU, and with the CPU renderer), and show a bar and a popup with it in the canvas. Second: write what blur behind the window needs: how a window asks the compositor on our OS (existing Wayland protocols and what our compositor would implement), the system material on macOS, and what a desktop without a GPU shows instead (Q96). Queued behind the window design tasks.

## Done when

- [ ] Frame cost of in-window blur measured in the four setups, with a canvas entry (a bar over scrolling content, a popup).
- [ ] A design note for blur behind the window: the protocol, the compositor's part, the fallback; Q96 updated.
- [ ] Checked by the coordinator and on main.
