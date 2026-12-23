---
id: T812
title: Compositor: a window says it is dark, so that its shadow and outer line are dark's
status: in-progress
owner: window edge agent
area: kit
created: 2026-12-23
updated: 2026-12-23T12:57Z
---

## Goal

The owner settled the window's edge as a double line in both appearances (T622, 2026-12-23): "Yes, let's double in both light and dark."

In dark the outer line and the shadow are stronger than in light. The compositor draws both, but it has no way to know that a window is dark: neither the window shape protocol nor the material protocol carries it, and it asks for every piece in light.

Until this is done, a dark window on our desktop has light's fainter outer line and light's shadow.

What is proposed:

- A new request in the window shape protocol (version 2) that says the window's appearance.
- Our framework sends it for an app's own window.
- The compositor asks for the shadow piece in that appearance.

The title bar the compositor draws is also asked for in light only. That is the same gap, and is to be decided with this task: a window with our title bar has no shape object, so it needs another way to say it.

It comes after T622's first part, which puts the light line on the real windows.

## Done when

- [ ] A window of ours tells the compositor whether it is drawn light or dark, with the commit that shows it, and again when it changes
- [ ] The compositor asks for the dark shadow piece for a dark window, and its own shadow, used when no piece is ready, follows the same appearance
- [ ] A window that says nothing is drawn as today (light)
- [ ] Both outside reviews are read before it merges, since any client can send the request
- [ ] Pictures of a dark window over a dark and a light one, at scale 1, 1.75 and 2, looked at

## Log

- 2026-12-23T12:57Z started
- 2026-12-23T12:57Z Started while T622's runs go, on kit/t812-dark-windows, cut from T622's branch. It lands after T622.
