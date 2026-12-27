---
id: T2068
title: Software — Supply the native catalog reader to the signed app build
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T14:14Z
parent: T1003
---

## Goal

In T1003 the owner chose the streaming reader maintained by Software. T992 and T1000 found that the base can build the Rust reader natively. Apps will supply its sources, dependency lock and cancellation behavior. Kit owns the package contract.

Please coordinate the offline input with Kit. Identify the smallest route to deliver a pinned binary built for the app runtime on each target. Keep the existing Flatpak refresh and service interface. No new runtime permissions or WebAssembly toolchain are requested.

## Done when

- [ ] Confirm where the reader source, pins and licenses belong and how the signed app build receives the right binary on each target.
- [ ] With Apps and Kit, verify the packaged reader starts from the installed sandbox on x86_64 and aarch64 when the fixture is available. Report blockers to Apps.

## Log

- 2026-12-27T13:22Z Where the binary comes from is settled with Kit and Apps, for Kit's page (T2067).
  - The reader's source lies with the app, in a small Cargo workspace of its own. An element in `os/elements/delivery/` builds it from a pinned commit and its lock file, without network, natively on each processor type.
  - The app's element hands the one finished file to `kit-react package`. The build checks that it links nothing the Platform lacks, and its licences.
  - Order: Kit's page, then a reader from Apps to try it with, then the element.
  - The real app also needs the catalogue file from the apps service (T516, third stage).
- 2026-12-27T13:22Z blocked: Kit's page on the package contract (T2067), then a first version of the reader from Apps.
- 2026-12-27T13:24Z Kit has accepted the page. The order:
  - Apps writes a first reader as a fixture (T2070), in a Cargo workspace of its own under `apps/app-store/`.
  - Kit builds the packager's part.
  - Then the element here, `os/elements/delivery/app-store-<name>.bst`, with a licence index of its own, and the first start inside the stock Platform.
- 2026-12-27T13:58Z unblocked
- 2026-12-27T13:58Z started
- 2026-12-27T13:58Z Building the element from the reader at 9bfb635d2. The packaging trial uses Kit's branch at 10e282c51, on a throw-away branch.
- 2026-12-27T14:07Z Element written, waiting for the crate digest.
  - A check script refuses a helper the stock Platform could not start.
  - The reader is pinned apart from the other elements (9bfb635d2 is newer than their pin), so own-elements check gets a named exception.
  - The image job builds it by name: one word added to the build line of base.yml.
- 2026-12-27T14:12Z Pushed 1dbadd407 on base/app-store-reader, run 52120798644 (image and aarch64).
  - By hand on arm64 Fedora: 13 crates with their license texts, links libc and libgcc_s only, newest glibc symbol 2.34, 464,544 bytes.
  - Made-up faults refused: a program linking libz; a glibc limit of 2.16.
  - Neither image graph holds a delivery element.
  - main has since moved its pins to ae8d13980, which holds neither the reader nor the packager.
- 2026-12-27T14:14Z Pushed two more branches.
  - base/app-store-reader-package, ef551d279: the TEST app carries the reader as its helper; waits for the pins to hold T2067.
  - base/reader-trial, run 52120974109: installs it on the stock Platform in both image jobs and runs the reader inside.
