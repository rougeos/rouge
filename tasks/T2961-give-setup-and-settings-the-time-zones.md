---
id: T2961
title: Give setup and Settings the time zones this computer offers
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T497
---

## Goal

Setup and Settings need the list of time zones the computer accepts. Kit already reads and writes one selection through computer.timeZone (T1780). The preview used the language runtime’s list and sample cities. That list can differ from the system’s.

Use the system list described in os/docs/computer-answers.md (ListTimezones). On a new computer UTC can mean no choice yet. Offer Etc/UTC for an explicit choice. Apps will match the offline cities from T2948 to the available zones.

## Done when

- [x] Apps can ask for the available time zone identifiers before and after sign-in. It can distinguish an unavailable service from a list.
- [x] Check an explicit Etc/UTC choice and a missing service. Give Apps the names of the interface and the test double.

## Log

- 2026-12-31T12:55Z assigned: t2961-time-zones
- 2026-12-31T12:55Z Taken for build 87. The runtime's own list is no substitute: on the Mac it has 418 zones, none named Etc/UTC, and Asia/Calcutta where the system says Asia/Kolkata.
- 2026-12-31T12:56Z started
- 2026-12-31T12:56Z Names for Apps (first word, code follows on kit/t2961-time-zones):
  - source `computer.timeZones` from @rouge-kit/system, read with useSystemValue; asked of the system only while something reads it, and once.
  - type `TimeZoneList` = { kind: 'listed', zones: readonly string[] } | { kind: 'failed' }.
  - the source's own kinds: unknown = no answer yet; noService = nothing to ask; value = TimeZoneList.
  - zones are the system's identifiers, in its order; bare UTC is left out where Etc/UTC is listed.
  - test double: startFakeComputer({ timeZones: { kind: 'listed', zones } | { kind: 'failed' } | { kind: 'unknown' } | { kind: 'noService' } }), and FAKE_TIME_ZONES, from @rouge-kit/system/testing.
  - to ask again after failed: stop reading the source and read it again.
- 2026-12-31T13:08Z Red seen before the code (hosted arm64 run 52968731253): the new computer.py zones cases and 5 package tests fail. The code and docs are on the branch (1026a2bd44); hosted runs on both processors are going.
  - The computer's real list (Fedora 44, systemd 259): 598 names, 8.5 KB, a call 3 to 32 ms. It holds old spellings too (Asia/Calcutta beside Asia/Kolkata) and names that are no place (Factory, which Intl refuses).
- 2026-12-31T13:22Z Done on the branch (head 5db4344171). Hosted runs on 90f43da42f passed on both processors (arm64 52970922138, x86_64 52970935281): computer.py 49 cases, cargo tests, clippy; package tests 18 of 18 (runs 52969443122, 52969457701). The whole kit run with x86_64 is started: 52972278506.
- 2026-12-31T13:49Z Kit run 52972278506: arm64 behaviour-8 red on sound-menu.swipe only, a known fault of the base since repaired on kit/joint-87. Merged joint-87 into the branch (96f32e22b7) and started the whole run again with x86_64.
- 2026-12-31T15:08Z checked: Apps can ask for the available time zone identifiers before and after sign-in. It can distinguish an unavailable service from a list.
- 2026-12-31T15:08Z checked: Check an explicit Etc/UTC choice and a missing service. Give Apps the names of the interface and the test double.
- 2026-12-31T15:08Z Kit run 52976057786 (96f32e22b7, both processors), every job read: all green except x86_64 conformance-frames, red only on first-frame.entries for the Playback bar, the known fault T2902. For Apps: computer.timeZones gives TimeZoneList (listed with zones, or failed); no answer yet is unknown, no service is noService; the double is startFakeComputer({ timeZones }) and FAKE_TIME_ZONES. The call was run as an unprivileged user on Fedora, not as setup's user on our image. Ready for the coordinator.
- 2026-12-31T15:09Z Read whole by the coordinator, accepted and joined into build 87 (56acc13e25). Leaving the bare UTC out of the list is right: the base's own page says to offer Etc/UTC. Left: the call made as setup's user on our image.
- 2026-12-31T16:17Z No agent is at work on it: the library's part is finished and in build 87 (pushed, e61c9b154a). Its whole run on both processors is 52995873507; the task is looked at again when the build lands on main.
- 2026-12-31T17:57Z No agent is at work on it: the piece is finished and in build 87 (7bc7500e27). Its desktop run 53009610166 is green; its framework run 53009606306 is going, nothing red so far. Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
Setup and Settings can read the time zones that the computer accepts, and tell a service that is not there from a list.
