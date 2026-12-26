---
id: T1767
title: Store — Refresh an unverified catalog once across open windows
status: in-progress
owner: Store refresh agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:44Z
parent: T1766
---

## Goal

OS T1765 records the supplier of a local catalog, but the system’s daily update check never fetches one. T1766 correctly hides results when the supplier is unknown or disagrees with the current source. That can happen after a source changes or on an older installation.

Try one background Refresh for an affected enabled source at startup or after a change. Use a generated service and the Kit reader from ea024debf. Keep other verified sources available. The periodic refresh interval stays open under D538.

## Done when

- [ ] Show two windows sharing one attempt. Check an older reply, a replacement under the same name, unchanged catalog bytes after success, repeated searches, a disconnect and an unrelated source change. No automatic Look or install operation.
- [ ] After failure, leave a retry to the next opening or a deliberate press. Test overlap with an explicit refresh, a disabled source and closing a window. Record call counts and provide a private replay.

## Log

- 2026-12-26T19:44Z started
