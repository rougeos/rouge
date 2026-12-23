---
id: T257
title: Framework on the image: the native module, the JavaScript side, the launcher and the background as elements
status: done
owner: image agent
area: kit
created: 2026-12-19
updated: 2026-12-23T01:07Z
---

## Goal

The compositor is an element of the dev image and reads the desktop's pieces from the image's folder, but nothing of the framework is in the image: every run so far copied a payload in by hand (the native module from a workflow artifact, node_modules, an app's bundle).

This task puts the framework on the TEST/dev image as elements, built from pinned sources with no network at build time:
- the native module (Rust, with the renderer's fork as a pinned source and its large compile measured on the runner that builds the image),
- the JavaScript side (React and its few dependencies, our packages, and how TSX becomes JavaScript in such a build),
- the launcher at /usr/bin/kit-react,
- and the desktop's background installed as the first piece, with its declaration written at build time by the CLI into /usr/share/rouge/shell.d/.

Proposal first: the hard choices are how the JavaScript side is built and vendored without a package manager in the image or the network in the build, where the files live under /usr, what is shared between apps, and what the compile costs the image build (time, memory, cache).

Done in stages on base/ branches with the base system's coordinator, who merges; TEST and dev images only, checked by the image's lint that product images carry none of it yet.

It replaces the remaining part 2 of T074 and meets the base system's T210 and T245.

## Choice

Your questions on the spell checker, answered, then the choice again.
How big is it: small. About 10,500 lines of Rust in one crate, with one small dependency. The renderer's layer over it is a few files.
What it does: it reads Hunspell dictionaries (a rules file and a word list per language), says whether a word is right, and suggests corrections.
Can we write our own with international support: yes. The engine is the small part.
The languages come from the dictionaries, and nearly every open dictionary (the ones LibreOffice, Firefox and Chrome use, over a hundred languages) is in that Hunspell format, so our own engine should read the same format.
My estimate for a clean-room engine that matches on the major languages, proven against word lists: two to three weeks of one agent.
The long tail is where it is hard: compounding in German, Hungarian or Finnish, and languages written without spaces (Chinese, Japanese, Thai), which need word splitting that the Hunspell model does not give.
Owning it is worth it in the long run, I agree: suggestion quality, speed, a personal dictionary, language detection per paragraph, and later grammar.
Two things owning it does not change.
(a) The dictionaries are data files with licenses of their own, several of them copyleft (from memory: English is permissive, German is GPL, French is MPL);
they are shipped beside the code and not linked, but each one we ship is a choice to make.
(b) It is not one of the bricks others are waiting for, so I would place it after window frames and the first desktop pieces.
So the choice is what text fields on our OS do until our own exists.

1. Use the existing one unchanged now, replace it with our own later (recommended): spell checking on now
2. Keep spell checking off until our own engine exists; write it after the first desktop pieces
3. Write our own now, ahead of other work
4. Use the existing one and do not plan our own

Lean: 1

## Answer

- 2026-12-21T04:22Z option 1: Use the existing one unchanged now, replace it with our own later (recommended): spell checking on now

## Done when

- [x] A proposal (kit/docs/proposals/framework-on-the-image.md) read by the coordinator and by the base system's coordinator before the build: sources and pins, how TSX is built, the layout under /usr, the build's cost measured or bounded, stages.
- [x] The native module as an element of the TEST and dev images; its build time, peak memory and cache behaviour on the image's runners stated.
- [x] The JavaScript side and the launcher as elements; kit-react start --app runs an installed app with no file copied by hand.
- [x] The desktop's background installed as a piece with its generated declaration;
  - on the dev image in a VM, rouge-session start with our compositor shows the background with nothing copied or written by hand; picture read by the coordinator;
  - size added to the image stated.
- [x] Checked by the coordinator, merged by the base system's coordinator, on main.

## Log

- 2026-12-19T10:26Z started
- 2026-12-19T10:30Z Proposal pushed: kit/docs/proposals/framework-on-the-image.md on kit/t257 (57dd90b7, [skip ci]).
  - Read, not built: kit's lock (482 crates; module tree 404 without dev) and package-lock (run time react/react-reconciler/scheduler only, inside each bundle; build path esbuild (Go), oxc-parser (Rust N-API), tailwindcss, magic-string).
  - Stop item: spellbook 0.4.2 (MPL-2.0) is linked into the module through rune's default hunspell feature: Q71 is the owner's; the fallback is hunspell off on the image.
  - Recommended: esbuild from source with freedesktop-sdk's Go and oxc's binding from source, 8 npm tarballs as remote sources generated from the lock;
  - layout /usr/lib/rouge/kit + /usr/lib/rouge/apps/<name> + /usr/bin/kit-react; own cache entry for the module;
  - four stages. x86_64 compile not measured yet (a job on a base/ branch).
- 2026-12-19T10:32Z The proposal is on main as ebdf23aa (kit/docs/proposals/framework-on-the-image.md), read by the coordinator. What it found: at run time nothing from npm is needed beside each app's bundle;
  - the build needs the bundler (a Go program) and our style compiler's parser (a Rust binding), both built from source in the sandbox, and six plain-JavaScript packages as tarballs pinned by the lock file's hashes;
  - the module's compile took 9 to 14.5 minutes and about 9 GiB on the image's arm64 runner (x86_64 not measured); a pin move, not every change, rebuilds it.
  - One thing stops the module: a spell-checking crate under MPL-2.0 behind a feature the renderer has on by default (the owner's open question on such licences).
  - The coordinator's choices: /usr/lib/rouge/kit, and the launcher as one file. The base system's four choices go to its coordinator.
- 2026-12-19T10:32Z checked: A proposal (kit/docs/proposals/framework-on-the-image.md) read by the coordinator and by the base system's coordinator before the build: sources and pins, how TSX is built, the layout under /usr, the build's cost measured or bounded, stages.
- 2026-12-19T10:32Z Correction: the first item was ticked by the coordinator too early.
  - The coordinator has read the proposal; the base system's coordinator's reading is still to come (sent 10:50 UTC with its four choices).
- 2026-12-19T10:32Z asked: A license question, the first time it decides something we ship (it is the open question Q71: are MPL-2.0 dependencies acceptable?).
  - The renderer under our framework includes a spell checker for text fields (a Hunspell-compatible one, written in Rust). That crate is under MPL-2.0.
  - Everything else in the framework's native module (about 400 crates) is MIT, Apache, BSD or similar.
  - What MPL-2.0 asks: if we change that crate's own files and distribute the result, we publish those files' changes. It does not reach our code or the image; we link it unchanged.
  - It is the same license Firefox is under. Our project is MIT for now (D122).
  - Until you answer, the framework on our image is built with that spell checker turned off: text fields on our OS do no spell checking. macOS builds use the system's checker and are not affected.
  - Note for later, same question: the dev-mode tooling (not shipped on the image) also pulls one MPL-2.0 package for CSS.
  - (1: MPL-2.0 dependencies are fine when used unchanged (recommended): turn spell checking on; 2: Keep it off for now; decide MPL later; 3: No MPL-2.0: find or write another spell checker)
- 2026-12-19T10:34Z The base system's coordinator has read the whole proposal and accepts its shape and stages (10:34 UTC); the first item now holds.
  - Its answers: npm tarballs as sources yes,
  - under three conditions recorded as its decision D179 (pinned from the lock file with a check; JavaScript text only, the build failing on a native module, an executable or WebAssembly in a tarball, that check written with a failing case first; licences recorded, and shipped where content reaches the image);
  - bundles made by CI stay refused, also as a fallback; go_module yes, through the junction already pinned, with a mirror alias for the Go module;
  - an own cache entry for the module yes, done as Node's (the name from os/tools/ci-keys, a mode in os/tools/own-elements);
  - x86_64: measure first, then the levers, a swap file is fine, a larger runner is the owner's call with a number.
  - For stage 1: the element's comment says why hunspell is off; the product lint names the element in the product's absence list.
  - Stages 1 and 2 may run in parallel after the pin branch; a word to it before each first push.
- 2026-12-19T11:11Z Stage 1 prepared on base/kit-module (from main ebdf23aa), nothing pushed:
  - commit 5246a88f (kit only, [skip ci]) adds a hunspell feature of ours, default on (rune taken without defaults, all listed but hunspell; rune-render, rune-edit, rune-transfer taken directly for the defaults a feature list cannot name; Cargo.lock gains three edges). cargo tree:
  - the workspace's resolved features are unchanged;
  - kit-node-host --no-default-features compiles rune-spell without hunspell and no spellbook.
  - Element kit/node-host.bst (uncommitted until the cargo-vendor ref can be tracked after commit A is pushed): /usr/lib/rouge/kit, fonts, licences of the COMPILED crates (cargo tree for the build's features), failing on MPL/GPL-family without a permissive alternative;
  - tested on the kit machine: 473 vendored = lock, 289 compiled crates + 3 ours pass with the image's features, and fail on spellbook with kit's defaults.
  - Measurement workflow kit-module.yml: the element alone on both architectures.
  - Stage 2 finding: the oxc-parser npm tarball holds parser.wasm32-wasip1.wasm, so under D179 its JavaScript comes from oxc's repository at the binding's tag, not the tarball;
  - both wrappers take a binary built from source (ESBUILD_BINARY_PATH, NAPI_RS_NATIVE_LIBRARY_PATH).
- 2026-12-19T11:13Z Feature commit moved off base/: kit/t257-feature from main 5ef4a423, a035e673 (5246a88f without [skip ci]);
  - pushed, kit workflow started. cargo tree on the four targets kit builds (aarch64 and x86_64 Linux, aarch64 and x86_64 macOS): the workspace's resolved features are identical before and after, the only lines that differ being the 'default' labels now written out.
  - Wait bounded at 40 min (a run is 15 to 20 min, more with the module rebuilt), then one status call.
- 2026-12-19T11:35Z kit run 50480417996 on kit/t257-feature (a035e673): the jobs that count passed at 11:35 UTC: build arm64 7m50s, macOS 7m23s, conformance 12m33s, unit-pictures 11m23s, behaviour 1 and 2 11m32s and 13m44s, the shard check;
  - x86_64 build, conformance, behaviour-1 and unit-pictures green, behaviour-2 still running (does not decide). No timing check failed.
  - Ready for the coordinator to land; stage 1's measurement waits for the main commit's hash.
- 2026-12-19T11:36Z The feature change is on main as ea3148cf (branch kit/t257-feature, run 50480417996: arm64's six jobs and the macOS compile green, no timing check failing; x86_64's last behaviour shard still running when landed, which does not decide a run).
  - Read by the coordinator: the renderer's defaults written out but hunspell, three of its crates taken directly, our feature on two crates, default on.
  - For the next rebase of the fork (T042): making hunspell non-default on the fork itself, one line, would let this list collapse back to one feature; weigh it then.
- 2026-12-19T11:37Z Stage 1 measurement: base/kit-module from main ea3148cf (the hunspell feature, landed);
  - f6aa956b pins kit/node-host.bst to ea3148cf (cargo-vendor digest 47f74a87 from bst source track) with kit-module-measure.yml; pushed 11:37 UTC, base.yml not on the branch.
  - Wait bounded at 45 min (14.5 min doubled, plus ten, plus the runner's set-up), one call every three minutes.
- 2026-12-19T12:02Z Measurement run 50482640830 (f6aa956b, element pinned to main ea3148cf, no hunspell), 11:37 to 12:00 UTC, cold, 4 jobs, rustc 1.100.0. aarch64 (ubuntu-24.04-arm, 15.9 GiB): fetch 72 s, the element's commands 14 min 55 s, bst build 913 s;
  - runner's lowest MemAvailable 6434 MiB; sandbox's peak rustc 7.04 GiB RSS on crate rune;
  - module 40.9 MB, licences 4.4 MB. x86_64 (ubuntu-24.04, 15.6 GiB): fetch 65 s, commands 14 min 48 s, bst build 905 s; lowest MemAvailable 6679 MiB;
  - peak rustc 6.86 GiB on rune; module 44.8 MB, licences 4.4 MB.
  - Both fit without any lever; runners reported about a quarter slower than this morning (the coordinator's control job).
  - A restored entry would save these ~15 min per architecture (Node's restored step takes about 30 s).
  - Rest of stage 1 prepared locally, uncommitted: TEST stack entry, N1 loads the module, KIT_KEY in ci-keys, own-elements kit mode, base.yml restore/build-alone/export/save/prune as Node's;
  - not in repro's list (asked).
- 2026-12-19T12:03Z Stage 1's measurement (run 50482640830, workflow kit-module-measure, 11:37 to 12:00 UTC on runners slower than in the morning; element pinned to main ea3148cf, without the spell checker), cold on standard runners:
  - aarch64 build 14 min 55 s, 913 s in all, peak rustc 7.0 GiB, lowest available memory 6.3 of 15.9 GiB, module 40.9 MB;
  - x86_64 build 14 min 48 s, 905 s in all, peak 6.9 GiB, lowest available 6.5 GiB, module 44.8 MB; licences 4.4 MB. x86_64 fits a standard runner with nothing added.
  - Three points put to the base system's coordinator before the branch's first base run: the form of the product absence check, whether the module joins the reproducibility workflow, and removing the measurement workflow in that push.
- 2026-12-19T12:04Z Stage 2 paused at a clean stop (nothing written in the tree; base/kit-build-tools has no commit): oxc's parser binding is the crate oxc_parser_napi 0.163.0 at oxc's tag crates_v0.163.0 (source tarball sha256 668331c3...; workspace lock 450 packages);
  - its npm package's JavaScript (src-js, 28 files, bindings.js included) is all committed at the tag, identical to the published copy where compared, so the wrapper comes from the tag with no generated step;
  - the binding will be built without the optional 'allocator' feature (mimalloc, a C allocator for speed).
  - Next when resumed: the element (tar source with an alias for GitHub's archive downloads, cargo-vendor on napi/parser/Cargo.toml, the compiled-crates licence step), then the bundling proof.
  - Stage 1's push first.
- 2026-12-19T12:06Z Stage 1 pushed: base/kit-module bdd85889 (main merged in), base run 50485232792 started 12:05 UTC.
  - Absence list os/files/product-absent (nodejs, compositor, node-host) checked by os/tools/product-absent before the image job builds;
  - its self-test was seen failing 3 of 4 cases against a stub, then passing; locally against BuildStream, oci/image.bst passes and oci/test/image.bst fails naming all three.
  - Variant job restores the module's entry (same KIT_KEY as the generic jobs: the key does not read the variant).
  - Module in repro's list; repro.yml runs only on main for its own files or by hand, so it is started by hand on the branch after the base run.
  - Cache entry names computed by the branch: own-aarch64-kit-d3f9a4592139ad751ff3, own-x86_64-kit-d3f9a4592139ad751ff3. One watcher, bounded at 70 min.
- 2026-12-19T13:16Z 13:17 UTC: the hour without a line was one call of mine, a local check of stage 2 (bundling the background app with the prebuilt parser for comparison) that waited on a permission prompt and never ran;
  - nothing of it is left running (no job under the lock in either build machine). The base run's waiter (background) did fire at the end: run 50485232792 red on updates F (x86_64).
  - I had not logged it: my fault. The reproducibility run was not started yet (planned after the base run).
  - From here no call longer than 10 minutes.
- 2026-12-19T13:17Z Base run 50485232792 (bdd85889) read: module built cold in the image jobs, element commands 12m36s aarch64 and 14m35s x86_64 (fetch 39 s and 34 s);
  - entries own-aarch64-kit-d3f9a4592139ad751ff3 and own-x86_64-kit-d3f9a4592139ad751ff3 saved (12:25 and 12:26 UTC).
  - Absence check before the build: 'oci/image.bst carries none of the 3 listed elements' on both, plus oci/nvidia/image.bst on x86_64.
  - N1 PASS (integrity memory, x86_64): kit_module=present, 44827824 bytes, 11 exports, links only libc, libm, libgcc_s and the loader.
  - Red: updates F (x86_64), F-hang and F-noroot both refused by bootc before anything was staged: 'Insufficient free space ... (available: 2.0 GB required: 2.0 GB)' on the 16G disk updates.yml makes for A;
  - main's F passed at 11:55 and 12:19 today, so the module's added size (about 45 MB plus fonts and licences) tipped a margin that was already at the edge.
  - Not rerun, updates test untouched; for the base system's coordinator.
  - Repro run 50492051212 started by hand on the branch at 13:17 (x86_64, build twice), one waiter bounded at 340 min (the last green one on main took 5.5 h).
- 2026-12-19T13:18Z Stage 1's first base run (50485232792) put to the base system's coordinator: red only on updates F (x86_64), where bootc refused to stage for want of space on the test's fixed 16G disk (available 2.0 GB, required 2.0 GB): the module's 45 MB and its licences used up a margin already at the edge;
  - F passed on main twice the same hour. Its choice: a larger disk in the updates test or the module out of that image.
  - Nothing pushed or rerun meanwhile.
  - The rest passed, with the module built in the image job in 12 min 36 s (aarch64) and 14 min 35 s (x86_64), its cache entries saved, the absence check passing on the product images, and N1 finding the module in the booted image, loaded by node with 11 exports.
  - The agent lost an hour inside one call that waited on a permission prompt; the coordinator stopped it at 13:17 UTC, 30 minutes after the run had ended.
- 2026-12-19T13:18Z Stage 2 item 1 proven locally: the parser element (os/elements/kit/build/oxc-parser.bst, oxc tag crates_v0.163.0, cold 94 s, licences 379 vendored / 70 compiled / 17 oxc's own) installs exactly the published files list;
  - the background app's bundle step (cli.mjs build, style compiler on) ran with @oxc-parser removed and no wasm present, and the bundling process reported loading one native file, the binding built from source (src-js/parser.linux-arm64-gnu.node);
  - bundle 171 KiB, 0 warnings.
- 2026-12-19T13:19Z Stage 2 at a clean stop for stage 1's disk change: item 1 proven (logged);
  - item 2 begun on paper only: esbuild v0.28.2's only module is golang.org/x/sys (go.sum read by go_module's track), the element not yet written;
  - item 3 not started. Branch base/kit-build-tools holds the uncommitted parser element only.
- 2026-12-19T13:21Z Stage 1 pushed again: base/kit-module ecf7abb5 (main merged in with its 24G update disk and the lab tag rule; a branch run skips lab, so the tag job does not run),
  - base run 50492398636 started 13:20 UTC. updates.py now records the root's free space (df on /sysroot) right before each update case, no threshold;
  - the summary leads with the smallest. One waiter, bounded at 55 min (45 usual plus ten; the module should now restore).
  - The repro run 50492051212 (bdd85889) goes on; repro.yml has no concurrency group, so the push does not cancel it.
- 2026-12-19T13:24Z The cause of the red update test, found by the base system's coordinator: not image size as such, and nothing stored twice.
  - The account service gives a signed-in person's folder all free space above the system reserve, which is min(4 GiB, an eighth of the partition): 2.0 GB on the test's 16 GiB disk;
  - and bootc refuses to stage unless the whole compressed image's size is free (2.0 GB today). The module's 49 MB tipped an equality.
  - Main's test disk is now 24G (a 3 GiB reserve); the real fix is the base system's T262.
  - Asked of this task: the TEST image's compressed size after each stage, and the free-space line in each update case.
- 2026-12-19T14:10Z Stage 1's rerun is green: base run 50492398636 on ecf7abb5 (main merged in, 24G update disk from main), ended 14:07 UTC;
  - image jobs 16 min (aarch64) and 20 min (x86_64) with the module restored from its cache entry; both update jobs and every integrity job passed.
  - Put to the base system's coordinator to read and merge. The reproducibility run (50492051212) is still in progress.
- 2026-12-19T14:11Z Stage 1 is on main: the base system's coordinator read base/kit-module and merged it as 34081e26 on run 50492398636.
  - The framework's native module is an element of the TEST and dev images, built from source without the spell checker, loaded by node in the booted image, with its own cache entry;
  - product images are checked to carry none of it (os/files/product-absent).
  - The reproducibility run (50492051212) does not hold the merge; its verdict is still owed, after which the branch and its cache entries are deleted by the base system's coordinator.
  - Main compiles the module cold once and saves its own entry. Next: stage 2, the build tools from source.
- 2026-12-19T14:11Z checked: The native module as an element of the TEST and dev images; its build time, peak memory and cache behaviour on the image's runners stated.
- 2026-12-21T00:43Z 2026-12-21 00:50 UTC, back after the 12-19 stop: nothing of mine left running (no job under the lock in rouge-base or rouge-de-ts, no waiter).
  - Main's module entries: own-aarch64-kit-d3f9a4592139ad751ff3 (19.0 MB, saved 12-19 14:32) and own-x86_64-kit-d3f9a4592139ad751ff3 (20.5 MB, 14:38), the names the branch computed.
  - Repro run 50492051212 was cancelled by its own job limit (repro.yml timeout-minutes 330): build a finished in 312 min, build b reached 330.3 min at 18:47; no person, no newer run; not restarted.
  - Run 50492398636's free space right before each update (24G disk): F-hang 3076866048 B (2.87 GiB), F-noroot 3076882432 B; M and S cases 18.0 to 18.6 GB (16.8 to 17.3 GiB).
  - So F's machine has about 14 GiB less room than M's and S's on the same disk size: for the base system's coordinator. TEST image compressed size (M cases): 2010060078 B (1.87 GiB).
- 2026-12-21T00:44Z Stage 2 rebased onto main 0336f5ed (clean).
  - Item 3: the tarballs are now remote sources (7: react, react-reconciler, scheduler, tailwindcss, magic-string, @jridgewell/sourcemap-codec, and esbuild's JavaScript wrapper), each ref the sha256 of the file whose sha512 the lock names (all 7 checked);
  - unpacked in the build. The check os/files/kit-tools/npm-text-only: self-test written first, seen failing 7 of 8 cases against a stub, then passing;
  - on the real packages it passes (165 files, all text); on the two tarballs D179 refuses it fails: oxc-parser 0.163.0 (parser.wasm32-wasip1.wasm) and @esbuild/linux-arm64 0.28.2 (bin/esbuild, ELF).
  - Fixed on the way: the make build stack has no tar (tar and gzip added); a YAML value starting with @ quoted.
- 2026-12-21T00:47Z From the base system's coordinator (2026-12-21): the reproducibility run 50492051212 was cancelled by its own job limit (its second build stopped at 330 minutes; the first took 312), not by anything in this change;
  - the check no longer fits a hosted job and is its task T264; the module stays in that check's list and its verdict comes when T264 lands;
  - no run is started for it. base/kit-module is deleted with its cache entries.
  - Main has saved the module's entries (own-aarch64-kit-d3f9a4592139ad751ff3 and the x86_64 one), so the next base/ branches restore it: 18 to 19 minutes of image job warm against 33 and 41 cold.
- 2026-12-21T00:50Z Stage 2's three items hold locally (base/kit-build-tools d10cb6c8 on main 0336f5ed, one commit, not pushed).
  - End to end: the background app's bundle step ran with a node_modules made only of the three elements' files plus kit's workspace links, ESBUILD_BINARY_PATH at the esbuild built from source;
  - the bundling process started one program (that esbuild) and loaded one native file (the parser binding built from source); bundle 172 KiB, 0 warnings.
  - Cold element times on the aarch64 build machine: oxc-parser 94 s before the 12-19 stop, 3m35s today on a shared machine; esbuild 10 s with Go pulled (23 s for the pull); npm-packages 7 s.
  - No image depends on any kit/tools element (bst show of oci/image.bst and oci/test/image.bst: 0). Waiting for the coordinator's word before the first push.
- 2026-12-21T00:51Z Stage 2 holds locally (one commit on base/kit-build-tools, not pushed):
  - the parser's binding from source (oxc at crates_v0.163.0, 379 vendored crates), esbuild from source at v0.28.2 with golang.org/x/sys as one go_module source,
  - and seven JavaScript tarballs as remote sources (react, react-reconciler, scheduler, tailwindcss, magic-string, the sourcemap codec, esbuild's JavaScript wrapper), each checked against the lock's sha512.
  - The check that a tarball holds only text was written first (7 of 8 cases failing against a stub), passes on the real packages (133 files) and refuses the two tarballs D179 refuses.
  - End to end: the background bundles with only these (one program started, the esbuild built here; one native file loaded, the parser built here; 172 KiB, no warnings). No image carries any of it.
  - From stage 1's run 50492398636: the smallest free space before an update was 2.87 GiB (the F cases; M and S had about 17 GiB on the same disk size), and the TEST image is 2,010,060,078 bytes compressed.
  - Put to the base system's coordinator before the first push.
- 2026-12-21T00:51Z The base system's coordinator's answer on stage 2's push: it waits and arrives with stage 3, one branch and one review, with no workflow step for elements nothing depends on yet.
  - Its conditions: the launcher element depends on all three tools so that both image jobs build them, with their cold times on both architectures reported;
  - the parser gets its own cache entry in the same push if it costs more than about five minutes on a runner;
  - and it is told before a stage adds more than 300 MB compressed to the TEST image (the update test's smallest machine has about 1 GiB of margin until its T262 lands). Stage 3 is being built locally.
- 2026-12-21T00:53Z Stage 3 plan, 1 of 3 (what installs where): one element kit/launcher.bst builds the framework's JavaScript from our repository at a pinned main commit, with no network: build-depends on the three kit/tools elements and rouge/nodejs.bst, depends at run time on rouge/nodejs.bst and kit/node-host.bst.
  - It installs /usr/lib/rouge/kit/kit-react.mjs (the launcher, cli.mjs bundled into one file by the esbuild built from source; build and dev mode left out), /usr/bin/kit-react (a shell script),
  - and the background app as the first installed app, /usr/lib/rouge/apps/background/{package.json,dist/app.mjs} (about 172 KiB, its shell.d declaration stays stage 4's).
  - Expected under 0.5 MB in all. kit/launcher.bst joins the TEST stack and the product-absent list; the check is to be seen failing first on a product image that would carry it.
- 2026-12-21T00:53Z Stage 3 plan, 2 of 3 (the launcher): /usr/bin/kit-react runs only 'start --app DIR [--bundle FILE] [options] [-- backend flags]'.
  - It refuses any other command (build, dev, shell-piece are not on the image), a DIR that does not resolve to a folder directly under /usr/lib/rouge/apps/, and a bundle path that is absolute or has '..'.
  - It clears every NODE_* and LD_* variable from the environment, sets KIT_ADDON=/usr/lib/rouge/kit/kit_node_host.node and KIT_FONT_INTERFACE / KIT_FONT_CODE to the fonts under /usr/lib/rouge/kit/fonts unconditionally, and execs /usr/bin/node /usr/lib/rouge/kit/kit-react.mjs.
  - So the module, node, the launcher and the bundle are all read from /usr, and nothing of the user's (environment, home, current folder) picks what code runs; the app runs as the session's user.
- 2026-12-21T00:53Z Stage 3 plan, 3 of 3 (licences): /usr/share/licenses/rouge-kit/ gains npm/react, npm/react-reconciler and npm/scheduler (their LICENSE files; they are inside every bundle).
  - What else ends up inside the bundles is read from esbuild's metafile of the background's bundle before deciding: any other package found there gets its licence there too;
  - tailwindcss, magic-string, oxc-parser and esbuild are build-time only and stay under rouge-kit-build in no image.
- 2026-12-21T00:55Z Stage 3: element kit/launcher.bst written (pin main a1566b22, tracked) with os/files/kit-launcher/{kit-react,node-modules.mjs}.
  - Read before writing: the background's bundle holds, from outside our tree, only react-reconciler, react and scheduler (esbuild metafile), plus the vendored tiwi (MIT, its own LICENSE);
  - so /usr/share/licenses/rouge-kit gets our LICENSE, tiwi's and npm/{react,react-reconciler,scheduler}.
  - Local build limit found: the element build-depends on rouge/nodejs.bst, which no local cache holds (80-90 min cold, past the lock's 40-min stop), and a full local TEST image would also need our kernel cold.
  - So the local proof takes main's latest green CI image-aarch64 (Node, the module and the compositor already in it) plus one layer with this element's files, made by the element's own commands run outside BuildStream with the stage-2 tools;
  - the element's own sandbox build is first proven by the branch's CI run. Said here before doing it.
- 2026-12-21T00:58Z Stage 3: the element's own commands, run outside BuildStream on aarch64 with stage 2's tools and the tree at a1566b22, install 9 files, about 197 KB:
  - /usr/bin/kit-react 2074 B, /usr/lib/rouge/kit/kit-react.mjs 14402 B (6 of kit's files; the metafile check finds nothing else, imports of node:* and ./build.mjs only),
  - /usr/lib/rouge/apps/background/{package.json 635 B, dist/app.mjs 176115 B}, /usr/share/licenses/rouge-kit/{LICENSE, tiwi/LICENSE, npm/react, npm/react-reconciler, npm/scheduler}.
  - Found and fixed on the way: an apostrophe inside the element's single-quoted node -e script would have failed the sandbox build.
- 2026-12-21T00:59Z Stage 3: kit/launcher.bst added to the TEST stack (oci/test/stack.bst) and to os/files/product-absent.
  - The absence check seen failing first: with kit/launcher.bst put on the product stack (oci/stack.bst) by hand, 'product-absent check oci/image.bst' exits 1 naming kit/launcher.bst (and the rouge/nodejs.bst and kit/node-host.bst it brings at run time);
  - with the stack restored, 'oci/image.bst carries none of the 4 listed elements'; oci/test/image.bst, given as if it were a product, names all four.
- 2026-12-21T01:02Z Stage 3 local proof under way: derived image = CI image of main run 50499104287 (f8fe1962) + one layer with kit/launcher.bst's files (root-owned, 0755/0644), made in rouge-base under the lock in 50 s;
  - the VM's disk (build/mac-vm-kit, port 2291) is being made from it with os/tools/mac-vm make (seal with throwaway keys, install).
- 2026-12-21T01:08Z Stage 3, found while making the local image: (1) kit/node-host.bst already installs /usr/share/licenses/rouge-kit/LICENSE, so the launcher's copy was an overlap between elements;
  - removed from kit/launcher.bst (our LICENSE stays node-host's).
  - (2) The first derived image was refused by sealing ('layerkeep: usr: directory metadata changed by sealing'): my added layer had changed the mtimes of directories the base already had;
  - the layer is now unpacked without overwriting existing directories and their mtimes put back. Both are about the local proof's layer except (1), which would have hit the element too.
- 2026-12-21T01:15Z Stage 3, a real bug found in the booted VM: the bundled launcher printed fonts.mjs's usage and exited, because fonts.mjs runs its own command-line block when process.argv[1] equals its file, and in one bundled file both are kit-react.mjs.
  - The launcher's refusals all held as uid 1000 (build, dev, shell-piece, no --app, --app /tmp, a folder below an app, apps/../kit, a bundle with .. or absolute: each exit 2 with its reason).
  - Fix proposed for kit (a framework change, so a kit/ branch, not this one): the block also requires its file to be named fonts.mjs.
  - With that line patched locally the launcher gets past it, loads the declaration and the module, and stops only for want of a Wayland display (then aborts with std::bad_alloc on the way out, a second thing to look at).
- 2026-12-21T01:21Z Stage 3 local proof in the booted TEST image (VM build/mac-vm-kit; main's CI image of run 50499104287 + this element's files, with the fonts.mjs fix patched into the launcher):
  - with /etc/rouge/shell.d/background.shell naming '/usr/bin/kit-react start --app /usr/lib/rouge/apps/background', 'rouge-session start dev --compositor rouge' rc 0;
  - the compositor started the piece ('shell process background started (pid 2149)'), node runs as uid 1000 in session.slice/rouge-compositor.service, and the screen shows the app's gradient: picture corners #3d4a5c (top left) and #8a6a52 (bottom right), the exact ends of the background's gradient;
  - the compositor draws none of its own. NOT seen: the app's {event: first-frame} line.
  - It waits for the renderer's 'presented' callback for the first commit, which never came for this layer surface in 78 s (the frame is on screen);
  - the compositor relays the piece's stderr with no limit, so the line was never written. For the renderer's or the compositor's owner.
  - VM stopped.
- 2026-12-21T01:22Z A correction from the base system's coordinator: the image's module element builds from our repository at a pinned commit (ea3148cf) with its vendored crates at a pinned hash, not from the tree, so a landing under kit/ rebuilds nothing in the image and changes nothing in it.
  - Newer framework code reaches the image only when a change under os/ moves that ref (and the vendor hash when the lock changed);
  - that push builds the module cold and saves a new cache entry on main, and the base system's coordinator is told first.
  - Planned once, in the stage that first needs it; the JavaScript side's element and the module are to take the same pinned commit, checked at build time.
- 2026-12-21T01:23Z Stage 3, prepared locally (base/kit-build-tools 87f2ac5e, not pushed): (1) the module and the launcher from one commit, checked at build time: kit/node-host.bst records the commit its git_repo source staged (.git, read with plain shell) at /usr/lib/rouge/kit/source-commit;
  - kit/launcher.bst build-depends on it and fails unless its own commit is the same (shell logic tested: mismatch exit 1, match exit 0).
  - (2) The build tools' own cache entry, own-ARCH-kitbuild-<hash> (KIT_TOOLS_KEY in os/tools/ci-keys, mode kitbuild in own-elements), restored, built one by one with step times, exported, saved, checked and pruned as the module's;
  - the variant job restores it too; the name avoids own-ARCH-kit-, which the module's restore and prune match by prefix. kit/launcher.bst is in the general entry (cache list).
  - (3) The re-pin: both refs move together in stage 3's push, to the main commit that carries the fonts.mjs fix (kit/t257-fonts-guard b0cccebc, local, not pushed), with cargo-vendor's hash;
  - that push builds the module cold once.
- 2026-12-21T01:24Z Stage 3 is prepared locally (base/kit-build-tools, not pushed): a launcher element, kit/launcher.bst, installing /usr/bin/kit-react, the launcher bundled into one file, and the background app's bundle (176 KB) with the licences of what it bundles;
  - it joins the TEST stack and the absence list (the check seen failing first with the launcher put on a product stack by hand).
  - The launcher runs only 'start', only an app that is a folder directly under /usr/lib/rouge/apps, clears every NODE_ and LD_ variable and sets the module's and fonts' paths itself (each refusal tried as the session's user).
  - It build-depends on the three tools, node and the module, and fails unless its pinned commit equals the one the module records. About 60 KB compressed added to the image.
  - In a VM, on main's image plus one layer with the element's files: the session's own command started the background from a declaration through the launcher, and its gradient is on screen.
  - Two things did not hold: the app's first-frame line never came (it waits for the first commit to be reported as presented; with the compositor's agent, bounded), and without a compositor the launcher ends with std::bad_alloc on its way out.
  - A fault of the framework's found by bundling: fonts.mjs ran its own command line inside any bundle; the one-line fix is on kit/t257-fonts-guard for its run.
  - The element's build inside the sandbox is not yet proven: the branch's first run does that.
- 2026-12-21T01:28Z bad_alloc on exit without a compositor (bounded look, 01:25-01:30 UTC; nothing changed): not the bundle.
  - On the TEST image (aarch64, node 26.15), with the image's own module, 10 runs each: unbundled cli.mjs start exits 139 once, 69 three times, 134 six times;
  - bundled kit-react.mjs exits 69 twice, 134 eight times (an earlier batch: 69 nine times, 139 once). Before the crash it prints the one line 'kit: no shell surface: no Wayland display ...';
  - then, varying: 'terminate called after throwing std::bad_alloc', a node assertion 'ncrypto::CSPRNG' in a worker's isolate set-up, or nothing.
  - Cause, from the core dump's stacks: launch.mjs starts the app's Worker and then calls host.run;
  - the backend's shell::unavailable() calls std::process::exit(69) at once, and libc exit runs node's process destructors (the platform's shutdown, the crypto set-up) while the worker thread is still in node::NewIsolate, which aborts (uv_mutex_lock on a destroyed mutex), faults or throws.
  - Effect: the 69 that means 'do not start me again' reaches the compositor only some of the time; otherwise it restarts the piece three times in a minute, each with a core dump.
  - Proposed fix for kit's owner (not made): in unavailable(), end the process without running destructors (libc _exit(69) after the line, stderr being unbuffered), or have the CLI take the shell surface before it starts the worker.
  - The compositor's own check uses a probe, not node, so it does not see this.
- 2026-12-21T01:29Z Push report for the base system's coordinator drafted (in my report to the kit coordinator).
  - Checked for it: Node's BuildStream key is the same with and without this branch's two new aliases (5fbb493f...), so although NODE_KEY and KIT_KEY change with aliases.yml, Node is restored by its prefix and not rebuilt;
  - its entry (35 and 37 MB) is saved once more under the new key and the old one pruned. The module rebuilds cold in any case (node-host.bst gains the source-commit install).
  - Main has no change under os/ or .github/ since the branch's base; the fonts fix is not on main yet. Waiting for the coordinator's word; VM stopped.
- 2026-12-21T01:30Z Started: the exit-69 race fix on kit/t257-fonts-guard (coordinator's brief): the check first, seen failing on the remote build machine, then _exit(69) and a sweep of the other process exits in the backend and the node host.
- 2026-12-21T01:30Z The abort on the way out, found from a core dump: with no display, the backend prints 'no shell surface' and calls exit(69) at once from its own thread while the app's worker is still being set up;
  - the host runtime's process-wide teardown then races the worker, and the process ends with 134 or 139 instead of 69 most of the time (six to eight of ten runs, bundled or not).
  - It matters beyond the log: 69 is what tells the compositor not to start a piece again, and a piece that dies with 134 is restarted three times with a core dump each.
  - The fix goes with the fonts fix on kit/t257-fonts-guard, its check first (exit 69 every time over about twenty starts), and every other exit of that kind is listed;
  - the image's re-pin waits for both on main.
- 2026-12-21T01:31Z Check written first: shell.unavailable-exits-69 in the shell behaviour part (shard 2): the desktop's background started 20 times with no Wayland display through kit-react start (worker model), each must exit 69 with exactly the one 'kit: no shell surface:' line on stderr and nothing on stdout.
  - Pushed with [skip ci] on kit/t257-fonts-guard after merging main, to run it unfixed on the remote build machine.
- 2026-12-21T01:33Z The only process exit in the backend, the node host and core is backend-rune shell.rs unavailable() (three callers: not Linux, no Wayland display, the compositor refusing the surface);
  - the two in web-cef's helper are a separate CEF subprocess with no JavaScript runtime.
  - Fix written locally (_exit(69) after the line, a comment saying why), held until the unfixed remote run (20261221-013128-6671, running) has shown the check failing.
- 2026-12-21T01:35Z Check seen failing unfixed on the remote build machine (run 20261221-013421-db26, 3791d6ea's successor): shell.unavailable-exits-69 wrong 20 of 20;
  - exit 69 each time there, but every run printed node's 'Assertion failed: ncrypto::CSPRNG' and a native stack after the line (the same teardown race; on the TEST image it showed as 134/139).
  - Committing the fix next.
- 2026-12-21T01:37Z Fix passes on the remote build machine (run 20261221-013524-cd28): shell.unavailable-exits-69 20 of 20 exit 69 with only the one line; the rest of the shell part passes.
  - Fix commit 85d0233d on kit/t257-fonts-guard (with b0cccebc's fonts guard and a merge of main).
  - Workflow run 50708596946 started by hand with the macOS job (the pushes were [skip ci]); one waiter on it, bounded at 45 minutes.
- 2026-12-21T01:50Z The first-frame line: the compositor's agent read the code at the image's pin and at main and added a check (layer_first): a layer surface's first buffer gets its frame callback and its presentation feedback, headless and DRM alike, provided the commit was drawn.
  - So the cause is on the other side or in the VM's display path: a lost flip, a first commit superseded before it was drawn, or a first commit without damage.
  - The image agent reads the VM's log and a protocol trace for which, after the exit fix.
- 2026-12-21T01:52Z first-frame (bounded look, 01:49-02:00 UTC, nothing fixed): not the compositor. In the VM with WAYLAND_DEBUG=1 on the piece: no 'page flip' line in the journal;
  - the layer surface's first drawn commit asked wp_presentation.feedback (01:51:13.972) and got presented 45 ms later (14.017), and the next one too;
  - the framework's own shell trace then logged 'first frame presented after the show' and 'shown', yet no first-frame line ever came (checked 70 s later).
  - The same holds under sway on the remote machine (shell part at 85d0233d): the window process logs first-frame, the eight shell processes none, though six traced their first frame presented.
  - Reading: the reconciler's first-frame waits for Presented of its first batch, which host.rs asks for with after_presented on the window's transaction;
  - a shell app has no window (its tree moves to the overlay in that batch), so that hook never fires; the overlay's own after_presented (shell.rs) does.
  - A framework fault; with the coordinator. VM stopped, the piece removed from /etc.
- 2026-12-21T01:57Z Workflow run 50708596946 on kit/t257-fonts-guard at 85d0233d (fonts guard b0cccebc, main merged, the exit check and the _exit fix) passed: build, unit-pictures, conformance, behaviour-1 and -2, the shard check and the macOS compile, all arm64;
  - shard 2's log has PASS shell.unavailable-exits-69 (20 runs, 20 times 69, nothing after the line) among its 12 shell passes. x86_64 not run (nothing architecture-specific).
  - Ready for the coordinator to land; re-pin waits for main's commit.
- 2026-12-21T01:58Z Both framework fixes are on main as cfbc1682 (kit/t257-fonts-guard at 85d0233d, run 50708596946 green, macOS job included; read by the coordinator):
  - a shell piece with no display ends with 69 every time (the check: twenty starts, seen failing twenty of twenty without the fix), and the fonts tool's command line stays out of bundles.
  - The first-frame line: not the compositor and not the VM;
  - the compositor answered 'presented' 45 ms after the first drawn commit, but the framework's first-frame event waits on the window's transaction, and a shell app has no window (its tree moves into the overlay in that same batch), so it never fires for any shell app.
  - With the framework agent.
- 2026-12-21T01:58Z Fixes on main as cfbc1682. Re-pinning base/kit-build-tools: both refs and the vendor hash to cfbc1682, the wip commit reworded, main merged, the branch in base.yml's push list;
  - local sanity next; no push until the base system's coordinator's word.
- 2026-12-21T02:00Z The base system's coordinator said go for the push of stages 2 and 3 with the pin at cfbc1682, and wants the launcher's refusals as a test that runs in CI; the image agent adds it before pushing.
- 2026-12-21T02:03Z Pushed base/kit-build-tools at 1cc2559f (the go of the base system's coordinator):
  - stage 2's tools, stage 3's launcher, both refs and the vendor hash at cfbc1682 (vendor 2696d3fc...), the launcher's refusals
  - and the exit 69 checked in N1 (seen judging right on the VM's outputs: the refusals pass, the unfixed module's 69 cases fail, a refusal let through and LD_PRELOAD reaching node fail), the wrapper clearing NODE_*/LD_* before any other program.
  - Local: product stack carries no kit/ element (absence check passes), TEST stack carries node-host and launcher only, tools build-only;
  - keys own-ARCH-kit-917f0dd716c2deb4ccf7, own-ARCH-kitbuild-b81842a3d131b43817be, own-ARCH-node-08f06e0091cb3a6d4933.
  - Base run 50711493999; one waiter, bounded at 90 minutes (to 03:33 UTC), then one question to the coordinator.
- 2026-12-21T02:07Z reworded: A license question, the first time it decides something we ship (it is the open question Q71: are MPL-2.0 dependencies acceptable?).
  - The renderer under our framework includes a spell checker for text fields (a Hunspell-compatible one, written in Rust). That crate is under MPL-2.0.
  - Everything else in the framework's native module (about 400 crates) is MIT, Apache, BSD or similar.
  - What MPL-2.0 asks: if we change that crate's own files and distribute the result, we publish those files' changes. It does not reach our code or the image; we link it unchanged.
  - It is the same license Firefox is under. Our project is MIT for now (D122).
  - Until you answer, the framework on our image is built with that spell checker turned off: text fields on our OS do no spell checking. macOS builds use the system's checker and are not affected.
  - Note for later, same question: the dev-mode tooling (not shipped on the image) also pulls one MPL-2.0 package for CSS.
  - (1: MPL-2.0 dependencies are fine when used unchanged (recommended): turn spell checking on; 2: Keep it off for now; decide MPL later; 3: No MPL-2.0: find or write another spell checker)
- 2026-12-21T02:28Z first-frame fix on main at 5d1c5efc (b79bffce adds the painter's Wayland client): base/kit-build-tools stays at cfbc1682, as already pushed and as N1 runs with no display and needs no first-frame line;
  - the next pin move picks both up (its vendor hash to be checked then). Run 50711493999 in progress: Node restored without a rebuild, the module building cold on both architectures at 02:16.
- 2026-12-21T02:59Z answered: How big of a component is it? Can we re-create a spellchecker with international support? We might want to own that component in the long run anyway so that we can make improvements, no?
- 2026-12-21T03:00Z Measured for the owner's question: the spell checker is the crate spellbook 0.4.2 (MPL-2.0), about 10,500 lines of Rust in one crate with one small dependency (hashbrown);
  - the renderer's layer over it on Linux is a few files in its spell crate. It reads Hunspell dictionaries (rules file and word list); the dictionaries are separate data files with licenses of their own.
  - Not checked: which dictionaries our image carries today.
- 2026-12-21T03:00Z asked: Your questions on the spell checker, answered, then the choice again. How big is it: small.
  - About 10,500 lines of Rust in one crate, with one small dependency. The renderer's layer over it is a few files.
  - What it does: it reads Hunspell dictionaries (a rules file and a word list per language), says whether a word is right, and suggests corrections. Can we write our own with international support: yes.
  - The engine is the small part.
  - The languages come from the dictionaries, and nearly every open dictionary (the ones LibreOffice, Firefox and Chrome use, over a hundred languages) is in that Hunspell format, so our own engine should read the same format.
  - My estimate for a clean-room engine that matches on the major languages, proven against word lists: two to three weeks of one agent.
  - The long tail is where it is hard: compounding in German, Hungarian or Finnish, and languages written without spaces (Chinese, Japanese, Thai), which need word splitting that the Hunspell model does not give.
  - Owning it is worth it in the long run, I agree: suggestion quality, speed, a personal dictionary, language detection per paragraph, and later grammar.
  - Two things owning it does not change. (a) The dictionaries are data files with licenses of their own, several of them copyleft (from memory: English is permissive, German is GPL, French is MPL);
  - they are shipped beside the code and not linked, but each one we ship is a choice to make. (b) It is not one of the bricks others are waiting for, so I would place it after window frames and the first desktop pieces.
  - So the choice is what text fields on our OS do until our own exists.
  - (1: Use the existing one unchanged now, replace it with our own later (recommended): spell checking on now; 2: Keep spell checking off until our own engine exists; write it after the first desktop pieces; 3: Write our own now, ahead of other work; 4: Use the existing one and do not plan our own)
- 2026-12-21T03:15Z Run 50711493999: the module built cold in 15 min (aarch64) and 17 min (x86_64), the three tools in 3 min on each, Node restored without a rebuild;
  - but the image's Build step, 6 to 7 min on main, has run about 45 min on both architectures (since about 02:31 UTC). Its log is not served while the job runs.
  - Not reproduced locally: the background app builds in 127 ms with no network and a bare environment (Node 24 of the build machine, not the image's 26).
  - Waiting to the bound, 03:33 UTC, then one question to the coordinator.
- 2026-12-21T03:31Z Bound reached (03:33 UTC): run 50711493999's image jobs are still in their Build step on both architectures, about 62 min against 6 to 7 min on main; no test job has started.
  - A hang in one new element (most likely kit/launcher.bst inside the sandbox) would last to the job's 300-minute limit.
  - Asked the coordinator whether to cancel the run to read the Build step's log (served only once the job ends) or to let it run.
- 2026-12-21T03:34Z Cause of the long Build step (the base system's coordinator's reading):
  - every cache name in base.yml hashes the whole of os/include/aliases.yml and os/project.conf, and this branch adds two aliases (golang, npm) and one plugin (go_module), so no entry is restored by name and the image's Build step compiles the kernel on both architectures, about an hour;
  - a branch that touches either file pays the kernel once, and main pays it once at merge. Not a hang; local reproduction stopped (nothing found).
  - The BuildStream keys themselves did not move (Node, restored by prefix, built in under 30 s): only the names did.
  - The lines cannot go into an element's file:
  - aliases and plugin declarations are project-wide in BuildStream, and unaliased URLs are a fatal warning here. go_module alone could be dropped (git_repo into vendor/ plus a written vendor/modules.txt), but the two aliases would still change the names, so that buys nothing;
  - the lasting fix is the narrower names on the base system's coordinator's review. Waiter back on run 50711493999 until 04:25 UTC; nothing will be pushed while it runs.
- 2026-12-21T04:20Z 04:20 UTC: run 50711493999's image jobs are still in their Build step on both architectures (since about 02:28 UTC, 112 minutes), past the 03:50-04:15 the base system's coordinator expected for the kernel's compile.
  - Told the coordinator, who cancels on this; nothing pushed, the branch is at 1cc2559f.
- 2026-12-21T04:21Z 04:21Z: the base run 50711493999 on base/kit-build-tools was still in its Build step on both architectures after 113 minutes, past the 04:15 the base system's coordinator expected for a kernel compiled from nothing.
  - Cancelled by the coordinator, as announced; a cancelled run saves nothing to the cache.
  - Next: read the Build step's log of the cancelled jobs to see what it was doing (the kernel, or one of the new elements), before anything is pushed again.
- 2026-12-21T04:22Z answered: option 1 (Use the existing one unchanged now, replace it with our own later (recommended): spell checking on now)
- 2026-12-21T04:23Z The cancelled run's log, read by the coordinator (arm64 job): the cancel was a mistake of the coordinator's.
  - At 04:21:42Z, when the cancel arrived, the job was assembling oci/image.bst, the last element: the build was minutes from done, and a cancelled run saves nothing.
  - The kernel was NOT compiled: it was restored by prefix (own-aarch64-kernel-7842ee3c...). So were Node, the native module and our other elements.
  - The time went to freedesktop-sdk: 174 of its elements were compiled from source (mesa 14:46, glycin 10:27, systemd-base, gstreamer-plugins-rs, spirv-tools, fwupd, ruby and others; 110 minutes summed), because the public cache answered 'does not have artifact' 190 times and our own cache of those artifacts was not found under this branch's name (fdsdk-aarch64-c759cb3b...); the fallback restored an older entry (fdsdk-all-...-run-50449305323-1) that lacks them.
  - Ours: kit/node-host.bst 14:39, oxc-parser 2:09, esbuild 0:14, the launcher 0:04: 19 minutes summed. None of the new elements hung.
  - The run is started again (same commit) and will not be cancelled on a clock: it needs about 2 h 20 min once, then saves the entries under this branch's names.
  - Lesson: a deadline without a way to see progress is a guess. The workflow's Build step cannot be read while it runs; ask the base system's coordinator whether a progress line can be published (for example the element being built, to the step summary every few minutes).
- 2026-12-21T04:24Z The base system's coordinator read the same log and reached the same cause; it adds a fallback restore-key to the freedesktop-sdk step in base.yml, to main about 04:45Z.
  - So the second attempt, started by the coordinator two minutes earlier, is cancelled (nothing built yet): without the fallback it would be 112 minutes again.
  - Next: when the fallback is on main, merge main into base/kit-build-tools and push; expected 40 to 50 minutes. A slow run is not cancelled: the base system's coordinator reads its log while it runs.
- 2026-12-21T04:24Z Owner, 2026-12-21: option 1, 'Use the existing one unchanged now, replace it with our own later (recommended): spell checking on now'.
  - The image agent prepares turning the checker back on in the image's build with the MPL's conditions met, lists the dictionaries the image carries with their licenses, and drafts the record D211.
- 2026-12-21T04:29Z Spell checker on (owner's option 1, prepared locally, not pushed):
  - kit/node-host.bst builds with --no-default-features --features hunspell;
  - the licence step lets spellbook-0.4.2 (MPL-2.0) through by name and licence and still refuses any other MPL or GPL-family crate (seen: the step fails naming spellbook when told another name), and installs its LICENSE and a SOURCE note (crates.io archive, its SHA-256 from Cargo.lock, its project) under /usr/share/licenses/rouge-kit/crates/spellbook-0.4.2.
  - Run against a real cargo vendor of cfbc1682: 290 compiled crates (289 before), spellbook the only MPL.
  - Found and fixed on the way: a failed cargo tree inside the pipe left the step passing with 0 crates; it now writes to a file first and fails on an empty list (seen failing with exit 101, then passing).
- 2026-12-21T04:29Z Dictionaries, checked in the booted TEST image (main's CI image): the product and TEST stacks both already carry freedesktop-sdk's components/dictionaries.bst (with hunspell, hyphen and mythes):
  - 63 language folders under /usr/share/locale/*/hunspell, linked from /usr/share/hunspell (/usr/share/myspell links there), 327 dictionaries, about 285 MB;
  - their notices are under /usr/share/licenses/freedesktop-sdk/dictionaries.
  - A keyword pass over those notices finds GPL, LGPL, MPL, BSD, MIT, Apache, CC-BY-SA, LPPL and public-domain texts, mixed with the hyphenation and thesaurus notices; not a reading per file.
  - The module adds no dictionary.
- 2026-12-21T04:30Z D211 drafted and committed on base/kit-build-tools (not pushed):
  - decisions/D211-the-mpl-spell-checker-ships-unchanged-for-now.md, with rows in decisions/README.md and specs/open-questions.md;
  - D211 was free on main and on both kit/t203 branches.
  - Module change committed as 47d60bca; origin/main merged locally (fb160073: one conflict in os/files/product-absent, both lines kept).
  - Waiting for the coordinator's word on main's fdsdk cache fallback before merging again and pushing.
- 2026-12-21T04:31Z The image agent prepared, locally and unpushed: the module built with its spell checker (the license step lets only that crate through under MPL-2.0 and now fails on an empty crate list), the MPL text and a SOURCE note in the image's license folder, and the draft record D211.
  - Found: the image already carries freedesktop-sdk's dictionaries (63 languages, 327 dictionaries, about 280 MB) with mixed licenses, GPL and LGPL among them; told to the base system's coordinator, and to be put to the owner as a product choice (which languages ship).
  - Waiting for the fallback restore-key on main before the branch merges main and pushes.
- 2026-12-21T04:43Z Pushed f2a74d86 to base/kit-build-tools (merge of main at 00511e19, with the freedesktop-sdk cache fallback; spell checker on, D211 and its rows, and where the checker finds its dictionaries). Base run 50729951239, started 04:42Z; one waiter bounded at 60 minutes.
  - Dictionaries the spell checker uses, from the renderer at the pinned commit (rune-spell linux.rs and lib.rs), written also in kit/node-host.bst's comment:
  - search path: $DICPATH, $XDG_DATA_HOME/hunspell (or ~/.local/share/hunspell), each $XDG_DATA_DIRS/hunspell, /usr/local/share/hunspell, /usr/share/hunspell, /usr/share/myspell/dicts, /usr/share/myspell. On the TEST image only /usr/share/hunspell holds any: 160 .aff/.dic pairs (cap 256), mostly links into /usr/share/locale/<language>/hunspell/; en_US's are files there; /usr/share/myspell links to it.
  - languages opened: one per language named by LANGUAGE, then LC_ALL, LC_MESSAGES, LANG (C and POSIX skipped), best match exact, then bare language, then any regional one; en_US is added when none is English. The image's locale is en_US.UTF-8, so today it opens en_US only. At most 8 dictionaries, 64 MB, at once.
  - So removing /usr/share/hunspell, its links, the locale folders they point into, or en_US takes spell checking away.
- 2026-12-21T05:15Z Base run 50729951239 on the merged branch: the aarch64 image job passed 33 minutes after the push, the module rebuilt cold with its spell checker; x86_64 exporting at 05:15Z; lint and the tests running. The fallback restore-key on main removed the 110 minutes of freedesktop-sdk compiles.
- 2026-12-21T05:43Z Run 50729951239 (f2a74d86), so far (05:50Z):
  - the freedesktop-sdk fallback restored everything: no freedesktop-sdk element built; the build tools restored from their entry.
  - kit/node-host.bst cold with the spell checker: 9m07s aarch64, 15m38s x86_64. kit/launcher.bst: 3 s each. Image jobs: 29.5 and 34.4 minutes.
  - TEST image against main's run at 00511e19 (the merged base): aarch64 +757,806 bytes uncompressed (+625,778 compressed); x86_64 +819,246 (+195,781 compressed). Product images byte for byte the same size.
  - Both lints, G1 to G6, boot, machine, product, updates I, F and MS, accounts short-1 to 3: passed.
  - integrity tamper-1 (x86_64) failed in its set-up, 15 s, before any test: apt-get update got 403 Forbidden from the runner image's Microsoft package mirror (packages.microsoft.com noble InRelease), exit 100. Not ours: no test ran; the same job passed on main's run at 00511e19 at 05:05Z; other jobs of this run that set up at 05:17 to 05:24 passed. A re-run of that one job, after the run ends, is the coordinator's call.
  - Still running: accounts O, tamper-2, memory (memory failed on main's run at 00511e19). A second waiter is on it, bounded at 45 minutes.
- 2026-12-21T05:46Z Run 50729951239 ended 05:45Z: failure in integrity tamper-1 only (its set-up, apt 403 from the runner's Microsoft mirror, before any test; not ours); every other job passed, memory included. N1 passed with the launcher's cases: seven refusals exit 2 with their one line; no display exits 69 with one line; NODE_OPTIONS and LD_PRELOAD do not reach node. Module 45.4 MB on x86_64. Verdict and figures sent to the base system's coordinator and the desktop coordinator; re-run of tamper-1 left to them. Boot check: VM disk being made from this run's aarch64 image (own VM folder and port, no window).
- 2026-12-21T05:46Z Run 50729951239 on f2a74d86 read by the coordinator: both images, both lints and every test green but integrity tamper-1 (x86_64), which failed in its set-up on a 403 from the runner image's package mirror before any test ran (it passed on main's run at the same base). D211 on the branch read: the owner's choice in the owner's words, the recommendation's reasons marked as the coordinator's. Told to the base system's coordinator as checked; merging is its call, with stage 4 as a second push.
  - Figures: the module cold with the spell checker 9 min 07 s on aarch64, 15 min 38 s on x86_64; image jobs 29.5 and 34.4 minutes; the TEST image grows by 758 KB and 819 KB uncompressed; product images are exactly the same size.
- 2026-12-21T05:47Z Stage 4 committed locally (3585caf7), not pushed: per the base system's coordinator it goes as a second small branch from main after its T301 (our compositor by default, pin 54089050) lands, since both touch G6 and G3; f2a74d86 merges as it stands once tamper-1's re-run is green.
- 2026-12-21T06:03Z Boot check, run 50729951239's aarch64 image in the VM tool (own folder and port, no window, stopped after): boots to running; module at cfbc1682; /usr/bin/kit-react and the background installed; spellbook-0.4.2's LICENSE and SOURCE under /usr/share/licenses/rouge-kit/crates (INDEX 291 lines). Stage 4 rehearsed on it: the new wrapper bind-mounted, background.shell put in a shell.d folder, rouge-session start dev --compositor rouge: our compositor starts the background from the piece, as the user, and the screen's corners are exactly #3d4a5c and #8a6a52 (what G6 now checks, within 14).
- 2026-12-21T06:14Z OS coordinator: base/kit-build-tools read under os/ (the launcher's path checks, the build tools from source or as text with the no-binary check, the workflow's new cache entry) and its run read: every job green, the one failure (a runner package source answering 403) passed on re-run. Merged with the services brick and the package-source fix in one push
- 2026-12-21T06:16Z Stages 2 and 3 are on main (merged by the base system's coordinator at f2654580, with the services brick; base/kit-build-tools deleted). Stage 4 now sits alone on a local branch from main, base/kit-background-piece (5ee8a8c7: the background's piece, the wrapper's full bundle path, G6's check and picture), not pushed: it waits for T301 on main, then main merged, then the base system's coordinator's word.
- 2026-12-21T06:16Z Correction to the last entry: stage 4's local commit on base/kit-background-piece is 5a10fd88, not 5ee8a8c7.
- 2026-12-21T06:16Z checked: The JavaScript side and the launcher as elements; kit-react start --app runs an installed app with no file copied by hand.
- 2026-12-21T06:16Z On main: the base system's coordinator merged the branch as f2654580 (the module with the spell checker, the build tools from source, the launcher at /usr/bin/kit-react, D211), with its services brick; the branch and its cache entries are deleted. It reads main's run 50741342183. Stage 4 (the background piece) is ready on a local branch and waits for the session to start our compositor by default (its T301).
- 2026-12-21T07:20Z Main's run 50741342183 at f2654580 (the module, the build tools and the launcher on main) is green on every job, 63.0 min, as read by the OS coordinator; the lab tag moved to it. Stage 4 (base/kit-background-piece, 5a10fd88) still waits on T301.
- 2026-12-21T07:20Z From the base system's coordinator, 2026-12-21: main's run 50741342183 at f2654580 (the launcher and the build tools) is green on every job, 63 minutes; the lab tag moved to it.
- 2026-12-21T08:04Z Stage 4: main (bd70f9ac, T301) merged into base/kit-background-piece as 3032313d. The framework's pin does not move.
  - With T301, G6 became anvil's test, so the background's check moved into G3 (ours, the default).
  - The files under os/ were sent to the OS coordinator; the push follows in a few minutes unless they object.
- 2026-12-21T08:06Z Stage 4 pushed: base/kit-background-piece at 4a05dc52, base run 50756805729, with a waiter bounded at 150 minutes.
  - For the OS coordinator's reading: kit-react decides a --bundle on its resolved path (links followed, inside the app's resolved folder).
  - G5 follows the background across a kill: new check (h), one process before and one new one after, the new compositor's child. After the third death and after a stop it finds no background process and nothing in the compositor's cgroup.
  - base.yml carries the branch line until the merge.
- 2026-12-21T08:59Z Stage 4's base run 50756805729 at 4a05dc52 (52.2 min): every job passed but accounts O.
  - accounts O's one failure is SV11 [c-job], the same line that fails main's run 50756343822 at bd70f9ac, so not this branch.
  - G3 passed: the background drawn by ours, corners exactly 3d4a5c and 8a6a52, picture G3-background.png in the graphics report. A stop leaves no background and an empty compositor cgroup.
  - G5 passed with (h): one background before the kill and one new one after, each ours' child. After the start limit, no background and an empty cgroup.
  - Reported to both coordinators as ready to merge.
- 2026-12-21T09:00Z Stage 4 read by the coordinator: base run 50756805729 on 4a05dc52 (21 of 23; the one failing job, accounts O, fails the same SV11 line on main's own run, the base system's T311), and the picture G3-background.png from the run's graphics report opened: the gradient drawn by our background piece in our compositor on the image, the pointer over it, nothing else. Asked the base system's coordinator to merge.
- 2026-12-21T09:01Z Coordinator: stage 4 read under os/ (the element writes the piece's file at build time and checks its command line; kit-react decides 'inside the app's folder' on the resolved path; the session test's new checks) and its picture opened: the gradient across the whole screen with the pointer, nothing else. Run 50756805729: every job passed but accounts O, on the known random failure of the services test (T311), which is not this branch's; G3, G5 with the background started again after a kill, and G6 passed. Merged, the branch line taken out
- 2026-12-21T09:01Z Stage 4 is on main at d3345665, merged by the base system's coordinator (branch and cache entries deleted). The pointer drawn on the image is the compositor's stock arrow: ours to change (the compositor's cursors), the image provides none.
- 2026-12-21T09:01Z checked: Checked by the coordinator, merged by the base system's coordinator, on main.
- 2026-12-21T09:02Z Size added to the image by stage 4: 247 bytes for /usr/share/rouge/shell.d/background.shell, plus the launcher wrapper's resolved-path check (/usr/bin/kit-react, from 2207 to 2706 bytes).
  - The aarch64 TEST image's OCI tar is 4,413,911,040 bytes in both stage 4's run (50756805729) and main's at bd70f9ac (50756343822): the change is below the tar's block size.
  - Compressed (zst): 1,761,693,048 against 1,761,967,304 (-274,256), which is compression noise, not content.
  - The background app itself came with stage 3, whose sizes are in this log above.
- 2026-12-21T09:05Z checked: The desktop's background installed as a piece with its generated declaration;
- 2026-12-21T09:05Z done
- 2026-12-22T08:52Z t257-image: the root-workspace pin is named (main at 152a5462, T244 stage 2). Preparing the element changes for the new layout, the resolver, and G7's lower-corner check; no push before the kit coordinator's 'pin: go'.
- 2026-12-22T08:55Z t257-image: the root-workspace pin (152a5462) is prepared on base/kit-root and committed locally, waiting for the kit coordinator's 'pin: go'.
  - The resolver lays out the workspace from the repository's root and takes one trailing /*. Its 7 unit tests pass, and 9 fail against the old resolver.
  - The three elements run it on the root.
  - The lock's 127 outside packages are unchanged, so the npm sources stand.
  - G7 judges a framed window's lower corners against 18.
- 2026-12-22T09:03Z t257-image: base/kit-root pushed (794ab75d, the root-workspace pin 152a5462) on the kit coordinator's 'pin: go'. Full run 51017273529, no job named.
- 2026-12-22T09:51Z t257-image: paused at the owner's request (09:51Z): nothing local runs; only the wait on GitHub run 51017273529 continues.
- 2026-12-22T10:08Z t257-image: run 51017273529 (pin 152a5462) was red on G7's new corner check only. The test was at fault: the window opened with --title-bar hidden has no frame of ours.
  - Fixed in b668f3b9: the session's demo is closed, and a framed demo is opened and kept.
  - Full run 51029963631.
  - The resolver's unit test runs in both lint jobs, about 0.3 to 0.6 s.
- 2026-12-22T10:44Z t257-image: run 51029963631 on base/kit-root (pin 152a5462, the root workspace) is green, every job. Ready for the OS coordinator's merge.
  - G7 passes every check: the lower corners read 18.25 and 18.0 against 18, and the console switch passes.
- 2026-12-22T10:45Z t257-image: base/kit-root merged to main as 2d1085a0 by the OS coordinator (desktop at 152a5462; the npm workspace at the root). Main's run is 51037532333.
- 2026-12-22T10:47Z t257-image: build/t257/ cleaned on the kit coordinator's word: 5.2 GB deleted. Only the last run's report remains (run-51029963631, 7 MB), kept until the lab machine's look at the corners is logged.
- 2026-12-22T11:10Z t257-image: the owner's pause is lifted (11:10Z). Nothing of mine was waiting on it. Next: the next desktop pin on the kit coordinator's 'pin: go'.
- 2026-12-22T12:39Z The five elements pinned to 3f53d06b on base/kit-hold; full run 51059433370.
- 2026-12-22T12:44Z For the pin that brings T343 (OS coordinator, #1945): the element that installs the framework's native module installs each word list's NOTICE as /usr/share/licenses/<that element>/data/<set>/NOTICE, in the same commit, said in the message to the OS coordinator.
  - 3f53d06b does not bring T343 (no NOTICE file in the tree yet), so nothing for this pin.
- 2026-12-22T13:25Z T343's autocorrect is on main as 21acae15 (kit coordinator, #1995).
  - For the first pin that includes it: kit/crates/autocorrect/data/NOTICE goes under /usr/share/licenses/<element>/data/<set>/NOTICE, in the commit that moves the pin.
  - tests/data/NOTICE is build-time only and does not ship.
  - No pin is asked for today.
- 2026-12-22T15:02Z Pin 3f53d06b on main as 65d8a8a5. Next pin: autocorrect's data NOTICE under /usr/share/licenses/<element>/data/<set>/NOTICE.
- 2026-12-22T18:06Z For the pin after 3f948386 (kit coordinator, #2703): its workspace holds apps/files and the material's renamed tokens.
  - Before that push: compare the npm lock's outside packages against today's 127 and the offline inputs, and tell the kit and apps coordinators the difference.
  - Files goes into the image only on the apps coordinator's word (T519), from their packaging list.
- 2026-12-22T18:18Z A commit that is green on main could not be pinned by the image, for the second time: the image's package resolver refuses a folder under apps/ with no package file, which npm and kit's checks skip, and the Files merge added such a folder for Settings' tests. The apps coordinator fixed the tree (kit/t559-files-image). The coordinator asked for a guard: kit's own checks run the image's resolver on a clean copy of the workspace, so such a tree is red on its branch. Given to the spell agent, since the image's agent did not answer; both land on one run.
- 2026-12-22T18:20Z The kit coordinator asked the spell-check agent for a guard, on branch kit/t257-resolver-guard (from kit/t559-files-image), now at 3bb6b898 [skip ci]. It makes 'green on main' mean 'the image's resolver accepts the tree'.
  - kit/tests/ci/image-resolver.sh [REV]: git archive of REV into a temp folder, a stand-in tools folder with one package.json per outside package in package-lock.json, then that tree's own os/files/kit-launcher/node-modules.mjs run on it. It prints PASS, or FAIL with the resolver's message. If the file is missing or its usage line changes, it says so by name (the OS coordinator's request).
  - It runs as the stage image-resolver in the unit suite, beside cargo-lock. The OS coordinator agreed to the shape.
  - Which job runs it: the unit-pictures test job, on both architectures, after the build. On a branch, the build runs when the plan finds a changed file under the workflow's paths: kit/ (not its prose), apps/ (not *.md), the root package.json and package-lock.json, tools/task, the workflow, and the two compositor protocols. So a change under apps/ alone starts it; a change to os/ alone does not.
  - The remote check (red on main, green on the branch) is waiting for a slot.
- 2026-12-22T18:25Z The guard proven on the remote machine (run 20261222-182024-0ee0), head 3bb6b898; docs at 4a3a1149, all [skip ci].
  - On the branch: PASS image-resolver: os/files/kit-launcher/node-modules.mjs accepts HEAD's tree (344 ms). That is 21 of the workspace's packages linked and 125 from the stand-in.
  - On origin/main (ac2210f5): FAIL image-resolver: os/files/kit-launcher/node-modules.mjs refuses FETCH_HEAD's tree: workspace apps/settings: no package.json (171 ms).
  - kit/docs/ci.md: the stage in the unit row of the checks' table, with its time and why it exists.
  - No workflow run yet: the kit coordinator gives one for the fix and the guard together.
- 2026-12-22T18:25Z The guard is written (kit/t257-resolver-guard): a stage of kit's unit suite copies the commit's tree clean, builds a stand-in for the build tools from the lock, and runs the image's own resolver on it. On the remote machine it fails on main's tree with the resolver's message (apps/settings has no package file) and passes with the apps coordinator's fix, in 0.2 to 0.4 s. It names the resolver's file if it moves or its arguments change, as the OS coordinator asked. Its one workflow run is given.
- 2026-12-22T18:27Z Main merged into the guard branch (no conflicts); the one run for the fix and the guard together: run 51135823742 on 97f60cb7, [x86_64-now].
  - The lock's 127 outside paths are 125 top-level packages and 2 nested copies of @oxc-project/types 0.161.0 (under rolldown and @rolldown/binding-wasm32-wasi). The stand-in holds the 125, as the resolver links only the tools folder's top level.
- 2026-12-22T18:32Z Its run was cancelled while it waited in the queue (about 20 jobs at once for the whole repository, eight runs waiting). It is checked with three other landings in one run on a combined branch (kit/train-1222a, run 51137026675), which the coordinator reads and lands from.
- 2026-12-22T18:32Z The kit coordinator cancelled run 51135823742 and put the guard with the apps' fix (97f60cb7) on one train, kit/train-1222a (run 51137026675), which they read and land from themselves. Nothing more to push from the guard branch.
- 2026-12-22T18:53Z The image's agent has written nothing since about 18:06Z and reads no message; no command of its own is running. Nothing waits on it now: its pin's commit rides the OS coordinator's integration branch unchanged, and the resolver guard went to another agent. If the combined image run fails in something of the desktop's and it is still silent, the coordinator puts another agent on the branch.
- 2026-12-22T19:09Z The resolver guard landed on main as ecfa615d with the apps side's fix: PASS image-resolver on both architectures in the combined run (about 0.2 s).
- 2026-12-22T19:09Z The resolver guard landed on main as ecfa615d (the kit coordinator, from the combined run 51137026675). Nothing of the spell-check agent's part remains.
- 2026-12-22T23:31Z The menu bar pin (cee5fa24) runs inside the OS coordinator's integration branch base/next; base/kit-menubar is not pushed.
  - The Files pin goes to the OS coordinator's agent (base/files); none of mine.
  - The resolver guard in kit's lock check went to another agent (kit/t257-resolver-guard): red on main's tree with apps/settings, green with the apps fix.
- 2026-12-23T01:07Z The coordinator, 2026-12-23: the base system's combined image run on the desktop pin cee5fa24 (x86_64, software rendering) passed its desktop lines but two of 26 in one step: a misspelled word typed in Messages' draft was not marked. The coordinator's reading, sent to the OS coordinator: autocorrect landed between the two pins (T343), the draft is a text area and now corrects 'wrnog' to 'wrong' when the word ends, so no mark is left; the check's premise changed, not the keyboard's focus. To be confirmed by the next run, which prints the field's value and the focus. The other 24 pass, the bar's among them (its surface black to row 28, ready 1.1 s after start, all four shell processes in).

## Result

The framework is on the TEST and dev images: the native module, the JavaScript side and the launcher as elements, and the desktop's background installed as a piece that our compositor starts.

On main at d3345665 (stages 2 and 3 at f2654580), merged by the base system's coordinator.

Checked by the coordinator: stage 4's run 50756805729 read (every job its change touches passed; the one failing job fails the same line on main, T311), and the picture taken in the run's VM opened: our background drawn in our compositor, nothing copied by hand.

Size added by stage 4: a few hundred bytes (the piece's file and the launcher's path check); the module is 45.4 MB on x86_64.

What follows is T299: the play set and the painter on the image, then a look at it booted in a VM.
