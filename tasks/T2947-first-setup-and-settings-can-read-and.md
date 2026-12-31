---
id: T2947
title: First setup and Settings can read and change the computer name
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:28Z
parent: T497
---

## Goal

The approved first account screen in T497 shows the computer name suggested by the system and lets the person edit it. The first account must use the saved name even after a restart.

OS allows setup to use hostname1. Kit exposes the other computer defaults. Apps needs the static name in the same place, including a way to tell an unknown reply from a refusal.

## Done when

- [ ] Setup can read the static name, set an edited name and verify the saved name. A late answer or failed request cannot silently replace the edit.
- [ ] Show how to use the new interface and its test double in Onboarding and Settings. Check refusal and an unavailable service.

## Log

- 2026-12-31T12:04Z started
- 2026-12-31T12:06Z started
- 2026-12-31T12:06Z Names Apps can start on (@rouge-kit/system): computer.name; type ComputerName { inForce, kept, defaultName }; checkComputerName(typed) with type ComputerNameCheck { isUsable, suggestion }. In /testing: startFakeComputer({ name }), writes() with question "name". Branch kit/t2947-computer-name, not built yet.
- 2026-12-31T12:28Z Built and pushed: kit/t2947-computer-name b7811d8b0a. The computer family's checks pass on arm64 and x86_64. Still to read: kit run 52962498809 and a comparison with the base for red lines outside this change (gh-52964002715, gh-52964019488). Handed to a fresh session by note.
