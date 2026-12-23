---
id: T989
title: Store — Read a local AppStream catalog without blocking browsing
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:27Z
parent: T508
---

## Goal

Connect T987 to parsed entries from a local source. Check a streaming reader in isolation before adding a dependency to the Store or asking Kit for shared support.

T807 supplies the folder. The signed Store still needs its read-only grant from T516. Keep access limited to generated or previously published public samples in the workspace. Caching across starts and external screenshots belong to T892 and T893.

## Done when

- [x] Compare the reader options already available in the tree with the offline runtime and packaging model. Try a bounded read outside the UI thread. Explain how cancellation, input limits, missing data, locale fallback and catalog replacement work.
- [x] Connect the parsed records to T987. Measure time to first usable results and memory. Count matched and skipped entries by reason for both architecture labels. Distinguish generated evidence from any real published sample.
- [x] Review the smallest production path with Apps and route any framework or delivery requirement. No new runtime dependency or persistent index in the trial.

## Log

- 2026-12-23T19:19Z started
- 2026-12-23T19:20Z The Store has no JavaScript XML parser in its lockfile and the Node runtime has no DOMParser. The OS helper handles one ID and no search catalog. Kit already pins quick-xml and flate2. Trying those existing cached versions in an isolated streaming child with the signed matcher on a worker. T516 has two local copies of the public catalog used for OS measurements.
- 2026-12-23T19:20Z The offline Cargo command unexpectedly entered the system Rustup proxy. Despite Cargo offline mode, the proxy reported a stable channel sync and six component downloads into the isolated project scratch home. The auto-install completed before the command could be stopped. Cargo itself failed offline.
  - Removed the 1.3 GB scratch toolchain, including the download directory. Verified no scratch toolchain remains and cached crates match the existing project files. Continuing with direct preexisting binaries only.
- 2026-12-23T19:22Z Used the existing direct compiler with Cargo offline and the Kit lockfile. The reader now streams gzip from stdin, caps decoded input, fields and records, rejects DTDs and unknown entity references, and outputs plain localized fields. Running the signed matcher on a worker next.
- 2026-12-23T19:24Z A preliminary direct build emitted five macOS diagnostics while stripping debug data. Disabling that optional step in the scratch profile gave a clean offline release build. The trial uses existing Kit lock versions with no project dependency change.
  - The child reads gzip as a stream. A worker validates completion before it hands the first 24 matches to the caller. Retiring a source discards late results. The generated cases passed the regional, language and untagged fallback, exact nondefault offer, no bundle, DTD and unknown entity rejection, oversized input and replacement checks.
- 2026-12-23T19:24Z checked: Compare the reader options already available in the tree with the offline runtime and packaging model. Try a bounded read outside the UI thread. Explain how cancellation, input limits, missing data, locale fallback and catalog replacement work.
- 2026-12-23T19:24Z Across three starts per label on arm64 macOS, the T516 public samples gave 3,425 and 2,991 matches with first 24 ready at median 210 and 197 ms for x86_64 and aarch64. Skipped 1,472 and 1,336 non-desktop components, one non-app reference each and two other branches each. No public entries reached the size limits. Each sample lacked one description.
  - Parser peak RSS was under 4 MB. Node RSS rose about 52 and 48 MB at median. Generated mixed samples gave 2,702 matches each in 39 and 38 ms. These are architecture labels on the same Mac, without image startup, display or network.
- 2026-12-23T19:24Z checked: Connect the parsed records to T987. Measure time to first usable results and memory. Count matched and skipped entries by reason for both architecture labels. Distinguish generated evidence from any real published sample.
- 2026-12-23T19:24Z Sent results and the local replay for review. Proposed asking Kit how to ship a separate worker entry and app-private reader for both architectures in the signed Flatpak, with resource limits and shutdown. No shared XML API or cache decision proposed. Reader isolation, deployment and the T516 grant still need verification.
- 2026-12-23T19:24Z blocked: Waiting for Apps review of the delivery question and offline measurements.
- 2026-12-23T19:26Z unblocked
- 2026-12-23T19:26Z Reviewed the isolated reader, worker and timing method. The trial waits for the complete output and ignores an obsolete answer. Its timeout applies to a timing wrapper, so it does not prove the reader exits with the app.
  - Sent Kit T992 to Kit and OS for the packaging and lifetime questions. T993 checks cancellation separately. Keep the reader out of the shipping app for now.
- 2026-12-23T19:26Z checked: Review the smallest production path with Apps and route any framework or delivery requirement. No new runtime dependency or persistent index in the trial.
- 2026-12-23T19:27Z done

## Result

Recorded the bounded reader trial in d4b69b9f6. The two local catalogs returned their first 24 matches in a median 210 and 197 ms on the same Mac.

Kit T992 covers packaging and T993 checks stopping obsolete work. The signed Store still needs T516 and an installed test.
