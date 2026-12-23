---
id: T1049
title: Files — Check what Back and Forward select after a replacement
status: done
owner: Files history agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:14Z
parent: T117
---

## Goal

T1042 found that returning to a measured entry through history could highlight a new file with the old name and record that new identity for the next launch. Check ordinary Files history on its own.

Compare the rules in D517 for reopening with the live window. Use only generated entries. Find the narrowest way to keep the original evidence without a second large selection read or a change to ordinary folder navigation.

## Done when

- [x] Use the actual browser controllers, SQLite and native identity checks. Reproduce Back and Forward from ordinary visits, including when the file is edited in place, replaced by an equal-sized file or a folder, missing, or in a changed parent.
- [x] Record the first visible selection, the saved proof and restart. Separate ordinary timing from delays deliberately introduced in the test. Include mixed selections and a raw name.
- [x] Compare a guarded history visit with the current behavior. Report the cost on a large selection, any extra reads and the limits for unconfirmed entries. Keep policy and tracked app code unchanged in this trial.

## Log

- 2026-12-23T21:09Z started
- 2026-12-23T21:10Z At 2307dd7cf useNavigation.step restores names, then window.update starts an ordinary identity capture. Reopen instead hides names and compares saved evidence. Testing both immediate history and normal watch completion independently, with the launch host adapted for the real navigation and visibleSelection.
- 2026-12-23T21:12Z Reproduced in both directions without a forced delay or Storage request. After the native folder watch completed, an equal-size replacement, a folder at that name and a changed parent with the same child were highlighted on the first listing. The ordinary capture saved their new proof and restart accepted it.
  - Returning immediately while the listing was stale also showed a replacement, with no saved proof in the initial run. The guarded trial reused the departure proof and hid all unconfirmed highlights.
- 2026-12-23T21:12Z checked: Use the actual browser controllers, SQLite and native identity checks. Reproduce Back and Forward from ordinary visits, including when the file is edited in place, replaced by an equal-sized file or a folder, missing, or in a changed parent.
- 2026-12-23T21:13Z checked: Record the first visible selection, the saved proof and restart. Separate ordinary timing from delays deliberately introduced in the test. Include mixed selections and a raw name.
- 2026-12-23T21:13Z The guarded history visit carries the existing proof, uses the reopen mask and confirms once. It needs the active listing first. Without that, a visit after 18 other folders suppressed even the unchanged item until restart. Waiting for the existing cache preload when no fresh listing is ready restored it. A held native read was needed only to force the two interruption cases, never for replacement.
- 2026-12-23T21:13Z 36 checks passed per model in the isolated Linux arm64 guest. With 12,000 selected files the current median first commit was 1.93 ms with all names shown, 15.40 ms through capture. Guard with listing readiness committed in 3.39 ms empty and confirmed the same entries by 16.11 ms. Seven warm samples.
  - Both used one native batch. Guard reused 696,993 bytes of existing SQLite proof at departure and wrote once on return instead of twice. This trades immediate highlighting for confirmation and adds memory per retained visit. Scratch evidence ready for review, no product or policy changes.
- 2026-12-23T21:13Z checked: Compare a guarded history visit with the current behavior. Report the cost on a large selection, any extra reads and the limits for unconfirmed entries. Keep policy and tracked app code unchanged in this trial.
- 2026-12-23T21:13Z blocked: Waiting for Apps review of the ordinary history comparison and scope of any follow-up.
- 2026-12-23T21:14Z done

## Result

Reviewed the recorded results for all three trials on Linux arm64. In both directions a replacement inherited the selection and became the saved item on an ordinary return. Waiting for the listing and checking the original identities kept only four of seven mixed items and survived a restart.

For 12,000 items the median rose from 15.40 to 16.11 ms, with one batch of identity checks. The trial kept about 697 KB per large visit. T1052 covers the choice for live browsing. No change to the running app.
