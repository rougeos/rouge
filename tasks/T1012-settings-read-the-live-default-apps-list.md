---
id: T1012
title: Settings — Read the live Default Apps list through Kit
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T645
---

## Goal

Use the public Kit T999 reader in the Settings controller. Replace the proposed row and answer types with the shared ones. Keep one list per refresh, localized search, retry and direct invitations together. Do not register a Settings window or change the default.

## Done when

- [x] Work against the actual list and detail calls. Check recovery from a failed refresh and stale answers with the T1009 cases. Repeated render effects and query changes must not repeat the same list read.
- [x] Check the public contract with Kit and the Settings tests on both Linux architectures before landing. The installed service and page interaction stay in T645.

## Log

- 2026-12-23T20:05Z started
- 2026-12-23T20:06Z Using T999 at 41db2ce46 in a separate test snapshot. The Settings controller now owns one list read, the prepared localized search and direct invitations. Replaced proposed types with Kit KindApps, KindResult and KindsResult. Added only the existing Kit intl workspace dependency and matching lock entry.
- 2026-12-23T20:07Z Settings scoped no-emit and 21 tests passed against the T999 snapshot using the real public readers with controlled host replies. Strict Mode repeated mount, refresh presses and query changes shared one pending read. Verified failed refresh, missing host method, retry, null or absent metadata, delayed detail retirement, fresh mount, unlisted type, language changes and a successful empty list.
- 2026-12-23T20:08Z Reproduced a review finding with a page-only invitation. It returned page during the pending list. Now every detail waits for a successful list. A page-only invitation survives timeout and retry but clears if the person leaves while waiting. The case made three list calls and zero detail calls.
  - All 22 local Settings tests passed against 41db2ce46 on two starts, including the pseudo-language search case. Type and diff checks passed. No real service, preference change or UI.
- 2026-12-23T20:08Z checked: Work against the actual list and detail calls. Check recovery from a failed refresh and stale answers with the T1009 cases. Repeated render effects and query changes must not repeat the same list read.
- 2026-12-23T20:08Z blocked: Waiting for Apps review and T999 on a joint Kit branch or main. Both Linux checks remain open.
- 2026-12-23T20:08Z unblocked: Reviewed b0ce8fc0 with the public readers at 41db2ce46. The page-only invitation test caught the earlier detail shown during loading. The revised case passes through timeout, retry and departure. Sign the reviewed files locally. This change follows T999.
- 2026-12-23T20:09Z Signed the six approved paths locally as 251925354 on 6be36149c. The committed diff matches the approved patch byte for byte. No push.
- 2026-12-23T20:09Z blocked: Waiting for T999 and joint Kit checks on both Linux architectures before landing.
- 2026-12-23T20:09Z Verified signature and diff of 251925354. Kit has the request for a joint run after T999. The previous three changes are scheduled for the fifth batch.
- 2026-12-23T20:22Z Kit confirmed it will include the Settings reader 251925354 with T999. The three invitation and search patches already match the reviewed versions on the joint branch at c2c449a1d.
- 2026-12-23T20:50Z Kit reported that the T999 application list passed its focused checks at 56799a5ce. All 16 deliberate faults were detected. The signed Settings change 251925354 can join it. The combined workflow and translated names on the image still need checking.
- 2026-12-23T20:52Z Reviewed e1edb069b in the combined branch at 561377b63. The Settings files match 251925354 and the lockfile adds the same localization dependency. The other lockfile difference is Kit’s separate file access dependency. Both Linux workflow results are still needed.
- 2026-12-23T23:18Z On main in 5beaba266. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 35 Settings tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Check the public contract with Kit and the Settings tests on both Linux architectures before landing. The installed service and page interaction stay in T645.
- 2026-12-23T23:18Z done

## Result

Settings reads Default Apps through Kit and preserves an invitation through a retry. Controlled service replies covered the connection. Installed interaction stays in T645.
