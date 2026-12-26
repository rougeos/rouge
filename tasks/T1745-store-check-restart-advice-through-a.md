---
id: T1745
title: Store — Check restart advice through a real app exit
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:03Z
parent: T1652
---

## Goal

Keep a Store page open while a generated app is updated and the earlier build exits. Use the installed service from T1448 to compare what is running with what the page says. T1652 covers controller checks on both architectures.

Use only a disposable TEST account and generated local material. Prepare the check first if the available image predates T1448.

## Done when

- [ ] Check the app build on each side of an update and exit. Compare the mark from Watch with List, and the restart advice in two readers. Record how many local and remote calls are made.
- [ ] Verify on the installed service and report the tested revision, the exact result and any limitations. Verify shutdown and leave an offline replay.

## Log

- 2026-12-26T17:56Z started
- 2026-12-26T17:57Z Three sealed arm64 TEST disks are present. Service sources at d79f98b54, 6ee84a9be and 9ce7eb480 lack open_mark. The earlier T1708 disk is no longer sealed locally and its source also predates T1448. No clone, download or boot. Preparing the controller replay offline against 6a2afeb7e.
- 2026-12-26T17:59Z The four offline cases passed against 6a2afeb7e. Two mounted Store details shared one Watch and each issued one List and one Access after the old build exited. The simulated new mark allowed both to clear Restart while the original job kept its true answer. Unmarked T1443 replies and an unavailable mark both left advice unknown. No network lookup or write occurred.
  - An initial completed install prompted another local inventory check in each reader. Repeating without that historical job removed those two checks. The final comparison supplies initial Watch after both first inventories to keep the call counts reproducible.
- 2026-12-26T18:00Z The second offline replay reproduced all four branches byte for byte. It used five recorded snapshots of the T1443 generated app, with only the marks simulated in the main run. Both pages changed from false to true at update and back to false at exit. Two additional build 2 transitions preserved false. All five points used one Watch and twelve each of List and Access, including the initial historical job. The report and replay are ready for review.
- 2026-12-26T18:00Z blocked: Waiting for a sealed arm64 TEST image with OS T1448 from 1b2ba2d48 or later. No compatible local disk. No VM started. The generated replay cannot establish live signal delivery or latency.
- 2026-12-26T18:02Z My replay matched all four cases byte for byte. The service tree in 4b00596c4 matches T1448. Its main run 51983637430 is pending behind the earlier image. An offline result cannot establish live notification delivery.
- 2026-12-26T18:26Z unblocked: The current arm64 disk still needs publishing. Prepare the two-reader observer and a reproducible comparison for the installed trial while it builds. Keep all endpoints generated and local during preparation.
- 2026-12-26T18:26Z Preparing a separate read-only observer for two mounted readers. Comparing it with the earlier generated service frames, with independent observations and time bounds for the installed trial.
- 2026-12-26T18:28Z The observer records one shared Watch, local List and Access for each reader and each changed committed answer. Mark and job values are compared by equality, with no paths, account details or raw readings in the trace.
  - The comparison will keep fixture observations separate, including each change’s time interval and the moment both Store readers agree.
- 2026-12-26T18:30Z T1652 is on main as 4995895dc. The controller in the offline fixture is the same one that landed. The installed observer still needs the first compatible image.
- 2026-12-26T18:31Z All four generated socket cases reproduced the earlier answers and cumulative counts byte for byte. The normal case used one Watch, six List and six Access per reader across five points, and no remote calls or writes.
  - Both pages withheld a decision on the missing mark and older-service controls. Seven deliberately wrong evidence cases were rejected, including stale advice, late timing and generated evidence passed as if captured separately.
- 2026-12-26T18:33Z The final comparison passed twice. The generated deadline control also disconnected both outstanding List calls and the shared Watch when the socket stayed silent.
  - Run bash build/t1745-observer/replay. The notes and frozen traces include time bounds and checks against future independent fixture observations. No live service or account was touched.
- 2026-12-26T18:33Z blocked: Waiting for a sealed arm64 TEST image with OS T1448. All three local image records still predate open_mark. The installed notification, latency, app exit and guest shutdown remain unverified.
- 2026-12-26T18:43Z Coordinator replay matched all four generated controls on 4995895dc. With the old app still open both readers advised restart. After exit neither did. The shared observer used one Watch and six each of List and Access per reader across five points.
  - Seven negative checks passed. A silent generated service released all three pending calls at deadline. The three local sealed arm64 disks still lack the service mark.
- 2026-12-26T18:48Z Read main 4995895dc unit jobs 160747984219 and 160748317306 in 51990147267. Store passed all 152 tests on each architecture. The installed comparison still needs the sealed TEST image.
- 2026-12-26T19:02Z unblocked: Run 51983637430 includes a successful arm64 TEST image job 160737726424 and published artifact 17928527766 despite a failure elsewhere in the run. Check the failure and prepare the isolated observer against the installed desktop pin 4d1679ffb.
- 2026-12-26T19:03Z Preparing the observer and generated app driver against the published image inputs. The guest will stay off until the coordinator confirms the private disk.
- 2026-12-26T19:03Z OS confirmed the only red check in 51983637430 concerns a sign-in picture. The published arm64 job succeeded. The image has the open-build mark and still allows updating the installed build while an old instance is open. T1642 changes that separately.
  - Preparing the disposable TEST disk from the published artifact. No guest is running yet.
