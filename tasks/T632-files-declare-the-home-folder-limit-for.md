---
id: T632
title: Files — Declare the Home folder limit for desktop requests
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:46Z
parent: T594
---

## Goal

Use the Kit launch contract for the refusal chosen in T594. Keep the existing folder checks in Files.

A person using Show in Files outside Home should get feedback from the requesting app without disturbing Files.

## Done when

- [x] Adopt the Kit declaration and keep the existing checks for readable folders in Home.
- [x] Verify the error reaches a caller and the current window, folder, selection and saved state stay intact. Verify a valid folder still opens.
- [x] Land on main and tell OS which revision to test.

## Log

- 2026-12-23T06:06Z blocked: Waiting for the Kit declaration in T630
- 2026-12-23T06:10Z Kit agreed to opensWithin set to home, resolved as the user folder. The caller error will be com.rougeos.Launch.NotInHome with no path. Kit has not shipped this yet. OS will verify the result over the session bus.
- 2026-12-23T06:10Z blocked: Waiting for the Kit implementation of the agreed launch check in T630
- 2026-12-23T08:40Z unblocked: Kit published the implementation candidate 761af390e for T630. Stage the Files declaration and caller checks locally while Kit finishes its reviews and workflow. Landing still depends on T630.
- 2026-12-23T08:40Z started: Prepare the existing Home-only launch policy on the Kit candidate in an isolated checkout. Preserve the Files validation and keep the running window, selection and saved state unchanged on refusal.
- 2026-12-23T08:40Z assigned: Files actions agent
- 2026-12-23T08:40Z Read D504, T630 and T631. Staging the Files declaration at the Kit 761af390e candidate. Checking existing launch and window-state fixtures before adding focused coverage. No change to the system image.
- 2026-12-23T08:44Z Staged opensWithin home beside the existing directory declaration in the Files package. Its folder and readability checks are unchanged. Updated the Files README and the existing Linux launch fixture.
  - The fixture now calls org.freedesktop.Application.Open at com.rougeos.Files, /com/rougeos/Files. It expects com.rougeos.Launch.NotInHome without the path. The windowless branch checks this before its first valid Work open, preserving the bus owner with no window or saved row. The visible checks compare the active process, rows, selection and complete saved record including sort direction after bus and command-line refusals.
  - The Kit candidate accepted the declaration and applied the expected app ID, type and scope. Focused typechecking and whitespace passed. Eight nonvisual startup checks and four folder and saved-state checks passed. The Python fixture parses. The new bus assertions need the Linux files-home part once T630 is ready. The installed image check belongs to T631.
- 2026-12-23T08:44Z checked: Adopt the Kit declaration and keep the existing checks for readable folders in Home.
- 2026-12-23T08:44Z blocked: The declaration and regression are staged for Apps review. Exercising the updated launch fixture needs Kit T630 and a Linux files-home run.
- 2026-12-23T08:44Z Reviewed the three-file change against 761af390e. The declaration leaves the Files implementation unchanged. The new checks cover an existing window and a running Files with no window, then follow each refusal with a valid open.
  - Asked Kit about including this in the T630 workflow after its reviews. The actual Linux calls and the installed check on T631 are still pending.
- 2026-12-23T08:44Z Signed the three reviewed Files paths locally at 64af90112e2224737e72d48af7f9f614919726d8 on kit/t632-files-home. The worktree is clean. No push or workflow. Waiting for Kit T630.
- 2026-12-23T08:45Z Verified the signature is present, the parent is 761af390e and the diff contains only the three reviewed Files paths. Kit agreed to one joint run with T630 after its review changes and will request the head then. Apps will land only T632 after T630 reaches main.
- 2026-12-23T08:48Z Kit is correcting a case where Home has two links in its path. Asked which part is linked and what path reaches Files. The Linux cache opens the final user directory without following a link and expects requests under the original Home spelling. Keep those checks while confirming the supported account layout.
- 2026-12-23T08:49Z Checked the account layout against section 1.1 of spec 04. The account root is mounted read-only with a writable user subvolume. Kit confirmed the linked Home example does not apply to this image and withdrew that proposed change.
  - Keep the existing Home spelling and the check on its final directory. The joint run still waits for the remaining Kit review follow-up.
- 2026-12-23T08:50Z Reviewed Kit’s 14946abf4 update against D504 and T557. The agreed caller error covers requests outside Home. Kit can still accept multiple folders within Home, an internal link or a path with a parent step. Files declines those and leaves the original listing intact. A caller can receive success for those three requests.
  - Kept the current single-folder behavior for this run. The broader question of waiting for Files to accept a request remains separate.
- 2026-12-23T09:43Z The staged Files change 64af90112 merges cleanly with Kit T630 at b89de8a9f. The result adds only the three reviewed Files paths. The patch also applies cleanly on main with T635. Kit now accepts opensWithin in the packaging declaration.
  - Use the updated Kit branch for the joint run. The original branch includes an older Kit version and cannot be merged into main directly.
- 2026-12-23T10:10Z Preflighted the Files declaration against the latest Kit T630 at d698c97a8. The merge is clean and preserves exactly the reviewed Files diff in three paths. Kit has queued the CLI check. T706 and T707 use a separate joint run.
- 2026-12-23T10:45Z unblocked
- 2026-12-23T10:45Z Kit has accepted d698c97a8 for the joint run. The merge in the dedicated checkout preserves the original three Files paths and patch ID.
- 2026-12-23T10:45Z Signed a532a16f69b3eb17209da63c306c2dca111d8112 with parents 64af90112e and d698c97a8. Exactly the original three Files paths and patch ID relative to Kit. Typecheck, declaration environment, Python parsing and whitespace passed. 40 macOS checks passed with ten Linux skips. Sent the local head to Apps for the joint run.
- 2026-12-23T10:45Z blocked: Awaiting joint T630 Linux files-home checks on both architectures, including the live session bus refusal.
- 2026-12-23T10:45Z blocked: Submitted signed a532a16f6 to Kit for joint checks with T630 at d698c97a8. The three Files paths match the reviewed change. Waiting for the caller refusals and the valid open on both Linux architectures.
- 2026-12-23T10:47Z Verified that Kit joint run 51313029983 on b70730b6f includes a532a16f6 and has the same Files tree. Kit lands T630 first. Check back at 11:32 UTC if no result.
- 2026-12-23T11:22Z At 11:21 UTC, workflow 51313029983 still matched b70730b6f. The arm64 jobs and macOS passed. The x86_64 build had started. The caller refusals still need both detailed results.
- 2026-12-23T11:33Z At the 11:32 UTC deadline, five x86_64 jobs were still running. Asked Kit once for T630 status. I read the arm64 behaviour log. Both ordinary and windowless launches passed the external-folder refusals over the bus and CLI, the initial refusal saved no window and the valid folder opened. All 50 arm64 Files unit tests passed.
- 2026-12-23T11:37Z Read both behaviour-1 logs at b70730b6f. On arm64 and x86_64 a refused request before the first window left no saved row. With a window open, the selection and folder survived both bus and command-line refusals. The next valid request opened its folder. Files unit tests passed 50 of 50 on each. One other x86_64 job still running at 11:36 UTC.
- 2026-12-23T11:37Z checked: Verify the error reaches a caller and the current window, folder, selection and saved state stay intact. Verify a valid folder still opens.
- 2026-12-23T11:37Z blocked: Waiting for the last workflow job and for Kit to land the T630 launch check before applying the three reviewed Files paths.
- 2026-12-23T11:38Z blocked: All 19 executed jobs at b70730b6f passed on run 51313029983. Waiting only for Kit T630 on main.
- 2026-12-23T11:45Z unblocked: Kit T630 reached main at 91c3f27d8. Confirmed the checked launcher scope, the CLI declaration and the reviewed Files patch match before landing.
- 2026-12-23T11:46Z checked: Land on main and tell OS which revision to test.
- 2026-12-23T11:46Z Signed and pushed f7d33e58d over Kit T630 on main. Only the three reviewed Files paths changed. Notified OS and Kit in #5355 for the T631 installed-image check. Kit’s scope code, the CLI declaration and reopen.py match the tested workflow. Later main changes include the T693 launch backoff and the Files system package dependency.
- 2026-12-23T11:46Z done

## Result

Files now declares Home-only launches on main at f7d33e58d. Workflow 51313029983 verified refusals and valid opens with and without a window on both Linux architectures. OS has the revision for the installed G8 check in T631.
