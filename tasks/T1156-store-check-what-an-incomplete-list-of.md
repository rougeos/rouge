---
id: T1156
title: Store — Check what an incomplete list of installed apps tells the user
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:47Z
parent: T931
---

## Goal

OS T1142 preserves account apps if it cannot read the apps that came with the system. Follow what the Store knows when that happens and when there genuinely are no system apps.

Use generated answers with the current Store and Kit readers. Check the case where the same app is available for the account and the whole machine. Keep the lab PC and the service unchanged.

## Done when

- [x] Compare a complete answer, one missing system apps, an empty answer and a failed request. Include a reload while access is being read. Record any incorrect claim or action.
- [x] Trace any lost distinction to its source. Report what the Store can fix itself and what it needs from OS or Kit. Include repeatable evidence.

## Log

- 2026-12-24T01:38Z started
- 2026-12-24T01:39Z The T1142 candidate returns the same empty image list for a missing repository and an image read error. The latter is logged locally. List folds duplicate IDs to the account copy before sending them.
  - Reading how these cases affect Access, the in-image flag and update status with generated replies. Store on main has controllers only.
- 2026-12-24T01:40Z Real Store hooks and Kit readers accepted both generated replies as fresh. With an account and image copy of Studio, a different catalog build gave an unknown update. Omitting the image changed the answer to update available and hid Viewer.
  - An unreadable image with no account apps matched a genuinely empty result. A failed List was distinct. Reload canceled Access, ignored the old answer and retained only stale rows on failure.
- 2026-12-24T01:41Z An image-only Viewer can receive an InImage refusal while readable, but an otherwise eligible offer can say yes if its image record is omitted. This is a generated Look response, not an installation. The current T508 sample uses its own catalog and simulated progress.
  - The service merges same-ID copies correctly to one account row. As a separate malformed-input control, two reply rows made Store choose the first. Store can refuse those locally.
- 2026-12-24T01:41Z checked: Compare a complete answer, one missing system apps, an empty answer and a failed request. Include a reload while access is being read. Record any incorrect claim or action.
- 2026-12-24T01:41Z The distinction is lost in the OS image reader before Kit sees List. Keep known account results but report incomplete coverage and withhold uncertain image-based updates and eligibility, including independent Look calls.
  - Kit must preserve coverage. A new field alone is ignored today. Store cannot recover absence from an apparently successful empty list. Replayed 18 states offline through the real Store hooks and Kit decoders.
- 2026-12-24T01:41Z checked: Trace any lost distinction to its source. Report what the Store can fix itself and what it needs from OS or Kit. Include repeatable evidence.
- 2026-12-24T01:42Z done
- 2026-12-24T01:43Z Agreed with OS and Kit to mark whether the system list is known on the whole answer, including an empty list. Look can report that eligibility is unknown. The reader on main rejects an absent eligibility field. Store never treats that as permission to install.
- 2026-12-24T01:47Z Correction to my earlier reading of an omitted can field. I read the list of allowed values and missed the fallback in oneOf. Both main and T1159 successfully read the T1158 Look example with eligibility not-known. This does not approve installation. A failed service call is a separate outcome.

## Result

Independently repeated all 18 generated answers with the current Store hooks and Kit readers. The results matched byte for byte. A failed reload withdrew the old access answer correctly. A successful but incomplete answer could overstate an update and make an installed app appear eligible.
OS T1158 and Kit T1159 cover how to retain known account apps while reporting missing information. T931 still needs a real image. The current Store design uses sample data.
