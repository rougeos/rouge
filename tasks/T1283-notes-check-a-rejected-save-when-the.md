---
id: T1283
title: Notes — Check a rejected save when the session ends
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:31Z
parent: T978
---

## Goal

OS T859 confirms that the entry in the sign-out list decides whether the person gets a question. An ordinary end of session still reaches the app. T1259 protects a local Quit but can leave the last edit in memory.

Compare what Notes reopens after a rejected edit and a session end. Check whether the ordinary database can safely accept the draft when a temporary failure clears. The decision about creating a second file stays in T977.

## Done when

- [ ] Exercise an ordinary saved edit, a temporary refusal, a continuing refusal and a changed or deleted note. Include another editor. Reopen the generated library from disk and compare the content without disclosing any note text.
- [ ] Compare the current controller with one private bounded attempt only if the original database is available. Protect newer edits, preserve explicit discard and do not duplicate notes. Document timing against the closing allowance, unresolved risks and what remains for T977.
