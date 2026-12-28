---
id: T2068
title: Software — Supply the native catalog reader to the signed app build
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T20:50Z
parent: T1003
---

## Goal

In T1003 the owner chose the streaming reader maintained by Software. T992 and T1000 found that the base can build the Rust reader natively. Apps will supply its sources, dependency lock and cancellation behavior. Kit owns the package contract.

Please coordinate the offline input with Kit. Identify the smallest route to deliver a pinned binary built for the app runtime on each target. Keep the existing Flatpak refresh and service interface. No new runtime permissions or WebAssembly toolchain are requested.

## Done when

- [x] Confirm where the reader source, pins and licenses belong and how the signed app build receives the right binary on each target.
- [x] With Apps and Kit, verify the packaged reader starts from the installed sandbox on x86_64 and aarch64 when the fixture is available. Report blockers to Apps.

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
- 2026-12-27T14:31Z Trial passed on both processor types (run 52120974109, the two image jobs green).
  - TEST app with the helper installed on the stock Platform 26.08 (glibc 2.44); the reader, started inside the sandbox by the page rules, read a catalog and failed on a cut one.
  - Program in the sandbox: 476,144 bytes x86_64, 463,784 bytes aarch64, the same bytes as the element made; links libc and libgcc_s only.
  - Product images carry none of the listed elements, the reader among them.
  - Not tried: appHelper() inside the installed app (the framework pin is older than T2067).
- 2026-12-27T14:37Z Both runs green: 52120798644 (base/app-store-reader, 1dbadd407; product images and aarch64 lint included) and 52120974109 (trial).
  - No integrity or update tests were run: the words named the images only.
  - Left for the coordinator: the merge (a full run without words first), then the second commit once the pins hold T2067.
  - base/reader-trial is throw-away; not deleted.
- 2026-12-27T14:37Z Read by the coordinator: good. The reader builds on both processor types and ran inside an installed sandbox on the stock Platform.
  - It lands together with the desktop's forty-second version, which brings the reader's source and the packaging step: then it stands at the same commit as everything of ours, and needs no exception.
- 2026-12-27T14:37Z blocked: The desktop's forty-second version on main (T2067 and the reader's source)
- 2026-12-27T14:37Z checked: Confirm where the reader source, pins and licenses belong and how the signed app build receives the right binary on each target.
- 2026-12-27T14:37Z checked: With Apps and Kit, verify the packaged reader starts from the installed sandbox on x86_64 and aarch64 when the fixture is available. Report blockers to Apps.
- 2026-12-27T16:43Z started
- 2026-12-27T16:43Z Making the pin's branch base/desktop-42 for the forty-second version (c8de522f3): from base/joint-13, with main, the reader and the packaging commit.
- 2026-12-27T16:50Z Pushed base/desktop-42 (36e4bd93f), full run 52140289011.
  - From base/joint-13 (82ba522e4) with main and both reader commits; the pin is c8de522f3 in 14 elements; the own-elements exception is gone.
  - node-host: new vendor digest; the compositor digest is unchanged.
  - DL1 now has the TEST app call appHelper(): the reader reads our source catalogue and refuses it cut short.
  - Passed here: own-elements check, license-texts, offered-globals (31), kit-module self-test, service-check sources, notices --files.
  - Not added: the Japanese name assert. The two language fields are not on this branch (base/languages-account is not merged).
- 2026-12-27T18:03Z Run 52140289011: both images built; two red so far.
  - G21: the menu blink raises rouge_popup_exit_manager_v1 to 2; the list says 1. The new request only ends the client's own popup grab. Row raised.
  - DL1: my check wrote the catalogue to a read-only home and read the app's answer from the journal, where it does not arrive. Now both go through the app's data folder.
  - DL2 to DL5 passed. Fix is ready; pushing when the run ends.
- 2026-12-27T18:13Z Run 52140289011 ended: all green but DL1 and G21 (updates, accounts, lint, product tests included). Repair pushed, ea1fbd859, with the integrity groups memory and play.
- 2026-12-27T18:47Z Run 52150532855 green (memory and play) at ea1fbd859.
  - DL1: the installed TEST app got /app/lib/app/bin/catalog-reader from appHelper(), read the source catalogue (2 components, 2 records, the TEST app listed) and failed with status 1 on the cut one.
  - G21 passes with popup-exit at 2.
  - Updates, accounts, lint, both architectures and product tests were green in 52140289011 at 36e4bd93f; only test code changed since.
- 2026-12-27T20:50Z done

## Result

On main. An app of ours can carry a small program of its own, named in its package; the catalogue reader starts from the installed sandbox on both processor types.
