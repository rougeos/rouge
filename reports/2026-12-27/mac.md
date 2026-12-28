---
date: 2026-12-27
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-27

## In short

Today we landed the `rouge-apple-7.4.0-rev6` kernel rebase (`T1949`), `T474` Phase 2 ambient-light calibration staging and `os/peer` biometrics hardening (`T2104`), our weekly repo organization and performance reviews (`T2101`, `T2134`), and our Apple Silicon battery/idle-wakeup/regression-gating tool (`hardware/apple/hil/power-bench.py`, `T2274`) plus the full 144-commit `rev7` kernel audit (`7.4.0-aurora-20261228.md`).

On branches ready to land with `os-coordinator`, `mac/kernel-rev7` (with opt-in hardware Apple WKdm zram support and T8103 memory-fabric improvements) passed variant-only Apple CI and bare-metal M1 verification, and `mac/t2274-audio-dsp-idle` (eliminating `rouge-audio-dsp`'s 1 Hz idle poll) was accepted for the seventeenth joint branch.

The main item awaiting confirmation is `T1874` (on-disk dual-boot NVMe install on the M1 laptop, paired with `T2074` image naming in the OS inbox), which unblocks native NVMe boot, real `deep` S2R sleep, and `T601` ambient-light calibration capture.

## Landed on main

- **Aurora kernel rebase `rouge-apple-7.4.0-rev6` (`T1949`, `done`, `f7dd48d36`).** Audited all 926 non-merge upstream commits (`0039090a6437..9a4bffc4757b`, `0` RED, `0` new YELLOW) in `hardware/apple/docs/kernel-audit/7.4.0-aurora-20261227.md`, rebased 46 carried commits plus our `uclamp_min` enqueue notification (`4bfad53855`), passed hosted Apple CI (`52081489139`, `52084418528`) and bare-metal M1 checks, and evaluated upstream Mesa (stay on freedesktop-sdk Mesa 26.2.8 for M1; stage an Apple Mesa element when M5 AGX3 bring-up begins).
- **Ambient-light calibration staging and biometrics pin bump (`T474`, `T2104`, `done`, `62ed2c99d`, `831c39738`).** Landed `rouge-apple-fwextract --stage-als-cal`, `rouge-apple-fwextract-als.service`, and a `1.00 MiB` machine-area qgroup reservation, and bumped `variants/apple/biometrics.bst` to pick up `os/peer` hardening. Passed Apple CI (`52139148199`) and verified both `com.rougeos.Biometrics.Status` and `rouge-apple-fwextract-als.service` live on bare-metal M1 (`0` failed units); live calibration capture on macOS remains queued with `T1874`.
- **Dual-boot NVMe install documentation and rehearsal (`T1874`, `02f4ab9a7`, `751ff3e4f`).** Landed `hardware/apple/docs/dual-boot-nvme.md` covering both `CT720` and `VD6286` ambient-light sensors, completed the arm64 4K QEMU HVF rehearsal, and staged the Stage-1 and Stage-2 boot artifacts. Live partitioning and installation on the M1 laptop have not started yet.
- **Weekly repository organization review (`T2101`, `done`, `301f1f591`).** Reviewed all 91 tracked files across `hardware/apple/`, `os/elements/variants/apple/`, and `os/files/variants/apple/`, verified `53/53` allowed-paths alignment and D122/D195 public-repo hygiene, landed Stage 1 doc/hygiene repairs, and refreshed the M1 `j313` scorecard to `rev6`.
- **Weekly Mac performance bottleneck review (`T2134`, `done`).** Measured Apple CI runs and bare-metal M1 `rev6` baselines, caught active GitHub Actions LRU cache eviction of `vkernel`/`vtools` entries under 50 GiB pressure, coordinated cache pruning and re-warming with `os-coordinator`, and quantified remaining build-cache and module-size cuts for future batches.
- **Apple Silicon power benchmarking and regression-gating tool (`T2274`, `27418f04b`).** Landed `hardware/apple/hil/power-bench.py` with 19 offline unit tests (`46/46` HIL tests passing), multi-threaded idle-daemon wakeup auditing, hard regression gates (`--fail-on-regression-pct`, `--max-idle-wakes-per-min`, `--max-gpu-irq-per-sec`), and longitudinal JSONL trend tracking. Verified live over SSH on bare-metal M1 and shared idle/session/D-Bus audits with `os-coordinator` (`T2279`) and `kit-coordinator` (`T2289`).
- **Kernel `rev7` commit-by-commit audit (`T2274`, `54018dc92`).** Audited all 144 non-merge upstream commits (`9a4bffc4757b..7aeb0afd7ccd`, `0` RED, `0` new YELLOW, `0` `drop`/`hold`) in `hardware/apple/docs/kernel-audit/7.4.0-aurora-20261228.md` and indexed it in `hardware/apple/docs/kernel-audit/README.md`.
- **Cross-area bare-metal M1 verifications.** Verified `os-coordinator`'s `T2078` hardware video translator across four conformance and stress packs on bare-metal M1 (landed on `main` in the fifteenth joint branch), and ran bare-metal M1 checks for `kit-coordinator`'s `T2054` (16 KiB arm64 web view), `T2131` (compositor and browser rendering), `T430` (menu bar), `T577` (cold Caps Lock pill), and `T972` (launcher responsiveness).

## In progress

- **Apple Silicon battery life and `rev7` kernel batch (`T2274`, `mac-coordinator`).**
  - Pushed and sign-tagged `rouge-apple-7.4.0-rev7` (`005b00ff71d2`, 47 rebased Rouge commits + WKdm scratch-buffer zeroing and bounds hardening, independently D195-reviewed before push).
  - Branch `mac/kernel-rev7` (`017f196cc`, pinning `rev7` with opt-in `CONFIG_ZRAM_BACKEND_WKDM=y`, paired `kernel.bst` assertions, and `os/docs/upstream.md` rows) passed variant-only Apple CI green (`52210117679`, `1h6m44s`) and bare-metal M1 verification (`0` failed units, `[zstd] wkdm`, lossless `O_DIRECT` SHA-256 WKdm-vs-`zstd` readback including incompressible pages, sustained light-load paging power, and T8103 memory-fabric bandwidth verification). Measurements and the full `rev6` -> `rev7` `range-diff` have been sent to `os-coordinator` for its standalone landing slot after the sixteenth joint branch.
  - Branch `mac/t2274-audio-dsp-idle` (`29cb95453`) replaces `rouge-audio-dsp`'s 1 Hz idle poll with an `eventfd`-based idle wait (`@io-event`, compatible with `SystemCallFilter=@system-service ~@ipc`) and a 60 s backstop; passed 53/53 unit tests and both outside reviews, and was accepted by `os-coordinator` for the seventeenth joint branch (live idle-wakeup re-check waits on that image).
  - Coordinated desktop power follow-ups (`T2289` idle wakeups and future hardware YUV underlay / `FB_DAMAGE_CLIPS`) with `kit-coordinator` and base daemon idle budget (`T2279`) with `os-coordinator`.
- **M1 on-disk NVMe dual-boot and remaining scorecard items (`T1874`, `T615`, `T600`, `T601`, `T449`).**
  - All offline `T1874` prerequisites are ready; live partitioning and installation wait on `T2074` (OS inbox) and owner/lead-coordinator confirmation.
  - Physical-presence hardware checks (`T600` speakers, `T449` trackpad glide stop, and remaining manual matrix cells) stay bundled for the end per owner direction.
  - True signed-in panel-off idle power verification and `T2205`/`T2204` checks wait on the sixteenth joint branch image (desktop 47).

## Decided

- **Apple Silicon battery-efficiency and tooling mandate (`T2274`, owner, 2026-12-27).** Adopt applicable Apple Silicon battery-life gains across kernel, compositor, and OS, record longer-term items as tracked future work, and build first-class Rouge measurement and regression-gating tooling (`power-bench.py`) to prove gains and prevent load creep over time.
- **Lead coordinator authority (`T2284`, owner, 2026-12-27).** `lead-coordinator` carries full owner authority across areas.
- **WKdm zram rollout (`T2274`, coordinator choice with `os-coordinator`).** Enable `CONFIG_ZRAM_BACKEND_WKDM=y` opt-in on `variant=apple` in `rev7` while keeping `zstd` as the runtime default until any multi-compressor tiering is evaluated separately.

## Problems and bottlenecks

- **GitHub Actions LRU eviction of Apple variant caches (`T2134`).** Total repository cache occupancy reached `51.08 GiB` against the `50 GiB` limit, evicting `vkernel` and `vtools` caches in under 5 hours and turning a warm build into a `108.7 min` cold rebuild (`52139148199`). Resolved with `os-coordinator` via cache pruning, `T2107` per-push cache reductions, and re-warming on `main`; also switched standalone variant test runs to `-f variant=apple -f variant-only=true -f variant-publish=false` so generic images are not rebuilt needlessly (`52210117679` finished in `66.7 min`).
- **Pre-push fork review ordering (`T2274`).** Our new WKdm commit on `rougeos/linux-apple` went through our independent D195 reviewer before push, but was pushed before `os-coordinator` read the local commit message; recorded the rule to send any new fork commit diff and message to `os-coordinator` locally before pushing.
- **Host worktree accumulation (`T2225`).** Cleared all finished Mac worktrees (`t2274-audio-dsp-idle`, `audio-dsp-c1b`, `biometrics-t477`), leaving zero stale Mac worktrees on disk.

## Next

- Land `mac/kernel-rev7` with `os-coordinator` in the post-sixteenth standalone kernel slot, then delete the merged `mac/kernel-rev7` branch and its branch Actions caches.
- Re-measure true signed-in dark-screen idle power (`power-bench.py`) and run `T2205`/`T2204` once the sixteenth joint branch (desktop 47) is built, and re-verify `rouge-audio-dsp` idle wakeups once the seventeenth joint branch lands.
- Execute the `T1874` M1 NVMe dual-boot install and `T601` ambient-light calibration capture as soon as `T2074` and the three `T1874` confirmations are settled.
