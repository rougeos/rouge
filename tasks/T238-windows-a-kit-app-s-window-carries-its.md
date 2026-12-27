---
id: T238
title: Windows: a kit app's window carries its app id on Wayland
status: done
owner: kit coordinator
area: kit
created: 2026-12-19
updated: 2026-12-23T19:12Z
---

## Goal

Seen by our compositor's first stage (T236): the canvas's window arrives with an empty app id on Wayland.

A compositor, the dock and the window switcher identify an app's windows by it, and the desktop file is found through it.

An app built on the framework should set it from its own id, with nothing written by the app's author beyond that id.

## Done when

- [ ] A kit app's window carries its app id on Wayland (and the matching identity on macOS where one exists), set from the app's declaration; a check reads it through the compositor's window list.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-19T04:44Z Folded into T242: the app id is set by the same code that opens a window or a shell surface.
- 2026-12-23T19:12Z done

## Result

On main since a95dccb61 (T242): a window has its app's declared id; the base system's integrity test finds two apps by it. Not checked by anything: the matching identity on macOS. Read in T982.
