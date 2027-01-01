---
id: T615
title: Rouge Apple Silicon hardware validation matrix and 100% M1/M5 support scorecard
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2027-01-01T14:14Z
---

## Goal

Build Rouge's own automated hardware validation matrix and regression runner under hardware/apple/hil/ (inspired by aurora-silicon/hardware-validation, 100% MIT, integrated with rouge-hil.py), targeting 100% hardware feature support on M1 and M5 Macs.

Owner direction (2026-12-22):
- 'Also we can probably benefit from this: https://github.com/aurora-silicon/hardware-validation'
- 'It would be cool to hit 100% support. At least for M1 and M5 for now'

Tracks every applicable hardware feature on M1 (47 features, starting with J313) and M5 (58 features, starting with M5 MacBook Air) against our pinned Rouge image and kernel revision, runs automated checks via rouge-hil.py with reproducible receipts, renders a live Markdown support scorecard (hardware/apple/hil/SUPPORT.md), and maps every non-passing cell to its owning task so we systematically burn down every gap to 100% and catch regressions on every rebase.

## Done when

- [x] Declarative feature/board matrix schema and automated check hooks added to hardware/apple/hil/ covering all 47 M1 features and 58 M5 features (with unit tests in test_rouge_hil.py)
- [x] Rendered hardware/apple/hil/SUPPORT.md scorecard generated from real M1 bare-metal sweep receipts on our landed image, with every gap mapped to an active task
- [ ] M1 reaches 100% support across all applicable hardware features on bare-metal Rouge, and M5 reaches 100% once M5 bring-up (T597, T599, T600, T603, T605) is tested on hardware

## Log

- 2026-12-23T04:51Z started
- 2026-12-23T04:51Z Owner approved starting T615 (2026-12-22: 'Go for it.'). Delegating declarative M1/M5 feature matrix, expanded rouge-hil.py automated probes, and SUPPORT.md scorecard generator in build/worktrees/hil-matrix.
- 2026-12-23T05:35Z Landed declarative M1/M5 hardware validation matrix, 51 automated read-only probes in rouge-hil.py, 25 unit tests (python3 -IB -W error), and initial bare-metal M1 (j313) SUPPORT.md scorecard on main (dafd21f6ca3897ff9d72d94987b6d2b32af2d4bb):
  - Live M1 (j313) sweep on CI-built cee5fa24 (7.4.0-rouge-apple): 36/47 PASS (76.6%), 2 PARTIAL (speakers -> T600, power-profiles -> T597), 2 FAIL (ane -> T605, video -> T603), 7 UNTESTED (ext-display + 6 manual checks).
  - 100% PASS already on Networking (2/2), Storage & I/O (4/4), and Input (2/2); 86% Camera & Media (6/7), 83% Power & Thermal (5/6), 83% Security & SEP (5/6).
  - Remaining work on T615: burn down the remaining 11 M1 features to 47/47 (100%) and bring up M5 (j813) to 58/58 (100%).
- 2026-12-23T05:35Z checked: Declarative feature/board matrix schema and automated check hooks added to hardware/apple/hil/ covering all 47 M1 features and 58 M5 features (with unit tests in test_rouge_hil.py)
- 2026-12-23T05:35Z checked: Rendered hardware/apple/hil/SUPPORT.md scorecard generated from real M1 bare-metal sweep receipts on our landed image, with every gap mapped to an active task
- 2026-12-23T06:45Z Upgraded merged M1/M5 hardware validation matrix to 100% uncompromising criteria and landed on main:
  - Tightened sensors-aop (requires readable numeric lux/raw values, ENODATA -> PARTIAL), s2idle & deep-sleep (requires verified wake suspend_success>=1, advertised-only -> PARTIAL), and merged 11 Rouge-native rows (idle-power, hibernation, display-p3, auto-brightness, speaker-dsp-tuning, webcam-pipeline, haptics-palm, awdl, x86-compat, flatpak-gpu, rouge-only-install).
  - Matrix now tracks 69 features (60 automated probes + 9 manual): 58 applicable on M1 (j313), 69 on M5 (j813); 27/27 unit tests pass under python3 -IB -W error.
  - Live bare-metal M1 (j313, cee5fa24) uncompromising score: 38/58 PASS (65.5%), 9 PARTIAL, 4 FAIL (ane T605, hibernation T597, video T603, x86-compat T604), 7 UNTESTED — includes verified live bench-cpu (36.1 Mops/s, 27.25W, full 2064/3204 MHz boost), bench-gpu (58.0 GiB/s Honeykrisp Vulkan 1.4.354), idle-power (3.93W sys, 15 DARTs suspended), and haptics-palm.
- 2026-12-23T11:08Z Completed read-only automated matrix regression sweep on landed main 253cc2fe (rouge-apple-7.4.0-rev2, bare-metal M1 J313):
  - Zero regressions across all 49 automated probes: 35/49 automated PASS (38/58 total PASS = 65.5% with verified manual bench-cpu/bench-gpu/reboot), 9 PARTIAL, 4 FAIL (ane T605, hibernation T597, video T603, x86-compat T604), 1 automated UNTESTED (ext-display, no external monitor attached).
- 2026-12-24T06:16Z Refreshed live bare-metal M1 scorecard on main 1291708fd (run 51519473138): 40/58 PASS (69.0%), 9 partial, 3 fail (ane, hibernation, x86-compat), 6 untested.
  - speakers: partial -> PASS (rouge-audio-dsp=active on AppleJ313)
  - video: fail -> partial (/dev/video16 apple-avd active from sealed avd-fw)
  - auto-brightness: partial (rouge-power=active, awaiting T474 ALS calibration)
  - Updated rouge-hil.py to detect live /run/user/*/rouge-power/power socket (27/27 unit tests pass).
- 2026-12-27T15:07Z Ran full read-only rouge-hil.py matrix sweep on bare-metal M1 booted on rouge-apple-7.4.0-rev6 (main f7dd48d36): 0 regressions across all 38 automated PASS probes (0 failed units, T261 bundle.bin SHA-256 verified). Refreshed hardware/apple/hil/matrix/status/j313.json and SUPPORT.md to 7.4.0-rouge-apple (f7dd48d36).
- 2026-12-30T00:08Z Verified hardware mic-lid-disconnect live on the M1 laptop (1.20261228.7974): live capture active while lid open, exact all-zero samples while SW_LID=1 (aop-audio-lid), immediate recovery on lid reopen. Updated j313.json and SUPPORT.md on main (48/58, 82.8%). Also tested LG UltraFine 5K over Thunderbolt 3 on rev7: both 2x1 tiles routed to apple-dcp and 5120x2880@60 advertised, but external DCP link timed out with black screen; rev9 carries phy/apple/atc DP tunnel fixes (2fa40d7512, d5d9f64528) and will be retested cleanly once rev9 boots.
- 2026-12-30T07:18Z Updated M1 (j313) hardware support scorecard on 1.20261229.9471 (7.4.0-rouge-apple rev9) to 50/58 PASS (86.2%):
  - auto-brightness: partial -> PASS (rouge-power active with calibrated aop-sensors-als lux via iio-sensor-proxy, T601 closed).
  - rouge-only-install: untested -> PASS (T474 Phase 3a --source auto verified live with macOS partition hidden: source=recovery staged 29 core + 8 ISP files offline).
  - speaker-dsp-tuning remains partial with Phase 2 profile j313.json active at -30.00 dB pending brief owner listening check; ext-display and touchid-lid-disable are queued for the next physical check.
- 2026-12-30T07:31Z Verified speaker-dsp-tuning live on the M1 laptop (1.20261229.9471, Phase 2 j313.json DSP at -30.00 dB ceiling, 0 daemon errors; owner confirmed clean sound). Updated j313.json and SUPPORT.md on main to 51/58 PASS (87.9%).
- 2026-12-30T23:30Z Verified touchid-lid-disable (T2767) live on the M1 laptop running 1.20261230.10080: mid-scan lid close immediately aborted active capture with com.rougeos.Biometrics.Unavailable, new Verify/Enroll refused while closed, Status/ListEnrolled kept working, and normal scans resumed on reopen. Updated j313.json and SUPPORT.md on main to 52/58 PASS (89.7%, Security & SEP 6/6 = 100%).
- 2026-12-31T07:00Z Updated M1 Air (j313, 16 KiB) via rouge-update (16s) to signed rouge-apple-dev:1.20261231.10477 (Image 34 / Desktop 82 + T2805, run 52912880619, sha256:bf54deebf050): 0 failed units, T2805 live boot order verified (fwextract-isp completed before fwextract-als with zero lock collision), apple_isp (/dev/video0) active, ane.ko cleanly blacklisted, and com.rougeos.Platform.Web commit (c71de6e7537e...) verified identical to 4 KiB arm64 VM for apps-coordinator (T503).
- 2027-01-01T14:14Z Completed full bare-metal M1 Air (j313) automated hardware validation sweep on Image 40 (1.20270101.11050, One Home, Desktop 90, 7.4.0-rouge-apple):
  - 43/49 automated probes PASS (52/58 = 89.7% total with verified manual checks), 0 regressions across Boot, GPU, Networking, Storage & I/O, Input, Power & Thermal (including live s2idle + logind systemctl suspend deep S2R), Security & SEP, Audio, and Camera.
  - Fixed _probe_usb in hardware/apple/hil/rouge-hil.py (+ unit test in test_rouge_hil.py) to recognize bound idle/power-gated Apple DWC3 controllers under /sys/bus/platform/drivers/dwc3-apple/* when no USB-C data device is connected.
  - Refreshed hardware/apple/hil/matrix/status/j313.json and SUPPORT.md to 1.20270101.11050 (56/56 HIL unit tests + validate-matrix + check-sources 55/55 pass).
