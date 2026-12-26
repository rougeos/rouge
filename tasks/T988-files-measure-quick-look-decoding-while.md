---
id: T988
title: Files — Measure Quick Look decoding while thumbnails are busy
status: done
owner: t988-files-pictures
area: apps
created: 2026-12-23
updated: 2026-12-23T19:27Z
parent: T650
---

## Goal

T906 followed the selection to the start of a picture request. Measure the rest of the read with the actual Files queue and a Linux decoder. T102 covers drawing and the window.

Use generated pictures. Compare a quiet queue with a browser and dialogs loading thumbnails. Show whether a new selection gets a foreground read while both background slots are busy.

## Done when

- [x] Time the first 1040 × 650 picture and switches under both loads. Include a slow photo, a change during a read and a selection with a thumbnail already in progress. Separate request, decode and cancellation evidence from any simulated work.
- [x] Count actual overlapping reads and releases. Record the machine and method, compare to T906 and T681 and send any measured bottleneck to its owner. Leave UI choices and disk caching separate.

## Log

- 2026-12-23T19:17Z started: Measuring Files Quick Look at 1040 × 650 with real arm64 JPEG helpers. Comparing first opens, switches, and canceled reads under identical conditions except for browser and dialog thumbnails.
- 2026-12-23T19:18Z A saved arm64 Kit module from T704 exports openRegularFile and putPixels. The sandboxed helper read 4000 × 3000 JPEG facts and the module registered and released test pixels.
  - Using a private temporary filesystem on the arm64 Fedora 44 development machine. The first comparison uses an ordinary 1200 × 900 JPEG, the existing 12 MP JPEG and a slower progressive variant.
- 2026-12-23T19:21Z Completed 64 measured sessions in pairs after four warmups, with the real Files browser and dialog picture hooks, public Kit readPicture, native opens and native pixel registration. The test supplied visible keys and display scale under React test rendering.
  - The harness recorded helper spawn, Linux process state, first and last bytes, close, checked pixels, release and hook response. Comparing those intervals and cold versus active foreground selection.
- 2026-12-23T19:22Z All 32 busy first requests began alongside two live background helpers, one on the selected JPEG. Across all 160 busy requests, 141 overlapped both helpers.
  - The progressive 12 MP switch took 91.90 ms at the median under load and 101.29 ms once, before drawing. Its median helper start to first byte took 86.85 ms.
  - All 64 interrupted reads were still active, were canceled before the first byte and never published a picture. Repeating with the same inputs.
- 2026-12-23T19:22Z checked: Time the first 1040 × 650 picture and switches under both loads. Include a slow photo, a change during a read and a selection with a thumbnail already in progress. Separate request, decode and cancellation evidence from any simulated work.
- 2026-12-23T19:22Z Recomputed the timings and counts from 64 fresh sessions after warmup. All 32 busy first opens overlapped both thumbnail reads. Of 320 foreground reads, 256 produced pictures and all 64 interrupted reads stopped without publishing.
  - Shared the observations with Kit T102 and T681 and OS T907. With thumbnails active, a switch to the progressive photo took a median 91.90 ms before drawing. Of that measurement, the separate median for the interval from helper start to its first byte was 86.85 ms.
- 2026-12-23T19:23Z Found the harness was missing the third, identity-reader argument to the separate selection proof. The SQLite selection write and picture reads ran, but these first figures exclude a successful saved proof. Checking support and repeating with Kit identifyEntries supplied.
- 2026-12-23T19:24Z Final paired runs on Fedora 44 arm64 used main 805bc4f26, the native T704 module, real Kit readPicture and the sandboxed JPEG helper. Selection proofs were present for all 512 completed pictures. A React test renderer supplied scale 2 and visible keys. Timings stop at the hook, before drawing.
  - Across 128 sessions the median first selection took 11.41 ms quiet and 11.42 ms busy for 1200 × 900. The progressive 12 MP image took 89.95 and 90.60 ms. A 1040 × 650 request returned 867 × 650 pixels.
  - Median switches were 10.98 and 12.99 ms for the ordinary file, 49.77 and 50.93 ms for baseline 12 MP, and 87.90 and 93.30 ms for progressive 12 MP. Six of 64 progressive reads exceeded 100 ms in each workload.
  - On the busy progressive switch the median from helper spawn to first byte was 88.53 ms. Selection to request took 0.77 ms. T906 stops at that request. T681’s comparison used a 24 MP source and a different machine. The full 100 ms presentation target remains open.
- 2026-12-23T19:24Z All 64 busy first selections overlapped both live thumbnail helpers, including one on the selected file. The thumbnail reached the hook first. Across all 320 busy foreground starts, 276 overlapped both helpers, 39 one and five none.
  - All 128 interruptions killed a live helper before the first byte. Busy median cancellation to close was 0.47 ms. In a separate 320-interruption trial at 19 ms steps, no previous foreground helper was still live at the next spawn.
  - The 128-session comparison closed all 1,757 handles and released all 1,009 images, including 494 published thumbnails released by the harness at teardown. The review notes and repeat commands are in build/t988/README.md. The final data is under build/t988/proof. Sent the final results to Apps after the initial report to Kit and OS.
- 2026-12-23T19:24Z checked: Count actual overlapping reads and releases. Record the machine and method, compare to T906 and T681 and send any measured bottleneck to its owner. Leave UI choices and disk caching separate.
- 2026-12-23T19:25Z Independently recalculated the final sample using the run with all 512 saved identities. Six of 64 progressive reads went over 100 ms even with an idle queue. Sent the corrected numbers to OS and Kit for T907, T681 and T102.
  - The thumbnail queue admitted all 64 busy first reads while both background slots were occupied. Keep the drawing measurement in T908 separate.
- 2026-12-23T19:27Z done

## Result

Published the timings in d4b69b9f6. All busy first reads started alongside two thumbnails. A progressive photo could take more than 100 ms before drawing even with the queue idle.

Kit and OS have the measurements. T650 keeps the actual design, drawing and installed checks.
