---
id: T489
title: Test a Settings switch from a sandboxed React provider
status: done
owner: Settings prototype agent
area: apps
created: 2026-12-22
updated: 2026-12-22T18:05Z
parent: T398
---

## Goal

The owner chose the trial in T398. Start with a synthetic provider using native Kit rows. Keep credentials, network access and real accounts outside the trial.

## Done when

- [x] Exercise one switch and related status with a stalled provider, confirmed change, refusal and retained focus.
- [x] Update a signed test package to add a row. Check search, old replies, unsupported versions and removal without restarting Settings.

## Log

- 2026-12-22T13:23Z assigned: apps coordinator
- 2026-12-22T13:24Z First prove two-way communication from the host with no extra permissions on the image. Use a test deployment for one user. Keep the renderer trial separate from first-party credentials.
- 2026-12-22T13:28Z started
- 2026-12-22T13:28Z The existing Kit test host can capture real React commits without a native module. Agreed on a private single-switch snapshot and revision with the UI trial.
- 2026-12-22T13:29Z The child loaded the workspace React renderer and emitted the initial Mail switch and status together. The fixture uses Kit’s existing test hook, with no window or native module.
- 2026-12-22T13:30Z Eight Node checks passed in 1.67 seconds. One mounted root served two edits and repeated refusals.
  - Crash, stall, invalid and oversized output, stale revision and closing during an edit all stayed local to the page. Native focus and Flatpak delivery remain separate checks.
- 2026-12-22T13:30Z Signed local commit a3cc1a28 on kit/settings-provider-trial. The signature verified against the configured public key.
  - All ten Node checks passed in 0.94 seconds after adding version mismatch and inconsistent snapshot cases. git diff --cached --check passed.
  - The nonvisual fixture leaves both combined checklist items open for focus and package verification.
- 2026-12-22T13:32Z Found an existing Linux arm64 Node 24 installation for the signed trial. Preparing a standalone bundle and checking the disposable T491 environment.
- 2026-12-22T13:33Z Merged the T491 trial locally and ran its shell baseline on arm64 Fedora.
  - The 559556-byte prebuilt React bundle then ran with Node 24 in Flatpak 1.18.6 under --sandbox. Mail changed from off to on after install, update and rollback. Removal passed.
  - Next hold one session across a deployment change and check an old reply.
- 2026-12-22T13:34Z Signed local commit 2a3a11c1 on kit/settings-provider-trial. Verified both signatures including the merge.
  - React and shell peers each passed the signed deployment trial. The old pipe stayed open during update. Its valid reply was discarded after the installed commit changed. Reopening, rollback and removal passed.
  - Ten Node checks passed again. Calendar is installation metadata only. The probe controls updates and cannot authenticate the running deployment. Native focus and search remain open.
- 2026-12-22T13:34Z Checking that the optional bundle can run with a system Flatpak and without binding a tools directory. The Kit workflow includes apps test paths.
- 2026-12-22T13:35Z Confirmed the signed trial results in spec 18 (5cda4bd6) on main. OS T494 checks its image separately. Kit owns T372 for Settings design.
- 2026-12-22T13:36Z The no-tools invocation passed for shell and React in an isolated Fedora namespace with Flatpak under /usr/bin. No packages installed on the machine.
  - Ten Node tests passed again. The optional --bundle flag accepts a file without binding the working directory.
- 2026-12-22T13:36Z Pushed the signed trial branch at 17ead84e. git diff --check passed for the whole branch. The first status check had no Kit run yet. Checking again at the two-minute interval.
- 2026-12-22T13:37Z OS confirmed the two-way pipe on the x86_64 development image in T494. The shell fixture completed 1,000 exchanges. Use pipe closure to detect exit because the instance list can lag.
- 2026-12-22T13:38Z The bounded asynchronous check found Kit push run 51071191695 queued for 17ead84e. Verified all five commit signatures. Reported the run to the coordinator for follow-up.
- 2026-12-22T13:40Z The coordinator took over the bounded workflow wait. T494 checked the image’s private channel. Native focus and search still depend on the page design in Kit T372.
- 2026-12-22T14:46Z Kit run 51071191695 was still queued after 69 minutes at 14:45 UTC. Its arm64 build passed in 4m27s. The remaining jobs have not run. Asked Kit about the current queue policy. No rerun or new push.
- 2026-12-22T14:48Z Keeping the existing run for the planned T491 test landing. Kit estimates about two hours total in the current queue. No rerun or replacement. The previous timed wait is over.
- 2026-12-22T15:12Z At 15:11 UTC run 51071191695 on 17ead84e was in progress. Plan, arm64 build, compositor and unit pictures passed. Five arm64 jobs were running in this workflow, conformance and four behavior parts. Still waiting for their verdict.
- 2026-12-22T15:13Z Kit measured 13 simultaneous jobs across the repository at 15:12 UTC in T492. Its sample waited 15 to 20 minutes for a runner. No second run requested.
- 2026-12-22T15:19Z Reviewed the test branch. It isolates a synthetic signed package and exercises both the successful and rejected switch updates. The added row is deployment metadata. Native focus, search and rendering the updated row remain open.
- 2026-12-22T15:22Z At 15:22 UTC the arm64 behavior part 2 failed in run 51071191695. The second open and first close were both logged at 38 ms, in reverse order. Kit already tracks that race in T348. The branch changes only the synthetic Settings tests.
  - Eight jobs passed and the last behavior verdict was queued. The latest T492 reading was 13 simultaneous jobs across the repository. Reported the recurrence to Kit. No landing or new push.
- 2026-12-22T15:24Z Native focus and search can proceed separately from the Settings design by using a synthetic host. Check one stable switch through confirmation, refusal and timeout, and a local index during provider replacement and removal.
  - The current deployment fixture checks metadata. Rendering a second row and attaching it to real Settings still need separate checks.
- 2026-12-22T15:32Z 15:32 UTC check of Kit run 51071191695 on 17ead84e. Eight jobs passed. Only behaviour-2 failed, at the T348 check with both events at 38 ms.
  - The final arm64 behaviour verdict was still queued. Skipped the conditional rerun because the run had not finished.
- 2026-12-22T15:33Z Started a separate synthetic host from 17ead84e on kit/settings-provider-host. The original workflow branch stays unchanged.
  - Plan a stable controlled Switch with status read from the provider session, and a metadata-only index for deployment changes while the provider is stopped.
- 2026-12-22T15:35Z Signed 94246980 on separate branch kit/settings-provider-host with workflow skipped. The fixture built without warnings and all 11 Node tests passed, including search during provider stop, update, rollback and removal.
  - The headless Kit remote trial 20261222-153533-371e will check real keyboard focus and AT-SPI with the same synthetic provider. The original workflow branch is unchanged.
- 2026-12-22T15:38Z Remote run 20261222-153533-371e still queued after three minutes. The separate CI status timer remains active.
- 2026-12-22T15:42Z At 15:42 UTC Kit run 51071191695 completed with only the T348 failure and the aggregate verdict. The trial branch remained at 17ead84e. GitHub accepted one failed-jobs-only rerun under T492.
- 2026-12-22T15:42Z The headless trial 20261222-153533-371e was queued behind the two remote slots for seven minutes at 15:42 UTC. No workflow was requested for that branch. The native focus and AT-SPI result is unknown.
- 2026-12-22T15:43Z Coordinator took over the existing failed-jobs retry and synthetic host trial 20261222-153533-371e. The latter has been in the two-slot remote queue for seven minutes. Next bounded check at 16:03 UTC. No duplicate job.
- 2026-12-22T15:43Z The local Kit test host observed the same Mail switch node and role across all three edits. Each produced pending, then on, refused or unavailable with the correct value. The local hook cannot check native focus or AT-SPI.
  - Verified the 94246980 SSH signature and clean branch diff. The coordinator took over the remote result and CI rerun.
- 2026-12-22T15:50Z Kit reports T348 fixed on main after the 15:42 UTC retry had started. Keep the running retry intact. A new attempt would integrate the fixed check.
- 2026-12-22T16:02Z Read remote host run 20261222-153533-371e. Initial Off passed. On confirmation, the app tree still showed the switch focused and checked. The accessibility assertion failed on its value. The native object kept the same identity and gained state 20.
  - Assigned investigation of the native state mapping separately from the existing package workflow.
- 2026-12-22T16:02Z The headless trial kept focus and gained AT-SPI state 20 on confirmation. AccessKit exposes Switch as ToggleButton with Pressed (20), while the app tree uses checked. The test incorrectly expected checkbox state 4. Correct the client and check both views across the same transition.
- 2026-12-22T16:03Z At 16:03 UTC GitHub still reported the failed-job retry of run 51071191695 queued on 17ead84e. No job results in the retry yet, 20 minutes since submission. The last reported concurrency sample in T492 is 13 jobs across the repository.
- 2026-12-22T16:03Z Signed and pushed 41c1590a with workflow skipped. The test now waits for matching status on both interfaces, checks Pressed on the same accessible object and verifies the app tree still reports the same switch. Targeted remote run 20261222-160306-708d started.
- 2026-12-22T16:06Z The targeted run is still queued at 16:06 UTC, three minutes after submission, with both Kit remote slots occupied. The attached wait ends by 16:14 UTC.
- 2026-12-22T16:13Z The retry of 51071191695 on 17ead84e was still queued at 16:13 UTC. Kit has confirmed that the queue is clearing slowly. Keeping the run in place.
- 2026-12-22T16:13Z The bounded 610-second wait ended with only a waiting-for-slot message. Final status query has not returned. Native confirmation remains unknown and the same run can be read later.
- 2026-12-22T16:14Z I took over remote 20261222-160306-708d. The status call timed out after 15 seconds at 16:14 UTC. No verdict available. Keeping the same run, with the next check scheduled for 16:33 UTC.
- 2026-12-22T16:33Z Read completed Linux run 20261222-160306-708d at 41c1590a. The same accessible Mail switch retained focus and identity through confirmation, refusal and a stalled request. Its pressed state matched the application value, including the pending and unavailable states. Seven native observations passed.
  - The trial ran 49 seconds after a 26-minute queue. It uses the local synthetic provider. The signed deployment update and live row replacement remain separate work.
  - At 16:33 UTC GitHub still reported retry 51071191695 on 17ead84e queued. No duplicate run.
- 2026-12-22T16:33Z checked: Exercise one switch and related status with a stalled provider, confirmed change, refusal and retained focus.
- 2026-12-22T16:34Z Found an isolated Linux machine with Sway, Node and bubblewrap and a matching offline Cargo cache. Use it for one running Kit test host and a nested disposable signed Flatpak installation. No host session bus enters that installation.
- 2026-12-22T16:36Z Connected the installed snapshots to the native test host over the private installer pipe. The driver pauses after install, update, rollback and uninstall. The host retains earlier hits, checks that each became unusable, and displays the current search result independently of the rows.
- 2026-12-22T16:37Z The standalone Flatpak 1.18.6 React trial passed inside a second isolated Linux namespace. Updated the pipe to carry the installed rows and commit captured before launch alongside the accepted reply. The existing stale-reply check runs before handing the new rows to the host.
- 2026-12-22T16:38Z Eleven Node checks passed on arm64 Linux. The signed installer emitted four snapshots with Mail, Mail and Calendar, Mail from the original commit again, then an empty installation. The Kit native addon is still compiling after four minutes.
- 2026-12-22T16:40Z The first native run showed Mail, Calendar, Mail and no result across four stages in the same process, plus all seven accessibility checks. Session cleanup encountered a busy mount in the outer disposable test wrapper. Retesting with its session inside a private runtime directory.
- 2026-12-22T16:41Z Signed local commit 30b17de3 on kit/settings-provider-host. The isolated arm64 Linux check exited cleanly in 15.4 seconds. Eleven Node checks and seven native switch observations passed, including incompatible wire version and retained focus.
  - The same Kit process displayed Mail, added Calendar from signed installed metadata, returned to Mail after rollback and cleared the page on uninstall. AT-SPI confirmed results and removal. Earlier hits and an old reply were rejected.
  - This synthetic driver controls each transition and waits for the host. Production deployment notifications and authentication remain outside this trial. No push or workflow.
- 2026-12-22T16:41Z checked: Update a signed test package to add a row. Check search, old replies, unsupported versions and removal without restarting Settings.
- 2026-12-22T16:43Z Reviewed the signed update driver, native tests and headless log. One process handled all four deployment states with matching search and accessibility results. Confirmed all three signatures on the test host branch and pushed 30b17de3 with CI skipped. Spec 18 records the results and remaining limits at 7a085171.
  - At 16:43 UTC the earlier tests-only Kit retry 51071191695 was still queued. No further run started. Plan to verify the added host fixtures with the Files integration to avoid a separate workflow.
- 2026-12-22T17:00Z Verified the combined test files match 30b17de3 exactly. The Kit workflow at 60b35564 includes the current shared fixes and the Files test registration. The dedicated deployment checks ran separately on Linux.
- 2026-12-22T17:00Z blocked: Waiting for Kit run 51116698218 and the combined landing.
- 2026-12-22T17:59Z unblocked: Merged to main at 02a85204 after all jobs passed in 51116698218, including the x86_64 retry. Checking a clean install of that commit.
- 2026-12-22T18:00Z Fresh install of main at 02a85204 on Linux arm64. All 11 provider checks passed. Reusing the same main build of the native module as Files for the signed deployment and accessibility checks.
- 2026-12-22T18:05Z Reran the signed trial at 02a85204 from a clean Linux install. Seven keyboard and accessibility observations passed. One native host showed Mail, added Calendar, returned to Mail on rollback and removed the page after uninstall. All 11 provider tests also passed.
- 2026-12-22T18:05Z done

## Result

The signed provider trial landed at 02a85204. Verified the native switch, focus, refusal, pending and unavailable cases, updates and rollback on Linux. Old replies and search hits are rejected.
This is a test host with a synthetic installer and no accounts. A production watcher and provider authentication remain open.
