---
id: T3047
title: Dev environments: List says whether Developer Mode is on for the account
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T15:15Z
parent: T3044
---

## Goal

With an empty list, Terminal cannot tell whether Developer Mode is off or the last environment was removed. Read in the code, 2027-01-01: List answers the same in both cases, and Terminal, in its sandbox, has no other way to ask.

So Terminal sends a person who has Developer Mode on to check that it is on.

Asked for: in List’s answer, whether Developer Mode is on for the account, left out where it is not known. An app that does not know the field goes on as before.

It is small, and not urgent: it matters once Settings can remove an environment (T3041), which waits for the owner.

## Done when

- [x] List says it, on and off, with a test for each
- [x] Kit’s reader has it, and Terminal uses it (T3044)

## Log

- 2027-01-01T12:05Z assigned: agent-env-folders
- 2027-01-01T12:06Z started
- 2027-01-01T12:06Z List gets dev_mode: ?bool, read at each call, left out where not known; unit test and three engine rows written, suite run follows after that of T3015
- 2027-01-01T12:24Z Committed locally on base/env-folders, not pushed
  - field for Kit's reader: dev_mode, an optional bool beside environments in List's answer
  - 75+18+41+29 unit tests, clippy, check-sources 55 passed, EE42 16/16; the whole suite was not run again after this commit
  - red with the field taken out, and with not known said as off
- 2027-01-01T12:24Z checked: List says it, on and off, with a test for each
- 2027-01-01T12:24Z Read and accepted, for image 41: List answers dev_mode, true or false, and leaves it out where it is not known.
- 2027-01-01T12:26Z Kit's reader has it: isDeveloperModeOn beside the environments, left out where it is not known; also in the stand-in for tests. On kit/t3047-dev-mode (b887644760), for desktop 92. Terminal's half is T3044
- 2027-01-01T12:38Z checked: Kit’s reader has it, and Terminal uses it (T3044)
- 2027-01-01T14:18Z assigned: os-coordinator
- 2027-01-01T14:18Z Finished and read; it is in image 41, whose full run is under way. The task closes when 41 is on main.
- 2027-01-01T15:15Z done

## Result

On main with image 41. The list says whether Developer Mode is on for the account; Terminal uses it from desktop 92 on.
