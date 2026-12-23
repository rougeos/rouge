---
id: T828
title: Windows: a dark app under the desktop's own title bar gets a dark bar
status: queued
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T13:14Z
---

## Goal

A window that uses the desktop's own title bar gets a light bar, also when the app is dark. With dark windows (T812) the compositor can draw that bar dark; what is missing is that our framework says so for its own windows with such a bar.

It changes a look the owner has not seen, so it starts with a picture for the owner, light and dark side by side.

## Done when

- [ ] A preview entry shows a dark app under the desktop's title bar, as today and with a dark bar, and the owner has chosen
- [ ] The framework says a window is dark or light for windows with the desktop's title bar too
