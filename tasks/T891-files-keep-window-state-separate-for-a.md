---
id: T891
title: Files — Keep window state separate for a trial installation
status: done
owner: t891-files-app-data
area: apps
created: 2026-12-23
updated: 2026-12-24T05:06Z
parent: T117
---

## Goal

Files currently constructs the database path with the shipped app ID. Kit T883 can package the app under a different ID. Keep each installation’s window state in its own data folder using the same contract as Kit T757.

Preserve generated fixture isolation. Verify what the image, packaging and development launchers set before changing the path. Keep the Home browsing root independent of state storage.

## Done when

- [x] Use the application data folder identified by Kit. Reopen the existing installed window database without losing state. A trial ID and the shipped app must never write each other’s database.
- [x] Check generated production and trial launches, missing or inappropriate data folders and the existing headless fixtures. Verify with Kit packaging and both Linux targets before landing.

## Log

- 2026-12-23T15:36Z started: Tracing launch environments and existing fixtures before changing Files storage. Generated accounts only.
- 2026-12-23T15:38Z The image launcher sets KIT_APP_ID but inherits the shared XDG_DATA_HOME, which appFolders rejects. Desktop and service starts call kit-react start. The development ID and T883 packaging also need a matching folder.
  - On main and 5dfa68d00 T756 provisions Flatpak only. A Files-only switch would break image startup. Asked the Apps coordinator for Kit/OS provisioning before landing. Preparing an isolated change with generated data and no fallback.
- 2026-12-23T15:40Z Generated window-state and launch checks passed locally on the isolated app change, 41 passed with three Linux-only cases skipped. The installed database kept its inode and saved selection after trial and development IDs wrote separate windows. Missing, shared, mismatched and linked folders were refused.
  - Correction on T883 packaging: Flatpak supplies the trial folder. The CLI itself sets the ID. The image launcher still needs T756 part 2 and Kit is checking development launches. No change to the shipping tree.
- 2026-12-23T15:40Z OS confirmed the image launcher work is T756 part 2. It will preserve the current location and provision the folder before Files runs. T883 trial packages use the Flatpak provisioner in part 1. Keep the current image launch until part 2 lands.
- 2026-12-23T15:41Z The patch applies to a scratch export of 5dfa68d00. Strict Files typechecks passed on both trees, with 48 generated checks passing on the combined version and three Linux skips. No old openFilesDb arguments remain.
  - The files-home part uses check.py and reopen.py. Inspected all starts, parsed both files and exercised their launch environment helper twice per generated Home, including folder mode 0700. The real windows and launches still need Linux.
  - T883 packaging at 649ad75fa with the generated framework descriptor produced trial packages for x86_64 and aarch64. Applied the actual declarations locally for each trial, installed and development ID. All six paths rejected a shared folder and opened the matching private one. No Flatpak runtime was started.
- 2026-12-23T15:41Z checked: Use the application data folder identified by Kit. Reopen the existing installed window database without losing state. A trial ID and the shipped app must never write each other’s database.
- 2026-12-23T15:41Z Signed 3bc5c2fea locally on kit/t891-files-app-data. The nine changed files are all in Files. Holding the push for T756 part 2 and Kit’s development path.
- 2026-12-23T15:41Z blocked: Waiting for OS T756 part 2 to reach main for every image launch and Kit to confirm development provisioning before the two Linux checks.
- 2026-12-23T15:42Z Reviewed and verified local 3bc5c2fea. Filed Kit T894 for launches from a checkout. It is separate from package trials in T883 and image launches in T756.
- 2026-12-23T15:48Z Kit T894 now has a development launcher on a72e067d6. A small app with the Files ID reopened its own data independently in a generated home. This leaves the actual Files development start and the image launcher in T756 to check.
- 2026-12-23T15:51Z unblocked: Checking the actual Files data code with the T894 development launcher in isolation. The shipping change remains held for the OS T756 image launcher and both Linux targets.
- 2026-12-23T15:52Z Read the actual Files entry point and the T894 launcher. Files intentionally refuses startup on macOS, and the dev launcher enters the native host and claims a display-capable instance. No GUI launch will be attempted.
  - Using the actual declaration, developer folder preparation, appFolders, openFilesDb, FilesWindows and folder cache in fresh Node processes under an isolated generated Home.
- 2026-12-23T15:54Z The isolated check opened two generated installed and trial sentinel databases and ran six fresh development processes. The first two shared the same private .Devel SQLite file and two saved windows. Neither an absent cache nor a blocked cache changed the database. A missing data folder was refused.
  - A nested launch with HOST_XDG values still found the development database. FolderCache saw only the generated Home listing. Installed and trial SQLite bytes, inodes, modification and change times, directory contents and sentinels stayed unchanged.
- 2026-12-23T15:54Z Repeated successfully with the Kit configuration. Replay with bash build/t891-dev-prep/repeat. Saved names, folder and sort order persisted in both windows. The real window store hid the unproven choice. With an explicit key and generated identity evidence, the matching entry was selected and a replacement was not.
  - The current main entry passes neither a restore key nor the identity query. This fixture does not establish automatic visible restoration. It runs preparation and data code only, with no native host or service.
- 2026-12-23T15:55Z blocked: Awaiting T756 image provisioning, Kit review and real development and installed launches on both Linux targets before shipping.
- 2026-12-23T15:56Z Replayed the actual Files data modules and Kit development folder preparation in eight fresh processes. The generated installed and trial databases stayed unchanged. A matching selection reappeared only with an explicit key and injected identity evidence. The Mac trial does not establish automatic window restoration or a Linux native launch.
- 2026-12-23T16:09Z unblocked: Resuming only the headless Linux development trial using Kit T894. Shipping remains on hold for OS T756 on all image launches.
- 2026-12-23T16:11Z T894 a72e067d6 is already present in Kit joint head 1fb2b3752. Prepared an isolated branch with T903, the T891 storage change and the two new provisioned test opens.
  - Kit can run the actual Files dev entry in its headless Linux session. Preparing two process starts with generated data, an independent session bus and installed and trial sentinels. No change to the shipping hold.
- 2026-12-23T16:13Z Staged a hosted Linux probe for review on kit/t891-dev-proof from 0c2fc9c4c. It uses the actual development entry and checks bus ownership, Home rows, the development database inode and two distinct keys. The first choice and sort must remain on disk when a second fresh window opens. Generated installed and trial SQLite files must stay unchanged.
  - Local storage rehearsal passed twice using real CLI folder preparation, Files SQLite and folder cache. A deliberate sentinel change was detected. Strict typecheck passed and 51 launch and window tests passed with four platform skips. The hosted probe refuses Mac execution. No native Linux run yet.
- 2026-12-23T16:13Z blocked: Awaiting Apps review of the hosted development fixture before signing and coordinated Linux trials. Shipping stays blocked until OS T756 provisions every image launch and both Linux targets are checked.
- 2026-12-23T16:14Z unblocked: Reviewing the single SIGTERM shutdown path for the trial. T756 remains a shipping prerequisite.
- 2026-12-23T16:15Z Signed 22da54855 locally on kit/t891-dev-proof. One SIGTERM to a rendered window requests Ended and exit zero. Only an interrupted close expects a signal exit. The probe now requires an answered close, rejecting late or failed handlers even on exit zero. Eight synthetic shutdown outcomes passed. Linux confirmation still pending.
- 2026-12-23T16:15Z blocked: Awaiting coordinated Linux trials with matching Kit builds. Shipping remains blocked until OS T756 covers all image launches and both Linux targets pass.
- 2026-12-23T16:15Z blocked: Reviewed 22da54855 and verified its signature. Waiting for the arm64 development launch trial gh-51379117577 with modules from 51375569159. Check by 16:28 UTC. T756 still blocks shipping.
- 2026-12-23T16:18Z Verified the arm64 result of gh-51379117577 at 22da54855. The real Files development app opened twice under headless Wayland with a private session bus. Both processes reached their first frame and acknowledged shutdown.
  - The second launch kept the first window’s selection and sort in SQLite, added a fresh key in the same .Devel database and left both installed and trial files unchanged. The exercise took six seconds after 46 seconds of preparation.
  - After both checks the session cleanup script logged six permission denials while checking orphan processes. Reported to Kit. The hosted container was disposable.
- 2026-12-23T16:18Z blocked: Awaiting matching x86_64 modules from Kit and T756 image provisioning. The first native arm64 development run passed. The installed and packaged applications remain unverified.
- 2026-12-23T16:30Z blocked: The x86_64 development trial gh-51382017841 builds the missing native module and input tool from 22da54855. Check by 16:46 UTC. Installed and packaged starts still require T756.
- 2026-12-23T16:37Z Verified hosted x86_64 gh-51382017841 at 22da54855. All 56 launch and window tests passed with no skips. Two actual development starts with a generated Home under headless Wayland reused the same private SQLite file. Both shutdowns succeeded. The installed and trial sentinels were intact.
  - No matching binary was available. The native build took 316 seconds and the input tool another six. There were eight permission warnings from orphan checks during session cleanup, after both passes.
- 2026-12-23T16:37Z blocked: Development runs passed on arm64 and x86_64. The image launcher needs T756 and the account trial needs packaging and installed checks. Keep the development fixture out of production.
- 2026-12-24T00:47Z OS T756 landed its launcher in 87eb2f712. It sets per-app data, cache and temporary directories. A child launched outside the app gets the account directories back. Check the Files branch alongside this change before the installation trial.
- 2026-12-24T00:51Z unblocked: T756, T883 and T894 have landed. Reconcile the production patch with current Files and its pending session work, then exercise the generated install and trial data paths again.
- 2026-12-24T00:52Z Using 87eb2f712. Kit 7da40353c does not include the image launcher. Its Files session tests add database opens that will also need the same generated folders. Keeping the native development probe separate.
- 2026-12-24T00:56Z Ported the nine Files files to the image launcher contract. Added the app-id step missing from the manual staging instructions. Kept the hosted development probe out of the patch.
  - The current tests provision the data folder for the size and transfer fixtures too. Correction on 7da40353c, its extra session cases reuse the transfer fixture. Checking the same patch on both trees.
- 2026-12-24T00:58Z Released the extra Apps lock after a 111 second wait without output from the guest. Two offscreen runs had queued behind that lock. Keeping the shared Linux build lock for the isolated run and bounding its queue wait too.
- 2026-12-24T01:01Z The second bounded Linux queue wait expired after three minutes with all slots occupied. The nine-file patch applies cleanly to private indexes of both 87eb2f712 and 7da40353c. Running the generated Node checks and package step locally under the Apps lock, without a native start.
- 2026-12-24T01:02Z Reproduced the old error with a generated trial declaration. It opened the shipped database. With the patch on 87eb2f712, 95 launch, state and Kit folder checks passed, 11 Linux-only cases skipped. Scoped types and source structure passed.
  - Kit produced and checked trial folders for both target architectures using a fixture framework descriptor. Applied their real declarations to generated data and checked the installed database by inode, key, path, selection, sort and size. The launcher environment is modeled. No Flatpak or GUI started.
- 2026-12-24T01:04Z On 7da40353c the exact patch passed 99 checks with 13 Linux-only cases skipped. Scoped types, structure for 40 sources and both trial package layouts passed again. Six fresh development processes left installed and trial files unchanged on each tree.
  - The global OS override supplies Home separately from package metadata. The actual Flatpak mounts and IDs, headless image starts and both Linux targets still need checking. Ready for Apps review. Patch SHA-256 176f8ee2a7812ec7e7bf085503025c26be2eb34e8f1c53cb18c424c13564958b.
- 2026-12-24T01:04Z blocked: Waiting for Apps review and joint Kit verification on Linux, including the generated installed and trial launches.
- 2026-12-24T01:08Z Reviewed the exact nine-file patch, signed df0a06107 locally and requested inclusion in the next shared Kit run. The package checks use a fixture framework. The real launch on each target remains open.
- 2026-12-24T01:08Z blocked: Waiting for both Linux checks and actual installed and trial launches with Kit.
- 2026-12-24T01:14Z Kit accepted df0a06107 for the next integration branch after the panel correction.
- 2026-12-24T02:50Z Verified that 48aa40680 in kit/joint-g0 carries the reviewed df0a06107 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T04:53Z Checked the shared tree against additional callers. The Files home and reopen checks have private data. The memory pool benchmark in Kit still passes only HOME. appFolders returned no data in that environment and accepted the private folder used by the other memory benchmark. Kit T1234 covers that separate caller.
- 2026-12-24T04:59Z Read both ID-specific database cases in the arm64 unit log, including refusal of a missing or mismatched directory. The headless Home and reopen checks passed for ordinary and windowless startup. The packaged account trial remains a separate environment.
- 2026-12-24T05:03Z T1238 now tracks launcher and installed account checks beyond the generated package and database tests. The stage two delivery trial in T245 still uses a stand-in.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as b92d5f510 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Check generated production and trial launches, missing or inappropriate data folders and the existing headless fixtures. Verify with Kit packaging and both Linux targets before landing.
- 2026-12-24T05:06Z done

## Result

Files uses the data folder supplied for this installation. Generated packages and Linux launch checks kept the two databases separate and refused a missing or mismatched folder.

T1238 follows the actual account launchers and installed trial. Kit T1234 supplies a separate data folder to the memory benchmark.
