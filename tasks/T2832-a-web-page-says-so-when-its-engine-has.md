---
id: T2832
title: A web page says so when its engine has ended
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T00:44Z
---

## Goal

When the outer process of the web engine ends in a packaged app, the pages stay as they are and say nothing until the app is started again.

A person sees a page that no longer reacts, with no reason and no way out. Found by the OS coordinator (T2783), who left it to this area.

It matters for the browser first.

## Done when

- [ ] When the web engine ends while a page is open, the page's app is told within a second or two
- [ ] The page can be loaded again without closing the app, or the app says that it must be opened again
- [ ] Tried in a packaged app, by ending the engine's own outer process
