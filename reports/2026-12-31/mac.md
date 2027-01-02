---
date: 2026-12-31
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-31

## In short

Five Apple Silicon changes landed on `main` today across Images 36 and 37: the confined ANE dictation service (`T2621`), session-gated brightness claiming (`T2880`), DisplayPort audio jack detection (`T2897`), Stage 2a signal-path speaker protection (`T600`), and Stage 2b closed-loop IV-sense speaker protection (`T2921`, shipped disabled at today's `-30 dB` ceiling).

Signed Apple dev image `1.20261231.10714` (Image 36, `ac8e24c499`, run `53044650542`) was built, verified, and deployed to the M1 Air with Image 34 (`1.20261231.10477`) preserved as rollback. Cold boot (`21.2 s`, `0` failed units), `T783` Trash migration (`55 ms`), `T2805` firmware extraction ordering, and Stage 2a speaker protection all passed before sign-in.

What needs your attention most: signing in on the M1 Air so the post-sign-in checks can run (`T2880` brightness, `T2897` hidden disconnected audio outputs, sound, Files Trash, Terminal, sleep and wake), and answering `T600` in Tasks for the stepped speaker loudness test.

## Landed on main

**Image 36 (`ac8e24c499`, live on the M1 Air as `1.20261231.10714`, run `53044650542`)**

- **Confined ANE dictation service (`T2621`, `2a143dcda7`).** `rouge-dictation.socket` listens on `/run/rouge-dictation/socket` with `/dev/accel/*` stripped of `uaccess` and `ane.ko` still blacklisted until kernel driver review finishes. Verified listening on the M1 Air cold boot; live sign-in transcription waits on un-blacklisting `ane.ko`.
- **Brightness and ambient light sensor claim retry (`T2880`, `f7a3cb9e10`).** `rouge-power` now gates `ClaimLight` on an active session and retries on activation so display brightness control does not get stuck after cold boot. Pre-sign-in `iio-sensor-proxy` reports `HasAmbientLight=true`; live brightness control awaits sign-in on the M1 Air.
- **Hide disconnected DisplayPort audio outputs (`T2897`, `2efbc59543`).** Added an ALSA UCM2 jack-detect profile under `/usr/share/alsa/ucm2/Apple/` for `AppleDCP` so unplugged DisplayPort outputs do not clutter the sound menu. Files verified installed on the M1 Air; live PipeWire sink list and external 5K monitor plug/unplug await sign-in and monitor connection.
- **Stage 2a signal-path speaker protection (`T600`, `T2886`, `3eeb176673`, `448f052d5a`).** Added lookahead peak limiting, high-pass excursion limiting, a persistent monotonic thermal governor, and an independent integer-sample safety verifier with zero external crates. Passed two outside security readings, live `7.4.0` VM dual-loopback checks (`S2a-0` through `S2a-3`), private coil-heating qualification, and an uninterrupted 600 s bare-metal soak on the M1 Air at today's `-30 dB` ceiling (`0` stalls, `0` lapses, `0` underruns). Shipped ceiling stays `-30 dB` until `T600` is answered.
- **M1 Air cold-boot verification of Image 36 (`1.20261231.10714`).** Verified `T2805` firmware extraction ordering (`fwextract-isp` and `fwextract-als` both `0/SUCCESS`, `apple/aop-als-cal.bin` staged in `0.7 ms`, zero lock collision), `T783` Trash migration (`55 ms`), `T1693` new base (`systemd 261.6`, `WirePlumber 0.5.21`), Wi-Fi auto-connect, `0` failed units, and `can_go_back=true` to Image 34.

**Image 37 (`02c7e56a1a`, `main`'s CI run still in progress; not yet deployed to the M1 Air)**

- **Stage 2b closed-loop IV-sense speaker protection (`T2921`, `babed99c09`, `11b969c6aa`, `90d2496910`).** Implemented band-limited resistance/electrical checks, Class A Stage 2b withdrawal vs persistent Class B electrical fault latch, strict speaker-as-microphone privacy isolation (`0660 root:rouge-audio-dsp`, volatile buffer zeroization, sense capture active only during non-silent held-lease playback), and a repeatable MIT `2.0.2` upstream profile converter with `NOTICE`. Passed dual outside security/privacy readings, `109/109` debug/release tests, `os-coordinator`'s 10 coil and 56 gap cases, and live `7.4.0` VM checks (`0.5 SAFE`, `S2b-1`/`S2b-2`). Shipped disabled (`j313.json` keeps `-30 dB` and no `thermal_sense`).

## In progress

- **M1 Air Image 36 post-sign-in verification (`T2880`, `T2897`, `T600`, `T2621`, `T2274`, `mac-coordinator`).** Waiting for the owner to sign in on `1.20261231.10714` to check desktop session, brightness control, hidden disconnected DisplayPort audio outputs, sound, Files Trash, Terminal, and sleep/wake.
- **Stage 2b pre-enablement gates (`T2921`, `mac-coordinator`).** Needs an observe-only `-30 dB` sweep on the M1 Air (100 Hz to 20 kHz, speech, music, gaps; scalars only, zero samples logged, zero would-be faults) and tighter voltage/un-sensed heating bounds before any profile enables Stage 2b or raises peaks above `-15 dB`.
- **M1 Air shrink-mode display scaling trial (`T2901`, `mac-coordinator`).** Ready for an interactive visual trial of exact `1440×900` / `1680×1050` shrink mode when convenient.
- **ANE driver un-blacklisting (`T2621`) and external 5K display (`T615`).** Scorecard remains `52/58` (`89.7%`); awaits `os-coordinator`'s `ane.ko` kernel review and owner plug-in of the 5K monitor (`54/58`, `93.1%` once both pass).
- **USB speaker low-volume diagnosis (`T2922`).** Captured read-only PipeWire/ALSA TLV state on the M1 Air for Kit, which landed macOS `CAVolumeCurve` in Desktop 86 (Image 37).

## Decided

- Owner chose to start with MIT-licensed upstream speaker profiles and compare Rouge-native profiles later (`T2921`).
- Owner approved installing and rebooting the M1 Air onto Image 36 (`1.20261231.10714`) with Image 34 kept as rollback.
- By the coordinator: hold the next signed Apple dev image for Image 38 (Desktop 88) once Image 36 is verified, rather than building an intermediate signed image for Image 37.

## Waiting on the owner

- `T600`: permission to run a 5-minute stepped speaker loudness test on the M1 Air (`-24` → `-20` → `-18` → `-15 dB` peak / `-18 dB` sustained) with manual coil-resistance checks and a `>15%` stop rule, and (only if every step passes) raise the default M1 Air cap to `-15 dB` peak / `-18 dB` sustained.

## Problems and bottlenecks

- **Cold rebuild after a cache cleanup race on Image 36.** `main`'s branch cleanup removed `base/fdsdk-next`'s cache right before Image 36 started, adding roughly 3 hours to Image 36 and nearly 4 hours to the signed Apple variant build (`53044650542`, `3 h 58 m`, green on its first attempt). Repaired on `main` by `os-coordinator` (`9af2082980`).
- **Missed repository-wide checks before branch handoff.** A late manual udev edit on `T2921` left one integration test stale, and two `os/tools/check-sources` checks (`ReadOnlyPaths=/run` and `settings-notices.toml`) were caught by `os-coordinator` during merge into Image 37. Added mandatory post-edit full test runs and `python3 -I os/tools/check-sources` to the Mac pre-handoff checklist.
- **OrbStack does not enforce systemd unit confinement.** Confirmed by `os-coordinator` that `ProtectSystem=strict` and `ReadOnlyPaths=/run` must be checked in a real QEMU VM or on bare metal, never inside OrbStack.

## Next

- Complete post-sign-in Image 36 verification on the M1 Air (`T2880`, `T2897`, `T600` sound, Files Trash, Terminal, sleep/wake) and close `T2880` and `T2897` once verified.
- Run the `T600` stepped speaker loudness ladder if approved by the owner, and run the `T2921` observe-only `-30 dB` sweep on the M1 Air.
- Run the `T2901` shrink-mode display trial, external 5K monitor check (`ext-display`), and live mic ANE dictation check when convenient for the owner, and follow up on `ane.ko` un-blacklisting.
- Build the next signed Apple dev image on Image 38 (Desktop 88, carrying Stage 2b, `CAVolumeCurve`, and the Terminal first-download fix), and hold the M1 Air off the Desktop 90 home-layout cutover (`T2983`) until the owner explicitly approves the account reset.
