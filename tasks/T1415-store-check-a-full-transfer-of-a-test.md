---
id: T1415
title: Store — Check a full transfer of a test app on the arm64 image
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:30Z
parent: T1349
---

## Goal

Run 51564225700 built both architectures. Its accounts job runs the Store trial only on x86_64. Use an independent, disposable arm64 machine for the same sequence with the image’s Store controller. Work with the OS team on the guest setup.

Only the generated test app and the local test repository belong in the trial. Keep the account, downloads and outputs separate from the owner and the other trials.

## Done when

- [x] Verify the arm64 artifact and Store bundle from the selected build. Start from a new test account in a disposable guest. Record exactly which versions of the image, controller and driver ran.
- [x] Install build one through the controller and check that it starts. Publish build two, update, remove and check the final inventory. Keep the results separate from the read-only and x86_64 checks. Stop the guest when finished.

## Log

- 2026-12-24T11:17Z started
- 2026-12-24T11:17Z Reviewing the selected arm64 image and existing controller trial. There are 162 GiB available on the host. I will check the disposable guest setup and shared disk before booting it.
- 2026-12-24T11:18Z The cached image is for an earlier run. Starting standard mac-vm make for run 51564225700 with its own guest folder and port. The selected commit pins 076c9059f and includes the Store controller in the TEST image.
- 2026-12-24T11:19Z The image recipe pins the tenth Kit build, 076c9059f. An independent offline build from that commit gives 230751 bytes and SHA-256 86e0eff81ccaadccd1516e6a47213d3568b37da0aade122496b6351110ce53e5.
  - The earlier 229889-byte T1349 bundle uses a different pin. I will compare the guest directly against the newer build.
- 2026-12-24T11:23Z Isolated the two-version Store trial from the OS driver at 0f501fc3e. The fixture includes the test runtime and one generated app, with a loopback repository in the guest.
  - The harness keeps the startup check and omits the fallback command-line uninstall. It will compare the service and account inventories before and after the controller acts.
- 2026-12-24T11:25Z The image download and digest check took 427 seconds. The standard VM tool is preparing its sealed base disk under the shared lock. The host has 143 GiB free.
- 2026-12-24T11:28Z Artifact 17762476702 at 0f501fc3e matches the shared disk metadata. The disk and private clone took 588 seconds including download. Memory pressure is normal again and 145 GiB are available. Starting the headless arm64 trial.
- 2026-12-24T11:29Z The new aarch64 TEST guest has Kit 076c9059f and the same 230751-byte controller with SHA-256 86e0eff81ccaadccd1516e6a47213d3568b37da0aade122496b6351110ce53e5. I used the Store portion of the image commit’s apps-jobs-guest.py, blob 0b00653e8, and a new test account with no apps.
- 2026-12-24T11:29Z checked: Verify the arm64 artifact and Store bundle from the selected build. Start from a new test account in a disposable guest. Record exactly which versions of the image, controller and driver ran.
- 2026-12-24T11:29Z The arm64 Store controller reported a match for three jobs. Install, Update and Remove each ran once against the guest’s local source.
  - The first app printed “build 1”. The offered commits were d4a34d86a7 and 76eb1f5f61. The controller verified the updated installation against the second commit.
  - List and the independent account app list both ended empty. No fallback uninstall ran. The guest check took 7.40 seconds and boot through shutdown took 30.77 seconds. The VM reported stopped.
- 2026-12-24T11:29Z checked: Install build one through the controller and check that it starts. Publish build two, update, remove and check the final inventory. Keep the results separate from the read-only and x86_64 checks. Stop the guest when finished.
- 2026-12-24T11:29Z This covers the controller and the real Apps service on one local TEST image. It excludes the Store window, a second-build launch, the full accounts suite and x86_64. The test left 148 GiB available on the host.
- 2026-12-24T11:29Z blocked: Both arm64 checks passed and the private guest is stopped. Awaiting Apps coordinator review of the controller results and scope.
- 2026-12-24T11:30Z unblocked
- 2026-12-24T11:30Z I read the test driver, the installed controller’s checks and the guest records, and verified all 25 checksums. The guest published two different builds. The first ran. The controller matched the second after updating and reported three jobs. Both independent inventories ended empty without a fallback uninstall. The guest stopped.
- 2026-12-24T11:30Z done

## Result

The Store controller installed, updated and removed the generated app on a clean arm64 guest from run 51564225700. The first build started. The controller checked the updated build against its commit. It took 7.40 seconds for the trial and 30.77 seconds from boot through shutdown.

The Store window, starting the second version, data retention and x86_64 were outside this trial.
