---
id: T1162
title: Store — Keep known account apps when the system list is incomplete
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T931
---

## Goal

T1156 found that a successful inventory could hide the difference between an absent app and a system list that could not be read. OS T1158 and Kit T1159 are adding coverage to the whole answer.

Adopt the agreed public type in the current Store controllers. Keep account access available when the app and build match. Withhold uncertain updates or eligibility and distinguish an empty list from a partial reading. Leave the T508 sample alone.

## Done when

- [x] Replay current and older replies including empty, account only, duplicate ID, missing system rows and a delayed answer. Check what the controller exposes before and after a refresh.
- [x] Verify against the public Kit reader on both Linux targets. Record the limits of the development image check separately under T931.

## Log

- 2026-12-24T01:45Z started
- 2026-12-24T01:45Z OS shared the two proposed replies from T1158. Compare them with the service on main and the Kit reader in T1159. The service check on the installed image is still pending.
- 2026-12-24T01:47Z Kit 27948c9c3 provides imageApps, an optional isInImage value and an unknown offer result. Kit already collapses repeated IDs to the first row and warns. The Store receives no second row.
  - Using only the reader, its service name dependency and the shared test fixture as a temporary overlay. The controller can pass public values through without another interpretation.
- 2026-12-24T01:49Z All 43 Store checks passed on the Mac with Kit 27948c9c3. The focused type check covered every Store consumer. Delayed Access and Look replies stayed retired across refresh. An incomplete list stayed fresh and distinct from a failed reload with stale rows.
  - The exact OS examples also passed in a separate replay. Account Access matched and its explicit negative update survived. Eligibility for the second app remained unknown.
  - An older service can still report update or install eligibility positively while image coverage is unknown. That is no proof of absence. These are controller facts only, with no UI or action change.
- 2026-12-24T01:49Z checked: Replay current and older replies including empty, account only, duplicate ID, missing system rows and a delayed answer. Check what the controller exposes before and after a refresh.
- 2026-12-24T01:49Z blocked: Awaiting Apps review and the joint Linux checks with Kit T1159. The temporary Kit overlay has been removed. T931 tracks the separate installed-image check.
- 2026-12-24T01:50Z Verified 3e1c137cd on its exact Kit parent 27948c9c3. The focused consumer type check, all 43 Store tests and a separate replay using OS service examples passed on macOS. Kit carries the coverage through the existing controller. The change adds regression cases and documents the public field.
  - Requested both Linux results with Kit T1159. No live installation or design checks ran.
- 2026-12-24T01:50Z blocked: Waiting for Kit to check the new Store cases on both Linux targets with T1159.
- 2026-12-24T01:54Z Kit confirmed 27948c9c3 and 3e1c137cd together for its seventh shared build. The two Linux results will come from that run.
- 2026-12-24T02:50Z Verified that 801f41ee6 in kit/joint-g0 carries the reviewed 3e1c137cd change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T02:58Z Compared the four saved replies with a9c4f39b7 on main. All four matched exactly. Replayed the proposed Store and Kit from f6ee2317a against that new interface and those OS answers on macOS. All 57 tests passed without skips, including the comparison skipped by the older reader.
  - This checks the recorded replies. T931 still needs the updated image and both Linux results for T1162 are pending.
- 2026-12-24T03:02Z Kit confirmed it will include the new OS service files and reader comparison in the seventh build.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as c453e3222 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Verify against the public Kit reader on both Linux targets. Record the limits of the development image check separately under T931.
- 2026-12-24T05:06Z done

## Result

Store tests cover partial system lists, duplicate entries and late access replies using the public Kit reader. A missing system entry stays unconfirmed. Previously known account apps remain available.

The installed service check follows in T931 with OS T1142.
