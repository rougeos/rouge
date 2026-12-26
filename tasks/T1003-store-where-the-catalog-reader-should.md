---
id: T1003
title: Store — Where the catalog reader should run
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:31Z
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
