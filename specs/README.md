# Specs

One file per area. Each spec separates decisions from open questions.

| Spec | Area | Status |
| --- | --- | --- |
| [00-vision.md](00-vision.md) | Product vision, the seven pillars, the owner's refinements | Draft |
| [open-questions.md](open-questions.md) | Every open question and every decision | Maintained by the orchestrator |
| [01-base-system.md](01-base-system.md) | Comparative analysis of bases | Superseded by D18; kept as the record of alternatives |
| [02-desktop-environment.md](02-desktop-environment.md) | Compositor, UI toolkit, agent interface, agent desktops, GTK theme | Proposed, awaiting owner decision. Compositor proof done (section 10); UI framework proofs on `spike/*` branches: GPUI, Xilem, Dioxus Native and React done, with a same-method benchmark in `desktop/bench/` |
| [03-app-model.md](03-app-model.md) | Apps as Flatpaks: `~/apps/` layout, runtime cache, access rules | Decided: Flatpak (D21), per user, app data in `apps/` (D32, D34), a Flatpak patch for the data directory (D108), X11 through XWayland (D118), all of Flathub, direct at first (D124, D127). Open: app policy in Q15, Q17, Q18, Q29, Q112 |
| [04-state-model.md](04-state-model.md) | Users, the three folders, per-user encryption, and what the machine may hold | Revised for D22 to D36; D110 to D114 and D120 decided 2026-12-11 (homed conditional on a stress test, not run). Open: Q31, Q49, Q115 and section 15 |
| [05-agent-runtime.md](05-agent-runtime.md) | Agent environments, isolation, safeguards | Partly decided (D23, D28, D36), revised for D18 to D36. Open: Q20 to Q22, Q29, Q49, Q56 |
| [06-build-pipeline.md](06-build-pipeline.md) | Fedora bootc image slice, kept in `reference/fedora-bootc/` as the comparison baseline | Implemented in part: aarch64 builds; not bit-for-bit (one metadata string differs) |
| [07-from-source-base.md](07-from-source-base.md) | The from-source base: freedesktop-sdk, BuildStream, bootc delivery | Decided (D18); the two-week checkpoint passed with criteria unmet, and the base stays (D109) |
| [08-base-build.md](08-base-build.md) | The from-source image as built: how to build, seal, boot and test it, measurements | Week three done on x86_64: our kernel built unsigned and signed in a separate sealing step, signed boot under Secure Boot with test keys, `/etc` and `/var` in memory, users' and machine's subvolumes persistent, every tamper, update and reset test passing, and two builds from scratch sealing to identical bits; aarch64 builds, booted once by hand under emulation, not in CI |
| [09-agent-safety-snapshots.md](09-agent-safety-snapshots.md) | Making agent work safe: continuous snapshots, seeing and undoing changes | Partly decided (D38, D39, D100, D115, D126); remaining defaults in Q100; numbers not yet measured |
| [20-backup.md](20-backup.md) | Off-machine backup built on snapshots | Partly decided: launch feature (D100), one restic-format design with drive and S3 at launch (D116), retention tiers (D126); smaller questions in Q102; nothing tested |
| [21-boot-integrity.md](21-boot-integrity.md) | The chain of trust: what guarantees the OS is exactly what was shipped | Guarantee and scope decided (D102, D103); Secure Boot optional (D106), debug key (D107), TPM-bound folders (D120), signing keys (D121, D125); the key, signing and recovery design is proposed in section 6 with ten questions for the owner (Q104); built in part with test keys only |
| [22-sleep-and-power.md](22-sleep-and-power.md) | Sleep and power management on laptops: the promises as tests, why it fails today, measurement, qualification | Partly decided: D119, D130, D135 (targets accepted, key in memory during sleep, a closed lid sleeps, power fixes allowed). Hibernation open. Nothing measured. |
| [23-accounts-build.md](23-accounts-build.md) | User accounts as built: the machine area, our account service over systemd-homed, the ordinary-path tests and the homed stress test (spec 04 section 14.1) | Week four, x86_64 in CI: accounts kept across reboots in a TPM-opened machine area, the first account service, the ordinary path passing; the full homed stress test fails on one lockout from homed (a power cut during a password change), so the D114 condition is not met; storage and other questions for the owner |
| [24-performance.md](24-performance.md) | Performance in the manner of CachyOS: flags, processor level, scheduler, settings, measurement plan | Desk research 2026-12-12; direction decided (D132); options and a recommendation proposed, six questions for the owner (Q119); nothing measured |
| [25-hardware-lab.md](25-hardware-lab.md) | The hardware lab: our image on a physical x86_64 desktop, the lab disk and the `rouge-lab` update channel, what the hardware shows that QEMU did not | First run 2026-12-14 (Q124): boots and installs with Secure Boot off; hardware table; two updates (user space, kernel) through `rouge-lab`; Secure Boot with the lab key parked, as the firmware asks for a typed code at the machine; nothing decided |
| [27-certification.md](27-certification.md) | "Certified for Rouge": what a certification of a hardware configuration should check; tracking document for a future testing protocol | Started (D136); nothing decided beyond the programme existing |
| [28-hardware-profiles.md](28-hardware-profiles.md) | Hardware differences: which need their own image (candidates and kernel builds counted), the options for delivering Nvidia's driver, and the first Nvidia driver on the lab machine | Decided (D142): a base image and an Nvidia image, built and released together; small differences by detection in every image. The Nvidia image is not built yet; Nvidia's open modules 620.85.02 work in the lab's TEST image on one machine (section 10) |
| [proofs/file-plan.md](proofs/file-plan.md) | Proof experiment for the file plan (04) and snapshots (09), run in a VM; scripts in `tools/proof/file-plan/` | Run on a stock Fedora test bed, on a heavily loaded machine: most steps pass or pass in part; two fail without a patch or a helper (a read-only root of the user folder, Flatpak under it); several steps not yet run |
| [10-reactive-data.md](10-reactive-data.md) | How a SQLite database drives app UI reactively | Requirement recorded; design not started |
| [11-ui-framework-survey.md](11-ui-framework-survey.md) | Survey of UI frameworks missed by the earlier search, against the widened goals (D49 to D51) | Desk research, 2026-12-14; nothing built or decided |
| [12-text-input-on-other-platforms.md](12-text-input-on-other-platforms.md) | What macOS (and Windows) need from a text field, and how each candidate framework handles text there (D53) | Desk research, 2026-12-14; nothing run on a Mac, nothing decided |

Planned, not yet written:

- Dev environments
- Agent manager app
