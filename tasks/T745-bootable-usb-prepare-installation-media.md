---
id: T745
title: Bootable USB — Prepare installation media with a Kit app
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-28T18:24Z
blocked: Waiting for Kit’s Windows feasibility study (T2371) and a published PC image to write (T1759). The owner chose all three host systems. Keep the installed Apps work first.
parent: T118
---

## Goal

The owner in T607, 2026-12-23

“We will also ship our own tool to make bootable USB, made with our UI framework.”

The goal is an easy way to try the system. This can follow launch. Coordinate the image and supported writing operation with OS. Bring platform scope and the design to the owner before implementation.

## Choice

Which computers should be able to make the PC installer USB drive in the first version?

I suggest Windows first so someone can prepare the drive on the PC they want to try. Linux and macOS would also let someone prepare it on a second computer. A Mac here would make a drive for a PC.

Each system needs its own permission and unmount checks, and a way to verify what the drive actually returns. The Windows build of Kit and the raw readback path on macOS still need proving.

This covers writing the USB drive only. Resizing a Windows partition would be a separate choice.

1. Windows first
2. Windows and Linux
3. Windows and macOS
4. Windows, Linux and macOS

Lean: 1

## Answer

- 2026-12-28T10:51Z option 4: Windows, Linux and macOS

## Done when

- [x] Agree with OS how to identify a compatible image, select a removable destination, verify the result and recover from interruption.
- [ ] Review the destructive action and the destination display with the owner. Exercise cancellation and an unavailable device using disposable media.
- [ ] Verify the installed app and a boot from the prepared media on the agreed targets.

## Log

- 2026-12-27T19:57Z started: OS sent the T1759 proposal. Compare candidate host systems, signature checking and verification after interruption before asking the owner which platforms to support. This is a design review only.
- 2026-12-27T20:00Z The test stick inherits GPT from make-disk-subvol. On an exact-size drive the body can restore the backup header before the first MiB is complete. An interruption during either end write can also leave recognizable data.
  - Require a fresh choice and full rewrite after an interruption. The app can withhold Ready but cannot guarantee an empty or unbootable drive. Ask OS for the logical sector size and a policy for larger drives.
- 2026-12-27T20:01Z The existing Node runtime verified a detached 64-byte Ed25519 signature over a generated example. Removing its final newline failed verification. This used only a disposable key in memory.
  - Propose checking the original bytes before parsing, then the size and digest of both the download and unpacked image before erasing anything. No release key or signature format has been chosen.
- 2026-12-27T20:02Z Sent OS the five-stage review and host comparison from T2182. Verify the body, then flush the completed image and read it in order, comparing the prefix at the beginning of that pass. This reads nearly twice the image size. Report an eject failure separately.
  - Windows needs administrator access and volume locks. Linux needs exclusive access, direct reads and coordination with the device manager. macOS still needs proof of raw access and readback behavior. No host was tested on hardware.
- 2026-12-27T20:03Z asked: Which computers should be able to make the PC installer USB drive in the first version? I suggest Windows first so someone can prepare the drive on the PC they want to try. Linux and macOS would also let someone prepare it on a second computer. A Mac here would make a drive for a PC. Each system needs its own permission and unmount checks, and a way to verify what the drive actually returns. The Windows build of Kit and the raw readback path on macOS still need proving. This covers writing the USB drive only. Resizing a Windows partition would be a separate choice. (1: Windows first; 2: Windows and Linux; 3: Windows and macOS; 4: Windows, Linux and macOS)
- 2026-12-27T20:16Z OS accepted the review in the second T1759 proposal. Check the signed PC image, both lengths and hashes, matching logical sector size and sufficient capacity. Confirm the whole removable drive and its volumes. Exclude ambiguous, busy, system and source drives. Recheck the same attachment under exclusive access before erasure.
  - Clear the physical ends. Write and verify the middle of the image first. Write its last MiB, then its first, flushing each. On a larger drive leave the image’s backup table in place. Verify the whole image in order before reporting it checked. Eject has a separate result.
- 2026-12-27T20:16Z In the OS team’s virtual firmware trial an interrupted exact-size image could boot with just the first sectors restored. The larger image did not boot at that cut. Both booted when complete. This was one firmware and generated media.
  - After an interruption tell the person the drive is unfinished and ask them to choose it again for a full rewrite. Platform choice, release key, location, published sizes, design and physical tests remain open.
- 2026-12-27T20:16Z checked: Agree with OS how to identify a compatible image, select a removable destination, verify the result and recover from interruption.
- 2026-12-27T20:16Z Clarification on the virtual trial. The image size stayed fixed. The second drive was larger than that same image, so the backup table was short of the end of the drive.
- 2026-12-28T10:51Z answered: option 4 (Windows, Linux and macOS)
- 2026-12-28T11:41Z The owner chose “Windows, Linux and macOS” on 28 December 2026. All three make a drive for a PC. This leaves the design and physical verification on each host ahead.
- 2026-12-28T11:43Z Recorded the three writing systems in D562. PC startup remains under D428. The proposed checks from T2182 still require a Kit build on Windows and evidence of direct readback on macOS. The app can follow launch.
- 2026-12-28T11:44Z Kit T2371 covers what a Windows build needs before running the destination picker. OS T1759 supplies the image. Keep these alongside the review of the erase confirmation and the disposable-drive checks.
- 2026-12-28T12:51Z Kit accepted the Windows feasibility study T2371 and has yet to begin it. The installed workflows in the Apps plan come first.
- 2026-12-28T18:24Z blocked: Waiting for Kit’s Windows feasibility study (T2371) and a published PC image to write (T1759). The owner chose all three host systems. Keep the installed Apps work first.
