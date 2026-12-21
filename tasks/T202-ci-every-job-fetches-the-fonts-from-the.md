---
id: T202
title: CI: every job fetches the fonts from the network, and one refusal failed a run on main
status: done
owner: reorganization agent
area: kit
created: 2026-12-18
updated: 2026-12-18T22:49Z
---

## Goal

Main's run 50373841161 failed in five jobs on both architectures with no check run:
- each job's set-up fetches the interface and code fonts from a release page on the network (kit/fonts/fetch.sh),
- one connection was refused ('Failed to connect ... after 26 ms'),
- and curl's plain --retry does not retry a refusal.

First: retry every error (done on main).

Then the real cut:
- the fonts are the same files in every job of every run,
- checked against fixed hashes,
- so they belong in the prepared image the jobs start from (as the packages and the toolchain are since T136),
- keyed on the fetch script,
- and a job should need the network for nothing but its checkout and its artifacts.

Say how many seconds and how many downloads a run spends on fonts today.

## Done when

- [x] A refused connection is retried; a run on main passes with it
- [x] The fonts come with the prepared image; no job fetches them; the time and the downloads saved are measured

## Log

- 2026-12-18T20:13Z started
- 2026-12-18T20:13Z The retry fix is on main as c08ee0e1, committed by the coordinator directly (one line; main's own run is its proof). The failed jobs of run 50373841161 were started again.
  - Read from one failed job's log (unit and pictures, arm64): 'curl: (7) Failed to connect to github.com port 443 after 26 ms', setup failed (exit 7) after 4 s, 0 checks run.
- 2026-12-18T20:19Z The refusals went on: at 20:07Z stage 16's run (50377664762) lost its conformance and unit-and-pictures jobs the same way,
  - and there cargo too could not reach the host (so a job other than the build asks cargo for something over the network: to be found and removed with the fonts), and reorganization stage 8's run 50378011823 failed at 20:04Z.
  - Their agents started the failed jobs again. So for about half an hour the runners could not reliably reach the release host; nothing of ours caused it, and three runs paid for it.
- 2026-12-18T20:39Z assigned: reorganization agent
- 2026-12-18T20:39Z started
- 2026-12-18T20:41Z Measured on main's run 50373351994 (5f53f4d2, green, 12 jobs).
  - Fonts: fetched in 8 jobs a run, every Linux test job (behaviour-1, behaviour-2, conformance, unit-pictures, on both arches); not in the build jobs, the macOS job or the shard guard.
  - Each fetch is 3 downloads, Inter-4.1.zip (33.7 MB), Fira_Code_v6.2.zip (2.5 MB) and the Fira Code licence (4 KB): 24 downloads and about 290 MB a run on main (12 downloads, 145 MB on a kit branch's 4 arm64 test jobs).
  - It takes 0.73 to 1.18 s each (7.2 s a run), so the cost is the dependency on the network, not the time.
  - Cargo: only unit-pictures, in its cargo-test stage ('cargo test -p kit-core -p kit-style-resolve -p kit-macros'; style-conformance's cargo run/test come after and reuse it).
  - That job's /cargo is empty, because the build job's cargo home (756 MB, carried in the renderer artifact) never reaches the test jobs.
  - To load the workspace, cargo first fetches the renderer's git repository (rougeos/rune: 16.4 s arm64, 17.2 s x86_64), then the crates.io index and 25 crates (under 1 s).
  - That is about 17 s a job of network work, and it is what failed at 20:07Z.
- 2026-12-18T20:42Z kit/t202 c8e8e4aa pushed, with no workflow change.
  - Fonts: setup-fedora.sh --install fetches them once into /opt/kit-fonts (fetch.sh takes an output folder now; its hashes are checked; the licence texts go with the fonts). fetch.sh is added to box.sh's tag inputs,
  - so this run has no image and takes the fall-back path, and its box image jobs publish the new tag. suite.sh's setup copies /opt/kit-fonts into kit/fonts/files when it is there, else fetches as before.
  - Cargo: new tests/ci/cargo-offline.sh.
  - The build job packs the git databases, the registry index and the crates (from cargo tree of kit-core/kit-style-resolve/kit-macros, with dev and build deps) into target/cargo-offline.tar.zst;
  - the unit job unpacks it and runs cargo-test and style-conformance with CARGO_NET_OFFLINE=true when the file is there.
  - PROPOSED WORKFLOW CHANGE, not pushed, for the coordinator (and the OS coordinator) first: in kit.yml's build job, add 'kit/target/cargo-offline.tar.zst' to the 'Hand the built files to the test jobs' upload paths (kit-bin-<arch>), so the test jobs receive it under kit/target.
  - Also, optionally, add kit/fonts/fetch.sh to the plan job's x86_64 list, since it is now an input of the image. This run gives the file's size, which decides whether that is acceptable.
- 2026-12-18T20:54Z Cargo, findings.
  - (1) The build job's cargo home does not hold what the unit job needs: run 50384411324's pack stage failed on 'glob v0.3.4' (trybuild's dependencies, dev-only, which the build never downloads), so the file held no crates.
  - (2) The renderer's git database is 232 MB. Cargo offline needs a database that holds the locked commit, but a one-commit copy is enough.
  - Remote run 20261218-205154-78e2: 'git fetch --depth 1' of rev 752c5e70 from the local database gives 107 MB.
  - With it, the registry index and the crates, 'cargo metadata' and 'cargo test --no-run -p kit-core -p kit-style-resolve -p kit-macros' pass with CARGO_NET_OFFLINE=true.
  - The whole file is about 113 MB zstd-compressed (git objects do not compress further).
  - PROPOSAL, for the coordinator before any workflow push: (a) the build job's pack stage gets the missing crates with 'cargo fetch --locked' (offline first; online only when the carried cargo home lacks them, about 1 s against crates.io; a cold build's renderer artifact then carries them).
  - If that fails, the stage does not fail the build;
  - it writes no file, and the unit job falls back to the network as today. (b) kit.yml, build steps:
  - a new upload step after 'Hand the built files', artifact kit-cargo-<arch> = kit/target/cargo-offline.tar.zst (retention 7 days, compression-level 0, if the file exists). (c) kit.yml, test steps:
  - a download step after 'Get the built files', only when matrix.suite == 'unit-pictures', continue-on-error and timeout 5 minutes, into kit/target. (d) Optional:
  - kit/fonts/fetch.sh added to the plan job's x86_64 list, since it is now an input of the image.
  - A separate artifact rather than kit-bin, so that the 7 other test jobs do not download 113 MB they do not use.
  - Expected: the unit job's 17 s fetch from github.com becomes a few seconds' download from the artifact store.
  - Waiting for the coordinator's answer on (b) to (d); meanwhile finishing (a) and the fonts' proof.
- 2026-12-18T20:58Z checked: A refused connection is retried; a run on main passes with it
- 2026-12-18T20:58Z The retry fix is proven on main's run 50379403715 (on c08ee0e1): passed, both architectures.
- 2026-12-18T21:04Z Run 50384411324 on c8e8e4aa passed, all 15 jobs (arm64 and x86_64). That is the image-absent path: no prepared image for the new tag d11954fb8a1bb4fe, so every job installed.
  - The fonts were fetched during the container's set-up ('fonts: 0 s', '1 s'), and the box image jobs published d11954fb8a1bb4fe-<arch>[-rust] with the fonts in /opt/kit-fonts.
  - The coordinator approved the workflow change with a retention of 1 day.
  - Pushed dd8db074: the pack step fetches the missing crates and cuts the git database to the locked commit, the kit-cargo-<arch> upload (1 day, compression 0, only if the file exists), its download in unit-pictures only (continue-on-error, 5 min), fetch.sh in the x86_64 list, and docs/ci.md.
- 2026-12-18T21:11Z Run 50388138758 (dd8db074): both build jobs failed in the cargo-offline stage. cargo tree printed a blank line, which my awk took for a crate named '-', and the stage's exit failed the build.
  - Fixed: only 'name vX' lines are counted, and the pack runs as a process of its own, whose failure leaves no file and exits 0 (checked locally with no rustc on the path: message, exit 0). Pushed.
- 2026-12-18T21:32Z Run 50389262975 (25c2cc9f) passed, all jobs.
  - Every Linux job started from the new prepared image d11954fb8a1bb4fe, and every test job printed 'fonts from the set-up (/opt/kit-fonts)', with no font download.
  - The pack stage failed safely ('kit-macros-0.0.1 is not in the build's cargo home': a path crate marked (proc-macro) got through the filter), so it made no file and no kit-cargo artifact.
  - The unit jobs' download said 'Artifact not found', continued, and cargo fetched as before. That is the proof of the cargo fallback path.
  - Fixed: lines with a source in parentheses are dropped (fef159c8, pushed). Waiting for its run, the offline proof.
- 2026-12-18T21:39Z Owner's decision, D97 (asked 'Can we vendor the fonts in repo to avoid downloading?', answered 'Yes'): the three font files and their license texts are committed under kit/fonts/files, and nothing downloads them.
  - It replaces the fonts-in-the-image part of this task; the cargo part goes on. The agent has the change of plan; the record and the spec line are on main.
- 2026-12-18T21:40Z Change of plan (D97): the fonts are committed. 5400751c is on kit/t202, not yet pushed.
  - It merges origin/main, so that the pictures can be compared with main's.
  - It commits kit/fonts/files: InterVariable.ttf, InterVariable-Italic.ttf, FiraCode-VF.ttf and FiraCode-LICENSE.txt each match the given SHA-256.
  - Inter-LICENSE.txt is byte-identical to LICENSE.txt in Inter-4.1.zip: the archive was downloaded into the gitignored build/ and matched the pin in fetch.sh (9883fdd4...), and its LICENSE.txt hashes 262481e8.... It adds kit/fonts/README.md and a root .gitattributes with '*.ttf binary'.
  - It removes fetch.sh and its .gitignore rule, the font step in the CI setup, the .complete/fetch blocks in build-mac and guest-build.sh, and lib.sh's '--exclude /fonts/files/'. tests/lib/sync.sh and the remote tool (git worktrees) had no such exclusion.
  - The fonts.mjs messages now say a missing file is a broken checkout. kit/README.md, apps/canvas/README.md, docs/environment.md and docs/ci.md are updated.
  - The image work is undone: box.sh and setup-fedora.sh are main's again, and fetch.sh is out of the x86_64 list, so the jobs start from 390c9935df118b18, which exists. The cargo-offline part stays.
  - Run 50392781012 (fef159c8): the build's pack stage made a 114.5 MB kit-cargo artifact in 4 s. I am waiting for its unit jobs (the offline proof) before pushing, because the push cancels that run.
- 2026-12-18T21:47Z Run 50392781012 (fef159c8): the build packed a 114.5 MB kit-cargo artifact, and the unit job unpacked it in 0 s. Offline cargo-test then failed: 'failed to download equivalent v1.0.3'.
  - The reason, checked on the remote machine: cargo tree resolves features and leaves out toml's optional indexmap/hashbrown/equivalent (trybuild's), but cargo downloads by Cargo.lock's graph. style-conformance failed on the same cause.
  - Snapshots, restart, switches and cap-centring passed. Fixed: the crates are now the registry packages reachable in Cargo.lock from the three crates (a tomllib walk).
  - That gives the 25 that main's unit job downloads, plus 4 of other platforms that are skipped when not in the cache. Pushed with the fonts commit 5400751c (merged with main) as 2d8f7b6b.
- 2026-12-18T21:57Z Run 50395118623 (2d8f7b6b) failed in every test job: fonts.mjs had backticks inside a template literal (a SyntaxError, my fault).
  - Fixed in 33c50ece (node --check on every changed JS file, bash -n on the scripts), pushed.
  - The same run's unit job (arm64) proves the offline path: the kit-cargo artifact was unpacked in 1 s, cargo-test passed in 23 s and style-conformance passed, with no 'Updating' or 'Downloaded' line in the log.
- 2026-12-18T22:09Z Run 50396720053 (33c50ece), unit-pictures (arm64) passed. Its 586 pictures (kit-pictures-ARM64) are byte-identical to those of main's latest green run 50390411639, compared by SHA-256 of every PNG.
  - Waiting for the other jobs.
- 2026-12-18T22:22Z Proof, run 50396720053 (33c50ece): passed, all 15 jobs. Every Linux job started from the existing image tag 390c9935df118b18 (main's).
  - No job's log shows a font download (the only 'fonts fetched' text is the Tasks fixture T005).
  - All 586 pictures, on each of arm64 and x86_64, are byte-identical to main's latest green run 50390411639 (SHA-256 of every PNG).
  - The conformance clean-install check PASSed on both (162 entries, 0 failed). The unit jobs ran cargo offline: no 'Updating' or 'Downloaded' line.
  - The kit-cargo artifact took 114.8 MB, packed in 4 s and uploaded in 2 s in the build job, downloaded in 4.2 s (arm64) and 1.6 s (x86_64), unpacked in 0 to 1 s. cargo-test went from 38 s to 21 s (arm64) and from 38 s to 23 s (x86_64).
  - The fallback paths were shown earlier: the image absent in 50384411324 and the cargo artifact absent in 50389262975, both green.
  - Cost: the build job's pack still downloads 68 crates from crates.io (cargo fetch for the host platform, about 1 s), because the carried renderer cargo home lacks trybuild's dependencies and others.
  - This ends when the renderer artifact is next made cold.
  - Saved a run: fonts 24 downloads and about 290 MB (8 jobs, 0.7 to 1.2 s each, about 7 s of job time), and one dependency on a release page that has failed jobs before;
  - cargo, 2 clones of the renderer's git repository from github.com plus the index and 25 crates, about 15 s off each unit job, against about 6 s added to each build job.
  - Ready for the coordinator; nothing marked done.
- 2026-12-18T22:24Z Landed on main as 3b121b5f (run 50396720053 read: 13 jobs green on both architectures and the macOS compile; the five committed files compared by the coordinator with the files in use on the Mac: same SHA-256; the workflow's change and cargo-offline.sh read).
  - From the main checkout: the fonts check passes, the canvas stayed healthy, the Mac build script parses. The stale marker file of the removed script deleted from the main checkout.
- 2026-12-18T22:49Z Proven on main's run 50400987028 (on 3b121b5f): passed, both architectures and the macOS compile, with the fonts read from the repository and the unit job's cargo offline.
- 2026-12-18T22:49Z checked: The fonts come with the prepared image; no job fetches them; the time and the downloads saved are measured
- 2026-12-18T22:49Z done

## Result

Landed as c08ee0e1 (the retry) and 3b121b5f.

By the owner's decision D97 the fonts are files of the repository and not part of the prepared image, as this task's second item first said: no job, build script or set-up downloads a font (a run on main made 24 downloads, about 290 MB).

The unit job's cargo runs offline from an artifact the build job hands over (kept one day; cargo-test 38 s to about 22 s; the build job about 6 s longer).

Proven on main's run 50400987028, both architectures; all 586 pictures identical.
