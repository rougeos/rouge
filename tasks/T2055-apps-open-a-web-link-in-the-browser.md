---
id: T2055
title: Apps: open a web link in the browser, right after a press
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T12:51Z
parent: T1733
---

## Goal

An app in a sandbox may open a web link in the person's browser, only right after a press in that app. The owner decided this on 2026-12-27 (D255).

Example: you press a link in a chat, and the page opens in the browser.

The system's part is the request an app makes for this. It is refused today.

- Web links alone, http and https. A mail address and other kinds of links are not covered.
- A press that is a moment old counts, as for the Settings links of D234. Without one, nothing opens.
- Opening files through the same request is not decided by this and stays closed.
- It waits for our work on the program that takes such requests (T1701).

## Done when

- [ ] A sandboxed app opens a web link in the browser after a press, shown on an image; without a press, with another kind of link or with a file, nothing opens
- [ ] Kit and Apps know how an app asks
