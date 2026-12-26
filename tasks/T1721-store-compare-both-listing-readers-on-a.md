---
id: T1721
title: Store — Compare both listing readers on a published catalog
status: done
owner: Store reader agent
area: apps
created: 2026-12-26
updated: 2026-12-26T16:41Z
parent: T1003
---

## Goal

The owner asked whether the Store can use the catalog reader Flatpak already uses. T1700 compared a streaming reader with the AppStream library on generated data. Both kept the same fields on a large example, but several small cases differed.

Compare them on one identical public Flathub catalog. The earlier T516 samples are gone. Use a repeatable snapshot for the two runs. Keep the data out of the repository. This is a comparison only. Leave packaging open.

## Done when

- [x] Identify the sample by its version or digest. Compare the builds and the fields someone will see in the Store. Count disagreements and inspect representative cases with the current Store matcher.
- [x] Measure reading time and peak memory on the same input. State the actual library version, what can be reused and any limits of the comparison. Leave a repeatable offline trial.

## Log

- 2026-12-26T16:28Z started
- 2026-12-26T16:29Z The earlier public catalog files are gone. The T1700 binaries, launcher and generated control inputs remain, and its listing matcher matches the current source. Looking for one anonymous upstream XML object without requesting artwork.
- 2026-12-26T16:30Z Pinned the anonymous public x86_64 gzip catalog from Flathub. SHA-256 29cf805e723f93f499b5848b3a3f8b9cd8e35c954790bf1c727ed474b24a38fa, 11,851,029 bytes. Only the XML object was fetched. No account, artwork requests or configuration changes.
- 2026-12-26T16:32Z The arm64 Linux pilot used the existing T1700 binaries with libappstream 1.1.3. Both counted 4,907 components. Streaming emitted 3,433 desktop bundles and the library driver emitted 3,431 for each locale. Checking the XML behind those two records and the Store-visible differences separately from timings.
- 2026-12-26T16:34Z Six alternating pairs on the same public fr-CA input gave medians of 396 ms and 2.50 MiB reader peak for streaming, 801 ms and 432.5 MiB for libappstream 1.1.3. The image pins 1.1.6, which was not measured. Matching, SQLite and parent memory are separate.
  - The Store accepted 3,429 common search rows, with identical names, publishers, categories and 6,854 eligible cached icon declarations. Streaming also exposed two untyped PyQt BaseApp builds as one search result. The language fallback differences changed actual search results.
- 2026-12-26T16:35Z The exact XML confirms fr_CA text for KaraFun and Parallel Launcher in the streaming output, with base French in the AppStream result. Searching for gestionnaire differed by Parallel Launcher. The en_US description of Widelands changed the result for ever-growing. The remaining MenuLibre difference concerned inline phrase spacing. Checking whether changing just the language argument also matters.
- 2026-12-26T16:35Z checked: Identify the sample by its version or digest. Compare the builds and the fields someone will see in the Store. Count disagreements and inspect representative cases with the current Store matcher.
- 2026-12-26T16:37Z AppStream gave byte-identical exports with fr_CA and en_US as the requested language instead of fr-CA and en-US. Changing the requested spelling alone did not resolve the differences. The direct and matched outputs were checked against the XML. The bounded offline replay keeps the original input, reader digests, fields, search differences and timing records for review. Packaging remains open.
- 2026-12-26T16:37Z checked: Measure reading time and peak memory on the same input. State the actual library version, what can be reused and any limits of the comparison. Leave a repeatable offline trial.
- 2026-12-26T16:40Z The independent replay has waited over two minutes for a shared Linux slot. The input and reader digests and the current Store matcher match the preserved trial. The replay has a 500 second outer limit.
- 2026-12-26T16:41Z I replayed six alternating pairs on the identical gzip with the current Store matcher. Both readers’ raw and mapped outputs and the search counts matched the first trial byte for byte, in both languages. Independent checks against the XML passed.
  - Median elapsed time and peak memory were 331 ms and 3.28 MiB for streaming and 763 ms and 432.55 MiB for AppStream 1.1.3. These are isolated readers. The arm64 Linux host read the x86_64 catalog. This excludes SQLite, the search process and any installed app.
- 2026-12-26T16:41Z done

## Result

On one published catalog, 3,429 shared listings agreed on names, publishers, categories and 6,854 cached icon references. Streaming exposed one extra untyped BaseApp. Translation choices changed which apps two queries found. The trial is repeatable offline. T1003 covers the pinned library and packaging.
