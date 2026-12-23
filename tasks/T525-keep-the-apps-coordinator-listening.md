---
id: T525
title: Keep the Apps coordinator listening throughout design review
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T15:07Z
parent: T487
---

## Goal

The T487 idle test only proved a synthetic wake. T484 feedback reached the backup before the coordinator acted.

Keep the official listeners under the coordinator and keep a wait active on real events. Check the entire path from an actual event to handling, including restarting the listeners.

## Done when

- [x] Show that real events wake the coordinator before another owner message and that the next watch is active.

## Log

- 2026-12-22T14:54Z Combined --area apps and --task T484 in the coordinator listener. Both it and agentcom restart before reporting each batch. An active wait receives events directly.
  - The design agent now stays in a separate active wait on the current thread. The coordinator retains responsibility for reading and acting on each change.
- 2026-12-22T15:00Z A real T484 reply arrived at 14:58 UTC without another chat message. The backup reported it at 14:58:16 and the Files agent acknowledged all three requests at 14:58:20.
  - The coordinator recovered the same reply at 14:59:29 after a context refresh. Checked all three subscriptions, read the original and assigned the changes. Testing missed-event recovery on an isolated board.
- 2026-12-22T15:02Z T484 iteration 4 was posted within the same review, covering all three requests.
  - On an isolated board the coordinator received three thread replies and an answer in 489, 423, 376 and 299 ms from the start of each write. Two replies landed 47 ms apart. Read and acknowledged the batch and checked the second choice.
  - Stopped just the isolated primary. The independent listener saw reply 5 in 685 ms and the primary recovered it on restart. Both were listening again.
- 2026-12-22T15:03Z Idle test 6 failed. Both listeners received it, but the handoff to an idle test subagent returned an error. No new turn or acknowledgment appeared in 30 seconds. Keeping direct waits active and checking the handoff.
- 2026-12-22T15:04Z Probe 7 returned an explicit Codex error. Direct app-server input is unavailable for multi-agent subagents. The live destination is the parent conversation. Testing the supported destination separately.
- 2026-12-22T15:06Z The same handoff succeeded twice to an idle, ordinary Codex conversation copied for this test. Before each write we verified the destination was idle. Each reply started a distinct turn with no owner chat.
  - From write start to observed active turn, 3.649 s and 4.653 s. To the matching acknowledgment in the isolated task, 23.665 s and 9.965 s. Both turns returned to idle.
  - Use the coordinator thread as the destination. The independent listener runs in its own active session. It forwards IDs and leaves the original reply on the board for verification.
- 2026-12-22T15:07Z checked: Show that real events wake the coordinator before another owner message and that the next watch is active.
- 2026-12-22T15:07Z Recovery instructions landed on main in 3b1e3fec. Rechecked both Apps subscriptions, the independent watch and the design agent on T484. The test receiver was archived after both turns.
- 2026-12-22T15:07Z done

## Result

The 14:58 UTC Files reply was acknowledged without a chat reminder, all three requests were delegated and iteration 4 followed. Both subscriptions were running after the event.
The isolated tests recovered a missed reply after a stopped primary and twice started a fresh turn on an idle coordinator copy. Each turn read and acknowledged the matching task change.
The independent listener needs an active Codex session. Restart instructions and the delivery check are in agents/coordinators.md at 3b1e3fec.
