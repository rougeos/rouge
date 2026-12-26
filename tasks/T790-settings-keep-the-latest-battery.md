---
id: T790
title: Settings — Keep the latest battery subscription alive on a quick return
status: done
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T12:13Z
parent: T498
---

## Goal

Watch power.battery, stop, then watch again. In T498 the second helper reported 59 after the first reported 46. A late exit of the first made the second unknown. Another helper started after one second.

The same race may affect other families. Also distinguish a missing IsPresent from explicit absence and check recovery after an initial failed bus connection.

## Done when

- [ ] Ignore lines and exits from the retired helper. Confirm the final unsubscribe closes the current helper without a spare restart.
- [ ] Exercise recovery and missing values with a controlled source. Report any remaining limits to Settings.

## Log

- 2026-12-23T12:13Z done

## Result

The same fault as T793, filed in the same minutes: T793 holds the work, with an agent on it. This task's two points are in T793's list.
