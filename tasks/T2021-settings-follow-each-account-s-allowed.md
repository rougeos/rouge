---
id: T2021
title: Settings — Follow each account’s allowed actions when administrator rights change
status: done
owner: Settings accounts agent
area: apps
created: 2026-12-27
updated: 2026-12-27T10:01Z
parent: T498
---

## Goal

T1813 clarified two cases for Settings. One of two administrators may give up their own right. An account recovered without a display name still has a sign-in name and may allow an administrator to act.

Check the existing Kit mapping with generated replies in an isolated caller. Keep the work on the list and its presentation. No live service, account changes, password fields or screen design.

## Done when

- [x] Compare the current list with the proposed examples, including the last administrator and a recovered row without a display name.
- [x] Follow a change of allowed actions in an open list. Check the visible name and the controls that would remain available. Use generated data and no service calls.
- [x] Replay the comparison and distinguish what needs the stage three service, Kit and the Settings design.

## Log

- 2026-12-27T09:59Z started
- 2026-12-27T10:00Z Kit maps each known action directly from the row and keeps a missing display name as undefined. An account’s revision may stay the same when its allowed actions change.
  - I will watch a generated list with the Kit file reader and compare a caller using each fresh row with one that caches by account and revision.
- 2026-12-27T10:01Z The current Kit reader mapped the generated stage 1 and both proposed stage 3 lists without a change.
  - It returned four actions for one of two administrators and two for the last administrator. The last one could still edit their profile and change their password.
  - A recovered row kept its sign-in name and both management actions with no display name. Add remained unavailable in all three examples.
- 2026-12-27T10:01Z checked: Compare the current list with the proposed examples, including the last administrator and a recovered row without a display name.
- 2026-12-27T10:01Z One open Kit list reported six readings from generated file replacements. The Settings model kept selection by ID and took the name and actions from each reading.
  - A trial cache keyed by ID and revision wrongly kept both removal and administrator controls. Filtering for a display name hid a recovered row that still allowed both actions.
  - A change to allowed actions alone took the recovered row from two controls to zero and back. A malformed list cleared every row. This tested presentation data only, with no account operation or live service.
- 2026-12-27T10:01Z checked: Follow a change of allowed actions in an open list. Check the visible name and the controls that would remain available. Use generated data and no service calls.
- 2026-12-27T10:01Z I repeated all six readings and checked the 13 example lists on main with the current Kit reader. I applied the proposed action changes to copies in memory. The last administrator retained profile and password changes. A recovered row retained its sign-in name.
  - The simulated third stage allowed an administrator to give up their right only when offered, without enabling Add. The amended fourth stage also allowed Add. Compare the published lists with Kit after T1813 lands. Screen integration waits on T372.
- 2026-12-27T10:01Z checked: Replay the comparison and distinguish what needs the stage three service, Kit and the Settings design.
- 2026-12-27T10:01Z done

## Result

The existing Kit reader handled both proposed cases. Use the current actions on each row, even when its account ID and revision have not changed. A recovered account with no display name can still be shown by sign-in name.

The caller used generated rows. The examples on main still predate the change. The service, the Settings screen and real account changes were outside this trial.
