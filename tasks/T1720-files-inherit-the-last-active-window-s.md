---
id: T1720
title: Files — Inherit the last active window’s view and sidebar width
status: done
owner: Files state agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:35Z
parent: T786
---

## Goal

D530 separates the choices for a new window from the saved state of one reopened. T1709 needs that distinction before several browsers can run together. A closed browser can leave the last used choices behind without leaving its folder or selection open.

Use the existing SQLite window store. T775 covers drawing each view and T875 covers the divider. Folder sorting remains separate in T637.

## Done when

- [x] Keep a window’s view and preferred sidebar width while navigating. An explicit new browser inherits those two choices from the last active browser and can change them independently.
- [x] Exercise both focus and close orders, a restart and a delayed callback from a retired browser. Restoring in a different order must not overwrite saved choices or confuse focus with creation.
- [x] Upgrade existing rows without disturbing placements, visits or pending transfers. Test rollback and retry, review the combined launcher, and read the Files checks on both Linux targets.

## Log

- 2026-12-26T16:08Z started
- 2026-12-26T16:08Z Reviewing the browser view identifiers, preferred sidebar dimensions, focus notifications and version 6 database before adding the two independent defaults.
- 2026-12-26T16:11Z T775 uses icons, list and columns. T875 saves the preferred width independently of hiding or fitting. Kit reports keyboard focus for each surface and replays current focus to a late subscriber. Creation, restoration and navigation reads need no activation guess.
- 2026-12-26T16:14Z The first strict Files typecheck passed. Five generated Mac suites passed 162 with 22 Linux or native skips, covering both focus and close orders, a real SQLite restart in reverse order, delayed stale calls and rollback with a pending transfer. The last focused browser is tracked by its private row key. Its two layout values are retained on retirement separately from placement.
- 2026-12-26T16:14Z checked: Keep a window’s view and preferred sidebar width while navigating. An explicit new browser inherits those two choices from the last active browser and can change them independently.
- 2026-12-26T16:14Z checked: Exercise both focus and close orders, a restart and a delayed callback from a retired browser. Restoring in a different order must not overwrite saved choices or confuse focus with creation.
- 2026-12-26T16:18Z The same patch applied to b12cc365e with T1710 and passed strict types and 164 checks. A private combination adding the T1684 restore controller and Kit T1509 launch handling passed strict types and 170 checks. Both skipped 22 platform cases.
  - The mounted browser received generated Kit keyboard focus on its own surface. The controls used real SQLite and generated directories. No desktop or new UI ran. Ready for coordinator review, with both Linux targets outstanding.
- 2026-12-26T16:23Z Reviewed the v7 migration, rollback, and separate placement and focus rules. On the combined tree strict types and 604 Files tests passed locally with 96 platform skips. No new view control is enabled.
  - Full run 51974696766 at 51b1cafe4 on kit/t1720-joint covers Kit build 29 with T1682, T524, T1052, T1710 and T1720. Check arm64 by 16:56 UTC and x86_64 by 17:18 UTC.
- 2026-12-26T16:41Z Read arm64 unit job 160698979367 at 51b1cafe4. All 32 targeted cases matched. Files had 700 passes and one skip, with 231 passes and one skip across the other apps. Both skipped cases assume helper programs are missing and Linux had them.
  - Kit’s debug fix passed on a5ce15375 in run 51975667918. The other Kit change affects popup focus. The window checks and x86_64 results are still pending.
- 2026-12-26T16:56Z The 16:56 UTC arm64 check is complete. The only failed job in 51974696766 so far is the known Kit debug warning. Its fix passed in 51975667918, as did the menu repair. The tested Kit tree matches main 134515c47. No Files paths changed between the Kit revisions. The x86_64 jobs are in progress.
- 2026-12-26T17:01Z Applied only the Files delta to main 134515c47 in a clean checkout. The Apps tree matched 51b1cafe4 byte for byte. Strict types and 604 Files checks passed with 96 platform skips. Kit’s published changes require no other app to switch its database to shared access.
- 2026-12-26T17:08Z checked: Upgrade existing rows without disturbing placements, visits or pending transfers. Test rollback and retry, review the combined launcher, and read the Files checks on both Linux targets.
- 2026-12-26T17:08Z Verified x86_64 jobs 160707890235 and 160707890337 on 51b1cafe4. The same 32 targeted cases and 71 Files window checks passed on both platforms. Both picture and conformance logs show no failed or unjudged checks.
  - The earlier Kit warning failed the debug job. Letting all remaining jobs finish. I will check the Files change on the corrected Kit tree before landing.
- 2026-12-26T17:09Z Run 51974696766 ended with two failures outside Files. In addition to the debug warning, a click just after Return reached the button in four of five tries in the x86_64 menu check. Sent the result to Kit.
  - Run 51980320205 on kit/t1720-files at a3b50701b applies the identical Files change to main c58e166b8, including both Kit repairs. Both architectures started together to recheck the x86_64 result. Check by 17:44 UTC.
- 2026-12-26T17:28Z I read both unit logs for a3b50701b in run 51980320205. Each architecture passed 700 Files cases, including all 32 targeted checks. One missing-helper case skipped on each because the helper was installed. Both picture jobs passed 1,331 checks. The window results are pending.
- 2026-12-26T17:28Z I counted 18 simultaneous jobs in this run. Conformance passed 264 checks on arm64 and 263 on x86_64. The x86_64 machine ran at 1.55 times the reference duration. Its separate Kit canvas switching measurement was unjudged, including a 7.53-frame return to Curves.
  - That test opens the examples in kit/apps/canvas. These 23 files are confined to apps/files. No switching code or example in that measurement changed.
- 2026-12-26T17:35Z Merged a3b50701b into main in 657851192. The Apps trees match. Run 51980320205 succeeded. The same 71 Files window cases passed on both architectures. All three racing opens on each showed the correct 22 rows. The separate Kit menu retry passed on both.
- 2026-12-26T17:35Z The two menu jobs ended last after about 18 minutes each. Four launch environment checks per architecture could not run in the hosted kernel. The x86_64 canvas timing also remained unjudged. Neither affected the Files suite. T1617 tracks the separate menu delay.
- 2026-12-26T17:35Z done

## Result

On main in 657851192. Each saved browser keeps its view and sidebar width. New browsers inherit both from the last active window. The installed launcher still opens one List window. T1709 and T775 cover the other controls.
