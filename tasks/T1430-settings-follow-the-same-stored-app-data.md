---
id: T1430
title: Settings — Follow the same stored app data through removal and reinstall
status: done
owner: Apps storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:06Z
parent: T802
---

## Goal

T1418 followed the app’s saved data on a test image. Replay those observations through the reviewed Settings storage calculation and compare which app row the person can trust before and after removal. Check how gaps in either inventory affect the answer.

## Done when

- [x] Show the reported state of each row at installation, update, removal and reinstall. Distinguish actual observations from any generated input, including sizes and missing inventories.
- [x] Check for double counting and stale claims. Record the smallest missing information from OS or Kit and any misleading result. Leave design choices open.

## Log

- 2026-12-24T11:59Z assigned: Apps storage agent
- 2026-12-24T12:01Z started
- 2026-12-24T12:02Z Verified the saved T1418 reports. List and account Flatpak counts were 1, 1, 0 and 1. The update kept installation 1 and reinstall of the same second build created installation 2.
  - The app and independent account reader matched five, ten, six and six sample files across the stages. While absent only the account reader ran. There is no measured app total, allocation, savings or retained-data record in these observations.
- 2026-12-24T12:03Z At 9c03aea91 the calculator returns no named rows when supplied just the program observations and no app data reading. The bytes, split and possible savings remain unknown.
  - Supplying a named row from the fixture’s independent evidence, still with unknown size, gives active, active, retained, active. This is a projection. Store List did not supply that retained row.
  - Both launches of the second build used the same program reference, but Kit’s installation selector distinguishes the two aliases. Settings cannot identify an installation from the storage row.
- 2026-12-24T12:03Z checked: Show the reported state of each row at installation, update, removal and reinstall. Distinguish actual observations from any generated input, including sizes and missing inventories.
- 2026-12-24T12:04Z The saved inventory fields match before first installation and after removal, although the independent sample checks went from zero to six. Immediately before removal and on reinstall the saved program fields differ only by installation alias.
  - On 16 generated pairings of report times, six changed the active or retained classification. Another four pairs used the same reference for a different installation without changing that classification. These combinations were constructed offline.
- 2026-12-24T12:04Z The unchanged calculator passed all 17 tests. The 48 generated coverage combinations gave 18 active rows, 29 unmatched and one retained. Twenty further cases covered overlaps, incomplete data, duplicate references and stale answers.
  - Two account branches and one image copy counted 600 generated private bytes once. An old positive copy still gives active with partial coverage. A named row without proof still gives retained when both program lists are complete and empty.
- 2026-12-24T12:05Z Minimum handoff for T770, Kit T1331 and T803 is positive current ownership or kept status and a way to retire obsolete entries, including positive starts. Both lists, the starting copy and private data need to describe one current app reading. Withhold a failed association, keeping any independent total.
  - The prepared replay matched byte for byte and all archived hashes verified. No new guest, live account, service or UI was used. Design and removal policy stay open.
- 2026-12-24T12:05Z checked: Check for double counting and stale claims. Record the smallest missing information from OS or Kit and any misleading result. Leave design choices open.
- 2026-12-24T12:05Z blocked: Offline replay and supporting observations are ready for Apps coordinator review.
- 2026-12-24T12:06Z I compared the source and tests with 9c03aea91 and the input with T1418. My independent and packaged replays matched. All 17 calculator tests passed.
  - The app lists look the same before installation and after removal even with six known saved samples. Combining data and program lists from different observations changed six of the 16 simulated labels. No local stale row was measured in a real Settings window.
- 2026-12-24T12:06Z done

## Result

Settings can account for the shared data once. It needs the association from the app service before labeling data left by an absent program. Generated combinations exposed the danger of joining reports from different times.
