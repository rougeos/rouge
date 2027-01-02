# Building Chromium, and measuring it

Stock Chromium Stable for Linux, x86_64 and arm64, from the release's own source archive (T2736). It is step 4 of [the web engine's plan](../../kit/docs/proposals/web-view-engine.md). Nothing of ours is in the engine yet. Never build it on a Mac.

The scripts are here and not under `kit/`: every push that touches `kit/` starts the whole framework's checks, and these need none of them.

## The stages

One script each. All take a work folder, which holds everything (at least 200 GB free for a whole build). Any x86_64 Linux machine with Docker, Python 3.11 and xz can run them.

```sh
W=/somewhere/chromium
tools/chromium/box $W make                        # the build machine (network)
python3 -I tools/chromium/fetch.py $W             # 1. download and check
python3 -I tools/chromium/unpack.py $W            # 2. unpack and check again
tools/chromium/box $W /scripts/configure.sh x64   # 3. gn gen, then the checks below
tools/chromium/box $W /scripts/build.sh x64       # 4. build
tools/chromium/box $W python3 -I /scripts/package.py x64   # 5. $W/result/x64
python3 -I tools/chromium/compare.py ONE/files TWO/files   # 6. bit for bit
python3 -I tools/chromium/change.py $W source     # 7. then 4 again (or: header)
```

`sample.py` is not a stage of a build: it times 600 compile steps picked at random, for the estimate below (`pick`, then ninja on the picked list, then `report`). Run it again when the version moves far.

`arm64` in place of `x64` cross-compiles, from the same machine. `TARGETS` and `GN_LABEL` build and package something smaller than the browser (`TARGETS=d8 GN_LABEL=//v8:d8`). `python3 -I -B tools/chromium/test.py` tests the guards, the comparison and the table on made-up input.

Stage 3 fails, before anything is compiled, on: a source the archive lacks; a program that a command calls by a bare name and the build machine lacks; a library that the build machine cannot load and that a program of the build is linked with ([libs.py](libs.py): the build makes such programs and then runs them); a file of the package's list that no step writes (`package.py --check`). What a program loads only by itself while running is not seen. The machine's libraries are the release's own list, in [pins.toml](pins.toml).

## The inputs

[pins.toml](pins.toml) names all of them.

- **Downloaded:** two files. The release's full source archive (4.8 GB, 25 GB unpacked) and the arm64 sysroot (18 MB).
- **Inside the archive:** clang, Rust, Node, gn, ninja, gperf, the x86_64 sysroot, the PGO profile and V8's profiles. No depot_tools, no `gclient`, no hook. The "lite" archive (1 GB) lacks the compilers and the sysroot, so it is not used.
- **The machine:** a Debian image by its digest, with Debian's packages as they stood at one moment (snapshot.debian.org).

**What a build would fetch by itself:** with a plain checkout, the hooks of `DEPS` fetch the compilers, sysroots and profiles. None runs here. The compiling runs with `docker run --network none` ([box](box)), so anything still wanting the network fails the build. Only `box make` and `fetch.py` use the network.

## The settings

[args/x64.gn](args/x64.gn) and [args/arm64.gn](args/arm64.gn), each line with its reason. They are those of an official release, with Chromium's name, without debug data, and with no H.264 or AAC (the owner's open question).

## The workflow

`.github/workflows/chromium.yml`, started by hand. GitHub offers that only once the file is on `main`; the run itself must be on a work branch.

| Stage | Runner | What |
| --- | --- | --- |
| `check` | free | fetch, unpack, `gn gen` for both targets, every source present |
| `build` | paid | one target from nothing, packaged and kept 3 days |
| `build-and-rebuild` | paid | the same, then the two one-line changes, each rebuilt |
| `compare` | free | the kept results of two runs, bit for bit |
| `start` | free | starts a kept package on a runner of its own architecture ([start.sh](start.sh)) |

```sh
R=kit/t2736-chromium-build
gh workflow run chromium.yml --ref $R -f stage=check
gh workflow run chromium.yml --ref $R -f stage=build-and-rebuild -f target=x64 -f runner=rouge-large-x64
gh workflow run chromium.yml --ref $R -f stage=build -f target=x64 -f runner=rouge-large-x64
gh workflow run chromium.yml --ref $R -f stage=compare -f target=x64 -f first=RUN1 -f second=RUN2
```

**The paid runner** is `rouge-large-x64`: Linux x86_64, 64 processors, $0.162 a minute (the owner, 2026-12-31). [runners.toml](runners.toml) is the list; a label that is not in it is refused. A runner must have GitHub's Ubuntu image (it has Docker).

**Guards** ([guard.py](guard.py), on a free runner before the paid one is asked for): this repository only, started by hand, on a branch, never `main`, a label that is in the list, and a job whose time limit costs $30 at most (180 minutes, $29.16). Whoever may push a branch may change the list on it: the guards stop mistakes, not a person with that right. One paid build runs at a time unless `alongside` is set. GitHub keeps only one run waiting in such a group, and a third cancels it.

**A `build` that is killed** leaves its table, if it got as far as that step, and ninja's times: it is paid for and lost. A `keep` that fails or runs out of its build step's time still keeps its build folder. The package (about 0.2 GB compressed) is kept 3 days.

## A build kept, and gone on from (T3001)

A try of a change need not start from nothing: a job keeps its build folder, and a later one takes it up and compiles what changed.

| Stage | Runner | What |
| --- | --- | --- |
| `keep` | paid for the browser | builds from nothing and keeps the build folder |
| `go-on` | paid for the browser | takes up the kept folder, applies the branch's patches, builds, packages the browser; keeps the new state only when `keep` is on |
| `plan` | free | takes up the kept folder and says what ninja would run, and why. Builds nothing |

`what=d8` does `keep` and `go-on` with V8's shell on a free runner, to try the way itself. `change` makes one of [change.py](change.py)'s one-line changes. Changes of ours are `patches/*.patch` (none yet), applied with `patch -p1`.

```sh
gh workflow run chromium.yml --ref $R -f stage=keep -f what=browser -f target=x64 -f runner=rouge-large-x64
# Write the run's id and the digest it printed into kept.toml, commit, push.
gh workflow run chromium.yml --ref $R -f stage=plan -f what=browser -f target=x64                      # free
gh workflow run chromium.yml --ref $R -f stage=go-on -f what=browser -f target=x64 -f change=source -f most=100 -f runner=rouge-large-x64
```

**What makes ninja compile only what changed** ([keep.py](keep.py)). ninja goes by the files' times.

- The sources come out of the pinned archive with the same times in every job. The one file `unpack.py` writes (clang's stamp) gets a fixed time.
- `gn gen` writes `build.ninja` anew in every job, and steps of the browser read it (the credits page, and all that is made from it: 53 steps for one changed file, run 53224388524). It gets its old time back when only the sizes of gn's pools differ, which gn takes from the machine.
- The build folder is packed in tar's `posix` format, which keeps times to the nanosecond.
- A file that a patch or `change.py` changes gets back the time it had in the kept build when its bytes are the same, and the time of now when they are not. That covers a change taken away: the file's time from the archive is old, and ninja alone would keep the object built from the changed file.
- The build runs in the same folder (`/work`) in every job.
- A kept build is refused when `pins.toml` or the target's settings changed since.

**Trust.** [kept.toml](kept.toml) names the run that kept a build and the SHA-256 that run printed; it is written by hand. The guard asks GitHub and refuses a run that is not this workflow, on `kit/t2736-chromium-build`, in this repository, started by hand. The job refuses an archive with another digest, before unpacking it. A release is built by `build`, which takes up nothing.

**A go-on job stops before building** when ninja would run more than `most` steps: a kept build that went stale costs the few minutes up to there, not a whole build.

**Kept where:** as the run's artifact, 7 days for the browser, 2 for d8. It needs no permission to write anything in the repository, cannot be changed once uploaded, and belongs to its run. The others compared, from GitHub's pages (read 2027-01-01):

| Where | Limits | Price for a public repository | Why not |
| --- | --- | --- | --- |
| [Artifact](https://docs.github.com/en/billing/concepts/product-billing/github-actions) | up to 90 days | $0.25 per GB and month past the plan's allowance; the page does not say that public repositories are free of it | taken |
| [Release file](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases) | under 2 GiB a file, so in parts | no limit on size or traffic | the job needs `contents: write`; shows among the project's releases |
| [Container registry](https://docs.github.com/en/billing/concepts/product-billing/github-packages) | 10 GB a layer, 10 minutes an upload | free "currently" | the job needs `packages: write`, which also reaches our images |

At the worst price, 3 GB for 7 days is under $0.20. The Actions cache is not used: it is shared and full.

**Measured on free runners** (2027-01-01), made-up bytes that do not compress, as one artifact: 11 GB up in 100 s and down in 86 s, unpacked in 46 s (run 53203673927); 14 GB up in 93 s, down in 146 s, unpacked in 32 s (run 53204897337). The real folder packs small: d8's 1.9 GB became 0.40 GB.

**Tried with d8** (free runners, 2027-01-01). Kept: 3,933 steps, 37.7 minutes (run 53203670818). Then, in later jobs:

| Change since the kept build | Steps ninja ran | Building | Run |
| --- | ---: | ---: | --- |
| none | 0 | 4 s | 53209567526 |
| one line in `d8.cc` | 2 (that file, the link) | 38 s | 53209570281 |
| the same line taken away again (from the state kept by the run above) | 2 | 21 s | 53210957643 |
| one line in `v8-isolate.h` (and `d8.cc` back) | 1,040 | 37 min | 53215299806 |

**The whole browser, x86_64** (2027-01-01 and 02, `rouge-large-x64`). The build folder is 11 GB, 2.7 GB packed.

| What | Billed | Run |
| --- | --- | --- |
| `keep`: 57,873 steps from nothing in 47.8 min; packing 13 s, upload 28 s | 53 min, $8.59 | 53218447951 |
| `plan`, free: nothing changed 0 steps, one `.cc` 2 steps, `web_contents.h` 3,538 | $0 | 53228055165, 53228052242, 53228059478 |
| `go-on`, one line in a `.cc` of content/: 2 steps | 9 min, $1.46 | 53229450039 |

**What an attempt costs**, one changed source file, 8 min 46 s in all:

| Part | Time |
| --- | ---: |
| Waiting for the machine | about 20 s |
| Setting up, the build machine | 45 s |
| Downloading the kept folder (2.7 GB) | 1 min 24 s |
| Fetching and unpacking the sources, unpacking the kept folder | 1 min 50 s |
| `gn gen` and its checks, ninja's plan | 1 min 6 s |
| Compiling the one file | 26 s |
| Linking `chrome` | 2 min 56 s |
| Second look, packaging, upload | 13 s |

A header that much includes (`web_contents.h`, 3,538 steps) was not run as a `go-on`: about 17 minutes and $2.75 by calculation, from the 11.2 minutes of the same rebuild in run 53070578835. Keeping the new state too adds about a minute ($0.16). The kept folder lasts 7 days (the one above until 2027-01-09 00:39Z); a new one from nothing is $8.59, and at the price above 2.7 GB for 7 days is $0.16 at most.

## Price

Read 2026-12-29 from GitHub's [price list](https://docs.github.com/en/billing/reference/actions-runner-pricing) and [billing page](https://docs.github.com/en/billing/concepts/product-billing/github-actions): Linux x64, 32 processors, **$0.082 a minute**; each job's minutes are rounded up; larger runners are billed for public repositories too. That runner has [128 GB and 1200 GB of disk](https://docs.github.com/en/actions/reference/runners/larger-runners). The arm64 target is built on the same x86_64 runner, at the same price. The 64-processor one in the plan's table is $0.162.

## Figures

### Measured, on GitHub's free runner (4 processors, 16 GB), 2026-12-30

| What | x86_64 | arm64 (cross) | Run |
| --- | ---: | ---: | --- |
| Fetch, unpack, configure | 3.5 min | 4 to 5 min | 52698880999, 52718770401 |
| `d8` (V8's shell) from nothing | 43.5 and 43.7 min | 92 min | 52698880999 |
| The two `d8` builds | 3 files, the same bit for bit | built once | 52698880999 |
| Steps in the whole browser | 57,815 | 95,082 | 52718770401 |
| of which compiles | 47,270 | 80,246 | |
| 600 compiles picked at random, mean | 3.15 s ± 0.36 | 2.83 s ± 0.33 | |
| Other steps built on the way, mean | 0.53 s | 0.56 s | |
| Compiles that read `web_contents.h` | 3,492 | 3,474 | |
| Compiles that read `base/functional/callback.h` | 21,889 | 31,223 | |

No build had a network. All 600 picked compiles of each target succeeded. The whole browser has **not** been built or linked.

### Measured, on the paid runner (`rouge-large-x64`)

| Run | What | Billed | Result |
| --- | --- | --- | --- |
| 53059132943 | x86_64, build and rebuilds, 2027-01-01 | 36 min, $5.83 | Failed: `v8_context_snapshot_generator` could not load `libglib-2.0.so.0` |
| 53070578835 | x86_64, build and rebuilds, 2027-01-01 | 67 min, $10.85 | Passed |
| 53078572047 | arm64 (cross), build and rebuilds, 2027-01-01 | 64 min, $10.37 | Passed |
| 53085448354 | x86_64, second build from nothing, 2027-01-01 | 52 min, $8.42 | Passed |
| 53091175155 | arm64 (cross), second build from nothing, 2027-01-01 | 49 min, $7.94 | Passed |

The machine: 64 processors, 251 GB of memory, 1.9 TB free. Build machine, fetch, unpack and configure took 2.3 minutes. The build stopped after 33.3 minutes at step 47,513 of 57,873, the browser not linked, with 54.5 GB of memory at most and 98 GB of disk in use (56 GB of it before the job).

**x86_64, run 53070578835.** The whole browser built and linked with no network.

| Stage | Minutes | Dollars | Peak memory GB | Disk in use GB |
| --- | ---: | ---: | ---: | ---: |
| Build machine | 0.6 | 0.10 | 4.9 | 61 |
| Fetch, unpack, configure | 2.5 | 0.41 | 32.7 | 94 |
| Build from nothing, 57,873 steps | 48.5 | 7.85 | 57.6 | 102 |
| Package and compress | 0.1 | 0.01 | 5.4 | 102 |
| Rebuild after one line in a `.cc` of content/, 2 steps | 3.5 | 0.57 | 16.3 | 102 |
| Rebuild after one line in `web_contents.h`, 3,538 steps | 11.2 | 1.82 | 63.6 | 103 |

The package: 4,867 files, 777 MB unpacked, 209 MB compressed. The link of `chrome` took 296 s in the build from nothing and 184 and 218 s in the rebuilds (ninja's times). The link's own peak memory is not measured: a stage's peak covers all that runs in it. A build from nothing with no rebuild would be about 52 minutes of stages (estimate below: 55). **Two builds are the same bit for bit:** all 4,867 files of the package of this run and of a second build from nothing (run 53085448354: 47.9 minutes of building, 55.6 GB of memory at most) are equal (the free comparison, run 53090930220). The second ran on the same kind of runner, in the same folder, from the same pinned inputs; another folder or kind of machine was not tried. The comparison is of the files' contents, not of the archive around them.

**arm64, cross-compiled, run 53078572047.** The same, on the same kind of machine.

| Stage | Minutes | Dollars | Peak memory GB | Disk in use GB |
| --- | ---: | ---: | ---: | ---: |
| Build machine | 0.6 | 0.09 | 4.5 | 64 |
| Fetch, unpack, configure | 2.2 | 0.36 | 32.7 | 98 |
| Build from nothing, 95,140 steps | 51.8 | 8.39 | 55.7 | 108 |
| Package and compress | 0.1 | 0.01 | 5.2 | 109 |
| Rebuild after one line in a `.cc` of content/, 2 steps | 1.9 | 0.30 | 15.1 | 109 |
| Rebuild after one line in `web_contents.h`, 3,538 steps | 7.2 | 1.17 | 62.1 | 109 |

The package: 4,867 files, 757 MB unpacked, 212 MB compressed. The link of `chrome` took 164 s in the build from nothing and 89 and 103 s in the rebuilds. The estimate below for a build from nothing was 1.3 h.

**Two arm64 builds are the same bit for bit:** all 4,867 files of run 53078572047 and of run 53091175155 (46.0 minutes of building, 53.1 GB of memory at most) are equal (comparison run 53096224368).

**The archives** of those four runs differ between two builds of a target in the files' times only: the same 5,202 entries, order, owners, modes and sizes. Packed again with `--sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner` they have one SHA-256 for each target (runs 53091472416 and 53096224368). The workflow packs so since; no paid build has run with it.

**Step 4 in all:** $43.41 for five paid runs, one of them failed ($5.83). The four that passed cost $37.58.

### The built browser, started (2027-01-01)

On free runners with Ubuntu 24.04, from the kept packages of the second builds: x86_64 (run 53096812683) and arm64 on an arm64 runner (run 53096814985). Both said `Chromium 159.0.8154.112`, and neither runner lacked a library. The page was written by the job; no name resolved, so nothing came from the network.

- **Shown**, headless and in a window on a virtual display with drawing in software (looked at in the pictures): text, a picture, a heading changed by a script, and a 3-second VP9 video, which played in the window.
- **Codecs**, as the browser answers `canPlayType`: plays VP8, VP9, AV1, MP3, Opus, Vorbis, FLAC, WAV; not H.264, HEVC, AAC, Theora. Only VP9 was really played.
- **Sandbox:** its own, on; `--no-sandbox` was never given. The runner as it is stops it ("No usable sandbox!"), because Ubuntu 24.04 bars unprivileged user namespaces for a program without an AppArmor profile. With that bar lifted (`kernel.apparmor_restrict_unprivileged_userns=0`), the renderers ran with seccomp filtering and in user, process and network namespaces other than the browser's; the GPU process with seccomp. The SUID helper was not tried.

Not tried: a real graphics card, Wayland, sound, our own system and its sandbox.

### Estimate for the whole browser, not measured

Time = (compiles × mean + other steps × mean) ÷ processors + linking + 6 minutes to get ready and package. That is 43 processor-hours for x86_64 and 65 for arm64. It assumes a larger runner's processor is as fast as the free runner's and that all of them stay busy.

**Linking is the weakest figure.** The optimizing happens there (ThinLTO), and the browser was never linked here. Taken: 30, 17, 11, 9 and 9 minutes on 8, 16, 32, 64 and 96 processors. It comes from `d8`'s link (134 s on 4 processors), scaled up by the number of files; public reports of 8 to 15 minutes on 64 processors agree in size.

A build from nothing, one target, at [GitHub's prices](https://docs.github.com/en/billing/reference/actions-runner-pricing) (Linux x64, read 2026-12-30):

| Processors, memory | $/min | x86_64 | arm64 (cross) |
| --- | ---: | --- | --- |
| 8, 32 GB | 0.022 | 6 h, $8 (over the job's limit) | 8.8 h: does not fit |
| 16, 64 GB | 0.042 | 3.1 h, $8 | 4.5 h, $11 |
| **32, 128 GB** | 0.082 | **1.6 h, $8** (1.3 to 2.3 h, $7 to $11) | **2.3 h, $12** (1.9 to 3.3 h, $10 to $16) |
| 64, 256 GB | 0.162 | 55 min, $9 | 1.3 h, $13 |
| 96, 384 GB | 0.252 | 42 min, $11 | 56 min, $14 |

A GitHub job stops at 6 hours. An arm64 Linux runner is cheaper a minute, but Chromium brings no compilers that run on it, so it was not considered.

The rebuild after a patch, **in the same job**, with the objects still there:

| The patch changes | on 32 processors | on 16 |
| --- | --- | --- |
| one `.cc` file | 12 min, $1 | 18 min, $1 |
| `web_contents.h` | 16 to 17 min, $1.50 | 28 min, $1 |
| `base/functional/callback.h` (nearly the worst) | 47 to 57 min, $4 to $5 | 1.5 to 1.8 h, $4 to $5 |

**In a later job the rebuild costs as much as a build from nothing:** the workflow keeps no objects and no compiler cache.

Step 4 as planned, on 32 processors: each target once with the two rebuilds and once again to compare the bits. About **$44** and 9 hours of runner time ($36 to $62). The most four jobs can cost before their time limits stop them is $120.

### What is kept

The package (tens to hundreds of MB) for 3 days, the times for 14 days. Nothing goes into the Actions cache. GitHub's cache holds 10 GB a repository without charge, more at $0.07 per GB and month, and drops an entry nobody has read for 7 days. The objects of a whole build are 11 GB for x86_64 and 14 GB for arm64, not compressed (the disk in use after the build less that after configuring, runs 53070578835 and 53078572047). Keeping them between jobs: above, "A build kept, and gone on from".
