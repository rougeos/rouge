---
id: T2154
title: Accounts — Read the current account again before a Files edit
status: queued
owner: unassigned
area: kit
created: 2026-12-27
updated: 2026-12-27T17:50Z
parent: T2144
---

## Goal

In T2152, Settings turned editing off and received success. A separate Files process still saw on and sent a simulated change while waiting for its watch. The account service publishes the replacement list before it replies.

Give Files a public way through Kit System to read that list again after preparation, immediately before each app data change. Keep current(list) as the watch’s cached value. Reuse Kit’s parsing and share the result with the open windows. No OS interface change.

## Done when

- [ ] Read after the request even if an earlier read is in flight. Return a checked reading or an explicit unavailable outcome. A timeout, lost watch, absent or malformed file must never return the old on value as fresh.
- [ ] Show the timing case with two independent readers and a delayed notification. Check unchanged, off and rapid off then on, including the revision. Document how Files can use the call and its limit if the account changes after the read.
