---
id: T2547
title: Web preview app: show hovered link URL pill in bottom left
status: done
owner: branding-coordinator
area: branding
created: 2026-12-29
updated: 2026-12-29T05:41Z
---

## Goal

Owner feature request from T2372 (2026-12-28, via flatpak-coordinator #18254): 'Add to the preview tool: A way to see what a link points to when hovering, like browsers have in the bottom left.'

In web/dev/preview-app/, listen to the guest webview/WebContents 'update-target-url' event and render a clean browser-style bottom-left status pill showing the hovered target URL (truncating cleanly for long URLs and hiding immediately when the URL is empty or pointer leaves), without obstructing page interaction (pointer-events: none).

## Done when

- [x] Hovering a link in the Electron web/page preview window displays its target URL in a clean bottom-left pill
- [x] Leaving the link hides the pill immediately, long URLs truncate cleanly, and clicks pass through unobstructed
- [x] Verified with an automated check in web/dev/ and landed on main

## Log

- 2026-12-29T05:35Z started: Taking the link preview request from T2372. I will check both website branches and hosted pages, including long links, leaving the page and clicks beneath the label.
- 2026-12-29T05:37Z Electron exposes update-target-url on the guest element for both preview kinds. The label reads that event directly in the preview shell. It stays fixed when the simulated viewport scrolls. No page script, IPC or task file receives the destination.
- 2026-12-29T05:38Z Read the destination from a relative link in an offline Electron guest. The shell received it with the query and fragment intact. At the narrowest window width the long address truncated before the thread and the hit test under it returned the webview. Reviewed both appearances and the mobile preset off screen. Asked the lead to check the look.
- 2026-12-29T05:39Z Lead coordinator, 2026-12-28, after inspecting all three screenshots
  - "Approved (#18261 / T2547 visual sign-off for this internal preview tool, decided by lead-coordinator): inspected all three screenshots (short-light, long-dark, mobile) — crisp pill styling in light and dark, clean truncation, zero overlap with the Thread sidebar. Go ahead, finish your checks, and land on main!"
- 2026-12-29T05:40Z The link check and existing preview tests passed on the work branch. The test sends Electron’s target notification from a hidden guest and checks the browser’s hit target under the label. It does not drive the owner’s mouse. The wider checks covered HTTPS, Vite, thread display, reuse and process cleanup.
- 2026-12-29T05:40Z checked: Hovering a link in the Electron web/page preview window displays its target URL in a clean bottom-left pill
- 2026-12-29T05:40Z checked: Leaving the link hides the pill immediately, long URLs truncate cleanly, and clicks pass through unobstructed
- 2026-12-29T05:40Z Signed 877b6e460. The offline check also passed from that exact commit. Waiting for the web build on the branch.
- 2026-12-29T05:41Z The branch web build passed in 36 seconds (52458238236). Landed on main at 877b6e460d. Checking the real guide through the launcher from main and the standalone offline test.
- 2026-12-29T05:41Z On main the offline Electron check passed, then the guide opened through Tasks on a temporary board in 3.9 s. The page returned 200 with the thread present. Notified FlatPort and the lead. Existing windows need closing and reopening to load the updated shell.
- 2026-12-29T05:41Z checked: Verified with an automated check in web/dev/ and landed on main
- 2026-12-29T05:41Z done

## Result

Web and page previews now show the destination at the lower left while a link is hovered. The label shortens long URLs, clears on leave and navigation, and leaves the page clickable. Landed 877b6e460d. To pick up the change in an existing window, close the preview and reopen it from Tasks.
