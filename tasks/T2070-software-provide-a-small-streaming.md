---
id: T2070
title: Software — Provide a small streaming reader for the package trial
status: done
owner: apps-reader-fixture
area: apps
created: 2026-12-27
updated: 2026-12-27T16:40Z
parent: T1003
---

## Goal

Prepare the Software reader fixture for Kit T2067 and OS T2068. D552 keeps the source under apps/app-store. Use a separate Rust workspace with locked inputs. Adapt the T1721 reader to consume an open catalog file and return bounded results. Include generated compressed input for an offline test.

Kit sets the package contract. OS builds each native binary from source and checks its runtime libraries. A generated catalog lets the teams check delivery while access to an installed catalog waits for T516 stage C.

## Done when

- [x] Provide Kit and OS with the source, lock file, dependency licenses, invocation and a generated example with expected listings. Check malformed or partial input and early cancellation.
- [x] After agreeing the package contract, confirm the fixture works through the declared path and pass its revision to OS. Leave full installed checks on both targets in T2069.

## Log

- 2026-12-27T13:22Z OS confirmed a separate Cargo workspace and a native build for each target. D552 keeps the source in apps/app-store. The package trial can use a generated file without the installed service.
- 2026-12-27T13:23Z blocked: Waiting for Kit’s T2067 proposal to agree how the package declares the helper and how the app finds it. The fixture can use generated input before T516.
- 2026-12-27T13:24Z assigned: apps-reader-fixture
- 2026-12-27T13:24Z unblocked
- 2026-12-27T13:24Z Kit and OS agreed the package proposal. Test the start rules with a generated catalog in a checkout.
- 2026-12-27T13:24Z started: Checking the agreed launch rules against the streaming prototype and a generated catalog.
- 2026-12-27T13:26Z The T1721 prototype reads stdin and can skip an oversized component. The fixture will read descriptor 3, reject limits or incomplete streams, and require a final count plus a clean exit.
- 2026-12-27T13:27Z Generated a lock offline. The old cached serde release is yanked, so the fixture uses the cached versions from Kit’s system helper, serde_json 1.0.157, serde 1.0.230 and libc 0.2.192.
- 2026-12-27T13:28Z On macOS, setting a 64 MiB address-space limit failed with EINVAL. A separate system-call check reproduced it. The CPU limit succeeded.
  - Keep the address-space limit mandatory on Linux. Both checkouts retain the CPU, byte, parser and parent checks.
- 2026-12-27T13:29Z The checkout path and launch rules worked on arm64 Linux and macOS. A generated gzip arrived on fd 3, and both children returned the expected listing and final count. Sent the result to Apps for Kit.
- 2026-12-27T13:30Z The first five headless tests passed on arm64 Linux and macOS, including a partial read before a bad gzip trailer, cancellation, timeout and a closed pipe. The release builds passed Clippy.
  - The Linux binary lists libc.so.6 and libgcc_s.so.1. OS still checks the actual Platform build.
- 2026-12-27T13:30Z The checkout trial worked on both arm64 systems with the parent ID as the first argument and the open file on descriptor 3. Told Kit it can begin T2067. The Mac checkout lacks the Linux address space limit and parent death signal.
- 2026-12-27T13:31Z A separate Linux check observed the live reader with both soft and hard limits at 64 MiB and 5 CPU seconds.
  - When the launcher died while the outer test held the pipe open, the reader ended on SIGKILL. The test reaped it.
- 2026-12-27T13:32Z Shared the source, offline lock, license list, invocation and generated sample with Kit and OS. All six checkout tests passed on arm64 Linux and macOS, including separate compressed, expanded and output limits.
  - The coordinator can now review and hand off the revision. No signed installation or x86_64 run was attempted.
- 2026-12-27T13:32Z checked: Provide Kit and OS with the source, lock file, dependency licenses, invocation and a generated example with expected listings. Check malformed or partial input and early cancellation.
- 2026-12-27T13:33Z Tightened the fixture launcher to reject invalid UTF-8 and a missing component count. All six checks passed again on Linux and macOS arm64. The standalone workspace is ready for the coordinator to review.
- 2026-12-27T13:38Z Reviewed the launch rules against Kit 10e282c51. The source, manifest, lock and tests match the arm64 Linux replay. My checkout checks on macOS accepted a single listing and an empty catalog and rejected bad XML and a truncated gzip.
  - Kit accepted the arm64 Linux binary for aarch64 and rejected it for x86_64. Packaging and discovery inside the installed app are still unverified.
- 2026-12-27T13:38Z The signed fixture is on kit/t2070-reader at 9bfb635d2. Verified the signature and remote branch tip. Sent Kit and OS the revision and requested packaged discovery and launch on each Linux architecture with the new Kit code.
- 2026-12-27T13:39Z checked: After agreeing the package contract, confirm the fixture works through the declared path and pass its revision to OS. Leave full installed checks on both targets in T2069.
- 2026-12-27T13:39Z blocked: Waiting for the two packaged launches with Kit T2067 and confirmation of the joint integration tree before landing. Installed catalog access stays in T2069.
- 2026-12-27T13:43Z Kit reports eight checks passed on each Linux architecture with the reader at 9bfb635d2. These exercised helper discovery in a checkout and packaged app with a generated catalog. The installed Flatpak still needs T2069.
- 2026-12-27T13:44Z unblocked
- 2026-12-27T13:44Z blocked: Kit will include 9bfb635d2 in joint build 42 with T2067. Close once the checked version reaches main. T2069 covers the installed Flatpak.
- 2026-12-27T16:25Z The whole Software folder in the second candidate for Kit 42 matches 9bfb635d2. The notices inventory at a8cd74c92 also includes the reader lock file. Still awaiting the checked landing.
- 2026-12-27T16:40Z done

## Result

On main with the forty-second version (c8de522f3): the program that reads the store's catalog, with its lock file, licenses and a generated example, found through the declared path.

The full check of an installed app on both processor types is T2069.
