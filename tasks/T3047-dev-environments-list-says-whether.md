---
id: T3047
title: Dev environments: List says whether Developer Mode is on for the account
status: in-progress
owner: agent-env-folders
area: os
created: 2027-01-01
updated: 2027-01-01T12:06Z
parent: T3044
---

## Goal

With an empty list, Terminal cannot tell whether Developer Mode is off or the last environment was removed. Read in the code, 2027-01-01: List answers the same in both cases, and Terminal, in its sandbox, has no other way to ask.

So Terminal sends a person who has Developer Mode on to check that it is on.

Asked for: in List’s answer, whether Developer Mode is on for the account, left out where it is not known. An app that does not know the field goes on as before.

It is small, and not urgent: it matters once Settings can remove an environment (T3041), which waits for the owner.

## Done when

- [ ] List says it, on and off, with a test for each
- [ ] Kit’s reader has it, and Terminal uses it (T3044)

## Log

- 2027-01-01T12:05Z assigned: agent-env-folders
- 2027-01-01T12:06Z started
- 2027-01-01T12:06Z List gets dev_mode: ?bool, read at each call, left out where not known; unit test and three engine rows written, suite run follows after that of T3015
