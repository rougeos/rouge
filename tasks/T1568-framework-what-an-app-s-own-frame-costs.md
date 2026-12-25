---
id: T1568
title: Framework: what an app's own frame costs, from React to the picture, up to a 5K window
status: in-progress
owner: t1568-app-frame
area: kit
created: 2026-12-25
updated: 2026-12-25T22:43Z
parent: T1566
---

## Goal

The desktop can only be as smooth as the app in front. At 120 pictures a second an app has 8.3 ms for its own work, and it shares the graphics card with the compositor.

To find out: where the time of an app's frame goes (React, our protocol, the layout, the renderer's own work, the card), how it grows with the size of the window, and how much is drawn again when only a small part changed.

The renderer moves to its makers' newest version in January (T385), and its core was replaced there. So each finding says whether it holds after the move, and nothing is built twice.

First the reading and the list, no change to the framework.

## Done when

- [ ] The time of an app's frame is read by its steps, from the change in React to the picture handed over, for a scroll, an animation, typing and a resize, at three sizes up to 5K
- [ ] It is known what is drawn again when a small part of a window changes, on the processor and on the card
- [ ] A ranked list of what to cut, on a page, with what each saves and whether it survives the renderer's move in January (T385)
- [ ] What is accepted is built, one change at a time, each with its reading before and after

## Log

- 2026-12-25T22:43Z assigned: t1568-app-frame
- 2026-12-25T22:43Z started
