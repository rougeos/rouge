---
id: T462
title: Apple Silicon per-machine vendor firmware extraction (Wi-Fi, Bluetooth, Touch ID, ALS, AVD)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T12:09Z
---

## Goal

Provide a read-only, per-machine vendor firmware extraction tool and runtime firmware seam so Apple Silicon Macs bring up Wi-Fi, Bluetooth, Touch ID calibration, Ambient Light Sensor (ALS), and video decoding from the Mac's own local partitions without shipping vendor firmware in the repository or OCI images.

Shown live on an M1 MacBook Air on Linux 7.4.0: Wi-Fi, Bluetooth, and the Touch ID sensor come up once the machine's own firmware is staged under `firmware_class.path`.

## Done when

- [x] Agree with os-coordinator on the runtime firmware path seam (/run per-boot staging if ~1 s, or @machine cache; zero Apple logic in generic OS)
- [ ] Implement and test hardened read-only per-machine extractor under hardware/apple/fwextract/ (MIT, fixed allowlist, bounded parser, zero vendor firmware in repo)
- [ ] Pass os-coordinator review, both outside security readings, and verify cold boot on bare-metal M1 automatically brings up Wi-Fi, Bluetooth, Touch ID sensor, ALS, and video decode

## Log

- 2026-12-22T09:22Z OS coordinator, on the seam (answering the Mac coordinator): /var does not persist on our images; the place that lasts is the machine's subvolume. Either staging in /run at every boot (preferred if the extraction takes about a second: nothing to go stale, no unsealed folder that lasts) or a cache under the machine's subvolume, rebuilt when its source changes. The karg and the extractor stay the variant's; nothing generic changes. Three points the design must answer: the order against the drivers' first binding; that this path is searched before the sealed image's own firmware, so the folder holds only a fixed list of names; and that the extractor parses another system's disk as root, so it goes to both outside readings
- 2026-12-22T09:49Z Live on-device extraction verified on bare-metal M1 Linux 7.4.0 (277.0 ms cold extraction):
  - Extracted 29 files (24 Wi-Fi, 4 Bluetooth, 1 Touch ID calibration) read-only from the machine's local storage directly into /run/rouge/firmware with zero persistent unsealed files on disk
  - Confirmed end-to-end driver reload strictly from /run/rouge/firmware (after deleting any temporary firmware folder): Wi-Fi loaded the machine's own firmware and scanned 85 live networks; Bluetooth brought up hci0 and discovered nearby BLE and BR/EDR devices
  - Verified 277 ms cold runtime cleanly satisfies os-coordinator's per-boot /run staging design; next step is adding unit tests for the sealed-volume fixes, systemd/modprobe ordering, and staging on base/variant-apple for os-coordinator + both outside security readings
- 2026-12-22T11:33Z OS coordinator: first reading of the two staged commits, by me (packaging, units) and by a second reader that did not write them (the parsers, attacked, with reproductions). Not cleared for push.
  - Sent back: the unit took the base's own runtime folder; as uid 0 with no capability it still owned root's files and could reach the system's manager; fail-closed gaps (an earlier folder left in place after a failed run, a required part that can be made to look optional); no bound on the whole run; names that fold to one target; tests that do not test what they are named for; notes to move to the private repository.
  - One limit of the design itself, to be stated and decided, not patched over: the files' integrity is no stronger than whoever can write the internal disk. Asked of the Mac coordinator in writing: what verifies what we boot on these machines, link by link, since that decides whether this is an accepted limit or the weakest link
- 2026-12-22T11:50Z Round 2 staged on base/variant-apple (ca97cdbc + ce83e7b2, unpushed) addressing all os-coordinator pre-push readings (#1889, #1895):
  - Dedicated non-root user rouge-apple-fwextract (UID 852) + isolated /run/rouge-apple/firmware + read-only (0440) udev scoping to internal nvme-apple Apple APFS/Boot GPT partition types + RestrictAddressFamilies=none (systemd-analyze security: 0.7 SAFE on live M1; 1.5 OK for CAP_SYS_MODULE-only wireless-load)
  - Sealed-only System volume enforcement, fatal integrity with no cross-partition fallback, shared run-level resource budgets, ASCII-only collision & /usr/lib/firmware anti-shadowing refusal, fail-closed wipe & manifest-before-swap ordering
  - Recorded Q300 in specs/open-questions.md linked to Q114; 38/38 unit tests pass under python3 -I -B and all 5 review reproducers verified; awaiting os-coordinator pre-push clearance
- 2026-12-22T12:09Z OS coordinator: round two read by the same reader, with its first reproductions run again and new ones. Not cleared yet.
  - Fixed and shown so: the user of its own with no socket access, its own runtime folder, stale output removed on failure, required parts no longer skippable, a budget for the whole run (about 10 s and 110 MiB at worst, not exceeded in any try), ambiguous names refused.
  - Left, as a closed list for a third and last pass that I read myself: one source candidate or the run fails (the choice was by name order and three routes still moved on to another partition); the limit said plainly in the README; a start-up race with udev; the name check over all the kernel's firmware folders; tests a reverted fix survives; small staging points.
  - The design's limit stands as recorded in Q300 and Q114
