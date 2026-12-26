---
id: T1238
title: Files — Check data isolation from the real installed and trial launchers
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:54Z
parent: T891
---

## Goal

T891 verified generated packages and private launch fixtures. Trace the Files entry and data on the development image and through Kit’s account trial ID.

Check what can run now from the existing ingredients. Record any missing packaging step under OS T245. Preserve existing window state. Work with disposable data only.

## Done when

- [x] Check both generated launch environments with the available OS and Kit launchers on Linux. Verify the same Home and separate databases. Include a missing or wrong data folder and a second start. Distinguish generated environments from real installed apps.
- [x] Launch both installed IDs on the development image and compare state before and after opening, closing and reopening. Name the image and architectures checked and any remaining limits.

## Log

- 2026-12-24T05:03Z started
- 2026-12-24T05:04Z T245's repository builds the framework and com.rougeos.TestSample only. The Files element uses a separate pin. Checking the two launcher scripts in Linux with generated folders and the actual Kit trial packaging path.
- 2026-12-24T05:07Z First Linux arm64 start passed in a disposable namespace. The image shell script provisioned data, cache and tmp. The actual Kit CLI ran the Files worker. After a generated activation, the recording host saw the synthetic Home marker and a completed session end.
  - The generated account trial declares needs=1.0, matching both bundle headers and the launcher range 1.0–1.0. Checking repeat starts and negative cases.
- 2026-12-24T05:08Z Six arm64 Linux launches passed. The generated image start and the packaged trial both read the generated Home marker. In each ID three processes exercised an initial window, explicit close and fresh opening.
  - Separate database files and original key, selection, sort and size survived. Opening one left the other database unchanged. Five deliberately invalid configurations were refused, including a trial pointed at the image folder.
  - The real Kit JS launchers, worker, Files and SQLite ran. The native host and Flatpak account mounts were modeled. No real account, session bus, installed Flatpak or GUI.
- 2026-12-24T05:09Z checked: Check both generated launch environments with the available OS and Kit launchers on Linux. Verify the same Home and separate databases. Include a missing or wrong data folder and a second start. Distinguish generated environments from real installed apps.
- 2026-12-24T05:09Z Repeated with bash build/t1238/replay. The 02425fd8d8 Apps and Kit trees match 3687a4105. The latter OS elements still pin b6fe0bf4e, where Files directly names the shipped path. The T245 repository has no Files trial.
  - An installed run needs a coordinated pin with T891, a trial outside the image namespace, its matching framework and platform and access to Home. The framework element still lacks T427 serves metadata. The trial handoff and an account comparison reader are in build/t1238/README.md for review.
- 2026-12-24T05:09Z blocked: Awaiting an OS development image with the updated Files pin and an installable account trial plus matching extension for both Linux targets. T245 currently packages TestSample only.
- 2026-12-24T05:09Z Independently rebuilt the two packages and repeated the trial directly from main 3687a4105 with the same results. The framework range covers both bundles. All six generated launches passed and all five invalid starts were refused.
  - OS has the request to include a Files account trial alongside the image copy. T1183 already covers the missing framework metadata. No installed check is claimed.
- 2026-12-24T05:10Z OS confirmed its upcoming image update to 3687a4105 will include a side-by-side account trial on both processors and T1183. Sent the tested account ID org.example.FilesTrial and the disposable comparison steps.
- 2026-12-24T05:11Z Ran the account comparison through all seven stages with generated rows. Comparing only the entire row missed a reused window key after a resize. The revised comparison checks the key independently. All six controls were refused, including a database shared by both apps, a missing Close and a stale key after reopen. Sent the correction to OS.
- 2026-12-24T05:11Z OS T1240 will take the comparison reader and the seven steps into the actual delivery checks, with the standard permissions only. A refusal to see the generated Home marker will be a result to investigate.
- 2026-12-24T06:02Z Found a second blocker before the next OS rerun. The delivery test calls its condition again when it first succeeds. The reader records a step on success, so baseline then failed with FileExistsError in my isolated reproduction. Sent OS a correction.
  - The first build at 0d7203130 also stopped on a missing tool in the framework build. No installed Files checks ran.
- 2026-12-24T06:04Z The repaired OS wait in 4f9997b20 returned success on the first accepted baseline in my reproduction. OS also checked all seven steps with simulated windows. The installed comparison now runs in 51523003288.
- 2026-12-24T06:40Z OS T1240 reports both images built in 51523003288. The trial installed and could reach Home. The test exited its launcher before Files could check who called. The request was refused. The window state comparison remains unverified.
  - OS is switching the test to the normal desktop entry and clearing older windows first.
- 2026-12-24T07:07Z OS T1240 reports that the only remaining failure in 51523003288 is the launcher in DL5. It now waits for the answer and clears the test session’s first windows. The focused rerun is 51531681500 on d788c08dd. Installed state separation still needs both results.
- 2026-12-24T07:26Z I checked the workflow at d788c08dd. The two image builds are separate from DL5. The integrity group uses the x86_64 image alone, so this rerun can only prove an installed launch there.
  - The six arm64 launches used the real Files worker with a generated host and mounts. I asked OS where the installed arm64 comparison can run.
- 2026-12-24T07:26Z blocked: Waiting for the x86_64 DL5 comparison on T1240 and the separate installed arm64 check.
- 2026-12-24T07:26Z OS confirmed that the first installed x86_64 run reached the baseline. The trial installed, read the shared Home marker and found both window lists empty. The next launch failed before the five remaining checks. The arm64 package is built but has no installed caller yet.
- 2026-12-24T07:27Z T1311 will trace the arm64 test inputs and rehearse the seven steps before using an installed image. The image and trial package need the same framework and desktop pin.
- 2026-12-24T07:29Z The arm64 VM driver supports the graphics groups but lacks the delivery test’s repository disk. Filed OS T1312 to run the same comparison with a matching repository and an isolated TEST image. It need not hold up the existing pin.
- 2026-12-24T07:30Z OS will add the repository disk to the arm64 test driver after T1240. Apps will run the installed comparison once OS supplies the command and a matching image and app repository from the same run. Use a dedicated disposable VM and account.
- 2026-12-24T07:30Z blocked: Waiting for the x86_64 DL5 results on T1240 and the arm64 test command and run ID from OS T1312.
- 2026-12-24T07:33Z OS T1240 landed in acdbc8665. Its x86_64 delivery check passed in 51531681500 on d788c08dd with desktop 3687a4105. The saved window counts for image and trial went from 0/0 to 1/0, 1/1, 0/1, 0/0 and then 0/1 and 1/1 after restart.
  - Only the intended database changed and each reopened window had a fresh key. Renaming the shared marker changed each window and reversing the rename restored its picture. This used a test platform assembled from image libraries. The arm64 run is still outstanding.
- 2026-12-24T07:33Z blocked: Awaiting the OS T1312 command and matching arm64 run for the disposable installed comparison. The x86_64 test passed.
- 2026-12-24T07:35Z The installed test waits for activation to finish. On a separate test PC, the earlier desktop refused two launches when the caller exited immediately. Kit T1315 is following that launch path. The passing seven steps do not cover callers that exit early.
- 2026-12-24T07:51Z The initial T1313 driver awaits a free virtual machine for its own first trial. At 07:51 UTC, 21 minutes after handoff was agreed, there is no matching run and tested driver pair from OS yet. In the meantime I checked the Store restart and the combined app controllers.
- 2026-12-24T08:05Z At 08:05 UTC the new driver had been waiting 27 minutes for a VM. I asked OS once for the current constraint and the expected run. No guest started here.
- 2026-12-24T08:06Z OS clarified that the VM was already free around 07:50. The new driver is in its own trial with run 51523003288. The 27 minutes between log entries included preparation and the start of the trial, so they cannot all be attributed to VM contention.
- 2026-12-24T08:06Z The driver reached the test guest but its repository disk was incomplete. OS corrected the transfer and is retrying on 51523003288. I requested the next available VM slot after that trial.
- 2026-12-24T08:15Z The first arm64 trial in OS T1313 found a short app disk copy before the comparison. OS corrected its copy step and is testing again. The verified image and repository from run 51523003288 can be reused for the independent Apps check.
  - The retry has occupied the shared VM for over eight minutes. I requested the next slot and continued checking T1320, T1327, T1329 and T1330.
- 2026-12-24T08:31Z I read the third OS trial. DL1 through DL4 passed. DL5 installed the trial and read the Home marker. The image copy opened and changed just its own saved window count from zero to one.
  - The trial step stopped computing a button position with a missing coordinate, before the next data comparison. A listed window can precede its placement. Sent the fault and suggested a bounded wait to OS. No conclusion about trial data yet.
- 2026-12-24T08:32Z unblocked
- 2026-12-24T08:32Z Started the independent arm64 run at 08:32 UTC with 9e2b96b51 and both artifacts from 51523003288, commit 4f9997b20. Compared the guest script with x86_64. The new wait treats a listed window without coordinates as an incomplete reading. The seven comparisons are unchanged.
  - OS measured 15 minutes 39 seconds including 222 seconds of checks. Expect the result by 08:58 UTC.
- 2026-12-24T08:35Z Replayed the previous coordinate error with generated compositor replies and ran the same guest function from 9e2b96b51. All 28 launch and 8 close cases passed, including coordinates at zero, partial placement, an unreadable window list and a timed out launch.
  - An unplaced window never counted as a completed close. This exercises the test driver alone.
- 2026-12-24T08:35Z Three minutes after starting, the image step still awaits one of three shared build slots. No Apps guest is running. OS has released its planned short trial and I have reported the queue.
- 2026-12-24T08:41Z The unpack began between 08:40:10 and 08:40:52 UTC, after about eight minutes in the queue. Keeping the 08:58 check on the run.
- 2026-12-24T08:54Z The independent arm64 run passed DL1 through DL5. I verified the run and revision of both artifacts, examined the Home window and read all seven states. The image and trial saw the same Home marker. Only the relevant database changed. Counts matched x86_64 at every step.
  - The elapsed time of 21 minutes 53 seconds included roughly eight minutes for a shared slot and 240 seconds in the test. The disks were released. OS has the result for T1312 and T1313.
  - This used the TEST build of desktop 3687a4105, a platform assembled from image libraries and activation for the installed launcher. It does not test migration, general private data or the shipping platform.
- 2026-12-24T08:54Z checked: Launch both installed IDs on the development image and compare state before and after opening, closing and reopening. Name the image and architectures checked and any remaining limits.
- 2026-12-24T08:54Z done

## Result

The installed Files copies shared Home and kept separate saved windows on x86_64 (51531681500) and arm64 (51523003288 with driver 9e2b96b51). Opening, closing at each button and reopening in reverse changed only the intended record.

This covers the two installed IDs on development images with desktop 3687a4105. Migration and the release runtime remain separate.
