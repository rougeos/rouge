---
id: T1003
title: Store — Where the catalog reader should run
status: done
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-27T13:21Z
parent: T508
---

## Goal

Choose where the Store reads its local catalog. The reader decompresses the catalog and turns its XML into listings. Its output controls which information the Store shows for each build.

Kit T992 compared packaging and stopping each option. T1000 measured the same reader with two local catalogs. Q522 separately covers saving a search index across launches.

## Choice

Should the Store ship a small helper that uses AppStream to read Flatpak’s local catalogs in batches?

Flatpak already downloads and searches the catalogs. Its search can combine sources and leaves out full descriptions and artwork.

I recommend reusing AppStream for those details and filling the Store’s SQLite index in the background. Kit would package the helper for each processor.

On a published catalog, batching matched all 3,429 results from a full read in both languages. It cut reader memory from about 432 MiB to 25 MiB and took 31–60% longer to parse the catalog.

Our own parser used about 3 MiB but differed on translations and showed a developer package as an app. If the build can’t package the chosen approach, I’ll bring the choice back.

1. Ship a Store helper that uses AppStream in batches
2. Maintain our own streaming parser for lower memory use
3. Use Flatpak search alone and accept fewer details

Lean: 1

## Answer

- 2026-12-27T13:16Z option 2: Maintain our own streaming parser for lower memory use; How is it going to work to update the db content when it gets updated? Can we request only what changed and not read the whole thing every time? I like the idea of having our own search since we probably want to improve it over time and make it better than Flatpak's, but here it sounds like we're fighting a very inefficient battle and I don't like it.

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
- 2026-12-27T13:18Z agent: I’ll use the streaming reader you chose and keep our own search. Opening Software or typing a query should use SQLite. If the local catalog revision and source still match a complete index, we can skip opening the XML entirely.
  - Flatpak tells us which source’s catalog changed. Its public interface does not give us the individual listings that changed. When a revision changes, we need one background pass through that source’s local catalog, shared across windows. Flatpak handles the network separately.
  - I’m comparing how many rows and bytes we write for three changes among 3,430 builds in T2066. Today the revision is part of every row’s key, which would force every row to change.
- 2026-12-27T13:21Z agent: I checked the update cost. With an unchanged revision, the trial opened no catalog and wrote nothing. Changing three listings among 3,430 took 2.6 ms in SQLite and wrote 49 KB to its journal. Replacing that catalog took 10.6 ms and wrote 2.25 MB. When 3,000 positions shifted, the savings shrank.
  - The bigger cost was reading a changed catalog. Our earlier streaming trial took 0.33–0.44 seconds for a published Flathub snapshot. Flatpak gives us that snapshot, without a list of changed apps.
  - I recommend one background read per new revision and keeping the revision once per catalog. Then we can skip unchanged sources and update the rows that differ. I would avoid a second download service. The timings are separate trials. We still need to measure the entire import in the signed app.

## Done when

- [x] Record the packaging choice, including what should happen if the build cannot produce the chosen format.
- [x] Route the package support to Kit and the build input to OS. Keep a test of the signed Store on both architectures.

## Log

- 2026-12-23T19:53Z started
- 2026-12-23T19:53Z asked: Should the Store read catalogs in a WebAssembly worker or ship a native helper for each processor? I recommend the worker if the OS build supports it. One module works on both processors and ends when the Store closes.
  - The prototype limits its own memory and receives just the catalog bytes. The native helper was faster on the same Mac. It returned the first 24 matches in 206–227 ms.
  - A fresh worker with WebAssembly took 299–307 ms, or 258–275 ms with the module reused. Both returned identical listings. These are local trials without drawing the Store. A native helper needs separate packaging, memory limits and shutdown handling.
  - Either way we can keep working on search and catalog updates. (1: Prefer WebAssembly if the OS build supports it. Otherwise use a native helper.; 2: Ship a native helper for the faster read.; 3: Compare both in a Linux app before choosing.)
- 2026-12-23T23:33Z reworded: Should the Store ship a native catalog reader for each processor? OS checked the build tools. They can build the native reader for both processors.
  - The WebAssembly trial worked with a separate compiler, but the base lacks both the Rust target and LLVM support. Shipping that version would mean building and maintaining another compiler. I recommend the native reader.
  - On the same Mac the first 24 matches took 206–227 ms with the helper and 299–307 ms with a fresh WebAssembly worker. Both returned identical listings. These were local trials without drawing the Store.
  - Kit would need to package the helper with the signed Store. It should receive only an open catalog file, have a memory limit and stop when the Store closes. Search and catalog work can continue meanwhile.
  - (1: Ship a native reader with the Store for each processor.; 2: Measure the cost of adding WebAssembly to the OS build before choosing.)
- 2026-12-26T10:06Z answered: Why do we need this? Who ships this reader? Is there a big benefit to use an existing one vs rolling out our own? Also, the system flatpak will already be parsing the catalogs no?
- 2026-12-26T12:01Z Flatpak already downloads and caches the AppStream catalog. [libflatpak](https://docs.flatpak.org/en/latest/libflatpak-api-reference.html#flatpak-remote-get-appstream-dir) exposes that local directory.
  - Our system interface currently returns details for one app at a time. The store needs a searchable list across sources.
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
- 2026-12-26T16:43Z The SDK pins AppStream 1.1.6 at c046aa7e, verified against the public Git revision. The Linux host has 1.1.3 and lacks Meson, Ninja, gperf and development files. Its shared check queued for about three minutes.
  - A cached arm64 SDK build of appstream-minimal has the same source revision. I verified the library and its companion files against their artifact digests. This build disables systemd and SVG, and omits API and manual documentation. Checking its load in isolation.
- 2026-12-26T16:47Z The first load identified a missing ICU 78 dependency for the SDK XML library. Its exact SDK artifact supplied the two needed libraries privately. The replay has waited just over three minutes for the shared Linux build slot. No package or machine configuration changes.
- 2026-12-26T16:49Z The loader and as_version_string confirmed the arm64 SDK AppStream 1.1.6 minimal build. Six alternating pairs on T1721 gave median child peaks of 431.9 MiB for the library and 3.23 MiB for streaming.
  - Median times were 1,031 and 435 ms with wide variation under load. These are reader-only results, outside the installed image.
  - The same 3,429 common matches and locale differences remain. The newer library also omits seven unsupported headings from suanPan. Searching for “analysis capabilities” found five results versus six with streaming. The XML and both locales were checked. No packaging decision. T1723 will measure limiting the input to the library.
- 2026-12-26T16:53Z Repeated the six pairs with the SDK’s 1.1.6 minimal library in a private directory. Verified the loaded library version, digests, both locales and the same search differences.
  - Whole reading took 683 ms at the median with 432.9 MiB peak RSS. Streaming took 325 ms with 2.49 MiB. The shared build slot took about 3½ minutes to become available. T1723 compares a third approach.
- 2026-12-26T17:00Z T1723 supplies the missing comparison. Reusing AppStream on up to 32 components at once gave exactly the whole library’s output in two languages. Across three trials peak reader memory fell from about 432 MiB to 24–25 MiB. The extra work cost 31–60% in median read time.
  - Proposing a small native helper shipped with the Store, using Flatpak’s local data and AppStream’s existing interpretation. Packaging, library availability in the app’s runtime and checks of the signed Store remain open.
- 2026-12-26T17:00Z asked: Should the Store ship a small helper that uses AppStream to read Flatpak’s local catalogs in batches? Flatpak already downloads and searches the catalogs.
  - Its search can combine sources and leaves out full descriptions and artwork. The helper would reuse AppStream for those details and fill the Store’s SQLite index in the background. I recommend this approach.
  - On one published catalog, batching gave the same 3,429 search results in both languages and cut reader memory from about 432 MiB to 25 MiB. It took 31–60% longer to refresh.
  - Our own parser used about 3 MiB but differed on translations and showed a developer package as an app. Kit would need to package the helper for both processors. If that proves impractical, I’ll bring the choice back before changing the design.
  - (1: Ship a Store helper that uses AppStream in batches; 2: Maintain our own streaming parser for lower memory use; 3: Use Flatpak search alone and accept fewer details)
- 2026-12-26T17:00Z reworded: Should the Store ship a small helper that uses AppStream to read Flatpak’s local catalogs in batches? Flatpak already downloads and searches the catalogs.
  - Its search can combine sources and leaves out full descriptions and artwork. I recommend reusing AppStream for those details and filling the Store’s SQLite index in the background. Kit would package the helper for each processor.
  - On a published catalog, batching matched all 3,429 results from a full read in both languages. It cut reader memory from about 432 MiB to 25 MiB and took 31–60% longer to parse the catalog.
  - Our own parser used about 3 MiB but differed on translations and showed a developer package as an app. If the build can’t package the chosen approach, I’ll bring the choice back.
  - (1: Ship a Store helper that uses AppStream in batches; 2: Maintain our own streaming parser for lower memory use; 3: Use Flatpak search alone and accept fewer details)
- 2026-12-27T13:16Z answered: option 2 (Maintain our own streaming parser for lower memory use); How is it going to work to update the db content when it gets updated? Can we request only what changed and not read the whole thing every time? I like the idea of having our own search since we probably want to improve it over time and make it better than Flatpak's, but here it sounds like we're fighting a very inefficient battle and I don't like it.
- 2026-12-27T13:17Z The owner chose our streaming parser for lower memory use. I will check what Flatpak can deliver incrementally and measure which parts of an update need a full read or a database write.
- 2026-12-27T13:19Z T2067 asks Kit to package a native reader and T2068 asks OS to supply the pinned build for each target. T2069 checks the signed app, including cancellation and process exit, on both Linux architectures.
  - This is the delivery trial for the chosen parser. If the native route cannot ship, bring that choice back to the owner before adopting a different reader or toolchain.
- 2026-12-27T13:19Z checked: Route the package support to Kit and the build input to OS. Keep a test of the signed Store on both architectures.
- 2026-12-27T13:20Z D557 records the streaming reader. The pinned Flatpak source returns unchanged before checkout when the active revision still matches. The service reads the active directory name to obtain the catalog mark. A new timestamp alone cannot require a parse.
  - A changed catalog still requires one pass for that source. T2066 measures the separate SQLite cost. T2067 starts with a package proposal only.
- 2026-12-27T13:20Z checked: Record the packaging choice, including what should happen if the build cannot produce the chosen format.
- 2026-12-27T13:21Z I replayed T2066. Reusing a matching revision scanned zero listings and wrote zero bytes. Comparing all 3,430 prepared builds and applying three changes took 2.61 ms and 49,472 journal bytes. Full replacement took 10.59 ms and 2,245,432 bytes.
  - If 3,000 positions shifted, the incremental trial took 8.89 ms and 1,425,552 bytes. These are warm SQLite timings with generated rows. They exclude reading the XML, which took hundreds of milliseconds in the earlier published catalog trial.
- 2026-12-27T13:21Z done

## Result

D557 landed in 60fa64fc3. Flatpak fetches catalogs and Software maintains a streaming reader. Matching catalog and source marks let a complete index skip the XML. One changed source needs one local pass.
Kit T2067 and OS T2068 cover the native package trial. T2069 checks both signed builds. Bring an unavailable packaging route back to the owner.
