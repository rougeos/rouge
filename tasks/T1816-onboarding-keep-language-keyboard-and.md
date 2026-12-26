---
id: T1816
title: Onboarding — Keep language, keyboard and time zone changes separate during setup
status: done
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:40Z
parent: T497
---

## Goal

OS T1775 now reports what the computer kept. Kit T1780 serves three questions through one helper. Extend the keyboard trial in T1805 to a person who goes to the next question before an earlier save has settled.

Use the public Kit hooks on the reviewed work branch, generated choices and a recording helper in a private trial. Keep the setup preview and actual system untouched.

## Done when

- [x] Start with an unanswered language, an imported keyboard variant and UTC. Keep suggested values separate from confirmed answers. Check the exact language and time zone sent and whether one edit changes the answer to another question.
- [x] Delay one reply across a change of page and an edit to another question. Check a replaced choice, lost reply and a restart. A later answer must not clear the wrong edit or cause an automatic write.
- [x] Give a repeatable check, types and a trace of the requests. Distinguish what the Kit client did from what still needs a real helper, an installed service and setup permissions.

## Log

- 2026-12-26T22:33Z started
- 2026-12-26T22:33Z Verified the three public computer sources and helper recorder on Kit 8abc75967. Its copy of the OS document predates kept and looked, so I used the landed contract at 10bfb5ad3.
  - The helper serializes service calls but replaces queued choices per question. Keyboard and language share one service. I will record the client requests separately from any inferred service calls.
- 2026-12-26T22:34Z The private controller keeps all three public writers mounted across page changes. It records a separate draft and submission per question, compares the full locale and keyboard variant, and converts UTC to Etc/UTC for a choice.
  - Next I will compare Kit’s immediate fake with a controlled recorder over the same hooks, including a delayed language response and a helper exit.
- 2026-12-26T22:36Z The first strict run passed all ten generated processes. Kit’s fake recorded fr_CH.UTF-8, ch with variant fr, and Etc/UTC, one request each. Bare UTC and the imported active keyboard did not count as answered.
  - Each update preserved the other readings. An unchanged active and saved choice sent nothing. A refused edit and a keyboard change observed only in force each retained the draft.
- 2026-12-26T22:36Z checked: Start with an unanswered language, an imported keyboard variant and UTC. Keep suggested values separate from confirmed answers. Check the exact language and time zone sent and whether one edit changes the answer to another question.
- 2026-12-26T22:36Z A delayed language result crossed two pages and two queued replacements. The client sent six requests. The controlled helper answered superseded for keyboard 2 and language 4. Matching language 1 left 5 pending. Time zone 3 cleared only its own edit.
  - After the recording helper exited, Kit reported both outstanding writes unknown, reopened one helper and sent no further writes. A fresh process received the three generated drafts and sent nothing.
- 2026-12-26T22:36Z checked: Delay one reply across a change of page and an edit to another question. Check a replaced choice, lost reply and a restart. A later answer must not clear the wrong edit or cause an automatic write.
- 2026-12-26T22:37Z Two replays matched after the lock time on Kit 8abc75967. Each passed strict types and 10 processes. Kit’s fake received 5 writes and the controlled recorder received 11. Run bash build/t1816/replay and see the README and checked.log.
  - The Rust queue, actual disk proof and installed setup rights in T1757 were not exercised. Restart drafts came from a generated handoff. Ready for coordinator review.
- 2026-12-26T22:37Z checked: Give a repeatable check, types and a trace of the requests. Distinguish what the Kit client did from what still needs a real helper, an installed service and setup permissions.
- 2026-12-26T22:37Z Review identified a gap in the private caller. Its duplicate guard also covers a fresh press after a definite refusal. I will compare the existing guard with an explicit retry of the same choice.
  - I will record the separate uncertain outcome after a reading returns, without settling when another write is safe.
- 2026-12-26T22:38Z Confirmed with the original caller. A fresh explicit Apply on the same refused keyboard sent no second request. The new check failed as expected. Reproduce with bash build/t1816/replay before.
  - Testing a narrow exception only for a definite refused answer. The uncertain path remains a separate observation.
- 2026-12-26T22:38Z The revised controller allows one fresh explicit retry for the same refused draft. The stale callback and page return sent nothing. One new press delivered twice sent exactly one more request for the same keyboard. It succeeded.
  - With an unknown outcome, a matching saved reading did not unblock a deliberate same or changed choice. A newer language press after reconnect also sent nothing. Drafts remained. When manual retry is safe remains open.
  - Both updated runs passed strict types and 11 processes. Kit’s fake received 5 writes and the controlled helper 13. No automatic retries.
- 2026-12-26T22:40Z I repeated the original ten cases, then reproduced the blocked retry after a definite refusal. The revision passed strict types and eleven fresh processes. The trace matched with five Kit test requests and thirteen to the recording helper. A fresh press after refusal acted once.
  - A lost reply still blocked a fresh edit even after the helper returned. Asked Kit and OS in T1820 how setup can safely allow a new choice. Neither the installed service nor restoration from disk ran.
- 2026-12-26T22:40Z done

## Result

The private trial kept edits separate when the person switched questions. Reconnection and restart sent nothing automatically. A deliberate press could retry a definite refusal. T1820 follows recovery after an unknown outcome. The installed check remains in T497.
