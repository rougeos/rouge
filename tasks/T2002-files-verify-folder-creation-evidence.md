---
id: T2002
title: Files — Verify folder creation evidence with the Linux file service
status: done
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:02Z
parent: T1996
---

## Goal

Use Kit’s Linux createFolder and the returned directory handle in a generated tree. Check how a transfer can tell a confirmed result from an unanswered one after restarting. Preserve any earlier copied file.

Cover an occupied name and a replacement at the original path. Include a failed write of the reply if possible. Leave the proposed transfer design unchanged.

## Done when

- [x] Show what the Linux caller can prove after each outcome. Compare recorded and current directory identities and verify that recovery makes no new folder or file operation.
- [x] Review the evidence, record the remaining uncertainty and identify the next step for transfer recovery.

## Log

- 2026-12-27T07:56Z started: Checking which creation replies and directory identities survive restart using a generated Linux tree and Kit’s real caller.
- 2026-12-27T07:57Z Hosted jobs require a branch. kit/t2002-folder-replies points to signed main revision 0d41d394c with no additional commit or product changes. The test will use a generated Linux tree, a real Kit handle and read-only SQLite readers in fresh processes.
- 2026-12-27T07:59Z Using the memory filesystem supported by Kit’s own Linux checks. The generated job checks one earlier file copy, real creation, a name collision, refusal on a read-only destination and a rejected reply write. Fresh readers will check the original name, a missing child, a replacement and the original child under a different parent.
- 2026-12-27T07:59Z Hosted Linux ARM64 trial 52078329474 started with matching modules from Kit run 52073044335. The test moves the child after createFolder has returned and before recording the identity from the handle.
- 2026-12-27T08:01Z ARM64 Linux trial 52078329474 passed. The hosted workspace supplied identities. The generated tree used tmpfs on one mount. Kit returned failed with EACCES, created and exists. The returned handle followed the original child when another folder took its name before the reply was saved.
  - Four fresh processes each read seven alternatives twice. Only the saved creation with both original identities matched. Neither a missing nor a replaced child matched. Returning the original child under a different parent also failed the match.
  - Three omitted replies and a trigger-rejected save yielded identical evidence throughout. Each reader made zero database changes and left the tree unchanged. The earlier copy, source and separate marker survived.
  - A returned handle identifies the folder opened. It cannot prove which actor made an empty same-user folder substituted within the creation clock tick, or an older empty one where birth time is unavailable. The experiment swapped only after return. It did not test unproven, a reboot or a shipping recovery process.
- 2026-12-27T08:01Z checked: Show what the Linux caller can prove after each outcome. Compare recorded and current directory identities and verify that recovery makes no new folder or file operation.
- 2026-12-27T08:02Z I checked the generated script and the raw results from 52078329474 on 0d41d394c. Each of the four readers left the database and tree unchanged. The saved success matched only in the original parent with the original child. Moving the original child under a new parent did not match.
  - The test moved the child after the call returned. It cannot establish who created a replacement before the service opened it. Keep each unresolved folder attempt separate from the confirmed file count.
- 2026-12-27T08:02Z checked: Review the evidence, record the remaining uncertainty and identify the next step for transfer recovery.
- 2026-12-27T08:02Z done

## Result

The Linux handle followed the original folder through a later rename. Compare the saved parent and child before continuing. A missing answer cannot establish success or authorize retry or cleanup. Checked on one Linux arm64 memory filesystem across process restarts.
