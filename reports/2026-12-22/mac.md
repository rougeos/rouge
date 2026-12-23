---
date: 2026-12-22
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-22

## In short

The Apple Silicon variant moved to Linux 7.4 and landed both its per-machine firmware extractor and its Touch ID service on `main`, after full outside security reviews and green variant CI builds.

The speaker protection service (`T316`) was unparked, cut down to the kernel lease and continuous-safe ceiling, verified green in CI (`0.5 SAFE`), and is one small diff read away from its final merge run.

What most needs the owner: restarting the M1 test laptop into its boot loader when convenient so the staged trial disk (`cee5fa24`) can run its cold-boot check (firmware extraction, Wi-Fi/Bluetooth, Touch ID activation, and the early menu bar), plus choosing priorities from the Aurora Beta release review.

## Landed on main

- **Apple Silicon kernel rebased to Linux 7.4 (T328, `4e940980`).** Passed variant CI (`50990960880`, 113 min cold build) and bare-metal M1 verification: booted in 48.3 s with zero failed units, verified SEP derive and machine-secret clear at the new ioctl numbers, and started the desktop session on OpenGL ES + Honeykrisp Vulkan.
- **Per-machine vendor firmware extractor (T462, `22ec87f5`).** Extracts Wi-Fi, Bluetooth, Touch ID, ALS, and AVD firmware on boot into `/run/rouge-apple-firmware` under dedicated user `rouge-apple-fwextract` (UID 852). Passed outside security readings and variant CI (`51085814323`, 97.1 min cold build). Not yet checked: bare-metal cold boot of the landed image (`systemd-analyze blame` for `udev-settle` and `fwextract`, zero early-boot firmware warnings, automatic Wi-Fi/Bluetooth bring-up).
- **Touch ID D-Bus service, root-only first landing (T463, `22ec87f5`).** Dedicated user `rouge-apple-biometrics` (UID 851), D-Bus activated, root-only at the bus until pre-consumer hardening (`T477`) and a real consumer are ready. Passed outside security readings and variant CI (`51085814323`). Not yet checked: bare-metal cold boot of D-Bus activation on the landed image.
- **Speaker ceiling decision (T434, closed).** Per the owner's answer, skipped the temporary kernel speaker ceiling and kept internal speakers safely muted until `rouge-audio-dsp` lands.

## In progress

- **Hardware-agnostic speaker protection service, Stage C1a (`T316`, area `os`, branch `base/audio-dsp`).** Unparked after `T434`, moved to UID 853, and cut down strictly to the kernel watchdog lease and pure-integer ALSA TLV ceiling (`I1`–`I8`, zero floats, zero external crates). Selective CI run `51215838228` passed green in 42.1 min (`0.5 SAFE`, 492 KB stripped x86_64 binary). Round-3 outside-review fixes (`d7bc19c4`) and the follow-up commit (`61634502`, refusing non-revocable unlock controls at open plus four removal-test regression tests; `44/44` tests, local BuildStream `7368e6ef` green in 19 s) are unpushed with `os-coordinator` for the 47-change re-run and confirming outside diff read before the merge run.
- **Unified M1 trial disk (`cee5fa24`, run `51143856225`, 21m 57s green with warm kernel cache).** Combines Linux 7.4, `T462`, `T463`, the early menu bar (`T430`), and scroll stop (`T449`) on a signed USB-NBD disk, ready to boot as soon as the M1 test laptop is woken into its boot loader.
- **Cross-team M1 hardware checks.** Measured real-GPU blinking-caret frame cost on the M1 (`T476`) for `kit-coordinator`; touchpad recording pass (`T478`) waits for ~5 minutes with the owner at the laptop.

## Decided

- **Skip kernel speaker ceiling, go straight to `rouge-audio-dsp` (T434, owner, 2026-12-22).**
- **Keep Touch ID root-only for its first landing (T463, `os-coordinator` ruling).** No consumer is wired and the bus policy stays root-only until `T477` (including the `com.rougeos.Biometrics` rename from D227) is closed and re-read by both outside harnesses.
- **Hold Stage C1b (shipping Apple speaker profiles) behind a narrow kernel unlock boundary (`T595`, `os-coordinator` ruling).** Stage C1a lands disabled on every machine; switching it on waits for a read-only UID gate in our kernel fork so unsandboxed user processes cannot take the speaker unlock while the service is down.
- **Track standalone Rouge-only install and firmware updates separately (`T474`).** Accepted extracting firmware from the existing macOS partition for now while recording standalone firmware updates as a follow-up brick.

## Problems and bottlenecks

- **Missing local BuildStream builds cost two wasted variant CI rounds (T462/T463).** Runs `51070171278` and `51076187875` failed inside BuildStream on a missing `build-depends`, a single-UID userns `chown` test, and a stale `fwextract.bst` commit pin (~35 min each in a 45 min queue). Fixed by running local BuildStream builds on `rouge-base` before every push (now a permanent rule in `os/docs/hardware-variant.md`); local builds of `biometrics.bst` (40 s), `fwextract.bst` (1 s), and `audio-dsp.bst` (19 s) caught faults in seconds.
- **Actions cache eviction (T538) delayed `base/audio-dsp` push.** Holding the push until `main`'s x86_64 cache refilled avoided a 4-hour cold build; once warm, the selective `[accounts]` run finished in 42.1 min.
- **M1 test laptop offline since mid-afternoon.** Cold-boot verification of `T462`, `T463`, and `T430` on `cee5fa24` waits on a manual reboot into the boot loader.

## Next

- Push `base/audio-dsp` once `os-coordinator` clears `61634502`, monitor the full merge-proof CI run, and land `T316` Stage C1a on `main`.
- Cold-boot the staged `cee5fa24` trial disk on the M1 as soon as the laptop is back in its boot loader; close `T462` and `T463` and report `T430`/`T449` observations to `kit-coordinator`.
- Batch the next `rougeos/linux-apple` kernel revision once priorities from the Aurora Beta release review are confirmed: Aurora Beta rebase (`+375` commits: scaled cursor, SEP serialization, built-in Display P3, M1 sleep), `T470` (drop `CAP_SYS_ADMIN` from Touch ID), and `T595` (narrow UID speaker-lock gate unblocking Stage C1b).
- Package `aurora-silicon/mesa` for the Apple variant (M3–M6 GPU support and Vulkan 1.4), then execute Stage C1b and `T477`.
