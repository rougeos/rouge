---
id: T1374
title: Checks: clippy covers the system helper too
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T23:09Z
parent: T1346
---

## Goal

The workflow's clippy stage reads the framework's and the compositor's workspaces, but not the system helper's (kit/system).
A hand run in T1346 found four findings there, in folders.rs, power.rs, sound.rs and units.rs.

The helper is held to the same rule as the rest, so that a finding shows on the branch that brings it.

## Done when

- [x] The four findings are gone, with no change of behavior.
- [x] The workflow's clippy stage covers kit/system on arm64, with its time told, and is seen to fail for a finding put in.

## Log

- 2026-12-24T19:35Z assigned: t1374-helper-clippy
- 2026-12-24T19:35Z started
- 2026-12-24T19:36Z Branch kit/t1374-helper-clippy from origin/kit/joint-m2. First hosted job (gh-51654109384): clippy on kit/system, cold and warm.
- 2026-12-24T19:45Z Four findings repaired (6990d22a0) and a stage clippy-system added to the debug job (0646e8e4d); the plan now runs that job for a change to the helper too.
  - units.rs got an allow: clippy's suggested fix would compare a JSON object with a string, never equal.
  - Hosted job gh-51654514564: debug stages all exit 0 (clippy-system 10 s), helper checks 471 PASS, 0 FAIL.
  - Next: a finding put back, seen in a kit run.
- 2026-12-24T19:50Z Seen to fail in kit run 51655439999: the sound.rs finding put back turned debug check (arm64) red (2m58s), and ci status showed 'FAIL clippy kit/system/helper/src/sound.rs:190:38 ...'.
  - Taken out again; the whole kit run is started on the last head.
- 2026-12-24T20:04Z Kit coordinator: read and accepted; the two commits (the four repairs, and the stage) are in the fourteenth build's tree. The full run 51656213963 of the branch is still on its way.
- 2026-12-24T20:16Z Kit coordinator: the full run 51656213963 is read on every arm64 job and macOS: no failure, the usual counts, four checks unjudged as on every hosted runner. The new stage takes 16 s. It lands with the fourteenth build; nothing is left for the agent to do.
- 2026-12-24T20:16Z Full kit run 51656213963 on the last head, read by the coordinator: green on every job that decides.
  - debug check (arm64) took 2m52s (main's last three runs: 2m28s to 2m44s); clippy-system itself 16 s.
  - Nothing added to the Actions cache: the debug job keeps none.
- 2026-12-24T21:56Z assigned: kit-coordinator
- 2026-12-24T22:03Z The fourteenth build's first joint run is read whole by the coordinator (51668083747, kit/joint-n1 at 4c6250ede): both processor types and both macOS versions, every job green, none of the thirteenth's checks missing on arm64. It closes when the build is on main.
- 2026-12-24T23:09Z checked: The four findings are gone, with no change of behavior.
- 2026-12-24T23:09Z checked: The workflow's clippy stage covers kit/system on arm64, with its time told, and is seen to fail for a finding put in.
- 2026-12-24T23:09Z done

## Result

On main in 9c8f7e3fa, the four repairs in 79ce47f26: the strict reading of the code covers the system helper's workspace too, on arm64; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
It was seen to fail for a finding put in.
