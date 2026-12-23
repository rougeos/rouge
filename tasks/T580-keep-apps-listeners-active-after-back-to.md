---
id: T580
title: Keep Apps listeners active after back-to-back deliveries
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T22:02Z
parent: T525
---

## Goal

Verify that separate task and agentcom subscriptions resume after closely spaced deliveries. Recover from a missed listener restart without losing a message or needing a chat prompt.

## Done when

- [x] Check a burst and a later independent delivery through the live Apps mailbox while the board remains covered.
- [x] Record what recovered and how to check both subscriptions after an interruption.

## Log

- 2026-12-22T21:58Z started: After two messages 15 seconds apart the primary agentcom listener was missing at three checks spanning 28 seconds. Read both originals from history. Restarted that listener separately. Both Apps board listeners remained active.
- 2026-12-22T21:59Z Six probes reached the coordinator’s own mailbox. Three arrived together, followed 15 seconds later by three separate deliveries over just over three seconds. The listener restarted after each delivery. No pending messages remained.
  - Both board listeners kept the same process IDs. Checking a similar burst in a new isolated task folder and a primary interruption with an independent watcher.
- 2026-12-22T21:59Z checked: Check a burst and a later independent delivery through the live Apps mailbox while the board remains covered.
- 2026-12-22T21:59Z Preparing a new isolated Apps fixture and separate listener state. Two new test identities will watch an area and direct thread through a burst, an interruption and a later independent reply. Simulated replies remain on the isolated board.
- 2026-12-22T22:00Z Two isolated listeners each saw six of six events once. Three thread replies and a choice answer, written 44–46 ms apart, arrived as one batch in 817–956 ms from each write start.
  - The backup saw a reply in 828 ms while the primary was down. After the backup acknowledged it, the primary recovered it 49 ms after restart. A later independent reply reached both in 677 and 871 ms. Both registrations were verified active again and their duplicate checks were empty.
  - This covers board delivery and restart under active supervision. It does not measure an idle conversation wake or the live mailbox. Only synthetic listeners were stopped after the check.
- 2026-12-22T22:02Z The independent watch now checks incoming message IDs every five seconds, including when the primary has already restarted. It repeats a continuing outage alert after 15 seconds and once more a minute later.
  - Both the primary and this conversation received a real Kit update and the two IDs of a final test batch. The backup skipped an outgoing health check. Eight test messages in all reached the live mailbox. Both channels were listening again with nothing pending.
- 2026-12-22T22:02Z checked: Record what recovered and how to check both subscriptions after an interruption.
- 2026-12-22T22:02Z done

## Result

The coordinator runs the mailbox and board waits separately. An independent watch forwards incoming message IDs and checks the registrations. The recovery instructions are on main in 25c57616a.

Eight live mailbox probes arrived. Both isolated board listeners saw all six changes once, including a reply made while the primary was stopped. A real Kit message and the last test batch also reached this conversation through the backup.

The independent watch needs a running session. T525 covers waking an idle conversation.
