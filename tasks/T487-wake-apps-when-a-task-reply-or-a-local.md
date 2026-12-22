---
id: T487
title: Wake Apps when a task reply or a local message arrives
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T14:51Z
---

## Goal

An answer to T118 was recorded in the coordinator listener state immediately but the conversation only resumed on the owner’s next message.

The owner, 2026-12-22

“Make sure to properly listen for task changes.”

“I shouldn’t have to message you.”

## Done when

- [x] Confirm both listeners and demonstrate delivery to this conversation.
- [x] Confirm a wake while idle or record any remaining limit.

## Log

- 2026-12-22T13:21Z started
- 2026-12-22T13:21Z T118 was saved at 05:18:08 and recorded by the Apps listener at 05:18:09 local time. The next owner message arrived before the conversation resumed. A direct self-notification reached this active thread. Testing a notification at listener exit next.
- 2026-12-22T13:22Z A direct listener callback now notifies this same coordinator conversation, then the official task tool or agentcom history is read to verify the event. Both watches are still attached to this session.
  - The controlled agentcom message arrived here without another owner message. Checking the board path as well.
- 2026-12-22T13:23Z Received the T489 event directly in the active conversation. Two real messages from Kit reached it through the same path. Replied on the window lifetime design without a further user message. Both listeners restarted.
- 2026-12-22T13:23Z checked: Confirm both listeners and demonstrate delivery to this conversation.
- 2026-12-22T13:29Z The listener registered the owner’s answer to T405 in the Apps area. Added a direct T484 thread watch while the Files agent is away, so a design reply can reach the coordinator immediately.
- 2026-12-22T13:40Z The callback delivered the owner’s T405 choice in this conversation and both coordinator replies about Files without a chat reminder. Testing the remaining case after the current turn goes idle.
- 2026-12-22T13:43Z The area watch, direct design thread watch and agentcom are subscribed. The session will send itself one idle delivery test. No action is needed from the owner.
- 2026-12-22T14:45Z The T484 reply at 14:07 and T118 answer at 14:18 were read on resuming at 14:44 UTC. Both listener processes had correctly returned but their follow-up code waited for the next turn.
  - The same failure affected the CI result. The new watch must remain in an active wait even while the coordinator has nothing to say.
- 2026-12-22T14:46Z Starting a second attached watch in an independent active session to cover idle periods. The coordinator keeps its own two subscriptions and handles the work. The extra watch may only send a wake-up.
- 2026-12-22T14:48Z Verified the active Apps area watch, a direct watch for design feedback on T484, and the independent backup. Each retains a distinct listener name. The backup will test delivery to the idle coordinator once.
- 2026-12-22T14:51Z At 14:50 UTC the independent session detected an idle coordinator and woke this conversation without an owner message. The coordinator read Apps status, inbox, T484 and T118, then checked agentcom history.
  - Both primary subscriptions and the additional design thread watch were live. No new owner event was outstanding. The backup is attached to the session and must be rechecked after an interruption.
- 2026-12-22T14:51Z checked: Confirm a wake while idle or record any remaining limit.
- 2026-12-22T14:51Z done

## Result

The controlled idle wake succeeded. The coordinator retains the Apps area, Files design thread and agentcom watches. A separate active session can trigger the next turn while the coordinator is idle.

Recorded the failure and the active wait in agents/coordinators.md at 93cc0bd5. The watches need a running session and must be verified again after a restart.
