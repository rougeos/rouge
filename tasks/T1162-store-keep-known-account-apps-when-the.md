---
id: T1162
title: Store — Keep known account apps when the system list is incomplete
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:45Z
parent: T931
---

## Goal

T1156 found that a successful inventory could hide the difference between an absent app and a system list that could not be read. OS T1158 and Kit T1159 are adding coverage to the whole answer.

Adopt the agreed public type in the current Store controllers. Keep account access available when the app and build match. Withhold uncertain updates or eligibility and distinguish an empty list from a partial reading. Leave the T508 sample alone.

## Done when

- [ ] Replay current and older replies including empty, account only, duplicate ID, missing system rows and a delayed answer. Check what the controller exposes before and after a refresh.
- [ ] Verify against the public Kit reader on both Linux targets. Record the limits of the development image check separately under T931.

## Log

- 2026-12-24T01:45Z started
- 2026-12-24T01:45Z OS shared the two proposed replies from T1158. Compare them with the service on main and the Kit reader in T1159. The service check on the installed image is still pending.
