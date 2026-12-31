---
id: T2852
title: Web view — The app’s Quit shortcut stops working when the page has focus
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:21Z
parent: T503
---

## Goal

Cosmos on kit/t503-quit at ff31cc42bf has one enabled app.quit command with Mod+Q and no conflict. It uses CommandWindow and the normal window Quit action.

A focused web page can take that key from the app.

- In a window with a TextInput and a WebView, load a local page with a textarea that calls preventDefault on modified key events.
- Click the textarea and type q. Press Ctrl-Q on the Control setting or Command-Q on the Command setting.
- Focus the address field in that same window and try the same shortcut.

In arm64 run 52892017370 the page received both the press and release and the app stayed open. The address field let the app quit normally.

The recorded page events have key q and keyCode 81. The physical code was reported as Digit3 even for plain q.

## Done when

- [ ] The enabled standard Quit command reaches the window once from either focus, under both shortcut settings. The app can run its usual unfinished-work check.
- [ ] The page receives plain q and keeps normal typing. It receives neither edge of the active Quit shortcut. Check both Linux architectures with a live page.
