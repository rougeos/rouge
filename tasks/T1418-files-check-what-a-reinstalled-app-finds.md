---
id: T1418
title: Files — Check what a reinstalled app finds after Remove App Only
status: done
owner: Store and Files delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:36Z
parent: T771
---

## Goal

T1415 observed an empty installation list after removal. That tells us nothing about the data the person wants to keep. Use only a generated app, a disposable account and the same local test source in an arm64 TEST guest.

Follow a sample written by the app through Update, the existing removal that keeps data, and a fresh installation from that same source. Compare the outcome with D520 and the outstanding work in T770. This trial does not offer deletion or exercise the Files window.

## Done when

- [x] Record what the generated app itself can save and reopen across an update and a same-source reinstall. Compare program inventories and the app’s own persistent and temporary files, distinguishing unknown results and unsupported operations.
- [x] Review the ordinary service calls and the observations independently. Stop the guest, report any missing platform behavior, and leave the decisions and deletion path unchanged.

## Log

- 2026-12-24T11:30Z started
- 2026-12-24T11:31Z T770 still owns the records for retained app data. The present Apps service can remove a closed app while preserving user data. I will compare its inventory, the account app list and the generated app’s own samples before and after a same-source reinstall.
  - The existing sealed arm64 disk is available. Host memory pressure is normal with 148 GiB free. I will check again before boot and use the shared locks.
- 2026-12-24T11:33Z The generated executable now uses XDG_DATA_HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, XDG_CACHE_HOME and TMPDIR. Each build writes its own five samples. The last launch is read-only. The driver checks List and Flatpak independently and waits for the app to close before Remove.
  - Another native build and a VM are active. I am preparing the independent result check first.
- 2026-12-24T11:34Z The native build has subsided. Memory pressure is normal and I cloned the cached sealed disk of run 51564225700 at 0f501fc3e into a fresh VM. Running the bounded service trial with a new account and local repository.
- 2026-12-24T11:35Z Four ordinary service jobs completed in the new arm64 guest. Update kept the installation ID. Build two reopened all five build-one samples and wrote five more.
  - With the app closed, Remove took the service and Flatpak app counts from one to zero. Both generations of data, config and state remained byte-for-byte. Cache and temporary samples were gone.
  - A fresh Install from the same source delivered the exact second commit with a new installation ID. Its read-only launch reopened all six persistent samples and none of the four temporary ones.
- 2026-12-24T11:35Z checked: Record what the generated app itself can save and reopen across an update and a same-source reinstall. Compare program inventories and the app’s own persistent and temporary files, distinguishing unknown results and unsupported operations.
- 2026-12-24T11:35Z An independent account reader matched all three reports by the app. The driver verified the only branch, the requested builds, Watch outcomes and both program inventories. No unknown or unsupported sample results.
  - The guest trial took 8.22 seconds and boot through shutdown took 32.51 seconds. The VM reported stopped. No Files window or data deletion was used.
- 2026-12-24T11:35Z The result agrees with the keep choice in D520. While six samples remained, List returned only apps, image_apps, shared_disk and sources. The app’s record was absent throughout.
  - Files still needs T770’s retained entry, source and explicit data status to distinguish kept data from a completely removed app. An empty inventory cannot decide that for Files.
- 2026-12-24T11:36Z Checked the ordinary service requests against the image commit’s interface and verified the serialized List fields. The offline review matched all 28 file checksums and reproduced the sample comparison from the saved results.
- 2026-12-24T11:36Z checked: Review the ordinary service calls and the observations independently. Stop the guest, report any missing platform behavior, and leave the decisions and deletion path unchanged.
- 2026-12-24T11:36Z blocked: The local arm64 trial is complete and stopped. Awaiting Apps coordinator review of the evidence and T770 dependency.
- 2026-12-24T11:36Z unblocked
- 2026-12-24T11:36Z Read all four job results, the three app reports and the matching account reads. I reran the six independent checks against the guest records and verified all 28 checksums. With zero apps installed, all six persistent samples remained. The guest stopped.
- 2026-12-24T11:36Z done

## Result

A same-source reinstall on arm64 restored access to both generations of data, settings and state. Four temporary and cache samples were gone. Update kept the installation ID and reinstall created a new one.

The installed list was empty while the six saved samples remained. T770 still needs to describe the retained data. This trial used the app service directly with one closed app. It did not exercise the Files window or erasure.
