---
id: T2547
title: Web preview app: show hovered link URL pill in bottom left
status: queued
owner: branding-coordinator
area: branding
created: 2026-12-29
updated: 2026-12-29T05:34Z
---

## Goal

Owner feature request from T2372 (2026-12-28, via flatpak-coordinator #18254): 'Add to the preview tool: A way to see what a link points to when hovering, like browsers have in the bottom left.'

In web/dev/preview-app/, listen to the guest webview/WebContents 'update-target-url' event and render a clean browser-style bottom-left status pill showing the hovered target URL (truncating cleanly for long URLs and hiding immediately when the URL is empty or pointer leaves), without obstructing page interaction (pointer-events: none).

## Done when

- [ ] Hovering a link in the Electron web/page preview window displays its target URL in a clean bottom-left pill
- [ ] Leaving the link hides the pill immediately, long URLs truncate cleanly, and clicks pass through unobstructed
- [ ] Verified with an automated check in web/dev/ and landed on main
