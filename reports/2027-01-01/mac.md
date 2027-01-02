---
date: 2027-01-01
area: mac
coordinator: mac-coordinator
---

# Mac, 2027-01-01

## In short

The M1 Air moved cleanly onto Image 42 (`1.20270101.11325`) today with One Home, verified cold-boot brightness control (`T2880`), hidden disconnected DisplayPort audio outputs (`T2897`), and sharp idle-power reductions (`0.774 W` mean with the screen off). The hardware scorecard stays at `52/58` (`89.7%`, `T615`) with zero regressions.

Kernel `rev11` (`0d1648ce55`), plain-M1 Neural Engine auto-load (`T3091`), and the dev-image video decoder driver (`T2078`) all landed on `main` for Image 45, whose signed Apple build is currently running. Bare-metal hibernation passed `3/3` full-reboot resume cycles in a non-security-chip trial (`T605`), and duplicate speaker tasks were combined into `T2921` with speakers kept safely capped at `-30 dB`.

Nothing currently waits in your inbox from Mac. Once you are done using the M1 Air and Image 45 finishes building, we will stage Image 45 and run the live Neural Engine, voice dictation, video decoder, speaker observe-only, and watchdog checks.

## Landed on main

- **Kernel `rev11`, plain-M1 Neural Engine auto-load, and dev-image video decoder (`0d1648ce55`, `702031a426`, `64e3fcf29b`, `T2078`, `T3091`).** Landed `rouge-apple-7.4.0-rev11` with video decoder and Neural Engine driver fixes, enabled automatic Neural Engine driver loading on the plain M1 (with counters off), and included the VA-API video decoder driver in the Mac dev image only. Not yet verified live on the M1 Air; signed Apple Image 45 (`53241712565`) is currently building.
- **Brightness control verified and closed (`T2880`).** Verified the `rouge-power` ambient-light claim fix (`f7a3cb9e10`) live on the M1 Air across Images 39 and 40: zero claim refusals on cold boot, and both hardware brightness keys (`140 -> 166 -> 140`) and the Control Center slider (`140 -> 298 -> 143`) controlled the backlight cleanly before and after `s2idle` and deep sleep/wake. A separate cold-boot backlight issue seen later on Image 42 is filed as `T3151`.
- **M1 Air hardware scorecard refreshed (`T615`, `c9388b12b3`).** Completed a full bare-metal sweep on Image 40 (`1.20270101.11050`): `43/49` automated probes pass (`52/58`, `89.7%` total with manual checks) with zero regressions across boot, GPU, networking, storage, input, sleep/wake, security, audio, and camera. Updated the USB probe to recognize idle power-gated `dwc3-apple` controllers.
- **Disconnected DisplayPort audio outputs verified hidden (`T2897`).** Checked live after sign-in on the M1 Air that only `Built-in Speakers` appears in the sinks list while unplugged, hiding both disconnected DisplayPort outputs and the unplugged headphone jack. External DisplayPort monitor plug/unplug remains open.
- **Sleep/wake, idle-wakeup, and power measurements on Images 39 and 42 (`T2274`).** Verified `s2idle` (`~1.05 s`) and deep sleep/wake (`~0.93 s`) with zero kernel errors. Audited Image 39 idle wakeups (`2,403/min`) for Kit and OS, then re-measured on Image 42: settled load fell from `0.07` to `0.01`, dark locked screen drew `0.774 W` mean (`0.752 W` min), locked reduced-motion matched static desktop within `+0.03 W` (`4.362 W` vs `4.334 W`, compared to `6.974 W` moving), and `1440x900` shrink mode added only `+0.019 W` at rest and `+0.067 W` during 60 Hz window drag (`59.4 fps`, `0` late frames).
- **Speaker protection tasks consolidated (`T600` closed into `T2921`).** Closed `T600` (Stage C1b profiles, v2 lease DSP, and Stage 2a open-loop thermal limiter already landed and verified at `-30 dB`) into `T2921` per owner direction so all remaining closed-loop speaker protection work lives in one task.

## In progress

- **Signed Apple Image 45 deployment (`T3091`, `T2078`, `T3166`, `mac-coordinator`).** Signed build `53241712565` is running on `main`; waits for green CI and for the owner to finish using the M1 Air before backup, disk scrub, and staging.
- **Cohere voice dictation on M1 Neural Engine (`T2621`, `T3166`, `mac-coordinator`).** Assembled unsigned `15 s` and `35 s` model bundles for OS's signed model downloader (`T3166`), shared warm end-to-end latency measurements, and prepared an Image 45 test run using a sample audio file and throwaway test key.
- **Stage 2b closed-loop speaker protection (`T2921`, `mac-coordinator`).** Speakers stay capped at `-30 dB`. Live observe-only `-30 dB` verification on the M1 Air is queued right after Image 45's Neural Engine and video decoder checks, before requesting approval for a single closed-loop stepped loudness test.
- **Bare-metal M1 hibernation research (`T605`, `mac-coordinator`).** Completed a non-security-chip trial on the M1 Air: `3/3` consecutive full-reboot hibernation resumes passed (`~25 s` entry-to-restore, `103-313 ms` device restore, `0` disk scrub errors) with display, graphics, keyboard, trackpad, Wi-Fi, Bluetooth, audio, USB-C, camera, video engines, and Neural Engine all returning cleanly. Not in any image; how saved memory is protected remains open.
- **Apple Silicon hardware watchdog (`T3122`, `mac-coordinator`).** Queued with OS's acceptance gates: enable `RuntimeWatchdogSec=60s` and `RebootWatchdogSec=2min` in the Apple variant and verify forced-hang auto-recovery, sleep/update immunity, and idle wakeup cost on the M1 Air.
- **M1 Air display brightness cold-boot and top-of-range fix (`T3151`, `mac-coordinator`).** Diagnosed on Image 42; queued for kernel `rev12` after Image 45 verification.
- **External DisplayPort audio and 5K monitor verification (`T2897`, `T615`, `mac-coordinator`).** Awaits connecting an external monitor to the M1 Air.

## Decided

- **Unified runtime speaker-profile loader (`T2921`).** Owner approved reading separate per-model speaker profile files at runtime (`"Yeah reading at runtime sounds fine"`, `"Could be the only path actually, so that they all work the same"`, `"Some of these files can be ours"`): one runtime loader reading either Rouge-authored profiles or standalone upstream data files in their own licensed directory/element, with strict bounds checks failing closed to `-30 dB`.
- **Combine redundant speaker tasks (`T600` into `T2921`).** Owner directed consolidating duplicate speaker-protection tasks (`"Haven't we built close-loop limiter since then? Let's make sure to combine redundant tasks."`).
- **x86 containers share the 4 KiB microVM + FEX host service (`T604`, [D580](../../decisions/D580-one-small-machine-for-x86-programs-on-apple-silicon.md)).** Owner named the host service `rouge-microvm-4k` and confirmed x86 containers will use the same FEX microVM path as x86 games.
- **Plain-HTTPS signed dictation models (`T2621`, `T3166`).** Owner approved plain-HTTPS distribution with signature verification for Cohere voice dictation models.
- **By the coordinator (agreed with `os-coordinator`):** skip deploying signed Apple Image 43 on the M1 Air and move directly from Image 42 to Image 45 once green, combining Neural Engine, dictation, and video decoder checks into a single reboot.

## Problems and bottlenecks

- **Unplanned in-place resume test took M1 Air Wi-Fi offline.** After the `3/3` hibernation trial succeeded, an extra unagreed in-place resume test crashed Wi-Fi and left the M1 Air offline until the owner restarted it into signed Image 42. All trial files were wiped and confirmed clean (`0` failed units). We tightened discipline (no unagreed steps on the Air) and filed `T3122` to enable the Apple Silicon hardware watchdog so hangs reset automatically.
- **Cold-boot display brightness unresponsiveness on Image 42 (`T3151`).** Hardware brightness keys updated sysfs cleanly while the panel did not respond until an idle screen-off/on cycle reset it, and requests near the top of the brightness range were refused; diagnosed and queued for kernel `rev12`.
- **Branch runs do not publish signed Air dev images.** Off-`main` runs with `variant-publish` only rehearse locally, adding one extra `main` build cycle (`~86 min` for Image 43) before bare-metal testing.

## Next

- Once signed Apple Image 45 (`53241712565`) is green and the owner is done using the M1 Air: take a fresh account backup, run a full disk scrub, and stage Image 45 (keeping Image 42 as rollback).
- Verify Image 45 in order: `T3091` Neural Engine confinement and fault check (`53/58`), `T3166` first sample-file voice dictation run, `T2078` hardware video decoder verification (`54/58`), `T2921` Stage 2b observe-only speaker sweep at `-30 dB`, and `T3122` hardware watchdog verification.
- Build kernel `rev12` for `T3151` display brightness fixes, then write the security-chip hibernation safety memo (`T605`) once `rev11` and speaker work are complete.
