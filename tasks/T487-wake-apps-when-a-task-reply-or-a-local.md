---
id: T487
title: Wake Apps when a task reply or a local message arrives
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T13:43Z
---

## Goal

An answer to T118 was recorded in the coordinator listener state immediately but the conversation only resumed on the owner’s next message.

The owner, 2026-12-22

“Make sure to properly listen for task changes.”

“I shouldn’t have to message you.”

## Done when

- [x] Confirm both listeners and demonstrate delivery to this conversation.
- [ ] Confirm a wake while idle or record any remaining limit.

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
