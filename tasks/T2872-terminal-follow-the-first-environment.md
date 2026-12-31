---
id: T2872
title: Terminal — Follow the first environment download and open the requested shell
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T05:49Z
parent: T507
---

## Goal

After turning on Developer Mode, an administrator can open Development in Terminal. The first shell needs a download. Show what is happening and open the requested shell when it finishes (T507, T2866, T2867, T2868).

Keep the selected environment through the wait. If the download fails, explain why and let the person try again. Never start another shell after an uncertain reply.

## Done when

- [ ] Review the first download, unknown size and retry states in the Terminal preview with the owner.
- [ ] On both processors, open the requested shell once after preparation. Check failure, retry, closing, removal and a lost reply without creating an extra shell.
- [ ] On a clean installation, turn on Developer Mode in Settings and reach the first shell in Projects. Confirm reattachment and no second download on reopen.

## Log

- 2026-12-31T05:49Z started: I read the OS interface at 674a6b645f and Kit’s plan in T2871. First design the download, unknown total and failure states in the existing Terminal window. Keep the separate warning about pasting in T507.
- 2026-12-31T05:49Z Terminal uses only List, NewSession and Attach. The first start can need about 400 MB. A preparing refusal confirms no shell was created. Check List once a second while the person is waiting and continue only for the same environment when ready. A missing reply still means check the session list and let the person choose.
