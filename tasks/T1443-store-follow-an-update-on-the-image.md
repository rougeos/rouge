---
id: T1443
title: Store — Follow an update on the image while the old version stays open
status: done
owner: Store inventory agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:36Z
parent: T851
---

## Goal

The Store can read a staged update again when the person returns to its page. T1375 used a simulated service, and T1418 updated a closed app. Check which running versions the real service advertises during the handoff.

Use only a generated local test app, a disposable account and a fresh copy of the existing sealed arm64 TEST image. Use its ordinary app service and supported launcher. No desktop windows, external sources or changes to existing installations.

## Done when

- [x] Compare the completed job with fresh inventory before update, while the original build runs, after its normal exit and after starting the updated build. Record which version actually runs and whether a restart is indicated. Do not assume every step is supported.
- [x] Exercise the Store reader against those observations if possible. Report the first missing observation or disagreement. Verify all app processes and the private guest have stopped. Keep automatic updates, user data and the live design untouched.

## Log

- 2026-12-24T12:27Z started
- 2026-12-24T12:28Z The sealed arm64 TEST disk from run 51564225700 is present. Free space is 63 GiB and memory pressure is normal. Preparing the test before cloning.
  - The guest will publish a generated app twice on loopback. Each launch will read its packaged version on command and exit normally. The driver will compare Watch with fresh List, Access and Flatpak readings without writing update preferences.
- 2026-12-24T12:29Z The clone passed the pinned disk and artifact checks. Starting a headless guest with restricted networking, a unique loopback port, the Apps lock and a heavy slot. Memory pressure remains normal with 62 GiB free.
- 2026-12-24T12:31Z The first guest showed build one still running after Update installed build two. Fresh List reported restart until the first process exited. Both processes exited with code zero. The guest is stopped.
  - The last Flatpak instance row persisted past the short polling window. I will separately measure service, instance and process observations after each exit in another fresh clone.
- 2026-12-24T12:33Z The second guest completed in 38.1 s. Both test launches exited normally. Fresh List showed no open builds and no restart on the first samples 52 ms and 63 ms later.
  - Flatpak still listed an instance with no corresponding live PID until sampled empty at 2.537 s and 3.705 s. Watch retained the completed job’s historical restart flag. Both guests are stopped and automatic updates remained on.
- 2026-12-24T12:33Z checked: Compare the completed job with fresh inventory before update, while the original build runs, after its normal exit and after starting the updated build. Record which version actually runs and whether a restart is indicated. Do not assume every step is supported.
- 2026-12-24T12:34Z Three offline runs through both Store controllers matched. On return after exit the image revision 076c9059f read only Access and retained the old running build until an explicit local read. With T1375 at 59361cc84, the page waited for List and Access and then cleared restart.
  - An unchanged job snapshot alone left a continuously visible page stale in both. The test app supplied no version labels. Commit IDs and its own build readings established which copy ran.
  - Replay and limits are in build/t1443/README.md. The real image provided the inventory and job records. The reader comparison used those records without opening any windows.
- 2026-12-24T12:34Z checked: Exercise the Store reader against those observations if possible. Report the first missing observation or disagreement. Verify all app processes and the private guest have stopped. Keep automatic updates, user data and the live design untouched.
- 2026-12-24T12:36Z I checked both recorded exits and repeated the reader comparison. I also selected 9c03aea91 as the newer reader in the replay. All twelve records matched after replacing the revision label.
- 2026-12-24T12:36Z done

## Result

The installed system distinguished a running older version from the new installation in both arm64 trials. A fresh inventory cleared Restart after normal exit. Store rereads on return with T1375. T1445 follows the page that stays open.
