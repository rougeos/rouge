---
id: T2859
title: Web view: an app's shortcuts over a page that has no use for them
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T04:28Z
---

## Goal

While a web page has the keyboard, an app's own shortcuts do nothing: Close Window, New Tab and Find go to the page and end there, also when the page has no use for them. Only Quit reaches the app (T2852).

In the browsers people know, three kinds are told apart: a few that a page can never take (new tab, close tab, new window), those that a page may take first and the browser gets when it does not, and those that are the page's alone.

To decide first: which commands are in the first kind for a browser and for an app that shows a page inside itself, and how an app says so.

## Done when

- [ ] A key that a page leaves unused comes back to the window's commands, once, by a check over the real engine
- [ ] An app can name commands that a page never takes, and Close Window is among them by default or the task says why not
- [ ] Typing, editing chords and a page's own shortcuts work as before, by the same checks
