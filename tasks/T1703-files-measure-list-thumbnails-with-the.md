---
id: T1703
title: Files — Measure List thumbnails with the image’s picture reader
status: done
owner: Files picture agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:20Z
parent: T524
---

## Goal

T1425 tried the image decoder with supplied bounds. T524 tested List in the mounted browser with a controlled decoder. Put the current browser and the real picture reader together on a disposable TEST guest with generated files.

Follow the listing, visible rows, thumbnail requests and displayed results. Separate the readings a controller can give from pixels or frames observed on screen. Keep the persistent cache choice on T939.

## Done when

- [x] Check a JPEG, a PNG and an unreadable picture with the real reader. Report the listing time separately from the first correct thumbnail, requested and returned sizes, and which rows kept the file icon.
- [x] Scroll away and return, replace an image and close during a read. Check that no old thumbnail replaces a newer one and that the reader releases outstanding work. Keep the two background slots bounded.
- [x] Report the exact build and inputs, what the test simulated and what still needs the installed browser. Stop the test guest and give a replay of the saved observations.

## Log

- 2026-12-26T15:08Z started: Reviewing the mounted T524 browser and prior isolated picture trials. Checking the sealed image, native interface match, generated inputs and host capacity before considering a guest.
- 2026-12-26T15:09Z T1425’s sealed disk has rotated out. A newer local arm64 TEST disk has the same filesystem and picture packages as the staged tree. The Node host diff concerns interactive thread scheduling. Using the mounted T524 Files screen over its own generated folder and recording Queue, helper and committed List results separately.
- 2026-12-26T15:12Z Verified all 179 tracked bundle inputs against d82b3fbfc and both original image hashes against T1425. A headless preflight mounted the real Files screen and produced nine List rows without opening a picture. Running the disposable guest with the installed helper and native file and pixel interfaces.
- 2026-12-26T15:14Z The first lock wait reached its 75-second bound before any boot. The private HOME override also changed OrbStack’s local runtime directory. Returning to the T1425 setup for the machine tool, with the untouched clone still stopped and all trial inputs in the dedicated scratch directory.
- 2026-12-26T15:14Z The shared locks were acquired and the headless guest started on the single new clone. More than 330 GiB remained free. The trial uses a private in-memory database, real generated files and watcher, two supplied scales and a recording wrapper around the installed picture reader.
- 2026-12-26T15:16Z The guest stopped and released both locks. At 1× and 2×, nine List rows committed at 46.28 and 52.50 ms. The first correct picture committed at 80.42 and 83.14 ms. JPEG returned 16×12 and 32×24, PNG 16×8 and 32×16. A truncated PNG returned damaged and kept its icon. PDF and GIF stayed on icons without requests.
  - Each process completed 14 picture reads, three damaged and five canceled, with at most two active. Pixel hashes matched separate decodes at both sizes. Old image data never replaced a new result. The last two 1× file closes had no promise timestamp before the report, but no matching descriptors, active reads or helpers remained in either process.
- 2026-12-26T15:16Z checked: Check a JPEG, a PNG and an unreadable picture with the real reader. Report the listing time separately from the first correct thumbnail, requested and returned sizes, and which rows kept the file icon.
- 2026-12-26T15:16Z checked: Scroll away and return, replace an image and close during a read. Check that no old thumbnail replaces a newer one and that the reader releases outstanding work. Keep the two background slots bounded.
- 2026-12-26T15:17Z Offline replay passed for both runs, including 28 native RGBA digests checked against separate decodes, exact dimensions and all 44 helper exits. Verified stopped and retired the disposable clone. Run bash build/t1703/replay for the saved observations.
  - Used TEST run 51953769831, Kit 013dce3f2 and Files tree d82b3fbfc. The React harness supplied scales, visible ranges and unmount timing. These were List commits in the mounted browser, without the installed launcher, a rendered window or a persistent thumbnail cache.
- 2026-12-26T15:17Z checked: Report the exact build and inputs, what the test simulated and what still needs the installed browser. Stop the test guest and give a replay of the saved observations.
- 2026-12-26T15:20Z Replayed the two guest traces and checked dimensions, pixel hashes, replacement, cancellation and the two-helper limit. The 1× trace has 33 of 35 close callback timestamps. Both finished with no active reads, helpers or matching descriptors.
- 2026-12-26T15:20Z done

## Result

With the mounted List in a disposable arm64 guest, nine rows arrived in 46–53 ms and the first correct thumbnail in 80–83 ms. All 28 decoded results matched. The broken image kept its icon and no stale result appeared.
The ranges and scales were supplied. Installed window timing and screen pixels remain separate checks on T524.
