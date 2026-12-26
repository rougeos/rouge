# 29 — Image layers: updates that download only what changed

**Status: decided by the owner (D141): our own tool, layerkeep, stateless in its first version. Built on `base/layers`, on `main` since 2026-12-15; measured in CI and QEMU, not yet on hardware.** Written by a delegated agent. Sections 1 to 10 are the comparison written before the choice, kept as the record of what was considered; section 10's recommendation (element groups, approach B) was not taken. The owner chose a tool of our own inspired by chunkah (D141), first with memory of the previous image, then, the same day, without it. Section 11 is the tool's design; section 12 sealing as built; sections 13 and 14 the measurements and the failure-path test; section 15 what is verified, inferred and not done; section 16 the edits proposed to other specs and the tracker. Choices made by the agent on the owner's behalf are marked **[agent's choice]**.

Tracker: Q107 (image size and update size), D141.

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

**No longer a requirement** (owner, 2026-12-15, recorded in D141): that the Nvidia image share every layer but one with the base image is a build optimisation, and BuildStream's element cache already shares the builds. Kept as the record of the analysis.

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

## 10. Recommendation (a proposal, not taken)

Superseded by D141: the owner chose a tool of our own, inspired by chunkah (section 11). What follows is the proposal as it was written.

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

## 11. layerkeep: the tool as built

`os/layerkeep`, Rust, about 1,000 lines, three crates from crates.io (`serde_json`, `sha2` and what they pull in; 22 packages in `Cargo.lock`), built as a pinned BuildStream element (`rouge/layerkeep.bst`, every crate pinned by checksum, as `rouge/accounts.bst`). It is standalone: it reads an OCI layout, an ownership file and a parameter file, and could be published on its own. It does two jobs:

- `layerkeep cut`, in the image elements (`os/include/oci-image.yml`), after `build-oci` and `normalize-layers.py`: replaces the one layer by layers.
- `layerkeep reseal`, in `os/tools/seal-image`: writes the sealed image back layer by layer (section 12).

### 11.1 Inputs and output

- **The root tree:** the one layer `build-oci` writes, normalised as before (spec 08 section 6.1). It carries the owners, modes, times and file capabilities that bootc will see, which a staged directory in the BuildStream sandbox does not **[agent's choice]**.
- **Who installed each file:** `owners.json`, written by the BuildStream element plugin `file-owners` (`os/plugins/file-owners.py`, about 90 lines; elements `oci/owners.bst` and `oci/test/owners.bst`). It stages every element of the image's stack, each in its own directory, and lists each file, symlink and special file with its element (`freedesktop-sdk:components/mesa.bst`, `rouge:rouge/accounts.bst`) and what the element installed: the content digest (read from BuildStream's content store, nothing is hashed) or the link target. When two elements install one path, the later in staging order wins, as in the compose. The plugin knows nothing of layerkeep; the file could feed any other cutter. The idea is Dakota's (section 4.4); the plugin is written anew. No extended attributes are written anywhere: layerkeep reads the file directly.
- **Fixed parameters:** `os/files/oci/layers/config.json` (section 11.3).
- **Output:** the layers, replacing the one layer in the layout; a plan (each layer's id, class and components), written beside the layout (`layerkeep/plan.json`, with a report) and into the manifest as annotations on each layer (`dev.layerkeep.layer`, `.tier`, `.components`), so that any published image says how it was cut.

The output is a function of these inputs only. There is no previous plan (D141, refined): no pinned plan file in the repository, no release step, nothing read from a registry.

### 11.2 Components

A component is what one owner put in the image:

1. **An element's files**, when their content in the image is what the element installed.
2. **Generated files:** files no element installed, or whose content differs from what their element installed (rewritten by an integration command: the ld.so cache, users and groups, compiled schemas and caches). Grouped by directory, three levels deep: `gen:etc`, `gen:usr/lib/modules` (the `depmod` indexes, whatever the kernel version), `gen:usr/share/glib-2.0`. Directories with nothing but directories under them are one component, `gen:empty-directories`.
3. **Parts of a very large component:** a component of 256 MiB or more is cut by directory, four levels deep (`linux-firmware.bst#usr/lib/firmware/intel`), so that a firmware update fetches the vendors that changed, not 1 GB. The rule depends on the component's own size only **[agent's choice]**.

Hardlinks go with their target. Directories are not owned: each layer gets, with its original header, every directory above anything it holds.

### 11.3 Placement rules, and why they are stable

Each component goes to a layer by rules that depend only on the component itself and on the fixed parameters:

- **Class**, from the component's name, by the longest matching prefix: `firmware` (linux-firmware, sof-firmware), `kernel` (our kernel, or freedesktop-sdk's), `base` (every other freedesktop-sdk element), `rouge` (our elements), `generated`. This is chunkah's grouping by how often things change, but known rather than estimated: our elements change with almost every commit, the kernel with its own changes, freedesktop-sdk elements with a release, generated files with anything. The order of classes in the config is the layer order, from the one that changes least.
- **Size:** a component of 16 MiB or more gets a layer of its own (chunkah's large components, with a fixed threshold instead of median plus 1.5 MAD).
- **Name:** any other component goes to one of its class's bins, `hash(name) mod bins`, with a fixed number of bins per class (firmware 4, base 40, kernel 2, rouge 8, generated 8). chunkah derives its bin counts from the tier sizes; this does not.

So one component changing, appearing or going away cannot move another: each component's layer depends on its own name and size, never on the rest of the image. **[agent's choice]** The one global rule: the budget of 110 layers (100 until the merge of Nvidia's elements, spec 28 section 8.2). If more components pass the 16 MiB threshold than there are layers left after the bins (110 - 62 = 48), the smallest of them share bins; the report lists them (`big_but_shared`), and the parameters should then be raised. Bins left empty are not written.

What a component that grows past the threshold costs: it moves to a layer of its own once, and its old bin changes once; both would be fetched anyway since the component changed.

### 11.4 The budget, and the limits that bound it

**[agent's choice]** 110 layers from the cut, plus the seal layer (section 12): 111. It was 100 until the TEST image, with Nvidia's two elements, had 39 large components for 38 places; raised to 110 at that merge, from that measurement (spec 28 section 8.2). Universal Blue uses 120 to 128. The bounds:

- **Sealing mounts the image with podman** (overlayfs). containers-storage's overlay driver refuses more than 500 lower layers (`maxDepth = 500` in `drivers/overlay/overlay.go`, read on its main branch); Docker's overlay2 driver refuses more than 128 (`maxDepth = 128`, moby `daemon/graphdriver/overlay2/overlay.go`), which is where Universal Blue's 120 to 128 comes from. 111 stays under both, so the image also runs under Docker.
- **bootc's composefs backend** has no layer limit of its own: it imports each layer into its repository and builds one composefs image.
- **Registries:** the OCI distribution specification sets no layer limit; GHCR has none documented.
- **Per-layer cost:** each layer is one request and a few hundred bytes of manifest; 100 layers make a manifest of about 60 KB with the plan annotations.

The measured layer count and sizes are in section 13.

### 11.5 Keeping the merged tree

The rules of section 8 hold by construction: entries are copied with their original header blocks, byte for byte (PAX records, owners, times and capabilities included); each file is in exactly one layer; a hardlink is in its target's layer, after it; a directory's header is copied into every layer that needs it, before what it holds; every layer ends with the end-of-archive marker. The sealing step's digest check proves it on every build (section 12).

### 11.6 Adding a previous plan later

Not built (D141). What it would take: one function next to `plan::fresh`, taking the previous plan (the parser, `plan::parse_plan`, is there), keeping every component where it was and placing only new ones; and a decision on where the previous plan comes from. To keep builds reproducible it must be a pinned input (a file in the repository, or the plan annotations of a pinned published image), updated by a step that commits the plan the last published build emitted; a stale plan must be handled deterministically (new components placed by the rules above, removed ones dropped). Prior art: rpm-ostree's chunked builds read the previous image's layer annotations and append new packages to a reserved last layer (ostree-ext `chunking.rs`, `basic_packing_with_prior_build`); hhd-dev/rechunk did the same with its own plan; chunkah has an open request for it (coreos/chunkah#39), where its author notes that clients do not all hold the same previous build, so optimising for one previous build can cost new clients.

### 11.7 What was taken from chunkah, and its licence

chunkah is MIT OR Apache-2.0; ours is MIT (D122). No code was taken. Ideas taken, and credited in `os/layerkeep/src/plan.rs`: large components alone in a layer; grouping by how often things change. Not taken: its statistics over the whole image (median and MAD of sizes, mean and standard deviation of stability, bin counts from tier sizes), which are what can move one component when another changes; its extended-attribute input.

## 12. Sealing, as built

`os/tools/seal-image` changes only at the end. Before, it committed the mounted, sealed root with `podman commit`, which put every signed module, the UKI and the signed systemd-boot into one new layer over the unsigned image. Now, while the root is still mounted:

1. `podman diff` lists what sealing changed: the modules (C), `vmlinuz` and `initramfs.img` (D), and what it added (A): the UKI under `/boot/EFI/Linux`, `systemd-boot*.efi.signed`, and, in the update tests only, the stamp.
2. `podman image save --uncompressed --format oci-dir` writes the unsigned image as a layout.
3. `layerkeep reseal` rewrites only the layers that hold a changed or deleted file: a changed file gets its new content under its original header (only the size changes; layerkeep refuses any other change of metadata, and any change to a directory's metadata); a deleted file is left out (no whiteout is needed, since no other layer holds it). Every other layer is kept as it is, blob for blob. Everything added goes into one top layer, `seal`, with times no later than the image's own (`SOURCE_DATE_EPOCH`, from `os-release`), so that it is the same for the same inputs. `/boot`'s own time is put back after the UKI is installed, as the other directory times already were.
4. The layout is pulled into container storage as the sealed image, and the existing check runs unchanged: the composefs digest bootc computes from the image as imported must equal the one signed into the UKI.
5. `seal-summary.txt` gains a `layers=` line with every layer's digest, so the integrity workflow's determinism check (two sealings of one image) and the repro workflow's comparison of two builds now cover the layers too.

The signed modules are deterministic for one kernel and one key (spec 08 section 11), so the kernel's layer is the same from build to build until the kernel or the key changes. The UKI (about 66 MB on x86_64, already compressed) is the floor of every update.

## 13. Measurements

### 13.1 The tools

- `os/tests/oci-registry.py`: a read-only registry serving one OCI layout. It logs the bytes of every blob it sends.
- `os/tests/make-variant.py`: makes a test image by rewriting only the layer that holds a changed file. A rebuild with that change gives the same result when the build is deterministic.
- `os/tests/updates.py` and `.github/workflows/updates.yml` (called by `base.yml` after every build on `main`, and on `base/layers` while it was built, or run by hand against an earlier base run):
  - They boot the installed TEST image under QEMU with Secure Boot (test keys) and swtpm.
  - **M tests:** one `bootc switch` through the registry. They record bytes received by the VM's network card, bytes per blob from the registry, the time, and then a restart into the new image.
  - **F tests:** run `lab/update.sh` against the VM with its rehearsal hooks: SSH through a forwarded port, the console through `LAB_TYPE`, and a power cut through `LAB_POWER_CYCLE`, which kills QEMU and starts it again on the same disk, firmware variables and TPM.
- `os/tests/layer-series.py` and `.github/workflows/layers-series.yml` measured consecutive states. The measurement is finished and both were removed on 2026-12-24 (task T1389); they are in the history, last at commit `ef8d4b4c2`:
  1. The workflow builds the TEST image, still one layer, at a series of commits of `main`, with the file-owners plugin added to each.
  2. It cuts each image with layerkeep and, as a baseline, with stock chunkah v0.7.1 given the same ownership as `user.component` attributes, which is Dakota's way.
  3. For each step it reports the layers and gzip bytes a machine holding the previous image would fetch. It compares this with the changed files alone: every entry whose content or metadata differs, or that is new, in one tar, gzip.

### 13.2 Before layering (baseline)

Updates run [49499230800](https://github.com/rougeos/rouge/actions/runs/49499230800) and [49504235570](https://github.com/rougeos/rouge/actions/runs/49504235570), on the image of main's base run 49465714619: one layer of 2,265 MiB plus the seal layer of 129 MiB, both gzip.

| Update | Fetched (registry) | Received by the VM | Time of `bootc switch` |
| --- | --- | --- | --- |
| One small file of one of our elements | 2,394 MiB (the whole image) | 2,484 MiB | 43 s |
| Module key changed (as after a kernel update) | 129 MiB (the seal layer only) | 134 MiB | 9 s |

The second row is lower than a real kernel update today: here only sealing changed, and sealing puts every signed module and the UKI into its own layer. A real kernel update also changes the unsigned modules and the kernel in the one big layer, so it fetches the whole image: 2,508 MiB on the lab machine (spec 25 section 6.4).

### 13.3 With layerkeep: the image

Base run [49507858291](https://github.com/rougeos/rouge/actions/runs/49507858291) (commit 9aaf518), x86_64, kernel rouge, TEST image:

- `file-owners`: 191,512 files from 458 elements.
- layerkeep: 92 layers and 1,142 components. Of the image's files, 59,021 are as their element installed them, 1,803 were installed by no element, and 621 were changed after install.
- The cut layers total 4,861 MB uncompressed, the same as the one layer.
- The largest layers are:
  - our kernel's modules, 288 MB;
  - linux-firmware's `qcom`, `intel`, `nvidia`, `mellanox` and `mrvl` directories, 283, 155, 115, 107 and 82 MB;
  - Mesa, 204 MB, and LLVM, 202 MB;
  - foomatic-db, 107 MB, and podman, 101 MB.
- The 40 shared freedesktop-sdk bins are 15 to 76 MB each. Our elements: bootc, 40 MB, and the initramfs element, 44 MB, which the seal empties, each alone; three small bins, under 1 MB together.
- Generated files take 8 layers, 14 MB in all.
- Sealing then rewrites 2 layers (2,175 signed modules; `vmlinuz` and `initramfs.img` removed) and adds a top layer of 66 MB: 93 layers in the sealed image.

### 13.4 With layerkeep: updates, in QEMU

Updates run [49515738399](https://github.com/rougeos/rouge/actions/runs/49515738399), on the images of base run 49507858291, built the same way as in 13.2:

| Update | Before (13.2) | With layerkeep | Layers fetched |
| --- | --- | --- | --- |
| One small file of one of our elements (`rouge/bootc-config.bst`) | 2,394 MiB, 43 s | **62.5 MiB**, 4 s | 2 of 93: the seal layer (UKI, 65.5 MB) and the 4.8 KB layer holding the file |
| Module key changed (as after a kernel update) | 129 MiB, 9 s | **129 MiB**, 7 s | 2 of 93: the kernel's layer (69.7 MB) and the seal layer (65.5 MB) |
| The whole image, gzip | 2,394 MiB in 2 layers | 2,267 MiB in 93 layers | |

- **The first row is the gain for our own changes:** 38 times less. What remains is the UKI.
- **The second row is unchanged** because the test changes only what sealing produces. A real kernel update changed, before layering, the one big layer as well: 2,508 MiB on the lab machine. With layerkeep it changes the kernel's layer, the UKI, and the generated `depmod` indexes (a small layer). That is measured, from real builds, in section 13.5.
- **The image is 127 MiB smaller:** the unsigned modules are no longer kept under the signed ones.
- **Sealing is faster:** each sealing took 109 to 116 s, against 153 to 198 s before.
- **The failure path passes again on the layered image** (F-hang and F-noroot, section 14). Staging the bad image fetched 65 MiB instead of 2,484.

### 13.5 Consecutive real states

Series run [49526975292](https://github.com/rougeos/rouge/actions/runs/49526975292).

- **States:** the TEST image (x86_64, kernel rouge) built at seven consecutive commits of `main` (1bd64ce to 4d60724), and at 4d60724 again with freedesktop-sdk one patch release older (26.08.5 instead of 26.08.6).
- **What is measured:** each pair is cut three ways. For each step, the table gives what a machine holding the previous image would fetch: layers fetched, of the total, and gzip MiB.
- **These images are not sealed.** A sealed update also fetches the UKI layer (62.5 MiB), and the kernel's layer when the kernel changes (section 13.4).

| Step | What changed | One layer | layerkeep | stock chunkah | Changed files alone |
| --- | --- | --- | --- | --- | --- |
| 1bd64ce → 7d449cc | `rouge-accounts` | 1/1, 2,124 | 1/92, **0.4** | 1/100, 7.6 | 0.4 |
| 7d449cc → 234d670 | nothing in the image (spec only) | 0/1, 0 | 0/92, 0 | 0/100, 0 | 0 |
| 234d670 → 568e07c | `os-release`, a getty drop-in | 1/1, 2,124 | 2/92, **0.4** | 3/100, 11.1 | < 0.1 |
| 568e07c → 0e067b6 | a getty drop-in | 1/1, 2,124 | 1/92, **0.4** | 1/100, 8.0 | < 0.1 |
| 0e067b6 → 53ebdd0 | kernel option: `vmlinuz` and `config` | 1/1, 2,124 | 1/92, **81.7** | 1/100, 81.8 | 20.2 |
| 53ebdd0 → 4d60724 | a `.link` file | 1/1, 2,124 | 1/92, **0.4** | 1/100, 8.0 | < 0.1 |
| freedesktop-sdk 26.08.5 → 26.08.6 | 274 files, 10 removed | 1/1, 2,124 | 20/92, **354.7** | 21/100, 238.4 | 115.1 |

The whole image, gzip: one layer 2,124 MiB; layerkeep 2,123 MiB; chunkah 2,125 MiB.

**Our own changes.** Every step fetched one layer: `rouge-01`, the 0.8 MB bin holding our small elements. Once `os-release` changed as well, `generated-01` (0.3 MB) came with it. That is 0.4 MiB, against 7.6 to 11 MiB for chunkah, whose bins mix our files with freedesktop-sdk's.

**No other layer moved.** Over the six steps, none of the other layers of the 92 changed: a component moved only when it changed, as the stateless rules intend.

**The kernel change** fetched the kernel's modules directory: one layer of 288 MB, 82 MiB gzip. The change touched only `vmlinuz` and `config`, 20 MiB gzip. Both live in `usr/lib/modules/<version>`, so the layer cannot be smaller unless that directory is cut further.
- A kernel version change touches every module anyway.
- In the sealed image, `vmlinuz` is removed and the modules are signed, so a sealed kernel update fetches this layer and the UKI, about 130 MiB.

**The freedesktop-sdk patch release** is where layerkeep is weakest:
- It fetched 20 layers, 355 MiB. That is three times the changed files (115 MiB) and 1.5 times stock chunkah (238 MiB).
- The release rebuilt elements spread over the base class: systemd, podman, skopeo, ffmpeg, Mesa, gnupg and others. Their small components touched 15 of the 40 base bins of about 50 MB each, and each touched bin is fetched whole.
- The `rouge/initramfs.bst` layer (44 MB) changed too, because it is built from freedesktop-sdk.
- chunkah does better here because it sorts by measured stability and size. That is the global statistic D141 set aside: it is what makes chunkah fetch 7.6 to 11 MiB for each of our one-file changes above, where layerkeep fetches 0.4.
- Section 13.6 measures how the bump's cost moves with the parameters.

### 13.6 Sensitivity of the freedesktop-sdk bump to the parameters

The bump pair of section 13.5 was cut again locally, from the same two states, with one parameter changed at a time. The budget stays at 100 layers.

| Parameters | Layers | Bump fetch, gzip |
| --- | --- | --- |
| As built: 40 base bins, own layer from 16 MiB | 92 | 355 MiB |
| 20 base bins | 72 | 527 MiB |
| 60 base bins | 93 | 363 MiB |
| Own layer from 8 MiB | 93 | 350 MiB |
| Own layer from 32 MiB | 78 | 420 MiB |
| Changed files alone | | 115 MiB |

- Fewer or larger layers cost more.
- Within the 100-layer budget, more layers do not help much. With 60 bins, the bins take 82 layers, so fewer large components can have a layer of their own and the rest share bins (section 11.3).
- A patch release rebuilds elements spread over the whole base class, so even with this many layers about a fifth of the base is fetched.

What would lower it, none of it built:
- A larger budget. Docker's limit allows up to about 127 layers. The effect is not measured.
- A previous plan, section 11.6. It does not help here directly: the components that changed are the same either way.
- Classes that follow how freedesktop-sdk rebuilds: elements that a patch release usually rebuilds kept apart from those it rarely touches. This needs a list kept by hand or a measured statistic, which is chunkah's approach and D141's open door.
- Deltas, section 5 E: they fetch only changed bytes, whatever the cut.

**[agent's choice]** I kept the parameters as built. They are not tuned to this one bump, and the measured alternatives were worse, or better by about 1 % at most.

## 14. The failure path of `lab/update.sh` (verified in QEMU)

Updates run [49504235570](https://github.com/rougeos/rouge/actions/runs/49504235570), x86_64, Secure Boot on (test keys), TPM by swtpm. Two images that do not boot were made from the installed image A by adding one file each (`make-variant.py`), then sealed:

- **hang:** `init=` points at a script that prints a line and sleeps forever. The machine never answers.
- **noroot:** a kernel option asks for a btrfs subvolume that does not exist (`rootflags=subvol=@missing`). The initrd cannot mount the root.

In both cases `lab/update.sh` ran against the VM with nobody involved. The steps were the same each time:

1. It pulled and staged the image (2,484 MiB in 33 to 34 s).
2. It pinned A's entry as the default and set the new entry as a one-shot.
3. It restarted the machine.

What happened next:

| | hang | noroot |
| --- | --- | --- |
| What the serial console shows | The new UKI boots; "update test: this image hangs on purpose" | The new UKI boots (its command line ends in `rootflags=subvol=@missing`); "Failed to mount Root Partition"; `rd.emergency=reboot` restarts the machine |
| What `update.sh` did | No answer for 300 s: power cut through the plug hook; back after 396 s | Back after 37 s; no power cut |
| Booted after | A: the same composefs digest (`fd6efca8…`), entry `bootc_rouge-0.1-0.conf` (default), nothing staged, Secure Boot on | A, the same |
| `update.sh` result | `== UPDATE FAILED: the machine runs the previous image again; the previous entry stays pinned as default`, exit 1, after 448 s | The same, exit 1, after 87 s |

**Verified:** an update to an image that never boots, or whose initrd fails, leaves the machine on the previous image after one restart or one power cut. The one-shot entry is used once and the pinned default takes over.

**Not covered:**
- An image that boots but fails later. It answers SSH, so `update.sh` reports success.
- A hang in the firmware or boot loader before the one-shot entry is consumed.
- Real hardware. The KVM, plug and firmware of Station01 behave differently from QEMU.

## 15. Verified, inferred, not done

**Verified**

- **How bootc 1.17.6 fetches** (section 2). Read in the source at the pinned versions, and confirmed by measurement: an update fetched only the layers whose digests were new, each one whole (section 13.4).
- **Cutting keeps the composefs digest.**
  - The same digest was obtained for the one-layer image and for the image cut by layerkeep, on aarch64 in the OrbStack machine. Both a cut with no owners and one with ownership by path gave `31a6aaee…`.
  - On every build, sealing checks that the digest signed into the UKI equals the digest of the layered image as bootc imports it. Every sealing in base runs 49507858291 and 49515742064 passed, in the integrity, accounts and updates jobs.
- **Determinism.**
  - Two cuts of one image gave identical layers.
  - Two sealings of one image with one set of keys gave the same `seal-summary.txt`, which now lists all 93 layer digests. This holds locally on aarch64 and in integrity run 49515742064 (`seal-determinism.txt`: "sealing is deterministic").
  - Images A and B of the update test U1 (B adds a stamp file) differ in the top layer only.
- **The integrity suite passes on layered images.** Integrity job of base run [49515742064](https://github.com/rougeos/rouge/actions/runs/49515742064) (commit 3558019): B0, P0, P1, E1, T1 to T8, U1 and U2 all pass; V1 and T10 are recorded. The accounts tests pass as well.
- **A machine installed with `bootc install` already holds the image's layers.** The first update after installation fetched only the new ones (section 13.4).
- **Update sizes in QEMU** (section 13.4), and **the failure path of `lab/update.sh`**, on both the one-layer and the layered image (section 14).
- **Bit-for-bit reproducibility on two runners.** Repro run [49511126437](https://github.com/rougeos/rouge/actions/runs/49511126437) built our elements twice with no cache of our own, on two hosted runners.
  - Both images, cut into layers, came out identical: `oci-image` and `oci-test-image`, 0 differing entries.
  - The two sealings gave identical `seal-summary.txt` files, with all 93 layer digests.
  - Build a first ran past the job's 4-hour limit, while 11 other jobs of this branch were running. Its rerun passed in 2 h 54 min.
- **Churn over real consecutive states** (section 13.5): only the layer holding what changed was fetched at each step.

**Inferred, not shown**

- A sealed kernel update fetches the kernel's layer plus the UKI, about 130 MiB. Inferred: section 13.5 measured the unsigned layer from real builds (82 MiB), and section 13.4 measured the sealed layer and the UKI. A sealed real kernel update was not run.
- bootc's garbage collection keeps the layers of the booted and rollback images, so an update after an update still fetches only what changed. Read in the source; not measured (each update test starts from a fresh install).
- The image still runs under Docker (101 layers, below overlay2's 128). Not tried.

**Not done**

- Nothing on real hardware: the lab machine belongs to another agent. The orchestrator measures it there.
- No previous-plan input (D141).
- No deltas (section 5 E).
- No smaller UKI.
- No aarch64 update test: the update tests run on x86_64 only, as integrity does.
- The product image's update size is not measured separately. It is cut the same way as the TEST image.

## 16. Proposed edits to other specs and the tracker (for the orchestrator)

I have not made these edits. `specs/open-questions.md` and `decisions/` are untouched.

**Spec 08 (base build)**
- **Section 2.1.** The export is no longer one layer. After `build-oci` and `normalize-layers.py`, `layerkeep cut` cuts the layer by file owner, reading `oci/owners.bst` and `oci/test/owners.bst` (the `file-owners` plugin in `os/plugins`). Add `os/layerkeep`, `os/plugins/file-owners.py`, `rouge/layerkeep.bst`, `os/files/oci/layers/config.json` and the test tools of section 13.1 to the table of tools.
- **Section 5.** Layers: 92 from the cut, 93 sealed (was 1 and 2).
- **Section 6.1.** The end-of-archive workaround still runs. Every layer layerkeep writes ends with the marker.
- **Section 7.1.** Replace step 5's `podman commit` with section 12's steps. Add that `seal-summary.txt` lists the layer digests.
- **Section 11.** Layers are now covered by the determinism checks. Proposed: add `rouge/layerkeep.bst` and `oci/owners.bst` to the repro workflow's `ELEMENTS`. Today they are covered only through the images they produce.
- **Section 4.** The cache key `FDSDK_KEY` leaves our local plugin declaration out of `project.conf`'s hash. Note that `base.yml` computes it that way.

**Spec 25 (hardware lab), section 6**
- `lab/update.sh` was exercised against images that do not boot, in QEMU, and left the machine on the previous image both times (section 14). It needs no change.
- On the lab machine, an update that changes our own elements should now fetch about 65 MB instead of 2,508 MiB. The orchestrator measures this.

**`specs/open-questions.md`**
- **Q107.** Record the measured update sizes (section 13) and D141 as built.
- **New questions for the owner:**
  - Shrink the UKI, the floor of every update (66 MB, two thirds of it the initramfs)?
  - Add a previous-plan input later (section 11.6), and where the plan would live?
  - Add oci-delta (section 5 E), and when?
  - Are the parameters right? 100 layers; 16 MiB for a component to get its own layer; 256 MiB to cut a component by directory; bins per class.
  - Is a freedesktop-sdk patch release costing about 355 MiB plus the UKI acceptable? The changed files alone are 115 MiB; stock chunkah fetches 238 MiB. Or should we add a measured statistic or a hand-kept list of elements that patch releases usually rebuild (section 13.6)?
- **D141.** Its record says the tool "does not exist yet and nothing has been measured". Refine it with "built; measured in section 13".

**`specs/README.md`**
- I updated the index line for spec 29 on this branch.

**AGENTS.md pointers (optional)**
- Pushing to a branch whose `base` run is in progress cancels that run, tests included. Wait for the run to finish before pushing changes under `os/`. This happened once here.

