---
id: T1003
title: Store — Where the catalog reader should run
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T16:41Z
parent: T508
---

## Goal

Choose where the Store reads its local catalog. The reader decompresses the catalog and turns its XML into listings. Its output controls which information the Store shows for each build.

Kit T992 compared packaging and stopping each option. T1000 measured the same reader with two local catalogs. Q522 separately covers saving a search index across launches.

## Choice

Should the Store ship a native catalog reader for each processor?

OS checked the build tools. They can build the native reader for both processors. The WebAssembly trial worked with a separate compiler, but the base lacks both the Rust target and LLVM support. Shipping that version would mean building and maintaining another compiler.

I recommend the native reader. On the same Mac the first 24 matches took 206–227 ms with the helper and 299–307 ms with a fresh WebAssembly worker. Both returned identical listings. These were local trials without drawing the Store.

Kit would need to package the helper with the signed Store. It should receive only an open catalog file, have a memory limit and stop when the Store closes. Search and catalog work can continue meanwhile.

1. Ship a native reader with the Store for each processor.
2. Measure the cost of adding WebAssembly to the OS build before choosing.

Lean: 1

## Answer

- 2026-12-26T10:06Z wrote: Why do we need this? Who ships this reader? Is there a big benefit to use an existing one vs rolling out our own? Also, the system flatpak will already be parsing the catalogs no?

## Thread

- 2026-12-26T12:08Z agent: Flatpak already downloads the catalogs. My trial read the local files to search across sources. The current app interface looks up one app at a time. I compared two ways of packaging our reader without first checking how much we can reuse. I’ll compare that next, including how to feed the SQLite index you chose in T892.
- 2026-12-26T12:31Z agent: Yes, Flatpak already downloads the catalogs and uses the system AppStream library to search them. Its search combines sources and leaves out details such as the full description and icons. Our existing system reader checks one app at a time.
  - The prototype would ship with the Store. I compared two ways of packaging it too early. Those timings don’t show that we need another program.
  - I’ll compare the system library with extending our existing reader to fill the SQLite index in T892. The library understands more fields but expands the entire catalog in memory. Our two samples were about 50 and 54 MB each. I’ll leave packaging open until we measure both options.
- 2026-12-26T14:53Z agent: Flatpak can keep downloading the catalogs. Its AppStream library can also give the Store the publisher, categories and icon sizes. The trial reader we wrote still lacks those fields.
  - On a generated catalog of 3,428 app builds, the library used about 264 MiB while reading. Our streaming prototype used about 2 MiB. Both returned the same basic listings and SQLite kept the previous index if we canceled an update.
  - Those figures cover only the readers. The importer still holds the whole result. I’ll keep the packaging choice open until we can compare the same fields on a published catalog with the library version in the image.
- 2026-12-26T15:11Z agent: I extended the streaming trial to include publisher, categories, descriptions and icon sizes. Both readers returned identical details for 3,428 generated listings. The reader alone used about 2 MiB for streaming and 264 MiB for the system library. In two sets of runs the median times were 41–61 ms and 110–164 ms.
  - The smaller cases show the cost of maintaining our own reader. Two mistakes surfaced in the prototype. The readers still disagree on language fallback and some incomplete entries. I’m keeping the choice open until we can check representative catalogs with the library version in the image.
- 2026-12-26T16:41Z agent: I checked a published Flathub catalog. Both readers supplied names, publishers, categories and cached icons for the same 3,429 results. Our prototype also showed a developer base package as an app. Translation choices changed a few search results.
  - The library used about 433 MiB while reading. The streaming prototype used 2.5 to 3.3 MiB. Those are reader processes alone. The library saves us work on the format, and streaming keeps background memory low.
  - Flatpak can keep handling downloads. I’m checking the exact library version in the OS before proposing how to read its local catalogs.

## Done when

- [ ] Record the packaging choice, including what should happen if the build cannot produce the chosen format.
- [ ] Route the package support to Kit and the build input to OS. Keep a test of the signed Store on both architectures.

## Log

- 2026-12-23T19:53Z started
- 2026-12-23T19:53Z asked: Should the Store read catalogs in a WebAssembly worker or ship a native helper for each processor? I recommend the worker if the OS build supports it. One module works on both processors and ends when the Store closes. The prototype limits its own memory and receives just the catalog bytes. The native helper was faster on the same Mac. It returned the first 24 matches in 206–227 ms. A fresh worker with WebAssembly took 299–307 ms, or 258–275 ms with the module reused. Both returned identical listings. These are local trials without drawing the Store. A native helper needs separate packaging, memory limits and shutdown handling. Either way we can keep working on search and catalog updates. (1: Prefer WebAssembly if the OS build supports it. Otherwise use a native helper.; 2: Ship a native helper for the faster read.; 3: Compare both in a Linux app before choosing.)
- 2026-12-23T23:33Z reworded: Should the Store ship a native catalog reader for each processor? OS checked the build tools. They can build the native reader for both processors. The WebAssembly trial worked with a separate compiler, but the base lacks both the Rust target and LLVM support. Shipping that version would mean building and maintaining another compiler. I recommend the native reader. On the same Mac the first 24 matches took 206–227 ms with the helper and 299–307 ms with a fresh WebAssembly worker. Both returned identical listings. These were local trials without drawing the Store. Kit would need to package the helper with the signed Store. It should receive only an open catalog file, have a memory limit and stop when the Store closes. Search and catalog work can continue meanwhile. (1: Ship a native reader with the Store for each processor.; 2: Measure the cost of adding WebAssembly to the OS build before choosing.)
- 2026-12-26T10:06Z answered: Why do we need this? Who ships this reader? Is there a big benefit to use an existing one vs rolling out our own? Also, the system flatpak will already be parsing the catalogs no?
- 2026-12-26T12:01Z Flatpak already downloads and caches the AppStream catalog. [libflatpak](https://docs.flatpak.org/en/latest/libflatpak-api-reference.html#flatpak-remote-get-appstream-dir) exposes that local directory. Our system interface currently returns details for one app at a time. The store needs a searchable list across sources.
  - The trial reader was ours, using existing XML and compression libraries. It would ship with the store. T1000 compared two ways to ship that reader. It did not establish a benefit over reusing the system library. I will check reuse before proposing a package. T892 settles the SQLite index separately.
- 2026-12-26T12:09Z Started a second reading of the pinned Flatpak and Store sources. I will separate downloading a source, enumerating listings and querying one app, then map the reusable parts to the SQLite decision.
- 2026-12-26T12:12Z The pinned Flatpak 1.18.6 command uses libappstream to read the local XML for search. It can refresh stale catalogs and merge matches from different sources. The public Flatpak library gives us the directory and repository refs. The existing system helper scans the catalog for one app at a time.
- 2026-12-26T12:15Z The pinned [AppStream file reader](https://github.com/ximion/appstream/blob/c046aa7e28e1950d44874bc5bdfc2268a338255f/src/as-metadata.c#L758-L799) holds the expanded XML before building its document. The two T989 inputs expanded to 53.94 and 49.68 MB. Either exceeds the existing names helper’s 16 MiB address limit.
  - Flatpak also has cached JSON listing output. Its description is the summary. It omits the full description, publisher, categories and icon declarations. T989’s full listing replies were 2.54 and 2.18 MB. A system reader would need batches or another handoff, as Kit defaults to 1 MiB per reply.
- 2026-12-26T12:17Z The reusable path is one local read per changed source into a rebuildable SQLite index. Kit can follow commits from a worker connection. Compare the two existing readers on complete listings before asking for a new package.
  - The signed Store still needs T516 access and a way to associate each read with its matching icons across replacement. No packaging choice or installed measurement was made.
- 2026-12-26T12:31Z Read the review against the pinned Flatpak and AppStream sources and the current Store interface. The existing system helper limits address space to 16 MiB. The two sample XML files exceed that even before parsing.
  - Compare the same per-source, per-branch fields from both readers and measure peak memory, elapsed time and cancellation through publication into SQLite. Sent to OS, Kit and the Flatpak coordinator.
- 2026-12-26T14:43Z Started a comparison of the two catalog readers using the same sample listings. Measuring how long they take to read and publish into a scratch SQLite index, how much memory they use and what the Store would show after cancellation.
- 2026-12-26T14:44Z Found system AppStream 1.1.3 and headers on the local arm64 Linux build machine. T989’s recorded public catalog files are absent at both original T516 paths. Looking for matching copies using the recorded hashes and checking the offline streaming build.
- 2026-12-26T14:46Z The exact samples were cleaned up with T516. Rebuilt the unchanged T989 reader offline for arm64 Linux beside the installed AppStream 1.1.3. The OS source pin is 1.1.6.
  - The old generated T989 stress fixture is deliberately sparse. AppStream refused it for missing essential tags. Keeping that case and preparing a valid generated catalog at the size and row count of the earlier public example.
- 2026-12-26T14:49Z Both Linux readers found 3,428 desktop records in the same generated source of 4,900 components, 54,441,569 XML bytes. The library returns all cached icon sizes, scale, publisher, category IDs and description markup. T989 returns the first cached icon leaf, plain description and no publisher or categories.
  - A locale check found a real difference between fr-CA and fr_CA in XML. Both matched fr-CA exactly. Only T989 normalized the underscore spelling, where the library used base French. Checking branch selection and SQLite publication next.
- 2026-12-26T14:51Z Generated arm64 Linux trial complete. Three runs per reader on the same 54.44 MB of XML gave medians of 68 ms and 1.9 MiB for T989 versus 181 ms and 264 MiB for AppStream. Exporting fewer fields barely changed AppStream memory. Reader peaks exclude the separate importer.
  - With the actual Store matcher, both readers kept stable and preview builds distinct across sources. The library supplied category IDs, developer and typed icons that the trial lacks. SQLite write plus commit medians were 44 and 48 ms. Rolling back at the halfway point or immediately before commit left all four previous builds visible to another connection. Successful publication replaced all 3,428 at once.
  - Stopping the isolated reader after 10 ms took under 1 ms in these runs. Already emitted partial data was discarded. In-process cancellation, real public inputs, the shipped 1.1.6 library, target access and packaging remain open. Sent the offline replay and limits for coordinator review.
- 2026-12-26T14:53Z Replayed the comparison with both readers and the Store’s branch selection. All 3,428 generated listings agreed on common fields. Cancellation before commit kept the previous four entries and the other source unchanged.
  - Median reader times varied with load. Streaming took 68 and 108 ms across the two runs and the full library took 181 and 346 ms. Peak reader memory stayed near 2 and 264 MiB respectively. The separate import process still held the full reply in memory.
- 2026-12-26T15:11Z T1700 measured identical listing fields on the large generated input, with the library using roughly 264 MiB and the expanded streaming reader about 2 MiB. Smaller inputs disagreed on locale fallback, handling missing IDs, publisher and icon names. Check the image’s library with representative data before choosing.
- 2026-12-26T16:38Z T1721 compared a current public Flathub catalog on the arm64 Linux host. Its library adapter kept the same 3,429 searchable apps as the streaming trial except for an extra untyped BaseApp in the latter. Three localized descriptions changed the search text across the two languages.
  - Check the 1.1.6 source pin on that same input next. Keep a source build distinct from any measurement in the installed image.
- 2026-12-26T16:39Z Checking the SDK source revision and available Linux build inputs for an isolated comparison against the same T1721 catalog. The existing image and Store are unchanged.
