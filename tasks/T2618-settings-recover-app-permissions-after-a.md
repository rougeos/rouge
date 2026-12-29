---
id: T2618
title: Settings — Recover App Permissions after a service restart
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T13:05Z
blocked: The Kit export and the recovering answers source are on the desktop 72 candidate at 98b52d0e38. Take the landed revision for the next Apps cycle.
parent: T498
---

## Goal

A person who leaves App Permissions open should see verified choices again when the service returns. In T2608, Kit restores the shared list of answers. Settings also reads each app’s installation and permissions directly.

Resume closed reads after a pause and listen for fresh answers. Keep the saved microphone and identity choices tied to the current installation and answer revision. If a check before saving is interrupted, only a new press can request a write.

## Done when

- [ ] Verify an interrupted Watch, List, Access and per-app answer read. After a five-second outage the page recovers without reopening, including when the shared answers list comes back.
- [ ] A replaced installation, a retired page and an uncertain write cannot replay a save. Keep verified unrelated rows usable and explicit refusals visible.
- [ ] Check both architectures with the T2608 public interface. Record the first installed Settings check separately on T498.

## Log

- 2026-12-29T13:04Z T2608 restores the shared source in desktop 72. The current Settings controller drops its separate Watch when the answers are unavailable, so later changes are ignored. Its List and Access also need to recover. Asked Kit which public exports will be available. The desktop 72 window is closed for new Apps pieces.
- 2026-12-29T13:04Z blocked: Waiting for Kit T2608 in desktop 72 and confirmation of the public interface. Check the shared source and the page together in the next Apps cycle.
- 2026-12-29T13:05Z Verified the isClosed export and updated guidance on the candidate desktop 72 at 98b52d0e38. It covers unknown/closed and notSent/noConnection. followAlways stays inside Kit. The page should follow the returning answers source and own only its additional reads.
- 2026-12-29T13:05Z blocked: The Kit export and the recovering answers source are on the desktop 72 candidate at 98b52d0e38. Take the landed revision for the next Apps cycle.
