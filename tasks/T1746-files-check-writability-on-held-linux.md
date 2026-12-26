---
id: T1746
title: Files — Check writability on held Linux files in Open
status: done
owner: Files dialog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:03Z
parent: T1741
---

## Goal

T1741 established how long Files can rely on a reading of the selected documents. Verify that the public file reader on Linux lets Files ask about the same regular file it has observed. Use generated fixtures and the existing reader only.

Keep the check advisory. The service still decides what access the app receives.

## Done when

- [x] Compare a writable file, a read-only file, mixed selections and a byte name on Linux. Confirm that a normal same-name replacement is detected before confirmation and no file is opened for writing.
- [x] Check the cost and open handle count on a larger selection. Give Kit a minimal missing operation if necessary. Keep the design with T659.

## Log

- 2026-12-26T17:56Z started
- 2026-12-26T17:58Z The local arm64 Linux environment is running under an ordinary account. Using the existing Node runtime and Kit native reader inside an isolated temporary directory, with only generated files.
  - Checking the local permission reading separately from lasting identity support, which depends on the file system.
- 2026-12-26T17:58Z Kit identified the generated folder, a real filename consisting of byte FF, and the distinct four-character name \xFF. Its public regular-file reader opened the byte name in the unprivileged arm64 Linux trial.
  - Next, checking the held descriptors, replacement and a 1,000-entry selection with four reads in flight.
- 2026-12-26T17:59Z The real public Kit reader and Files folder cache distinguished writable and read-only selections in both orders. Byte FF and the literal escape returned separate identities and write answers. A link to the writable item was refused.
  - After a generated name was replaced, the held original still reported writable while the replacement was read-only. Rechecking identity and the folder cache each rejected the old reading. Nothing was confirmed.
- 2026-12-26T17:59Z checked: Compare a writable file, a read-only file, mixed selections and a byte name on Linux. Confirm that a normal same-name replacement is detected before confirmation and no file is opened for writing.
- 2026-12-26T18:00Z A separate replay checked all 7,112 returned file descriptors. All were read-only opens. Every one closed and no handle led into the fixture at exit. The four-reader run held at most four returned files plus the selected folder, excluding temporary native duplicates.
  - For 1,000 generated names the full reading took 39 ms then 56 ms with four readers, 141 ms then 245 ms in series. The second run measured 1.3 ms to read identities alone. Each time is the median of three trials on temporary memory storage. The readings are advisory. No additional Kit operation is required for these local regular files.
- 2026-12-26T18:00Z checked: Check the cost and open handle count on a larger selection. Give Kit a minimal missing operation if necessary. Keep the design with T659.
- 2026-12-26T18:02Z My Linux arm64 replay on temporary memory storage also withdrew the old result on replacement. All 7,112 handles closed. With four readers the median was 8.6 ms for 32 and 177 ms for 1,000. Identity alone took 4.5 ms for 1,000. Keep this work asynchronous, limited to the current request and selection.
- 2026-12-26T18:03Z done

## Result

The Linux trial and review are on main in d263bfe06. Files can check the held local files without opening any for writing. Read-only and mixed selections stayed read-only. A replaced selection lost its earlier indication. T659 keeps the visible choice and the portal decides actual access.
