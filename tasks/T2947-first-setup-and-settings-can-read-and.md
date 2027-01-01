---
id: T2947
title: First setup and Settings can read and change the computer name
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T497
---

## Goal

The approved first account screen in T497 shows the computer name suggested by the system and lets the person edit it. The first account must use the saved name even after a restart.

OS allows setup to use hostname1. Kit exposes the other computer defaults. Apps needs the static name in the same place, including a way to tell an unknown reply from a refusal.

## Done when

- [ ] Setup can read the static name, set an edited name and verify the saved name. A late answer or failed request cannot silently replace the edit.
- [x] Show how to use the new interface and its test double in Onboarding and Settings. Check refusal and an unavailable service.

## Log

- 2026-12-31T12:04Z started
- 2026-12-31T12:06Z started
- 2026-12-31T12:06Z Names Apps can start on (@rouge-kit/system): computer.name; type ComputerName { inForce, kept, defaultName }; checkComputerName(typed) with type ComputerNameCheck { isUsable, suggestion }. In /testing: startFakeComputer({ name }), writes() with question "name". Branch kit/t2947-computer-name, not built yet.
- 2026-12-31T12:28Z Built and pushed: kit/t2947-computer-name b7811d8b0a. The computer family's checks pass on arm64 and x86_64. Still to read: kit run 52962498809 and a comparison with the base for red lines outside this change (gh-52964002715, gh-52964019488). Handed to a fresh session by note.
- 2026-12-31T12:35Z Taking over from the agent stopped at the session rotation: reading the runs and writing the report; no new code planned.
- 2026-12-31T12:35Z Compared the two extra jobs (branch and its base, with the workspace installed first): no FAIL line on either side; package tests 683 pass on the branch, 678 on the base, 0 fail, 1 skipped on both. The earlier red lines came from the job's own setup, not from this change. Waiting for kit run 52962498809.
- 2026-12-31T12:50Z Kit run 52962498809 on b7811d8b0a passed (arm64; x86_64 is not run on a branch).
  - Read every job: no FAIL; one UNJUDGED (external disk, no namespace there) and three KNOWN lines, none about the name.
  - The helper's check ran in it (computer family 35 passes) and the package tests (684, 1 skipped, 0 fail). x86_64 was run separately as a hosted job: computer family 35/35.
  - Ready for the coordinator to review and land. Not tried on an image.
- 2026-12-31T12:50Z checked: Show how to use the new interface and its test double in Onboarding and Settings. Check refusal and an unavailable service.
- 2026-12-31T12:50Z Ticked the second item: the package README shows the field in Onboarding and Settings and the test double, and refusal and an unavailable service are checked. The first is left for review: it holds against stand-ins only.
- 2026-12-31T12:51Z Reviewed by the coordinator and accepted for build 87. It is the first piece on kit/joint-87. The four action names that Settings needs are with the OS coordinator. Left: the real services on an image, and Onboarding and Settings using it.
- 2026-12-31T12:51Z assigned: kit-coordinator
- 2026-12-31T12:52Z Who may change what from Settings is decided in T2960 by a rule of the base, with no password prompt: the name is for administrators, the other three wait for the owner. Apps is told.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: the real service on image 38, with setup and Settings.
