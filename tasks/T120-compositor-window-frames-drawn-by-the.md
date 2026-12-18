---
id: T120
title: Compositor: window frames drawn by the compositor, and a way to move and close a window whose app draws its own (D93)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T01:31Z
---

## Goal

D93 (owner, 2026-12-18): "yes, support server side decorators. And we will need an option for apps that don't support it so that they can't get stuck." The compositor offers the decoration protocol in server-side mode and draws the title bar, buttons, borders and shadow of every app that accepts it, in our look (D80, D63). For apps that draw their own frame (most GTK apps with a header bar, and our own apps with a unified toolbar), the compositor keeps a way that never depends on the app: to move, resize, minimize and close the window, also when the app has stopped answering. First a design put to the owner (Q211): what that way is (for example a key held while dragging anywhere in the window, window commands in the dock and the window overview, a frame the compositor draws around a window that has stopped answering), how our own framework's windows hand the compositor their draggable region so that it moves them itself, and who draws the shadow and corners of client-drawn windows. For when the shell's compositor is built (D66); the design can come earlier. It serves the guarantees D84 and D86 (the OS coordinator's).

## Done when

- [ ] A design put to the owner (Q211), with the cases: an app that accepts our frame, one that draws its own, one that has stopped answering, an X11 app.
- [ ] In the compositor: an app that accepts it gets our frame; a window whose app draws its own frame and has stopped answering can still be moved, minimized and closed; a check holds each.
- [ ] Checked by the coordinator and on main.
