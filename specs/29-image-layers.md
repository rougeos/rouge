# 29 — Image layers: updates that download only what changed

**Status: comparison written 2026-12-15, nothing chosen.** Written by a delegated agent on the `base/layers` branch. At the owner's request the approaches are compared before any is built (sections 1 to 9); section 10 is a recommendation and is only a **proposal**. Nothing in the image build has changed. The update tests that do not depend on the choice (the registry harness and the failure path of `lab/update.sh`) are built and reported in section 11. Nothing here changes a decision.

Tracker: Q107 (image size and update size).

## 1. The problem

The bootc image is exported as one layer (`build-oci`, spec 08 section 2.1), and sealing (spec 08 section 7.1) adds a second one with `podman commit`. On the lab machine every update downloaded the whole image, 2,508 MiB, whether it changed one configuration file or the kernel (spec 25 section 6.4). The goal: an update fetches only what changed, without losing reproducibility, the sealed composefs digest, or the variant design the owner has in mind (section 9).

What is in the image, measured on the unsigned aarch64 TEST image of base run [49465714619](https://github.com/rougeos/rouge/actions/runs/49465714619) (main, commit 59cf9c7). The single layer was cut by path into groups, each written as its own tar and compressed with `gzip -6` (what `skopeo` and `podman push` use by default). Throwaway script, not in the repository.

| Group (by path) | Entries | Files, MB | gzip, MB |
| --- | --- | --- | --- |
| firmware, `/usr/lib/firmware` | 8,991 | 1,050 | 1,008 |
| everything else from freedesktop-sdk | 41,774 | 1,783 | 635 |
| of which Mesa and LLVM, `/usr/lib/<triplet>/GL` | | 461 | (not split out) |
| compiled locales, `/usr/lib/locale` | 7,001 | 1,018 | 233 |
| translations, `/usr/share/locale` | 5,555 | 647 | 174 |
| kernel modules, `/usr/lib/modules/<v>` without the two below | 5,847 | 364 | 89 |
| `vmlinuz` and `initramfs.img` (unsigned; replaced by the UKI when sealing) | 2 | 123 | 123 |
| our own elements' files (approximate, by path) | 50 | 33 | 14 |
| `/etc` | 1,311 | 4 | 1.5 |
| **Total** | 70,531 | 5,022 | 2,277 |

Firmware is 44 % of the compressed image and barely compresses. The sealed UKI, which every update carries (section 8), is about 66 MB on x86_64 (spec 08 section 5: `.linux` 21 MB, `.initrd` 44 MB), already compressed.

## 2. How bootc 1.17.6 fetches an update (read in the source)

Read at bootc tag v1.17.6 (commit b3bf6d2) and the crates it pins: composefs-oci 0.10.0, containers-image-proxy 0.11.2, oci-delta 0.1.1.

- **The unit of reuse is the layer, keyed by its uncompressed digest.** `composefs-oci` `skopeo.rs`, `ensure_layer`: the layer's key is `oci-layer-<diff_id>`; if the repository already has that stream, the layer is skipped ("Skipped" progress event) and nothing is downloaded. Otherwise the whole blob is fetched through the image proxy (skopeo) and split into the content store. So reuse needs the **uncompressed tar to be byte-identical**; the compression and the compressed digest do not matter for reuse.
- **Nothing finer than a layer is fetched from a registry.** `ensure_layer` reads the whole blob (`get_blob`); there is no range request. zstd:chunked layers are accepted and decompressed (bootc's test `switch_zstd_chunked.rs`, issue bootc-dev/bootc#2408) but still fetched whole. Partial pulls exist only in containers-storage's own pull path, which the composefs backend does not use.
- **Deltas exist, as a separate mechanism.** `bootc switch|upgrade --from-delta PATH` (bootc `delta.rs`) applies an *oci-delta* artifact: the target manifest and config, plus tar-diff patches for the layers that changed relative to a named source image, which must already be on the machine; unchanged layers are omitted. `composefs-oci` also recognises a delta artifact when a registry tag resolves to one (`skopeo.rs`, `is_delta_artifact`). The producer is the Go tool from containers/oci-delta. A delta is made per pair (source, target), and bootc's own notes say nothing signs it yet ("Trust model" in `delta.rs`). It is complementary to layers: it shrinks the layers that did change.
- **What is kept between updates.** Garbage collection (`bootc_composefs/gc.rs`) keeps everything reachable from the tagged images, which are the booted and the rollback deployment; their layer streams are kept with them. Inferred from the source; the measurement harness (section 11) checks it on a VM.
- **How layers merge into the tree bootc verifies.** `composefs-oci` `design.rs`: for a directory present in several layers, the metadata of the most-derived layer wins; hardlinks are kept as real shared inodes; times are whole seconds; only `security.capability` is kept among extended attributes (others, `user.*` included, are dropped from the tree); `/boot` and `/sysroot` are emptied for the digest; the root directory takes `/usr`'s metadata.

**Consequence for sealing.** The composefs digest is computed over the merged tree, so cutting the image into layers leaves it unchanged if and only if the merged tree is the same: same bytes, mode, owner, whole-second time and capability for every file; the same hardlink groups; every directory that appears in several layers carrying the same metadata in each; no file left behind by a lower layer. This is checked on every sealing already: `seal-image` refuses an image whose digest as imported differs from the signed one (spec 08 section 7.1, step 6).

## 3. What the build offers

- **freedesktop-sdk's `build-oci`** (26.08.6, `files/oci/oci_builder`): one layer per image entry, written from a directory; with `parent:`, the new layer is the difference between a full root and the parent's layers. It sets every time to `SOURCE_DATE_EPOCH` and adds a `freedesktopsdk.checksum.sha256` record to each file. Dakota found that parent mode writes a whiteout for every parent file missing from each directory the new layer touches, so it cannot add a thin layer, and wrote its own append tool (`scripts/oci_append_layer.py`, Dakota commit 6fa94a3). Multi-layer images with `build-oci` mean one staged root per layer.
- **BuildStream 2.8.2** knows which element installed each file: a plugin can ask any dependency for its file list (`Element.compute_manifest`), which is what Dakota's `chunkah-ownership` plugin does (section 4.4). A `filter` element stages one element's files without its runtime dependencies. A `compose` element records which files its integration commands *added*, but not which ones they *changed*.
- **All times are equal.** Because `build-oci` sets every time to one value, a file rewritten by an integration command (`ldconfig`, `systemd-sysusers`, schema and cache compilers) cannot be told apart by its time. It can be told apart by content: its digest differs from the one in the artifact of the element that installed it.

## 4. What Universal Blue did

### 4.1 hhd-dev/rechunk (Bazzite and Bluefin, 2024 to 2026)

`hhd-dev/rechunk` (README at commit 743c4f6, 2026-10-13) flattens an OSTree-based image, reads the RPM database, groups packages into "meta" packages that update together, and places them in N layers with a heuristic that minimises a year's download cost estimated from RPM changelogs; later runs start from the previous image's plan, stored in its manifest, so that layers move as little as possible. Its own numbers: 90 % smaller downloads for back-to-back builds (100 to 300 MB, mostly the RPM database), 40 % for weekly updates. It needs OSTree and an RPM database, and it is **deprecated**: its README now points to chunkah, with the warning that chunkah "results in larger updates". Bluefin still runs it as a pinned `legacy-rechunk` image (Bluefin `Justfile`, commit 3ca3349).

### 4.2 rpm-ostree `compose build-chunked-oci`

Groups files by the `user.component` extended attribute (one layer per value), reuses the layers of the previous output, and needs `--bootc` (an OSTree container). `--format-version 2` writes parent directories into every layer, which its documentation says is needed for reproducible builds. Universal Blue's image template keeps it as the "legacy" `ostree-rechunk` recipe (template commit 3f57ac2).

### 4.3 chunkah (now the default in Universal Blue's template)

`coreos/chunkah` v0.7.1 (2026-10-05; source read at 65b5cc8) takes a flat root and writes content-based layers. Its README calls it the generalised successor of `build-chunked-oci`, not tied to RPM or OSTree.

- **Components** come from the RPM or ALPM database, from `user.component` extended attributes, from "bigfiles" (every file over 1 MB is its own component) and, for the rest, one "unclaimed" component.
- **Packing** (`src/packing.rs`): components larger than median + 1.5 × MAD of all component sizes get a layer each (at most 80 % of the budget); the rest are split into three stability tiers by the mean and standard deviation of their stabilities, and within a tier assigned to `hash(name) mod bins`, where the number of bins comes from the tier sizes. There is no memory of the previous build.
- **Determinism:** the output is a function of the input root and `SOURCE_DATE_EPOCH`. File times are clamped to `min(time, clamp)`; nothing else is changed. It keeps every extended attribute except `security.selinux` and `trusted.*`, so `user.component` stays in the published tar.
- Default 64 layers; 120 to 128 suggested for bootable images. Universal Blue's template runs it with `--max-layers 128` (`just rechunk`). Bazzite 45 (announcement of 2026-11-03) credits chunkah, with build reproducibility fixes, for updates "as low as 100MB".

### 4.4 Dakota: Universal Blue's BuildStream image

Dakota (`projectbluefin/dakota`, read at 6fa94a3) is the closest project to ours: BuildStream on gnome-build-meta and freedesktop-sdk, shipped as a bootc image. It does:

1. A local BuildStream plugin, `chunkah-ownership`, records which element installed each file (`compute_manifest`); files no element owns, made by integration, get the component `dakota.integration`.
2. At export, the multi-layer BuildStream image is squashed into one layer with `podman build --squash-all`, which also patches `os-release`.
3. The component names are written onto the files as `user.component` attributes, on a writable overlay with a small C tool, because chunkah's raw system calls bypass freedesktop-sdk's `fakecap` shim (`chunkify` recipe, chunkah issue coreos/chunkah#113).
4. chunkah v0.6.0, pinned by digest, writes at most 120 layers.

Their notes record that chunkah has no file-manifest input yet (coreos/chunkah#113; pull requests #111 and #112 closed unmerged). Their Nvidia image is its own base element, squashed and rechunked on its own (`elements/oci/bluefin-nvidia.bst`, `Justfile`), so nothing makes its layers equal to the default image's layers. Their signed boot files are a separate top layer appended in BuildStream.

### 4.5 What applies to us

- We have no package database: **the BuildStream element is our package**. Ownership has to come from BuildStream, as in Dakota.
- We use the composefs backend, not OSTree. rechunk and `build-chunked-oci` produce OSTree commits, so neither applies. chunkah applies, as it does for Dakota.
- We seal **after** the build, outside BuildStream (spec 08 section 2.1). Any cut decided inside the build is undone by today's sealing, which puts every signed module and the UKI into one new layer. The sealing step must take part in the layering (section 8).

## 5. The approaches

Six ways were considered. Common facts: every approach needs sealing to change (section 8), and every approach keeps the build's output bit for bit reproducible only if its own cut is a pure function of its input.

### A. A few path groups, cut by our own script

- **How:** a script in the image element (replacing `normalize-layers.py`, which it absorbs) splits the one `build-oci` layer into fixed groups by path: firmware, compiled locales, translations, Mesa and LLVM, kernel modules, the rest of freedesktop-sdk, our own files, and generated files. "Our own files" needs a list: a `filter` element per element of ours, staged into the image element.
- **Needs from the build:** the filters, the script, and a table of path rules in the repository.
- **Deterministic:** yes, by construction: tar order follows the original, every directory entry copied from the original.
- **Digest:** unchanged if groups do not overlap and hardlinks stay together. The existing check proves it on every sealing.
- **Expected update sizes (aarch64, gzip, plus the UKI):** our element changes: our layer (about 14 MB) plus the UKI, about 75 MB in all. Kernel: modules (about 90 MB) plus the UKI, about 150 MB. freedesktop-sdk patch release: the 635 MB "rest" layer at least, plus whichever of locales, translations, Mesa and firmware changed: 0.7 to 2.3 GB.
- **Costs:** coarse for freedesktop-sdk updates; the list of our elements must be kept (an element missing from it lands in the rest layer, which is only a size loss).

### B. Element-group layers, cut by our own script (proposed)

- **How:** every file is assigned to the element that installed it, by a small local BuildStream plugin that reads each dependency's file list, as Dakota's does. A table in the repository maps elements to named layers: `firmware` (linux-firmware, sof-firmware), `kernel` (our kernel element), `graphics` (Mesa, LLVM), `locales`, our own elements (`rouge`), and the other ~700 freedesktop-sdk elements spread over a fixed number of layers K by a hash of the element's name (not of sizes or counts). Files rewritten or created by integration commands go to a small `generated` layer, found by content: a file whose digest differs from its element's artifact. The kernel's `modules.*` indexes, made by `depmod`, are generated files too.
- **Needs from the build:** the plugin (one Python file, about the size of Dakota's), the table, and the splitter script. No third-party tool.
- **Deterministic:** yes. A file's layer depends only on the name of the element that installed it and on the table. Adding, removing or resizing an element moves no other element.
- **Digest:** as A.
- **Expected update sizes:** as A for our elements and the kernel. A freedesktop-sdk bump fetches only the layers holding elements whose files changed. How many that is depends on how many elements a patch release rebuilds *with different bytes*; not measured (section 11).
- **Costs:** the plugin and its tests; K to choose (16 to 32); the `generated` layer changes whenever any input of an integration command does.

### C. chunkah with element ownership (Dakota's way)

- **How:** as Dakota: ownership from a plugin, `user.component` attributes written on a mounted copy of the sealed root, chunkah run on it.
- **Needs from the build:** the plugin, a step that writes extended attributes through a real overlay (chunkah bypasses `fakecap`), and chunkah itself. As a BuildStream element that means building it from source with every crate pinned, like bootc; it is not in freedesktop-sdk.
- **Deterministic:** for a given input root, yes (SOURCE_DATE_EPOCH, clamped times). Between two different inputs, layer membership can move: the size thresholds (median and MAD), the stability tiers (mean and standard deviation) and the number of hash bins per tier are all computed from the whole set of components (`packing.rs`). One new large element can change which components share a layer.
- **Digest:** times are clamped to `min(time, clamp)`; with `build-oci` all times already equal one value, so nothing should change, but the digest check is what proves it. The `user.component` attributes stay in the tars but are dropped from the composefs tree (section 2).
- **Expected update sizes:** finer than A or B for freedesktop-sdk bumps, by up to 128 layers; similar for our elements and the kernel, since the UKI dominates.
- **Costs:** a pinned third-party Rust tool to build; the extended-attribute step; packing tuned for RPM distributions; and no guarantee for variants (section 9).

### D. Stacked layers from BuildStream compositions (`build-oci` parent mode)

- **How:** one compose element per layer (for example the freedesktop-sdk base, then the kernel, then our elements), each a full root, each layer the difference from the one below.
- **Deterministic:** yes.
- **Digest:** generated files and deletions show up as overriding copies and whiteouts in the upper layers; the merged tree is the same if the top composition is the same as today's.
- **Expected update sizes:** our elements alone in a top layer: small. But the cut follows how the image is composed, not what changes: a freedesktop-sdk bump rebuilds every layer. And integration outputs (the ld.so cache, users, schemas) land in the top layer.
- **Costs:** one staged root (about 5 GB) per layer in every build; the whiteout problem Dakota found (section 3) for thin layers.

### E. oci-delta (later, on top of any of the above)

Supported by bootc 1.17.6 (section 2). Shrinks the layers that did change, firmware and modules included, with binary patches. Needs a producer (the Go tool) in the release pipeline, one delta per pair of versions a machine may hold, a way for the machine to find the right delta, and trust in it (not built in bootc yet). Worth doing after layers, not instead.

### F. Rejected

- **zstd:chunked**: the composefs backend fetches whole blobs (section 2); no saving.
- **Hashing paths into buckets**: one element's files are spread over `/usr/bin`, `/usr/lib` and `/usr/share`, so one change touches several buckets, and a kernel update touches all of them.
- **rechunk and `build-chunked-oci`**: need OSTree and RPM (section 4.5).

## 6. Sealing and the UKI

Today's sealing (`podman commit`) writes one new layer with every signed module, the signed systemd-boot and the UKI, and keeps the unsigned modules in the layer below. Whatever the cut, sealing must instead:

1. **Rewrite only the layers whose files it changed.** Module signing rewrites the kernel layer; for one kernel and one key, signing is deterministic (spec 08 section 11), so the signed kernel layer is identical from build to build until the kernel or the key changes. `vmlinuz` and `initramfs.img` are removed from it (they go into the UKI), with no whiteout needed since they are not left in a lower layer.
2. **Put the UKI in a small top layer of its own**, with the signed systemd-boot (about 100 KB). The UKI carries the composefs digest, so it differs on every build and between variants. Alone in its layer it never drags anything large with it. It is the floor of every update: about 66 MB on x86_64, already compressed.
3. Keep the existing digest check. It is what proves that the cut did not change the tree.

The other way, splitting the whole sealed root again after signing, also works for A and B, but reads and rewrites the full 5 GB tree on every sealing. Either is deterministic. The first is less work for the same result.

A smaller UKI would shrink every update: the initramfs is two thirds of it. That is a separate question (spec 21).

## 7. How each approach scores

| | A. Path groups | B. Element groups | C. chunkah + ownership | D. Stacked compositions |
| --- | --- | --- | --- | --- |
| Our element changes (aarch64, gzip) | ~75 MB | ~75 MB | ~75 MB | ~75 MB |
| Kernel changes | ~150 MB | ~150 MB | ~150 MB | ~150 MB plus the top layer |
| freedesktop-sdk bump | 0.7 to 2.3 GB | the changed element groups | the changed components, finer | everything |
| Layers | ~9 | ~25 to 40 | up to 128 | 3 to 5 |
| Deterministic for one input | yes | yes | yes | yes |
| Layer membership stable when other elements change | by path, yes | yes, by construction | no (global statistics) | no |
| Variant shares all other layers (section 9) | yes, if generated files are isolated | yes, if generated files are isolated | not guaranteed | yes, but thick layers |
| New tools in the build | script, filters | script, plugin | chunkah from source, plugin, xattr step | compositions |
| Build cost | one pass over the layer | one pass | xattr overlay, chunkah pass | one 5 GB root per layer |

All numbers are estimates from the table in section 1 plus a 66 MB UKI; none is measured end to end yet.

## 8. What the cut must guarantee to keep the digest

For A and B, both written by us, the rules are:

1. Each file goes to exactly one layer.
2. The names of one hardlink group stay in the layer of the first name.
3. A directory entry is written into every layer that holds something under it, copied from the one original entry.
4. Tar order follows the original layer.
5. The tar ends with its end-of-archive marker. This keeps the workaround of spec 08 section 6.1, since the layers are rewritten by Python's `tarfile`.

With those rules the merged tree is the original tree. The digest check at sealing proves it for every image.

## 9. Variants: a base image and an image with one more layer

The owner's likely design is a base image and an Nvidia image that is the same layers plus one, each sealed and signed on its own. The test: two images from one commit, one with an extra element group, share every other layer bit for bit, so a registry stores them once and a machine switching variant downloads only the difference.

What can differ between the two images, besides the extra group's own files:

1. **Generated files.** The integration commands run over the whole root, so the extra elements change their output: the ld.so cache, users and groups, compiled schemas and caches, the hardware database. With Nvidia, also `depmod`'s indexes (`modules.dep`, `modules.alias`, ...), which today sit in the kernel's directory.
2. **The UKI**: always different (section 6).
3. **The kernel layer after signing.** It is the same if the same kernel's modules are signed with the same key: signing is deterministic. Nvidia's modules must go into the Nvidia layer, not the kernel layer.
4. **Directory entries**: all directories carry the same time in our build (`SOURCE_DATE_EPOCH`), so a directory shared by both images has the same entry in both.

How each approach does:

- **A and B: can guarantee it**, provided every generated file, the `depmod` indexes included, goes to the small per-image `generated` layer. Then each other layer's content is a function of the files of the elements mapped to it, which are the same artifacts in both images. B's assignment does not depend on which other elements exist. A's path rules do not either, except that Nvidia's files under shared paths (for example `/usr/lib/<triplet>`) need an ownership rule, which is B's mechanism. The guarantee should not rest on reasoning alone: once built, CI should build the base image and a test variant with one dummy extra element, and fail if any layer other than `generated`, the variant's own and the UKI differs.
- **C (chunkah): cannot guarantee it.** Adding a group changes the global statistics the packing uses (section 5 C), so components can move between layers even though their files are the same. Whether they do for a given pair is a matter of luck and must be measured each time. Dakota's own Nvidia image does not share its layers with the default image by design (section 4.4).
- **D (stacked):** the variant as the base plus one appended layer shares every base layer by construction. Generated files then appear again, changed, in the appended layer, shadowing the lower copies. That is correct for composefs (the most-derived layer wins) and costs only those few files twice. This **append** construction combines with A or B: the variant's layers are the base image's blobs plus one built layer, so sharing is not just tested but structural.
- **The UKI and sealing:** each image is sealed on its own. Its UKI layer is its own; its kernel layer is the base's, unchanged, if the base's modules are signed with the same key; the Nvidia modules are signed in the Nvidia layer. Switching variant downloads the Nvidia layer, the generated layer and the UKI.

## 10. Recommendation (a proposal, not a decision)

**B, element-group layers cut by our own script, with sealing that rewrites only the layers it changes and puts the UKI in a small top layer of its own; variants built as the base image's layers plus appended layers.**

Why:

- It is the only approach that both keeps layer membership stable when other elements change and can guarantee that a variant shares every other layer. chunkah's packing cannot promise either, and the Nvidia design depends on the second.
- It uses what Dakota proved works with BuildStream (ownership from a plugin) without the parts that cost Dakota most: the extended-attribute overlay, and a third-party tool to build from source and pin.
- It is all ours, about the size of today's `normalize-layers.py` plus a plugin, deterministic by construction, and checked by the existing digest check and the repro workflow.
- It does not prevent the later steps: oci-delta on top (E), or chunkah, if its packing someday takes a previous plan or a fixed table.

What it gives up against C: coarser layers for freedesktop-sdk updates (tens of layers, not 128). K can be raised later; a freedesktop-sdk update should be measured first (section 11).

What it leaves open for the owner:

- The number of hash bins K for freedesktop-sdk elements (16 to 32 proposed).
- Whether to do E (deltas) at all, and when.
- Whether to make the UKI smaller (section 6), since it sets the floor of every update.

## 11. Measurements and tests (in progress)

Built on `base/layers`, independent of the choice:

- `os/tests/oci-registry.py`: a read-only registry serving one OCI layout, logging the bytes of every blob it sends.
- `os/tests/make-variant.py`: makes test images by rewriting only the layer that holds a changed file, which is what a rebuild with that change gives when the build is deterministic.
- `os/tests/updates.py` and `.github/workflows/updates.yml`: boots the installed TEST image under QEMU with Secure Boot, and either measures one `bootc switch` through the registry (bytes on the VM's card, bytes per blob, time, then a restart into the new image), or runs `lab/update.sh` against the VM with its rehearsal hooks (SSH through a forwarded port, the console through `LAB_TYPE`, a power cut through `LAB_POWER_CYCLE` that kills QEMU and starts it again on the same disk, firmware variables and TPM).

**Prototype: cutting does not change the digest (verified).** A throwaway script, not in the repository, cut the unsigned aarch64 TEST image of base run 49465714619 by approach A's path rules into 8 layers, following the rules of section 8. bootc computed the same composefs digest for both images as imported into container storage (`bootc container compute-composefs-digest-from-storage`, run in the image itself, rootful podman in the OrbStack machine): `31a6aaee…4556e95e8` for the one-layer image and for the 8-layer image. Two runs of the script gave identical layer digests. The 8 layers, uncompressed: firmware 1,056 MB, compiled locales 1,024, translations 651, Mesa and LLVM 462, the rest 1,384, kernel modules 368, `vmlinuz` and initramfs 123, `/etc` 5. The script took 11 s.

Results of the update tests follow when the first runs finish.
