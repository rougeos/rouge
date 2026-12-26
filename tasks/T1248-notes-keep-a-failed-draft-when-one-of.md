---
id: T1248
title: Notes — Keep a failed draft when one of two windows closes
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:28Z
parent: T496
---

## Goal

T978 protects a rejected edit from an ordinary Quit. Kit can also close one window while another remains. Determine whether a failed edit survives that Close, including one delivered before the next render.

Exercise the existing Notes controller and Kit window lifecycle with generated data, without changing the pending Notes design.

## Done when

- [x] Try closing the clean and the affected window, before and after a render, with the other still open. Compare a reported draft with a missed registration. Identify which path can lose the edit.
- [x] Show the smallest supported way to preserve the draft through an ordinary Close, retry it once and confirm from a fresh reader. Distinguish the limits for forced exit and the open recovery question.

## Log

- 2026-12-24T05:24Z started
- 2026-12-24T05:24Z Current Kit holds the close of a non-final window at most half a second when work is registered. This runs onClose, independently of the Quit question. T978 stores a rejected draft in the mounted hook. I will compare keeping that hook above the Window with putting it inside, including a missed notification and a held close that expires.
- 2026-12-24T05:25Z With real SQLite capacity failures and Kit’s JS Window dispatch, the affected editor inside its Window lost the draft on Close both before and after the next render. Registration only held the close. Ignoring the held request lost it when the modeled hold expired. Closing the clean window left the draft intact.
  - A stable owner above a replaceable Window kept the editor and its failed text through the same close events. After one missed notification that editor needed another report to protect a later Quit.
- 2026-12-24T05:26Z checked: Try closing the clean and the affected window, before and after a render, with the other still open. Compare a reported draft with a missed registration. Identify which path can lose the edit.
- 2026-12-24T05:26Z Two 26-case runs matched with Notes a07196991 and Kit 8ecd928a7. A stable editor owner remembered the rejected token synchronously and replaced only its Window on Close. A late event from the old root did nothing. Repeating that report after one thrown notification restored the Quit question without writing the draft.
  - With space restored, one Retry updated one row. Fresh readers found the full latest text at revision 2 and the clean note at revision 1. A missed registration followed by a terminal Quit had no question and left both at revision 1.
  - Replay with bash build/t1248/replay. The host models native close and quit routing. Kit’s JS Window dispatch and SQLite failures are real. Final Close or Quit already accepted, persistent notification failure and forced exit remain outside this protection. T977 is open.
- 2026-12-24T05:26Z checked: Show the smallest supported way to preserve the draft through an ordinary Close, retry it once and confirm from a fresh reader. Distinguish the limits for forced exit and the open recovery question.
- 2026-12-24T05:28Z done

## Result

The Apps coordinator repeated all 26 cases. Closing a clean editor left the rejected edit available. Closing the affected editor with its Window discarded it, even when it had registered unfinished work.

Keeping the editor mounted above a replaceable Window allowed a single Retry to save the whole draft. A second report recovered a missed registration. Fresh SQLite readers saw only the intended change.

The native host was modeled. T496 and T978 cover live integration. T977 covers recovery after exit.
