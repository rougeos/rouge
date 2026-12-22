---
id: T491
title: Test the private channel and packaging for the Settings provider
status: done
owner: Settings packaging agent
area: apps
created: 2026-12-22
updated: 2026-12-22T18:00Z
parent: T489
---

## Goal

Try a synthetic provider under Flatpak with standard input and output only. Use a disposable test deployment and keep the image, registry, accounts and personal files untouched.

## Done when

- [x] Exercise a two-way exchange with no optional grants or record the first missing dependency on the target.
- [x] Make the local trial repeatable and report what is needed to test signed version changes.

## Log

- 2026-12-22T13:28Z started
- 2026-12-22T13:29Z No Flatpak executable on any of the five local Linux machines. Checking local artifacts before trying a standalone pipe test.
- 2026-12-22T13:30Z Extracted and verified signed distribution packages under build. Flatpak 1.18.6 runs without installing anything on the machine.
- 2026-12-22T13:30Z Flatpak 1.18.6 in a disposable Linux namespace ran a shell peer with --sandbox and ordinary pipes.
  - A signed update changed the installed commit and added Calendar to the test row description. Both versions returned Mail off and then on.
- 2026-12-22T13:30Z checked: Exercise a two-way exchange with no optional grants or record the first missing dependency on the target.
- 2026-12-22T13:31Z Local signed commit 19f169bc. The host waits for the first state, then requests the change and checks confirmation.
  - The isolated script passed install, update, rollback and removal on arm64 Fedora with Flatpak 1.18.6. It uses a throwaway signing key on a private memory filesystem.
  - A shell peer tests the channel. Running the React provider and verifying launch policy on the OS image remain separate.
- 2026-12-22T13:31Z checked: Make the local trial repeatable and report what is needed to test signed version changes.
- 2026-12-22T13:40Z The package trial is part of branch kit/settings-provider-trial at 17ead84e. Waiting for Kit run 51071191695 before landing. The coordinator will check the results.
- 2026-12-22T14:46Z Waiting on the same runner queue as T489. The trial passed in isolation. The arm64 build passed and tests remain in the queue.
- 2026-12-22T15:12Z The matching T489 run was executing its five remaining jobs at 15:11 UTC. Waiting for the final verdict.
- 2026-12-22T15:22Z One unrelated framework check in T489 failed in the same millisecond as in T348. The package trial waits for a green run. No new push.
- 2026-12-22T15:32Z 15:32 UTC check of Kit run 51071191695 on 17ead84e. Eight jobs passed. Only behaviour-2 failed, at the T348 check with both events at 38 ms.
  - The final arm64 behaviour verdict was still queued. Skipped the conditional rerun because the run had not finished.
- 2026-12-22T15:42Z At 15:42 UTC Kit run 51071191695 completed with only the T348 failure and the aggregate verdict. The trial branch remained at 17ead84e. GitHub accepted one failed-jobs-only rerun under T492.
- 2026-12-22T16:03Z The failed-job retry was still queued at 16:03 UTC. No delivery verdict or new push.
- 2026-12-22T16:43Z The signed deployment stages were also verified in a running native test host. The earlier workflow retry remains queued one hour after GitHub accepted it.
- 2026-12-22T17:00Z At 16:58 UTC the older retry 51071191695 was still queued after 76 minutes. All its trial changes are included in the new combined head 60b35564 with the T348 fix. Use the combined workflow for landing.
- 2026-12-22T17:00Z blocked: Waiting for Kit run 51116698218 and the combined landing.
- 2026-12-22T17:59Z unblocked: Merged to main at 02a85204 after all jobs passed in 51116698218, including the x86_64 retry. Checking a clean install of that commit.
- 2026-12-22T18:00Z From an isolated clean main checkout of 02a85204, reran the disposable signed Flatpak trial on arm64 Linux. Flatpak 1.18.6 returned the Mail switch, rejected the prior reply, added Calendar on update, removed it on rollback and returned no provider after uninstall.
- 2026-12-22T18:00Z done

## Result

The private two-way pipe and disposable signed package trial landed on main at 02a85204. Confirmed install, update, rollback and removal on arm64 Linux. No network or optional grants were needed.
The provider and its installation are fixtures. Production deployment notifications and authentication remain separate.
