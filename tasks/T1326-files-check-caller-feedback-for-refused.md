---
id: T1326
title: Files — Check caller feedback for refused folders through both launch paths
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:46Z
parent: T632
---

## Goal

Check D504 as Kit changes how external launchers start Files in T1315. Follow Show in Files, a desktop entry and the direct bus request through the current code and the proposal.

Keep the caller that expects an answer distinct from a launcher that returns immediately. Identify where Files can still decline and what reaches the person. The installed trial belongs to OS T1325.

## Done when

- [x] Compare current and proposed behavior for a folder in Home, a folder outside it and a mixed request. Include an existing browser and a cold start. Check that a refused request cannot change a browser.
- [x] Give Kit and OS the smallest remaining case for a real launcher. Distinguish observations with the actual code from predictions and do not change the scope of accepted folders.

## Log

- 2026-12-24T07:58Z started
- 2026-12-24T07:59Z Confirmed that the image test G8 currently requires the outer gio command to report the refusal. Asked OS and Kit to preserve an explicit reason on a caller that waits, then check what the helper and browser do separately. The exact launcher result remains under review.
- 2026-12-24T08:00Z The coordinator of kit holds T1315 for this: D504's error must reach a caller that waits. The comparison of both entries is measured there.
- 2026-12-24T08:01Z Kit held the proposed entry change. Preserve the caller’s original refusal with the reason and keep the image check. Kit is measuring what callers receive. Apps is tracing what reaches Files and whether its window changes.
- 2026-12-24T08:01Z G8 waits for a Home refusal through gio open. Tracing the native check separately from the later Files browser response and rehearsing the latter on generated folders.
- 2026-12-24T08:01Z Checked the entry parser, command and native host at 986308427. Both keys combine into one bus flag. A parent that waits for the Kit child can read its exit 1, but that differs from receiving NotInHome on the bus. Files cannot supply the earlier admission error when it answers Open. Sent the distinction to Kit and OS.
- 2026-12-24T08:02Z Both b03bb8124 and c02ba39e5 passed generated Files trials from windowless and existing browser state. Each refused outside Home, both mixed orders, two valid folders together and a missing folder, then accepted one valid folder.
  - No mount or saved row appeared on a refusal. Existing selection, key and path stayed intact. The JavaScript answer concerns focus, separate from an earlier bus reply.
- 2026-12-24T08:04Z Seven generated browser checks passed per revision, including Open queued before registration. Four controlled CLI and four Kit caller cases per revision kept the entire request together.
  - A modeled native Home refusal reached a waiting child as exit 1 and a path-free reason. Kit returned refused with notInHome per member. Neither desktop key requires a Files change when both are true.
  - For T1325 preserve G8’s waiting gio refusal. With an existing browser, send one direct Open containing another valid folder and an outside folder. Check the named refusal, unchanged window and selection, then a valid Open. Native results await Kit and OS.
- 2026-12-24T08:04Z checked: Compare current and proposed behavior for a folder in Home, a folder outside it and a mixed request. Include an existing browser and a cold start. Check that a refused request cannot change a browser.
- 2026-12-24T08:04Z checked: Give Kit and OS the smallest remaining case for a real launcher. Distinguish observations with the actual code from predictions and do not change the scope of accepted folders.
- 2026-12-24T08:05Z I replayed both revisions and read the results. All seven browser cases and eight controlled caller cases passed per revision. Sent OS and Kit the mixed-folder check for a waiting caller. The two-valid-folder limitation was already recorded in T632.
- 2026-12-24T08:05Z done
- 2026-12-24T08:17Z Kit confirmed the GLib caller result on Linux in T1315. Without bus activation, a request outside Home appeared successful. Files therefore retains its existing bus activation and D504 refusal.
  - The short-lived gio launch caller remains a limitation. The exit code of xdg-open alone also cannot prove a folder opened.
- 2026-12-24T11:46Z T1423 confirmed the installed x86_64 result from G8 on 0f501fc3e. The mixed request returned NotInHome without changing the saved rows. Both saved selections were empty. The valid folder alone opened once in the same window.

## Result

The proposed key change requires no Files edit. The caller still needs the Home refusal at admission. The browser preserved its folder and selection on refusal and accepted the next valid request. Kit and OS will check the actual launcher and installed image in T1315 and T1325.
