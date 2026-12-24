---
id: T1214
title: Files — Answer each folder request with the browser that accepted it
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:07Z
parent: T856
---

## Goal

T1209 found Files answers too early. A concurrent Save or transfer window can be raised even for a refused folder. Use the Kit launch answer in the current single browser before several windows share this process.

Keep the present visual design and opening behavior. A queued request can be answered only for its own outcome. Preserve the first launch, restore and direct session API. Kit owns the native timeout.

## Done when

- [ ] Accepted Open and an existing folder return a live browser ID. A failed or dropped visit answers false. Close, local navigation, shutdown and a delayed read cannot hang or answer another request.
- [ ] Cover the real launch handler, a concurrent dialog or transfer, a busy database, a second queued visit and the cold start. Check the existing tests and report the native limits separately.
- [ ] Coordinator reviews the patch and both Linux results with Kit before landing.

## Log

- 2026-12-24T04:02Z started
- 2026-12-24T04:02Z Start at 0d3b75f42 with T1211. Kit already offers an explicit launch answer. Check what the public window ID means for the lifetime of the same browser.
- 2026-12-24T04:03Z Kit’s public Window id and promise-valued onLaunch support the requested answers. I will tie each Open to its own queued callback, accept when the browser subscribes to the requested listing or verifies its current folder, and explicitly refuse cancellations. The native timeout stays with Kit.
- 2026-12-24T04:04Z Kit confirmed in T820 that inferred launch answers should exclude child dialogs. Kit is correcting that independently. Files still needs to answer each queued request. The native 500 ms fallback remains.
- 2026-12-24T04:05Z Six focused checks passed with a stable browser id from the first frame. Delayed visits and their queued successors resolved false on close, local navigation and shutdown. The real SQLite refusal resolved false while a Save draft and transfer stayed live. The next queued Open returned the browser id in both render modes.
- 2026-12-24T04:07Z The coordinator replayed 16 cases with the first patch, including a concurrent transfer starting during a successful visit and a database refusal. No dialog answered those requests.
  - Kit documents window IDs across restart. A counter resets when Files starts again. Use the saved key for the committed browser and check that a fresh Open cannot inherit an abandoned restore key.
