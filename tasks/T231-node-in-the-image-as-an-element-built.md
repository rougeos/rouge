---
id: T231
title: Node in the image, as an element built from source
status: done
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T08:19Z
---

## Goal

Node is in our image as an element of ours built from its pinned source, so that the desktop's shell and apps start on the image with nothing copied in by hand

## Done when

- [x] An element builds Node 26.15.0 (the version the desktop's checks pin) from source on x86_64 and aarch64 in CI, using the image's own libraries where Node supports it (ICU, OpenSSL, zlib, Brotli and the others freedesktop-sdk has), with the time, the peak memory and the installed size measured
- [x] The TEST image carries it, and a test starts node, loads a native module built against it and reports the version and the module ABI
- [x] The run's time with the element cached is unchanged, and the cold build's cost is written down with where it is cached
- [x] Read by the coordinator, merged, and the desktop's coordinator told

## Log

- 2026-12-19T01:32Z started
- 2026-12-19T01:32Z started
- 2026-12-19T01:32Z From the desktop's coordinator: the node binary alone (no npm, corepack or npx); its native module uses N-API only and needs no headers;
  - node:sqlite must work (Node's bundled SQLite kept), with worker_threads, net, crypto, zlib, fs, child_process and createRequire; full ICU data; no pointer compression;
  - no shared libnode. Passed to the agent as requirements
- 2026-12-19T01:35Z Read the brief and the desktop coordinator's answers; Node 26.15.0 source tarball checked against the official SHASUMS256 (xz, b41e7fba...);
  - compared its bundled libraries with freedesktop-sdk 26.08.6's: ICU 78.3, OpenSSL 3.5 (fdsdk 3.5.9, Node's 3.5.10), Brotli 1.2.1, c-ares 1.34.9, zlib (zlib-ng compat), nghttp2 (1.70 vs 1.71) to share;
  - zstd (fdsdk 1.5.7, Node 1.6.0), libuv, simdjson, simdutf, ada, llhttp, uvwasi, abseil and highway (V8's), ngtcp2/nghttp3 (QUIC off) and SQLite (desktop's choice) bundled.
  - Temporal needs Rust (crates vendored in the tarball): building with fdsdk's Rust.
- 2026-12-19T01:39Z Element rouge/nodejs.bst written (tar source pinned by sha256, ninja, -j at most 4, no debug info, node binary + headers in the devel domain, no npm/corepack),
  - test/node-addon.bst (N-API 8 addon built against the installed headers, check script), TEST stack carries both and noto-fonts, noto-cjk, noto-emoji;
  - integrity test N1 in the memory group; Node gets a GitHub cache entry of its own, own-ARCH-node-<hash of its file, aliases.yml and the freedesktop-sdk key>, with the kernel's save guards.
  - Checked locally: the BuildStream key of rouge/nodejs.bst (b1b34077...) is the same with other kernel/accounts options and after unrelated changes under os/ (a file of the memory tests, accounts.bst);
  - source fetched. The check script passes on a Mac Node 26.15.1 with a JS stand-in for the addon. Now: configure plus a few objects that touch the shared libraries, in the build machine.
- 2026-12-19T01:44Z Local checks in the build machine (aarch64, bst shell --build): configure succeeds with the shared libraries;
  - the objects that use them (cares_wrap, node_http2, node_i18n, node_zlib, node_sqlite, crypto_context, crypto_tls, inspector_agent) compile with freedesktop-sdk's GCC 16.2 against its headers;
  - V8's Temporal crates build offline with its cargo 1.100 in 44 s;
  - the headers install in 1.7 MB and the test addon compiles against them (one fault found and fixed there: NAPI_MODULE_INIT takes no argument).
  - Commit 848802ca pushed to base/node: first base run, cold Node on both architectures.
- 2026-12-19T03:47Z Coordinator: run 50427159621 failed on x86_64 at 02:00 UTC, 8.5 minutes into Node's compile: buildbox-casd was killed (exit -9) on the 16 GB runner with ninja at four jobs and other elements building beside it, which reads as the kernel's memory killer.
  - The arm64 job built (115 minutes, about 90 of them the rebuild of freedesktop-sdk's unserved elements, T228, not Node).
  - Nobody looked for 105 minutes: the agent waited for the run's end and the coordinator's stall watch did not list this task (now it does).
  - Asked of the agent: the job count from available memory, Node built alone in a step of its own before the rest, its entry saved even when a later step fails
- 2026-12-19T03:47Z Run 50427159621 failed on both architectures, the same way: buildbox-casd killed with exit -9 (the kernel's memory killer) during Node's compile at -j4;
  - x86_64 8.5 min into the element (job's least MemAvailable 66 MB), aarch64 1.6 min into it (least 1.07 GB sampled every 5 s) after 90 min rebuilding freedesktop-sdk's unserved elements (not this branch's doing).
  - No compile_seconds line: neither finished. Nothing was saved for Node (guards held).
  - Next: measure the compile's memory per unit in the build machine, set jobs from MemAvailable, build Node alone in a step of its own.
- 2026-12-19T04:13Z Measured in the build machine (aarch64, GCC 16, -j3, first 1320 compile steps): V8's largest units take up to 2.7 GB each (maglev-graph-builder.cc 2712 MB, compiler/pipeline.cc 2597 MB, maglev-compiler.cc 2547 MB; 40 units above 1.6 GB);
  - rustc below that. Chosen: one job per 3.5 GB of MemAvailable above a 3 GB reserve, capped at the cores (3 on a standard runner), cargo bound the same. base.yml now builds Node alone in a step of its own before the rest and saves its entry right after (kernel's guards).
  - Merged origin/main (d8c149f1). Pushed 7539330a: run 50442031757, cold Node on both architectures; wait ends after 180 min, x86_64 image job looked at when it should have ended.
- 2026-12-19T04:23Z Run 50442031757 failed on both architectures 1.6 to 2 min into Node, casd killed (-9) again with Node built alone.
  - Cause found in the element's log ('[: : integer expected'): MAXJOBS is empty in BuildStream's sandbox (checked in the build machine), so run 1 ran ninja -j 0 (unlimited) and run 2 an empty -j: both failures were unbounded parallelism, not four jobs. Fixed: cores from nproc, an empty or zero job count stops the build; checked in the sandbox (jobs=4 of 10 cores with 17.4 GB available there; a standard runner gets 3). Note for our other elements: accounts.bst passes --jobs "${MAXJOBS}" to cargo, which is therefore empty too. Pushed the fix as a new run.
- 2026-12-19T04:24Z MAXJOBS settled with bst show --format '%{env}' in the build machine (x86_64, kernel rouge):
  - the five elements that pass --jobs "${MAXJOBS}" without setting it (accounts, accounts-homed, accounts-test-hook, anvil, gfx-client) do get it:
  - MAXJOBS: 8 there, set by our own includes (include/accounts-sources.yml and include/graphics-test-sources.yml, MAXJOBS '%{max-jobs}' with environment-nocache), as kernel/linux.bst, layerkeep, kmscube and nvidia/kernel-modules set it themselves.
  - So cargo receives the max-jobs value, not an empty one: my note on them was wrong, nothing to fix. Only rouge/nodejs.bst lacked it (it sets nothing, so it was empty there).
  - My element caps at nproc rather than setting MAXJOBS as the kernel does;
  - the two agree on a runner (max-jobs 0 means the cores, at most 8 by BuildStream's default), but nproc ignores a max-jobs given in configuration.
  - Switching to the kernel's way moves Node's key and costs one more cold build per architecture, so it is not pushed during run 50442933119: the coordinator's call whether to switch before the merge.
- 2026-12-19T04:47Z Run 50442933119 (8f885a39): both image jobs past the earlier failure point, in 'Build Node alone' since 04:26 UTC (x86_64) and 04:27 (aarch64), 27 minutes in at the last look.
  - Waiting with an end of 90 more minutes, then a look at the jobs.
- 2026-12-19T06:16Z Run 50442933119 (8f885a39): Node built cold on both architectures. x86_64:
  - step 'Build Node alone' 82 min (04:26-05:48 UTC), compile 4861 s at jobs=3 of 4 cores, MemAvailable 14.0 GB at start and 8.2 GB at least (of 16.1 GB), entry own-x86_64-node saved (139 MB raw, 0.04 GB as GitHub reports it), the image build after it 6.8 min. aarch64: step 93 min (04:27-06:00).
  - Integrity memory group passed with N1: node v26.15.0, ABI 147, N-API 10, binary 82 MB on x86_64, shared openssl 3.5.9, zlib (zlib-ng), brotli, c-ares, nghttp2 1.70.0, system ICU 78.3;
  - esm, sqlite 3.54.1, crypto, zlib/brotli/zstd, fs, child_process, Intl fr/ja/pl, native addon through createRequire, worker_threads and net all ok, run as nobody; no npm and no headers in the image;
  - node -e 0 in 58 ms. Fonts: fc-list 739 (652 Noto); /usr/share/fonts/noto 197 MB (Noto fonts and CJK together), noto-emoji 11 MB;
  - fc-match sans is still DejaVu Sans, ja/zh/ko all give 'Noto Sans CJK KR', ar and he give DejaVu Sans. Waiting for the run's end for aarch64's numbers.
- 2026-12-19T07:14Z Run 50442933119: every x86_64 job passed (image, lint, integrity groups incl. memory with N1, accounts, updates).
  - The aarch64 image job has been in its Build step (the rest of the image, after Node) since 06:00 UTC, past this run's 150-minute allowance for arm64: likely freedesktop-sdk's unserved elements again (not Node, which finished at 06:00).
  - Waiting up to 45 more minutes, then I read its state.
- 2026-12-19T07:16Z The aarch64 Node entry exists: own-aarch64-node-902ffe95cff8cb547480, 37.6 MB (saved right after the 93-minute step, before the job's long freedesktop-sdk rebuild, which the coordinator says is not Node's).
  - Second run pushed: 53a814f5 (a comment outside Node's commands, so its key is unchanged, checked: x86_64 ccc7526b; merged origin/main, one conflict in oci/test/stack.bst resolved by keeping both, Node and the fonts beside rouge/compositor.bst).
  - It must show Node restored on both architectures. Wait ends after 60 minutes.
- 2026-12-19T08:01Z Second run 50458811150 (53a814f5, Node unchanged):
  - Node restored on both architectures from own-ARCH-node-902ffe95... ('Build Node alone' 29 s x86_64, 30 s aarch64), freedesktop-sdk's missing artifacts restored (x86_64 from this branch's run, aarch64 from main's), image jobs 18 and 17 minutes in all.
  - N1 passed again. Two integrity results failed, neither in Node's elements:
  - D1 (the dev user's manager still 'activating' at the first check, 13 s after boot; it passed in run 50442933119 with the same Node),
  - and the product group's install of rouge-nvidia ('mount: /target: mount point is busy' at bootc's 'Finalizing filesystem root'), an image whose archive is byte-identical to main's.
  - The TEST image grows by 290 MB on x86_64 (124 MB compressed) and 285 MB on aarch64 (121 MB) against main run 50457118931; the product images are identical to main's.
  - Entry size: 0.04 GB stored per architecture (139 MB and 181 MB on disk).
  - Flaw found: the GitHub key hashes nodejs.bst as a file, so my comment-only commit saved the same artifact again under a new key (2 x 0.04 GB; pruning keeps two).
  - Docs pushed [skip ci] as a85..; the branch's work is done, for the coordinator to review.
- 2026-12-19T08:01Z checked:
  - An element builds Node 26.15.0 (the version the desktop's checks pin) from source on x86_64 and aarch64 in CI,
  - using the image's own libraries where Node supports it (ICU, OpenSSL, zlib, Brotli and the others freedesktop-sdk has),
  - with the time,
  - the peak memory and the installed size measured
- 2026-12-19T08:01Z checked: The TEST image carries it, and a test starts node, loads a native module built against it and reports the version and the module ABI
- 2026-12-19T08:01Z checked: The run's time with the element cached is unchanged, and the cold build's cost is written down with where it is cached
- 2026-12-19T08:01Z Correction to the last entry: the docs commit is 79f499e6 ([skip ci]), head of base/node.
- 2026-12-19T08:04Z Coordinator: read the branch (14 files) and the two failures of run 50458811150 myself.
  - D1: the test read the state of the test account's user manager once, 13 s after the VM started, while it was still 'activating' (a command run as the user already worked): a race in the test, present on main;
  - fixed on main (13f78ef5: it waits up to 60 s). Product group: bootc's install of the Nvidia product image stopped at 'Finalizing filesystem root' with 'mount point is busy', 30 ms after the trim;
  - that image is byte-identical to main's; first time seen in an install: noted, a task if it comes back.
  - The two failed jobs are running again (attempt 2); merge on their result
- 2026-12-19T08:19Z Coordinator: the two rerun jobs passed (D1 and the product install: neither fault repeated).
  - Merged into main, with the conflicts against the variants merge resolved by me: Node's cache name is now computed in os/tools/ci-keys with the others (same value as before), own-elements takes both the node list and a variant.
  - Known cost: the branch's Node entries cannot be read from main, so main's first run builds Node cold once (about 82 min on x86_64, 93 on arm64), and until that run has saved its entry a branch that merges main would build it cold too:
  - agents and the desktop's coordinator told to hold off merging main for that time
- 2026-12-19T08:19Z checked: Read by the coordinator, merged, and the desktop's coordinator told
- 2026-12-19T08:19Z done
