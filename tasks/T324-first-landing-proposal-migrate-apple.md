---
id: T324
title: First landing proposal: migrate Apple Silicon work into hardware/apple/ (D193)
status: in-progress
owner: coordinator
area: mac
created: 2026-12-21
updated: 2026-12-21T23:52Z
---

## Goal

Prepare the staged migration proposal required by D193 and os-coordinator before landing `hardware/apple/` onto `main`.

Covers three ordered stages:
- Stage A (`base/variant-apple`): `hardware/apple/kernel/` (GPL-2.0, LICENSE + SPDX headers on every file, curated Rev 6g patch stack) wired into `os/elements/variants/apple/kernel.bst` and passing the CI `variant apple (aarch64)` job.
- Stage B (`base/apple-machine-secret`): `hardware/apple/sep/` (`rouge-sep` / `/usr/libexec/rouge/variants/apple/machine-secret`), passing variant-check, MS2 seam test, and both outside reviews (correctness + security).
- Stage C (`base/apple-hardware`): `hardware/apple/audio/profiles/` (Apple chassis profiles decoupled from generic `os/services/audio-dsp/`), `hardware/apple/fprintd/`, and `hardware/apple/hil/` (`rouge-hil` bare-metal regression suite).

Strict D193 boundary: all Apple interface wire specs and clean-room observations stay strictly out of this public repository (destined only for a verified-private `rougeos/wire-specs` repo).

## Done when

- [x] Complete inventory (folders, file counts, sizes) of what moves into hardware/apple/ and what stays out (wire specs to private rougeos/wire-specs, .work, raw observations)
- [x] Every candidate file audited line-by-line confirming zero Apple interface notes, raw observations, secrets, personal details, hostnames, or Apple firmware
- [ ] Staged landing plan with branches, CI job/minute/cache impact, and outside review checkpoints accepted by os-coordinator before any big push

## Log

- 2026-12-21T10:18Z Completed read-only D193 first-landing migration audit and inventory across the Mac repository (HEAD 412eb72).
  - Total moving into hardware/apple/: 91 files (1.55 MiB) across 3 stages, plus hardware/apple/kernel/LICENSE (GPL-2.0-only).
  - Stage A (branch base/variant-apple -> hardware/apple/kernel/, GPL-2.0-only): 33 active Rev 6g Linux patches (893.5 KiB) plus pre-unified base patches/drivers if needed against the pinned upstream aurora-silicon/linux ref; aura bootloader patch stays out for the future boot-pieces seam.
  - Stage B (branch base/apple-machine-secret -> hardware/apple/sep/, MIT): 24-29 files (408.0 KiB, excluding prebuilt musl binary, target/, Arch mkinitcpio, and PAM files); installs only /usr/libexec/rouge/variants/apple/machine-secret and machine-secret.conf.
  - Stage C (branch base/apple-hardware -> hardware/apple/{audio,fprintd,hil}/, MIT): 29 files (280.8 KiB: 11 audio profiles/phase1 configs, 13 fprintd sources/dbus/unit, 5 hil scripts/baselines); Apple audio profiles decouple cleanly from generic os/services/audio-dsp/.
  - Strictly staying OUT (114,033 files, 16.49 GiB): 6 wire-spec docs and 3 observation files (167.3 KiB) -> private rougeos/wire-specs repo only; 5 cleanroom-observer working dirs (562.4 MiB), .work/ builds (14.4 GiB), target/ dirs (419.9 MiB), prebuilt binaries (1.79 MiB), and historical bring-up specs/crates stay out forever.
  - Pre-push cleanups caught by line-by-line audit (zero secrets, serials, hostnames, or Apple firmware found): remove one personal username in a passkey unit test, remove one local home path in rouge-hil.py, strip wire-spec/observation comments in 6 kernel patches (including removing unused MTP_CLK_SLOWDOWN comment block), switch all MIT OR GPL-2.0-only headers outside hardware/apple/kernel/ to strict MIT, prepend GPL-2.0-only SPDX headers to all Stage A patches, align state_dir from keeper/sep to keeper/apple per hardware-variant.md, and update os/tools/ci-keys VARIANT_KERNEL_KEY to hash hardware/apple/kernel/ plus add apple to base.yml variant options.
  - CI impact (manual workflow_dispatch only, 0 extra jobs/cache drift on generic pushes): Stage A +1 ubuntu-24.04-arm job (~60-85 min cold kernel, ~10-15 min warm, +100-150 MB cache own-aarch64-vkernel-apple-*); Stage B +1 warm job (~12-18 min, 0 MB new cache, plus MS2 + both outside reviews); Stage C +1 warm job (~12-18 min, 0 MB new cache, plus both outside reviews for fprintd).
- 2026-12-21T10:18Z checked: Complete inventory (folders, file counts, sizes) of what moves into hardware/apple/ and what stays out (wire specs to private rougeos/wire-specs, .work, raw observations)
- 2026-12-21T10:18Z checked: Every candidate file audited line-by-line confirming zero Apple interface notes, raw observations, secrets, personal details, hostnames, or Apple firmware
- 2026-12-21T10:27Z Measured kernel.org upstream delta for Stage A (per os-coordinator #511) and verified Stage B/C original-work MIT provenance:
  - Upstream public third-party Apple Silicon kernel repo: https://github.com/aurora-silicon/linux (public, not ours; active M1-M5 successor/extension of AsahiLinux/linux), pinned base commit 647e0475e2eb3288e1f893e98978c0a599e8cb07 (based on Linux v7.3.0).
  - Measured delta kernel.org v7.3 -> aurora-silicon/linux 647e0475e2eb: 4,843 files changed, +1,866,434 / -13,487 lines, 74.17 MB uncompressed diff (1,962,984 diff lines; 11.85 MB xz), >12,423 commits.
  - Even slimmed to kernel + DTS only (excluding tools/asahi, tools/aurora-*, tools/testing, Documentation): 3,343 files changed, +1,442,059 / -13,275 lines, 55.32 MB uncompressed diff (8.56 MB xz).
  - Measured delta kernel.org v7.3.8 -> aurora-silicon/linux 647e0475e2eb (without pre-merging v7.3.0..v7.3.8): 9,476 files changed, +1,906,034 / -107,987 lines.
  - Contrast with our own Rouge patches atop aurora-silicon/linux 647e0475e2eb: 45-59 files, 0.97-0.99 MiB total uncompressed (966.7 KiB active Rev 6g stack; 1,011.9 KiB including 14 pre-unified files).
  - Stopping before writing kernel.bst and sending these exact numbers to os-coordinator so they can put the aurora-silicon/linux upstream input vs 55-74 MB vendored-diff question to the owner.
  - License provenance (condition 4): audited every candidate file outside hardware/apple/kernel/ (rouge-sep, rouge-fprintd, rouge-audio/phase1, rouge-audio-dsp, rouge-hil). 100% of files being relicensed from MIT OR GPL-2.0-only to strict MIT are our project's own original work from scratch (zero third-party copyright notices, zero files taken from GPL or third-party sources).
- 2026-12-21T10:31Z Owner approved dedicated rougeos/linux-apple fork of aurora-silicon/linux (rebased periodically as a tracked mac board task):
  - Kernel lives in public GPL-2.0 fork rougeos/linux-apple with our ~1 MiB of Rouge patches as clean commits on top of aurora-silicon/linux.
  - rougeos/rouge stays 100% pure MIT (no hardware/apple/kernel/ GPL folder needed).
  - os/elements/variants/apple/kernel.bst pins github:rougeos/linux-apple.git by immutable commit ref.
  - Preparing local rougeos/linux-apple commits first for os-coordinator pre-push reading before creating/pushing the GitHub fork.
- 2026-12-21T10:55Z OS coordinator: reading 1 of the kernel commits before their first push (39 commits, by a reader that did not write them, every commit's message and diff): not ready. 12 things to fix before any push, held in a local untracked file: comments and test labels that carry notes in six commits, an internal decision number, a stage name, a debug print, a title that does not match its diff, hardware identifiers readable by every program in sysfs, and a base commit that squashes the stable tree's work under one author. No binary file, no Apple copyright notice, no personal detail, no agent attribution; all added files carry a licence line. Nothing is created or pushed; the fixed range comes back for a second reading
- 2026-12-21T10:55Z reading 1: 12 must-fix, list held locally
- 2026-12-21T12:18Z reading 2 requested after fixing all 12 reading-1 items, converting v7.3.9 to a real 2-parent git merge, compile-checking all touched drivers/KUnit targets, and adding the 1-line asahi DRM driver name commit for stock Mesa compatibility
- 2026-12-21T12:24Z reading 2: 2 minor fixes (R1, R3), list held locally
- 2026-12-21T12:26Z OS coordinator: the kernel range is cleared for its first push at f1f019ce (41 commits on the merge of v7.3.9, all signed). Two readings by a reader that wrote none of it, then my own read of the last two changed commits; the findings stay in a local untracked file. The fork is created by the Mac coordinator under the owner's answer on T326 (D195), two refs pushed by name
- 2026-12-21T13:18Z Created and pushed public kernel repository rougeos/linux-apple (D195) and verified directly from GitHub:
  - Repository: https://github.com/rougeos/linux-apple (public, plain repository, issues and wiki off, description: 'Linux for the Mac variant')
  - Default branch: rouge-apple-7.3.9 -> f1f019cef37a1ac71a213a99541a2902682869f0
  - Signed tag: rouge-apple-7.3.9-rev6h -> tag object 576ac10a57528f36bb97fe1fb033c3d5f98edf92 (verified: true) -> commit f1f019cef37a1ac71a213a99541a2902682869f0
  - Base merge commit: a1e89e95e24107143016ce4e4a51088d678d0e43 (real 2-parent merge of v7.3.9 onto aurora-silicon/linux 647e0475e2eb)
  - GitHub verification: 41/41 commits verified, only those two refs exist on the remote.
- 2026-12-21T13:20Z OS coordinator: rougeos/linux-apple read back from GitHub by me: public, not a fork, issues and wiki off, default branch rouge-apple-7.3.9 at f1f019ce, one tag, no other ref.
  - base/variant-apple (897656ca, 19 files, 404 lines added) read by me before its first push. Two changes asked: a header comment in the modprobe file cut down to what the file does, and the udev rules for services not yet in the image moved to the stage that brings those services.
  - Its runs are started by hand (the branch's push starts none). I merge on one hand-started run with the variant and every test, after a measurement that no cache key of the generic build moved
- 2026-12-21T13:28Z Measured BuildStream generic cache-key drift (bst show --deps all oci/image.bst oci/test/image.bst, main c8c89a75 vs base/variant-apple 317ab0cd, kernel=rouge):
  - aarch64: 0 of 802 generic elements moved
  - x86_64: 0 of 808 generic elements moved
  - os/tools/ci-keys: 14/14 generic cache keys byte-for-byte identical on both architectures.
- 2026-12-21T15:29Z OS coordinator: the kernel fork's fix commit 900f007a (five merge resolutions that did not compile with the image's configuration) read by me before its push: clear for the public-repository rule; pushed as a fast-forward with a new tag, the old tag kept.
  - Asked of the Mac coordinator before the merge run: where the built tree came from (the checkout's index and files do not match the commit), and a count of files that the third-party tree does not change and that differ from upstream v7.3.9 after the merge (expected 0)
- 2026-12-21T15:31Z Fast-forward pushed 900f007a9e1bf3d7d9ccecf958e67ed7e3f74f80 and signed tag rouge-apple-7.3.9-rev6i to rougeos/linux-apple, verified directly from GitHub, and completed mechanical v7.3.9 merge audit:
  - GitHub refs: refs/heads/rouge-apple-7.3.9 -> 900f007a9e1bf3d7d9ccecf958e67ed7e3f74f80 (parent f1f019ce, verified: true); refs/tags/rouge-apple-7.3.9-rev6h -> 576ac10a5752 (untouched); refs/tags/rouge-apple-7.3.9-rev6i -> 5674caeb9618 (verified: true) -> 900f007a9e1b.
  - Local bst2 build provenance: compiled from 900f007a9e1b's exact git tree exported on case-sensitive Linux inside rouge-base (not from the APFS working directory of build/linux-apple).
  - Mechanical v7.3.9 merge audit (git ls-tree -r across all 99,696 kernel paths): 94,851 paths untouched by aurora-silicon/linux (647e0475e2eb == v7.3 c03c1a14507d); 0 of 94,851 mismatch upstream v7.3.9 (d88db0afbbce) at merge commit a1e89e95e241, and 0 of 94,851 (excluding our 40 Rouge commits) mismatch upstream v7.3.9 at HEAD 900f007a9e1b.
  - Pushed base/variant-apple e05dc53442f1f1c36a36447e19e3d8819853ea32 (2 files, +13/-3 over 317ab0cd) and triggered manual variant=apple run 50834666387.
- 2026-12-21T16:41Z Re-measured BuildStream generic cache-key drift after adding variant == apple conditional build-depend on variants/apple/config.bst in os/elements/rouge/initramfs.bst (vs branch base c8c89a75, kernel=rouge):
  - aarch64: 0 of 802 generic elements moved
  - x86_64: 0 of 808 generic elements moved
  - Also recorded own-aarch64-vkernel-apple-f78c21f756063298ff69 Actions cache size from run 50834666387: 135.31 MiB.
- 2026-12-21T16:42Z OS coordinator: base/variant-apple at 38fc49c6 read against e05dc534 (6 files, +22/-10): the initramfs element's conditional on the variant's config element, the guide's rows, the built-in nvme_core out of the required list. Accepted.
  - Asked before the merge run: origin/main merged into the branch (43 commits behind, 6 files under os/; no conflict in a trial merge), then variant=apple with every other input at its default
- 2026-12-21T17:11Z OS coordinator: base/variant-apple at 78ed739b read: hid_apple out of the variant's initramfs list (our own rule leaves hid_.* out of every initramfs), then main merged in, nothing of main missing. The merge run is 50854677304 (variant=apple, other inputs at their defaults)
- 2026-12-21T18:21Z Mac coordinator: full default merge CI run 50854677304 on base/variant-apple (78ed739b141b784f3dcad4c06a58b8c7e116eaa6, variant=apple, all other inputs default) passed 25/25 jobs in 66.5 min.
  - variant-check apple: pass (196695 generic -> 196760 variant: same 191464, replaced 5230, generated 1, derived 1, variant 5294).
  - kernel-check: page size 16 KiB, 6923 options set, 0 required option(s) missing, 7.3.9-rouge-apple, VARIANT_ID=test-apple; bootc container lint: 17 passed, 1 skipped.
  - Unsealed initramfs (initramfs-variant.txt + initramfs-files-variant.txt, 88.0 MB stored, 1265 files): 832/832 module deps present, all 11 required modules present; explicit listing confirms usr/lib/modprobe.d/50-rouge-apple.conf (366 B), thunderbolt_apple.ko, phy-apple-atc.ko, dwc3-apple.ko, tps6598x.ko, tps6598x-core.ko, macsmc.ko, macsmc-reboot.ko, macsmc-power.ko, macsmc-hwmon.ko, gpio-macsmc.ko, rtc-macsmc.ko, spi-hid-apple.ko, spi-hid-apple-of.ko.
  - Sealed initramfs (seal-variant.log, UKI 7.3.9-rouge-apple.efi 111.6 MB = .linux 23.0 MB + .initrd 88.4 MB stored, 1264 files, 3027 signed modules, initramfs_sha256=86b59d5e87cfcc0bd30f90d479a0ea8e85f78e3f9f334224345d56e08524b425): rebuilt inside image root with 50-rouge-apple.conf (other: 58 files, modules/drivers/thunderbolt: 2 files), 832/832 module deps present, all 11 required modules present, Apple kargs + lockdown=integrity + module.sig_enforce=1 + composefs digest signed into UKI.
  - Ready for OS coordinator merge of base/variant-apple onto main.
- 2026-12-21T22:31Z OS coordinator: the merge run 50854677304 (base/variant-apple at 78ed739b, variant=apple, other inputs at their defaults) read: 25 jobs passed, 66.5 min; the variant job's checks (variant check, kernel options, both initramfs images, sealing with TEST keys) and every generic job. Main had moved by three commits since, none under os/ or the workflows. Stage A merged into main
- 2026-12-21T22:33Z Mac coordinator: Stage A merged onto main as c44922df (merge run 50854677304, 25/25 green).
  - Stage B prepared on base/variant-apple (kept same branch name to preserve the 0.14 GB own-aarch64-vkernel-apple Actions cache): fast-forwarded to origin/main eb7e7904 and cherry-picked signed Commit 1 696f33cd9aeab2377411b17c44486797b8f79c3c (hardware/apple/sep/, 17 files, 10783 lines, 100% MIT, zero external crates, 28/28 tests pass offline with -D warnings).
  - Unpushed; handed to OS coordinator for pre-push public-repo reading before pushing Commit 1 and adding the BuildStream element (Commit 2).
- 2026-12-21T22:36Z OS coordinator: stage B's first commit (696f33cd, unpushed; 17 files, 10,783 lines under hardware/apple/sep/) not cleared as it is. By its own imports the keeper's program uses four of the crate's ten modules; the others (passkeys, Touch ID, disk encryption through the enclave, a control program) are features nobody has decided and are later stages. Asked: the commit cut to the keeper.
  - Its cryptography is written by hand. Accepted for this stage on three conditions: published test vectors for each primitive kept (SHA-256, HMAC, HKDF, hash-to-curve on P-256), the whole derivation against one fixed answer, and both outside readings asked about it; a fault found there moves the keeper to the published crates
- 2026-12-21T22:46Z Mac coordinator: trimmed Stage B Commit 1 per OS coordinator review (#931) on base/variant-apple (unpushed signed commit 305f2860960bca657d3fca699d67e04f826b58f4 on origin/main eb7e7904).
  - Cut from 17 files / 10,783 lines to 11 files / 3,594 lines strictly covering rouge-machine-secret-apple (machine_secret, crypto, pnon, transport, uapi; zero #[allow(...)] attributes; non-keeper modules deferred to later stages).
  - Added published cryptographic test vectors: NIST FIPS 180-4 SHA-256 (5 vectors), RFC 4231 HMAC-SHA-256 (all 7 cases), RFC 5869 HKDF-SHA-256 (cases 1-3, PRK and OKM), RFC 9380 Appendices K.1/K.2 expand_message_xmd (20 vectors) and J.1.1 P256_XMD:SHA-256_SSWU_RO_ (all 5 messages asserting u[0], u[1], Q0, Q1, P), constant-time compare, plus fixed-label/fixed-secret golden end-to-end derive test; all vectors passed on the first run with zero arithmetic changes.
  - Verified in rouge-base: RUSTFLAGS="-D warnings" cargo test --offline --all-targets (18/18 PASS) and release binary rouge-machine-secret-apple (390 KB stripped). Handed to OS coordinator for pre-push reading.
- 2026-12-21T22:49Z OS coordinator: stage B, the recut keeper commit 305f2860 (unpushed, 11 files, 3,594 lines) read whole. Not cleared for push; seven changes asked
  - The shipped program accepted a mock flag that answers ready on any machine and derives from a seed in the source: test-only code from now, and the element fails if the built binary holds the seed's text
  - clear removed every regular file of the folder named by its environment variable: it becomes the hardware reset only, since the keeper stores nothing
  - The policy-digest query and its constants are never reached by the program: out
  - boot-state must say whether the answer depends on what was booted (our tpm2 keeper prints none): none unless shown otherwise
  - A missing state-folder attribute is broken, not skipped; the two loose fallbacks for finding the driver's folder go; describe's JSON form goes; two small ones
  - Checked by me: the interface numbers and both structs against the public fork's header at 900f007a; the commit's four fixed answers recomputed with a second implementation (Python, standard library): the RFC's first point, the golden point, the v1 point, the golden HKDF output: all match
- 2026-12-21T22:57Z Mac coordinator: recut unpushed Stage B Commit 1 on base/variant-apple (signed commit 5037be2ecc7320224651f07cb15205ba891fa134, same parent origin/main eb7e7904, 10 files / 3,409 lines, -185 lines vs 305f2860) addressing all 7 points from OS coordinator review (#943).
  - 1. Gated --mock CLI flag, MockSepTransport, mock seed strings, P256KeyPair/scalar_mul/ecdh, and test handles behind opt-in Cargo feature mock (tests/e2e.rs required-features = ["mock"]); default release binary (390 KiB) verified with strings to contain 0 mock strings and rejects --mock with exit 2.
  - 2. clear now invokes SEP_KEY_CLEAR only with no filesystem deletion; removed is_kernel_managed_state_file and its comment.
  - 3. Deleted src/pnon.rs and all unreachable pnon_xfer / SepPnonXfer / SEP_PNON_* code and parse_digest_hex.
  - 4. describe always reports boot-state=none (reduced-reason=derive-not-bound-to-boot-state); informational boot-chain-verified treats any unreadable attribute (including advisory) as not verified.
  - 5. check_ready fails closed (exit 2) when diag/state_dir is missing or unreadable; find_diag_dir scans only /sys/bus/platform/drivers/apple_sep/*/diag (no wildcard or debugfs fallback).
  - 6. Removed describe --json; extra args rejected with exit 2.
  - 7. hkdf_expand_sha256 refuses out_len > 255*32 (with unit test); describe default state-dir fallback changed to "unknown".
  - Verified in rouge-base (RUSTFLAGS="-D warnings" cargo test default 17/17 PASS, --features mock 18/18 PASS, release build 390 KiB) and live on bare-metal Apple Silicon hardware (probe -> apple, describe -> boot-state=none, derive -> 32 bytes, --mock & describe --json rejected with exit 2). Returned to OS coordinator for diff reading vs 305f2860.
- 2026-12-21T22:58Z OS coordinator: stage B, the second recut 5037be2e (10 files, 3,409 lines, unpushed) read as its difference from 305f2860: the seven changes are done as asked
  - The mock is behind a cargo feature that is off by default, clear is the hardware reset only, the unreached query is gone, boot-state is none, a missing state-folder attribute is broken, the driver's folder is the only one read (its name matches the public fork's driver)
  - Cleared for push to base/variant-apple, a fast-forward that starts no run
  - Commit 2 (the element and the seam's two files) is read for: default features only, the build failing if the binary holds the mock seed, the contract's install form, the crate's tests run in the build
  - Both outside readings on the crate run before stage B merges
- 2026-12-21T23:07Z Mac coordinator: OS coordinator cleared Stage B Commit 1 (5037be2ecc7320224651f07cb15205ba891fa134); pushed fast-forward to base/variant-apple.
  - Authored, locally verified, and pushed Stage B Commit 2 (5cdfa68e1e8a01af31fbcef4ea7330e36b89862d) to base/variant-apple:
  - os/elements/variants/apple/machine-secret.bst: pins 5037be2e via git_repo, builds strictly offline with default features only (RUSTFLAGS="-D warnings", zero external crates), runs cargo test --frozen --offline --all-targets on the builder architecture during the build, installs 0755 regular file /usr/libexec/rouge/variants/apple/machine-secret (398,920 B) + 49-byte one-line /usr/lib/rouge/variants/apple/machine-secret.conf + MIT LICENSE, and fails the build via grep -aFq if any mock flag or mock seed string appears in the installed binary.
  - Wired into os/elements/variants/apple/stack.bst and added the three paths to os/files/variants/apple/allowed-paths.
  - Verified locally in rouge-base: 0 generic cache-key drift (804/804 aarch64, 806/806 x86_64), variants/apple/kernel.bst key unchanged (06fd88bd), variants/apple/machine-secret.bst built cleanly in BuildStream (17 s), and os/tools/variant-check apple rule 4 passes (196763 files, variant 5297).
  - Notified OS coordinator to start the variant=apple workflow_dispatch run and outside readings.
- 2026-12-21T23:08Z Mac coordinator: proved anti-mock guard in machine-secret.bst fails on a --features mock release binary (stderr: 'machine-secret.bst: forbidden string present in installed binary: --mock', exit 1).
- 2026-12-21T23:18Z OS coordinator: both outside readings of the keeper crate are back (on 5cdfa68e, the same prompt to both, each started from an empty folder with the project's name replaced)
  - The derivation stays as it is: neither found an input for which the shipped arithmetic differs from the standards, and both confirm the mock cannot be reached in the default build
  - What neither did, done by the coordinator: a second implementation (Python, standard library) reproduces the 4 golden values and all 60 published values of RFC 9380 J.1.1, K.1 and K.2 as they stand in the crate's tests
  - Ten fixes ruled before the merge, each with its check first. The one that matters: probe said 'not on this machine' whenever it could not see the chip, read errors included, and a weaker keeper is tried after that answer; it now decides the family first, and on this family answers ready or broken only
  - The others: the wait covers the whole probe; a state-folder variable that is set but invalid is refused; the keeper no longer creates or chmods its folder (a planted link was followed, as root); clear's failure is no longer the code for 'another part does it'; describe refuses instead of guessing; a non-UTF-8 argument is a refusal, not a panic; more wiping and an unbuffered write; five tightenings of the element; the second implementation kept beside the tests
  - Core dumps of keepers are the dispatcher's: T362
- 2026-12-21T23:29Z OS coordinator: main's run on the merge of stage A (50915238670, c44922df) is green, every job, 55.5 minutes; the dev and lab tags moved. The generic images are unchanged by the variant's files, as measured
- 2026-12-21T23:29Z Mac coordinator: Stage B Commit 3 (K1-K8, K10, and U256 precondition docs) committed locally on base/variant-apple on top of 5cdfa68e (unpushed signed commit 75e71953fd1254ba71d5b9e2afcf792ba117d62d, 7 files, +1374/-229).
  - Every fix K1-K8 was written test-first and observed failing against 5cdfa68e before applying the fix; zero derivation/crypto output changes.
  - Verified in rouge-base (RUSTFLAGS="-D warnings", 0 #[allow(...)]): default debug 28/28 PASS, default --release 28/28 PASS, --features mock 30/30 PASS, default release binary 390 KiB passes anti-mock guard, tests/second-implementation.py prints "64 values recomputed, 0 not found" (exit 0).
  - Verified live on bare-metal Apple Silicon hardware: probe -> apple (rc=0), describe -> boot-state=none (rc=0), derive raw fd 1 -> 32 bytes (rc=0), wait>3600 / padded state_dir / symlink state_dir / non-UTF-8 arg all refused with rc=2 and zero panics.
  - Handed unpushed 75e71953 to OS coordinator for pre-push reading before pushing and adding Commit 4 (K9 + K10 element updates).
- 2026-12-21T23:31Z Mac coordinator: amended unpushed Stage B Commit 3 to 97127a1cd3b7b9897b6d5d1d94b124c95495f4b0 (same parent 5cdfa68e, diff vs 75e71953: 3 files +57/-6) adding the two #983 completions: K1 checks <sys_root>/firmware is a directory before treating missing devicetree as NonApple (empty root -> Broken exit 2, firmware/ without devicetree -> Absent exit 1), and K5 returns exit 1 (not 2) for invalid ROUGE_KEEPER_STATE or extra args when verb is clear. Verified debug 28/28, --release 28/28, --features mock 30/30, second-implementation.py 64/64.
- 2026-12-21T23:32Z OS coordinator: stage B's fix commit read before its push, twice: 75e71953 (K1 to K8, K10 and the doc lines, as ruled; the derivation untouched; the second implementation is the reviewed file byte for byte), then its amended form 97127a1c after two completions asked (probe answers 'broken' and not 'not this machine' when the hardware tree is not mounted; for clear, a bad environment or an extra argument exits 1, since 2 means another part does the erase). Cleared for push. Next: the element's commit, one small outside reading of K1, the merge on the variant's run of the final head
- 2026-12-21T23:36Z Mac coordinator: pushed Stage B Commit 3 (97127a1c) and Commit 4 (616513df26727fed238c55b79ec887d3634a9f62) to base/variant-apple. Commit 4 updates variants/apple/machine-secret.bst with K9/K10 (components/grep.bst + components/python3.bst in build-depends, second-implementation.py + debug & --release cargo test --no-default-features, conf from %{libexecdir}, separate file checks, grep rc==1 only pass); verified full local BuildStream build green in 19 s.
- 2026-12-21T23:38Z Mac coordinator: OS coordinator accepted Commit 4 (616513df) as-is; merge CI run 50926758311 (variant=apple) and final K1 outside reading are in flight.
- 2026-12-21T23:41Z OS coordinator: the probe decision's outside readings (both harnesses, the function and its test only) are back
  - neither found a way to 'not this machine' once the device tree was read and names the family
  - ruled, one last round: 'not this machine' needs positive evidence (a root compatible read whole that names another machine), everything unreadable or missing is 'broken'; the family is decided before the arguments are judged; a state attribute not yet readable is retried until the deadline; six test cases added, each seen failing first
  - this replaces the coordinator's own earlier ruling on a missing device tree, which was wrong in direction
  - no further outside reading: the coordinator reads the difference and merges on the variant's run of that head
- 2026-12-21T23:50Z Mac coordinator: committed unpushed Stage B Commit 5 (07cdc71c5b6d69e3c3d4e9ff4df891803ea68d72, L1-L4 final probe polish on top of 616513df, 4 files +698/-168; crypto.rs untouched). All 6 new L4 test targets observed failing on 97127a1c first. Post-fix verified in rouge-base (debug 32/32, --release 32/32, --features mock 35/35, second-implementation.py 64/64) and with the real release binary on both non-Apple DT (orbstack,virt: wait=3601 & bad env -> exit 1) and live bare-metal M1 (apple,j313: ok -> 0, wait=3601 & bad env -> 2). Handed to OS coordinator for pre-push reading.
- 2026-12-21T23:50Z OS coordinator: the last round's commit (07cdc71c, unpushed when read) is as ruled: 'not this machine' only on a device tree read whole that names another machine, the family decided before any argument is judged in the library and in the program, a state attribute not yet readable retried to the deadline, the new tests in place (the one that runs the real binary skips where the host has no device tree, so the build sandbox is not affected). Cleared for push; then the pin's commit, the variant's run on it, and the merge
- 2026-12-21T23:51Z Mac coordinator: pushed Stage B Commit 5 (07cdc71c) and Commit 6 (4cb1236477f8f291ecff660cb01b089dd187a424, pinning variants/apple/machine-secret.bst to 07cdc71c, verified green in local BuildStream build) to base/variant-apple. Handed to OS coordinator for final variant=apple merge CI run.
- 2026-12-21T23:51Z OS coordinator: stage B's final head is 4cb12364 on base/variant-apple (the crate at 07cdc71c, the element pinned to it; both signed, fast-forward pushes). The variant's run on it is 50929317508, started by hand; the merge follows when it is green
- 2026-12-21T23:52Z Mac coordinator: OS coordinator started final Stage B merge CI run 50929317508 on 4cb12364; holding base/variant-apple untouched until merge.
