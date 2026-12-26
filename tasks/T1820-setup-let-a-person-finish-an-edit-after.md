---
id: T1820
title: Setup — Let a person finish an edit after an uncertain save
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T22:39Z
parent: T1816
---

## Goal

The setup trial in T1816 keeps the draft when a helper took a keyboard change and exited before replying. After reconnect the saved and active choices may match. A current value alone cannot say if an earlier delayed call could still change the keyboard. Keeping Apply disabled indefinitely strands the person.

For example, a person wants to select a different keyboard before creating the first account. Language uses the same service. A time zone change can proceed separately. See OS T1775 and Kit T1780.

## Done when

- [ ] Explain to Apps what a caller can observe to safely accept a fresh reading or offer another explicit edit after a timeout and after a new helper starts. Cover a delayed result and loss of the service owner. Keep unknown distinct from refused or unsent.
- [ ] Give a repeatable generated example. If a caller lacks the information, agree the smallest change with OS and Apps and verify it. Never submit an edit again automatically.
