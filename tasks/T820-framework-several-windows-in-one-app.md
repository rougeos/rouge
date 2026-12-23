---
id: T820
title: Framework: several windows in one app
status: queued
owner: t258-painter, after T808
area: kit
created: 2026-12-23
updated: 2026-12-23T12:49Z
---

## Goal

An app shows more than one window at once, from one process.

Today a second <Window> is not drawn; the app's log says so. Files needs it for New Window, and the apps' design round for windows and pop-outs stands on it.

The renderer can already open several windows on one app's state. What has one window today is ours: the React root, the protocol, the core's tree, the backend, and what addresses a window from outside (the checks, the inspect interface, the focused window's commands). The study is section 3 of kit/docs/proposals/app-lifetime.md.

It shares its ground with T808 (several desktop surfaces from one program): several roots in one tree, each with its own layout and frames. So T808's protocol is written to serve both, and this comes right after it.

## Done when

- [ ] An app renders any number of <Window>, each with its key, title, size and close; closing one leaves the others, and the last one ends the app as today
- [ ] Every event, overlay, focus, spell check and drag belongs to its own window; a change in one does not redraw another (measured)
- [ ] A command acts on the focused window; a window of the same app can be asked for by its key instead of being opened twice
- [ ] What moving a view into a window of its own keeps and loses is written for app authors, with an example whose state lives above both windows
- [ ] The memory and the time of a second and a third window are measured on Linux
- [ ] Green on arm64, x86_64 and macOS; the apps coordinator has the interface before the design round closes
