---
id: T828
title: Windows: a dark app under the desktop's own title bar gets a dark bar
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T15:00Z
---

## Goal

A window that uses the desktop's own title bar gets a light bar, also when the app is dark. With dark windows (T812) the compositor can draw that bar dark; what is missing is that our framework says so for its own windows with such a bar.

It changes a look the owner has not seen, so it starts with a picture for the owner, light and dark side by side.

## Done when

- [ ] A preview entry shows a dark app under the desktop's title bar, as today and with a dark bar, and the owner has chosen
- [ ] The framework says a window is dark or light for windows with the desktop's title bar too

## Log

- 2026-12-23T15:00Z started
- 2026-12-23T15:00Z The picture for the owner is drawn, on branch kit/t828-dark-bar: "Title bar: a dark app under the desktop's own bar (compare)", not shown to the owner yet
  - four scenes: a dark app as today (light bar, light's shadow); A, a dark bar with dark's shadow and lines; B, the same with the light line inside the edge going on around the app's content; a light app, which does not change
  - why B: the light line is part of the bar, so under the bar two dark windows one over the other have nothing between them, black against black; seen in the enlarged pictures at scale 2
  - the bar, its controls and the title are the painter's own pieces at the compositor's sizes
  - looked at in light and dark, at scale 1 and 2
