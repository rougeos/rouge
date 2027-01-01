# The OS part of the repository

This folder builds Rouge's base system: a BuildStream project on freedesktop-sdk that produces a bootc OCI image. Read [AGENTS.md](../AGENTS.md) first for the working rules. The design lives in the specs; this file is only a map. It says where things are, how they are named, where a new thing goes, which test checks what, and how to run one test.

The specs that matter most here: [07](../specs/07-from-source-base.md) (why a from-source base), [08](../specs/08-base-build.md) (the image as built), [21](../specs/21-boot-integrity.md) (boot integrity), [29](../specs/29-image-layers.md) (layers and updates).

## Map

### `os/`

| Path | What lives there |
| --- | --- |
| `project.conf` | The BuildStream project `rouge`. Options: `arch` (`x86_64`, `aarch64`), `kernel` (`fdsdk`, the project default, or `rouge`, the default of every workflow). |
| `elements/freedesktop-sdk.bst` | The junction to freedesktop-sdk, at a pinned tag. |
| `elements/plugins/` | Junctions to the BuildStream plugin packages. |
| `elements/rouge/` | Elements of the product system: `system.bst` (the whole system), bootc and its configuration, the initramfs, presets, crash logs, the machine area, the account service, layerkeep, the sealing tools, Node (`nodejs.bst`, in the TEST image only for now; [docs/node.md](docs/node.md)), the font preferences (`fonts.bst`; [docs/fonts.md](docs/fonts.md)). |
| `elements/test/` | What only the TEST image carries: automatic login, sleep evidence, the account service's test hook, the graphics test tools, the memory test's tools, the Node test's native module and script (`node-addon.bst`). |
| `elements/kit/` | The framework, in the TEST/dev image for now: its native module with the renderer (`node-host.bst`), the launcher with the desktop's one program, whose first part is the menu bar (`launcher.bst`), the painter, the play set, the helper for system values (`system.bst`, `kit-system`), and the build tools under `tools/` ([docs/apps.md](docs/apps.md)). |
| `elements/apps/` | Our apps in the image, one element each, and the list of our own system apps: Files (`files.bst`) and `system-apps.bst`, in the TEST/dev image for now ([docs/apps.md](docs/apps.md)). |
| `elements/delivery/` | What an app installed as a Flatpak needs, in no image: the framework as one extension, a TEST app on it, and both in a repository that is not signed ([docs/app-delivery.md](docs/app-delivery.md)). |
| `elements/kernel/` | Our kernel (`linux.bst`, built unsigned) and its relink kit. |
| `elements/nvidia/` | Nvidia's driver as one stack: kernel modules, user space, settings. |
| `elements/oci/` | The images. `oci/` is the product image `rouge`; `oci/test/` the TEST image `rouge-test`; `oci/nvidia/` the image `rouge-nvidia`. Each has the same five elements: `stack`, `filesystem`, `init-scripts`, `owners`, `image`. |
| `elements/services/<name>/` | Services, one folder each ([docs/service.md](docs/service.md)). |
| `elements/variants/<name>/` | A hardware variant's own elements ([docs/hardware-variant.md](docs/hardware-variant.md)); its files are under `files/variants/<name>/`. |
| `services/<name>/` | The source and units of the services that are ours: Rust crates, or units only. A service's source may also live elsewhere (the portal's is in `desktop/portal/`). |
| `peer/` | The crate `rouge-peer`: who is on the other end of a service's socket ([docs/service.md](docs/service.md)). |
| `who/` | The crate `rouge-who`: which of a person's own apps holds a folder or a disk, for the desktop's dialog ([its page](who/README.md)). |
| `patches/<name>/` | Changes we carry on someone else's source that no one element's `files/` folder holds (Flatpak's); listed in [docs/upstream.md](docs/upstream.md). |
| `files/<name>/` | Files that an element installs, in a folder named after the element or its area (see the exceptions below). |
| `files/splash/` | The picture of start-up: the script that writes the placeholder, installed by `bootc-config.bst` ([docs/sealing.md](docs/sealing.md) section 2.7). |
| `include/` | YAML shared by several elements: `oci-image.yml` (the body of every image element), `accounts-sources.yml` and `graphics-test-sources.yml` (a crate's source plus its pinned crate list), `aliases.yml` (source URL aliases). |
| `plugins/` | Our local BuildStream plugins: `file-owners`, which records which element installed each file, for layerkeep ([29](../specs/29-image-layers.md)); `cargo-vendor`, a source that gives an element the crates of a Cargo workspace, vendored by Cargo and pinned by digest ([docs/cargo-source.md](docs/cargo-source.md)). |
| `accounts/` | The account service, a Rust crate ([26](../specs/26-account-service.md)). `own/` holds the unit, PAM service and drop-ins of the service. |
| `picture-helper/` | The program that gives the pixels of a picture or a PDF page nobody vouches for, and the decoders it starts in a sandbox, a Rust crate ([docs/picture-helper.md](docs/picture-helper.md)). |
| `layerkeep/` | The tool that cuts the image into layers, a Rust crate ([29](../specs/29-image-layers.md) section 11). |
| `memory-guard/` | The memory guard, a Rust crate: when memory runs out it pauses apps for the person to choose; as shipped pausing is off ([its README](memory-guard/README.md), [32](../specs/32-guarantees-base-system.md) section 2.2). |
| `metadata-room/` | A Rust crate that gives the bookkeeping of the computer's btrfs partition its room, once ([its README](metadata-room/README.md)). |
| `person-net/` | A network of its own for each signed-in person's apps and containers, a Rust crate ([its README](person-net/README.md), T2143). |
| `system-programs/` | The rule in the kernel about programs that are not the system's, and the program that loads it; it only writes down so far ([docs/system-programs.md](docs/system-programs.md)). |
| `video-translator/` | A VA-API driver of ours for video decoders that speak the kernel's stateless interface, a Rust crate ([its README](video-translator/README.md)). |
| `graphics-test/` | The graphics test tools for the TEST image: the compositor `anvil`, the test clients, and patches (spec [28](../specs/28-hardware-profiles.md) section 10.7). |
| `tests/` | The test suites and their helpers (see "Tests" below). |
| `tools/` | Scripts that build, export, seal, install and inspect images, and run CI's cache and measurements. |
| `docs/` | Working notes, one file each (listed below). |

### `os/docs/`

| File | What it covers |
| --- | --- |
| [apps.md](docs/apps.md) | How an app of ours gets into the image: its element, the three session files the framework writes, the list of system apps, the start at sign-in, and the checks (T519). |
| [app-delivery.md](docs/app-delivery.md) | How our apps reach a machine apart from the image: the framework's extension, the source in an account, publishing, keys, rolling back, and what is not built (T245). |
| [another-kernel.md](docs/another-kernel.md) | `os/tools/swap-kernel`: putting a kernel that is not ours into one of our images, and making a disk you can start. |
| [apps-service.md](docs/apps-service.md) | The App Store's service, `rouge-apps`: its calls, answers and errors (T807). |
| [apps-download.md](docs/apps-download.md) | Plan: an app's download is checked again when it is taken over (T1241). |
| [cannot-start.md](docs/cannot-start.md) | The screen of a computer that cannot start: the signed program that shows it, what a caller tells it, and its tests (T1540). |
| [cargo-source.md](docs/cargo-source.md) | The `cargo-vendor` source: how an element gets the crates of a Cargo workspace. |
| [ci.md](docs/ci.md) | How to get, wait for and read a run of the OS workflows, and what GitHub's cache holds. |
| [network-numbers.md](docs/network-numbers.md) | The numbers of route rules, route tables and marks, in one place; agreed and not in use yet (T2345, T1114, T2143). |
| [sound.md](docs/sound.md) | The names of outputs and inputs, and which output is taken, for the desktop and apps (T2477). |
| [desktop-entries.md](docs/desktop-entries.md) | The desktop entries' MIME cache: where `update-desktop-database` comes from, where the cache is built, and how it is checked (T564); the image's list of defaults, with the kinds no app opens by a click (T576). |
| [dev-image.md](docs/dev-image.md) | The development image (T216): SSH by a key given when the disk is made, a user already signed in. |
| [flatpak-ceiling.md](docs/flatpak-ceiling.md) | The Flatpak permission ceiling (T277). |
| [fonts.md](docs/fonts.md) | The fonts each image carries, where their preferences live, and how to check them (T373). |
| [hardware-variant.md](docs/hardware-variant.md) | Adding a hardware variant: a family's own kernel, modules, firmware and boot pieces. |
| [idle-apps.md](docs/idle-apps.md) | Swap with many idle apps: how the measurement is run, what it changes and how to read it. |
| [install.md](docs/install.md) | Installing the TEST/dev image on a machine from a USB stick with `rouge-install`, and updating it (T214). |
| [mac-vm.md](docs/mac-vm.md) | `os/tools/mac-vm`: the aarch64 TEST image in a VM on an Apple Silicon Mac, with a screen (T209). |
| [node.md](docs/node.md) | Node from source: what is shared, what it costs, how to move its version. |
| [picture-helper.md](docs/picture-helper.md) | The picture helper: how a program gets the pixels of a picture or a PDF page it does not trust. The interface, and what it costs (T675). |
| [computer-answers.md](docs/computer-answers.md) | The computer's own language, keyboard, time zone and name: where they are kept, how to set them, which are answered, and what the image can offer (T863). |
| [external-disks.md](docs/external-disks.md) | External disks: how Files and the desktop see them, open a volume and eject a disk so that it can be taken out, and who may do what (T2034). |
| [power-modes.md](docs/power-modes.md) | The battery menu's power modes: how a program reads and sets them, which computers have none and how that reads, what each mode writes, and who may change them (T899, T1620). |
| [bluetooth-service.md](docs/bluetooth-service.md) | The Bluetooth service, proposed: who may call it, how a pairing goes, what it asks of BlueZ and its tests; the interface is in [services/bluetooth](services/bluetooth/com.rougeos.Bluetooth.varlink) (T2252). |
| [sealing.md](docs/sealing.md) | What the image binds to the machine today, for whoever adds a second backend beside the TPM (T229). |
| [key-kinds.md](docs/key-kinds.md) | Every place where the system signs, checks a signature or agrees on a key, with the kind of key, who chose it, and whether an update can change it (T3084). |
| [service.md](docs/service.md) | Adding a service: the element, the hardened units, state, the caller check, the tests. |
| [dev-keys.md](docs/dev-keys.md) | The development image's keys: what the owner does, once. |
| [perf-review/](docs/perf-review/) | The weekly performance reviews, one page each. |
| [setup.md](docs/setup.md) | The first start's setup: when its program runs and what it is given (T1757). |
| [system-programs.md](docs/system-programs.md) | Only the system's programs run outside a sandbox: what the rule does today (D413, D438). |
| [typing.md](docs/typing.md) | Typing Korean and Chinese: what the image holds, for the desktop's side. |
| [web-engine-delivery.md](docs/web-engine-delivery.md) | Delivering the web engine: the extension, its packaging and tests (T1662). |
| [x11-apps.md](docs/x11-apps.md) | X11 apps, an X server for each: the base's half (T919). |
| [upstream.md](docs/upstream.md) | The running list of changes we carry that their projects should have. |

### `os/tools/`

| Tool | What it does |
| --- | --- |
| `bst` | Runs BuildStream in freedesktop-sdk's pinned `bst2` container, with `buildstream.conf` (`BST_CACHE`, `BST_RUNTIME`, `BST_IMAGE`). |
| `bst-fetch-retry` | Runs a BuildStream command again when it failed while fetching sources, three attempts in all by default ([docs/ci.md](docs/ci.md), task T138). |
| `build-again` | The reproducibility check: builds elements once more and compares each with what `main` ships, the images layer by layer (`pending`, `check`, `prove`, `merge`, `self-test`; `repro.yml`, [docs/ci.md](docs/ci.md), task T264). |
| `buildstream.conf` | The user configuration for BuildStream runs through `bst`. |
| `ci-apt-install` | Installs Ubuntu packages in a job on a hosted runner, and leaves a slow package server after a minute for the next one of the runner's list, keeping what it has (task T824). |
| `ci-apt-update` | `apt-get update` there, from Ubuntu's own package sources only: the other sources set aside, three tries of two minutes at most (tasks T259, T824). `ci-apt-install` calls it. |
| `ci-get-artifact` | Fetches one artifact of a run (an image, a disk) into a folder over eight connections, goes on where one stops or slows down, and checks the file against GitHub's SHA-256 before it unpacks it; with a `self-test` ([docs/ci.md](docs/ci.md), task T877). |
| `ci-has-artifacts` | Notes for a job's save step whether a cache folder has anything to save, without the runner's `hashFiles`, which fails the job after two minutes (task T833). |
| `ci-keys` | Prints, for `$GITHUB_ENV`, the names of the GitHub cache entries keyed on parts of our tree: our kernel, freedesktop-sdk's two families, Node, the framework's module and build tools, and a hardware variant's kernel ([docs/ci.md](docs/ci.md)). |
| `ci-plan` | Which jobs a run of `base.yml` has: on a push to a work branch, those its head commit's message names in square brackets (`[integrity]`, `[updates]`, …), all of them when it names none. `plan` runs in the workflow's first job, `show` prints the plan a message would give, and `self-test` checks its decisions ([docs/ci.md](docs/ci.md), task T327). |
| `ci-prepare` | Prepares a hosted runner: frees disk, chooses where BuildStream's cache lives (`BST_CACHE`), and prints the starting point for measurements. |
| `ci-prepare-vm` | Prepares a hosted runner for a test that boots virtual machines: `ci-prepare`, the disk sampler, QEMU and its packages, KVM, swtpm and `virt-firmware`; `integrity.yml`, `accounts.yml` and `updates.yml` call it (tasks T428, T2584). |
| `ci-wait` | Reads or waits for a run of the OS workflows (`status`, `wait`, `latest`), from the one answer that all agents share, so that waiting costs no calls of its own ([docs/ci.md](docs/ci.md)). |
| `hosted` | An agent's own short job of the base on a hosted runner, in public: `run`, `start`, `status`, `wait`, `log`, `stop` of `os-job.yml`, with kit's tool underneath ([docs/ci.md](docs/ci.md), task T2606). `self-test` holds its refusals. |
| `coverage` | How much of a target's dependency graph the configured remote caches hold, before a build. |
| `not-opened-kinds` | The kinds no app opens by a click: `write-text` and `write` derive the text-first MIME package and the image's list of defaults from its MIME database when the image is composed (`rouge/not-opened.bst`), `check` derives it again in the lint job, `self-test` tries both on made-up databases ([docs/desktop-entries.md](docs/desktop-entries.md), task T576). |
| `desktop-entries-check` | The desktop entries' MIME cache of an image, checked inside it in the lint job: the tool runs, the cache is what it gives over the image's entries, GIO finds each declared kind and a person's own entry, and every visible entry's program is there (T694) ([docs/desktop-entries.md](docs/desktop-entries.md), task T564). |
| `dev-publish` | Publishes the TEST/dev image `ghcr.io/rougeos/rouge-dev` and its installer disks (`push`, `pull`, `index`, `release`, `prune`, `check-size`, `self-test`; D189, task T214). It writes to ghcr.io and the Release only from a run of `main`. |
| `disk-sampler` | Records peak disk use, and the least memory available, while a job runs (`start`, `stop`). |
| `export-image` | Checks an image element out of BuildStream as an OCI archive (`TARGET` chooses the image; default `oci/image.bst`). |
| `workflow-step-length` | The longest step script of each workflow, failing above GitHub's 21,000 characters; run before a push that changes one (`self-test`). |
| `flatpak-ceiling-lint` | The lint of an image's Flatpak ceiling, for a TEST or a product image, with a `self-test` ([docs/flatpak-ceiling.md](docs/flatpak-ceiling.md), task T277). |
| `app-publish` | Signs built apps into the published repository and copies it to a folder in the order clients need ([docs/app-delivery.md](docs/app-delivery.md), task T245). |
| `gh-cache` | Housekeeping of GitHub's Actions cache: `usage`; `check` that a save was not refused; `prune` the older entries of a family; `sweep` the entries of merged and deleted branches (task T084). |
| `idle-apps` | Measures, on a TEST computer, how many apps stay open with most of them idle and what going back to one takes, with compressed memory alone and with a swap file behind it; puts everything back ([docs/idle-apps.md](docs/idle-apps.md), task T2780). |
| `initramfs-check` | Reports the size of each part of a UKI or an initramfs, and checks that it holds the storage drivers (with `--modules-dep`, also their dependencies). |
| `inspect-disk` | Prints an installed disk's partitions, filesystems, btrfs subvolumes and what is on the EFI system partition (needs root). |
| `kargs.py` | Kernel arguments: what bootc puts on an image's command line, and whether systemd's PID 1 imports system credentials with it (task T218). Its unit tests are `os/tests/test_kargs.py`. |
| `keepers-check` | Which keepers of the machine's secret an image carries, checked on the image's files, for a product or a TEST image, with a `self-test` (task T260, [docs/sealing.md](docs/sealing.md) section 5). |
| `kernel-check` | Checks a kernel's configuration (a `.config`, or a kernel image built with IKCONFIG) against `kernel-required-options`, and prints the page size. |
| `kernel-required-options` | What our image's user space needs from a kernel, one option a line, `need` or `want` (task T211). Read by `kernel-check` and `swap-kernel`. |
| `dev-tag` | With `--profile dev`, moves `rouge-dev:latest` to the image a run of `main` pushed and tested, or says why not. Run by `base.yml`'s job `dev tag`; `check`, `rehearse` and `self-test` change nothing (task T214). |
| `load-image` | Loads a zstd-compressed OCI archive into podman's storage under a name, streaming; the archive is deleted when loaded (task T084). |
| `mac-vm` | Our aarch64 TEST image in a VM on an Apple Silicon Mac, with a screen (`make`, `start`, `ssh`, `shot`, `stop`, `status`, `test`, and `test-delivery`, our packaged apps on arm64; [docs/mac-vm.md](docs/mac-vm.md), task T209). |
| `make-disk-subvol` | Builds the two-partition layout of D101 (an EFI system partition, and btrfs with `@os`, `@homes` and `@machine`) and installs an image into it with `bootc install to-filesystem`. |
| `oci-labels` | Sets labels in the configuration of an OCI layout's one image without touching a layer, with a `self-test` (task T325). |
| `own-cache` | Exports our elements' artifacts at their current keys into a directory for GitHub's cache, and imports one back (`export`, `import`, `export-keys`; [08](../specs/08-base-build.md) section 4.2). |
| `own-cache.py` | Copies the artifacts with the given strong keys, and every object they reference, from one BuildStream cache to another. Run by `own-cache` inside the `bst2` container. |
| `own-elements` | The one list of our own elements: what `base.yml` caches (`cache`, `kernel`, `node`, `kit`, `kitbuild`) and the groups `repro.yml` builds again (`again-kernel`, `again-node`, `again-rust`, `again-image`). A new element of ours is added here; `own-elements check`, run in the lint job, fails when an element file is in no cache list or in no group, and is not of a kind left out on purpose (T411, T264). |
| `pack-oci` | Writes a checked-out OCI layout as a reproducible tar, compressed with zstd on the way for an `OUTFILE.tar.zst`. |
| `product-absent` | Checks that no product image element depends on an element named in `os/files/product-absent` (`check`, `self-test`; task T257). |
| `seal-image` | The sealing step: signs systemd-boot, computes the composefs digest, and builds one signed UKI, keeping the source image's layers ([08](../specs/08-base-build.md) section 7.1). |
| `service-check` | What a service may install, and its user's number, checked ([docs/service.md](docs/service.md), task T213). |
| `service-check-test` | The self-test of `service-check`: one fault planted in each case; some cases run only as root or on Linux. |
| `swap-kernel` | Puts another kernel into one of our images and makes a disk you can start from it ([docs/another-kernel.md](docs/another-kernel.md), task T211). |
| `test-keys` | Makes throwaway Secure Boot and module-signing keys for one job. |
| `variant-check` | What a hardware variant may change in the image, checked from the owners maps of one image element built without and with the variant ([docs/hardware-variant.md](docs/hardware-variant.md), task T243). |
| `vmtest.py` | The tests' library: boots a disk under QEMU and talks to its serial console. Used only by `os/tests/`. |

### `lab/`

The physical test machine and its remote tools. [lab/README.md](../lab/README.md) documents each script; [25](../specs/25-hardware-lab.md) is the record.

| Path | What it is |
| --- | --- |
| `kvm.sh`, `kvm-view.py`, `msd.sh` | Screen, keys, mouse and virtual media through the KVM. |
| `plug.sh`, `wake.sh` | Power through the smart plug; Wake-on-LAN. |
| `ssh.sh`, `inventory.sh` | A root shell on the machine; a record of what the image sees. |
| `install-nvme.sh`, `update.sh` | Install onto the internal disk; update through the `rouge-lab` package, with a way back. |
| `sleep-soak.sh`, `graphics-test.sh` | Sleep cycles ([22](../specs/22-sleep-and-power.md) section 11.7) and graphics on the real screen ([28](../specs/28-hardware-profiles.md) section 10.7). |

### OS workflows (`.github/workflows/`)

| Workflow | When it runs | What it does |
| --- | --- | --- |
| [base.yml](../.github/workflows/base.yml) | Pushes to `main` or to a work branch `base/<name>`, and pull requests, that change `os/` (but its Markdown) or one of the base, integrity, accounts, updates, dev-seal and dev workflows; by hand | Builds the images and the sealing tools on both architectures, and lints and measures them. Then it calls, on x86_64, `integrity.yml` twice (the groups that boot only the TEST image, then those that boot a product image), `accounts.yml`, `updates.yml` and `dev-seal.yml`; and `dev.yml` once per architecture. |
| [integrity.yml](../.github/workflows/integrity.yml) | Called by `base.yml`; by hand with a base run's ID | Seals, installs and runs `integrity.py`, one job per group, then a verdict. |
| [accounts.yml](../.github/workflows/accounts.yml) | Called by `base.yml` (short mode); by hand (full mode) | Runs `accounts.py`. |
| [accounts-root.yml](../.github/workflows/accounts-root.yml) | Pushes to `main` or to a work branch that change `os/accounts`, `os/metadata-room`, `os/disk-views`, `os/peer` or the workflow; by hand | The account service's tests that need root, which the image's build leaves out ([docs/ci.md](docs/ci.md)). A run of its own beside `base.yml`'s, so a merge reads both. |
| [updates.yml](../.github/workflows/updates.yml) | Called by `base.yml`; by hand | Runs `updates.py` against images served from a local registry. |
| [dev-seal.yml](../.github/workflows/dev-seal.yml) | Called by `base.yml` on `main` with our kernel, or when `base.yml` is run by hand with `dev-seal` | Seals the TEST image with the development keys (their public certificates: `os/files/image-policy/keys/`; no private key is in git), publishes the `rouge-lab` package and the hardware lab's disk. |
| [dev.yml](../.github/workflows/dev.yml) | Called by `base.yml` once per architecture: on `main` with our kernel (x86_64 after the job `dev-seal`), or on a work branch whose head commit names `[dev]` | The TEST/dev image `rouge-dev` and its installer disks (D189). On `main` it pushes `rouge-dev:SHA-ARCH`; anywhere else it rehearses against a registry on the runner. On aarch64 it also starts the installer disk to a login (`os/tests/dev-start.py`). `base.yml`'s job `dev sign` then signs it on `main`, and `dev tag` moves `latest` and replaces the Release. |
| [kernel.yml](../.github/workflows/kernel.yml) | By hand only; a push that changes the kernel already builds it in `base.yml` | Builds our kernel alone, with its wall time and peak disk recorded. |
| [repro.yml](../.github/workflows/repro.yml) | Once a day on `main`; by hand | The reproducibility check: builds again every element whose present key has no verdict yet, in five jobs, and compares each with what `main`'s last green run ships ([docs/ci.md](docs/ci.md)). |
| [web-engine.yml](../.github/workflows/web-engine.yml) | Called by `base.yml` when the engine, the delivery or the apps service changed, or the head commit names `[web-engine]` | Builds the web engine's extension and a TEST app with a web view, in a job of its own for each architecture; publishes and signs nothing ([docs/web-engine-delivery.md](docs/web-engine-delivery.md)). |
| [variant-publish.yml](../.github/workflows/variant-publish.yml) | Called by `base.yml` in a run started by hand with `variant` and `variant-publish` | A hardware variant's development image: sealed with throwaway TEST keys, checked for firmware, installed and started in a VM; pushed from `main` only. |
| [video-translator.yml](../.github/workflows/video-translator.yml) | Pushes to `main` or to a work branch, and pull requests, that change `os/video-translator` (but its Markdown); by hand | The video translator's tests, also under Miri, the linter, fuzzing and films through the kernel's virtual decoder. |
| [os-job.yml](../.github/workflows/os-job.yml) | By hand only, with `os/tools/hosted`; never on `main` | One command of an agent on a hosted runner: a trial and not a check, public, read-only ([docs/ci.md](docs/ci.md)). |

`kit.yml` belongs to the app framework, not to the OS. `reference/fedora-bootc/` is the earlier Fedora image, kept as a comparison baseline only ([its README](../reference/fedora-bootc/README.md)).

## Naming, as the tree does it today

- **Element folders by role:** `rouge/` for the product, `test/` for the TEST image only, `kernel/`, `nvidia/`, `services/<name>/`, `variants/<name>/`, `oci/<image>/`. Element names are lower case with hyphens.
- **Files beside their element:** `os/files/<name>/`, with `<name>` the element's name or its area. Exceptions: `files/bootc/` serves `bootc-config.bst` and `bootc.bst`; `files/oci/` serves `rouge/oci-tools.bst`; `files/test/` serves `test/autologin.bst` and `test/sleep-evidence.bst`; `files/test-graphics/` serves `test/graphics-helper.bst`; the account service keeps its files in its crate (`os/accounts/own/`).
- **Installed names:** our units, programs and drop-ins start with `rouge-` (`rouge-machine-area.service`, `50-rouge-volatile.toml`); helpers go under `/usr/libexec/rouge/`. Test-only things say `rouge-test` (`rouge-test-journal.service`, `05-rouge-test.preset`, `/usr/libexec/rouge-test/`).
- **Images:** `rouge`, `rouge-test`, `rouge-nvidia`, and `rouge-lab` for the lab's package. Exception: their `os-release` variant IDs are `base`, `test` and `nvidia`.
- **Graphics test tools** go by several names: `os/graphics-test/`, `files/test-graphics/`, `include/graphics-test-sources.yml`, `test/gfx-client.bst`, `rouge-test-graphics`.
- **Plugins:** `os/plugins/` holds our local plugins; `os/elements/plugins/` holds the junctions to upstream plugin packages.
- **Tools:** scripts without an extension; Python helpers with `.py`, sometimes beside a script of the same name (`own-cache`, `own-cache.py`). `build-again` is Python without the extension.
- **Test files:** suites are `<name>.py`. Names mix hyphens (`accounts-guest.py`) and underscores (`integrity_groups.py`, `test_harness.py`).
- **Test IDs:** a letter, or two, and a number. The same letter means different things in different suites: see the next section.

### What the test letters mean

| Suite | Letters |
| --- | --- |
| `integrity.py` | `B` baseline (the untouched disk); `T` tamper, numbered as in spec 21 section 9.1, with lettered sub-results such as `T4a`; `E` state kept or lost across a reboot (`E1` is spec 21's T9); `V` the fs-verity reproduction; `S` start-up; `SL` sleep; `P` product image (`P0`, `P1`, `P2`; `PN` for `rouge-nvidia`; `PD`, and `PC` with `PA` and `PE`, what the product image refuses); `U` update and factory reset; `MS` the machine's secret; `G` graphics; `M` memory; `D` the development door and the dev image without a TPM; `N` Node; `F` fonts; `DL` an app delivered from a repository; `BT` Bluetooth; `LV` leaving: a restart or sign-out with a person signed in. |
| `accounts.py` | `O` the ordinary path; `F` Flatpak (`F14` is the App Store's service); `SV` the service skeleton and the machine area's limits; `AN` what each person said an app may do; `CT` containers; `HC` the hard conditions; `GB` what a sign-out gives back; `TR` the two layouts of a folder; `AD` speaker protection; `RT-<part>` request times; stress parts `A`, `B-*`, `CDE`, `F`, `P-power`, `P-kill` (P is password changes, not product), each part's stress result recorded as `S-<part>`. |
| `updates.py` | `M-<tag>` measurement, `F-<tag>` failure path, `S-<name>` updates in sequence, `R` room for an update, `I` the install command, `P-<a, b or c>` power cuts. |

Spec 22's promises are also called P1 to P10; they are not test IDs.

## Where a new thing goes

- **An element:** in the role folder under `os/elements/`. If both the product and the TEST image need it, list it in `rouge/system.bst` (or in `oci/stack.bst`); if only the TEST image, in `oci/test/stack.bst`, with a line in `os/files/product-absent` so that no product image can come to carry it. Then add it to the list of our own elements, which is one: `os/tools/own-elements`.
- **A file installed by an element:** `os/files/<element or area>/`, with a `local` source in the element. A crate's files stay in its crate.
- **A Rust crate:** its own folder under `os/` with its own `Cargo.lock`. Its element gets the crates with the `cargo-vendor` source ([docs/cargo-source.md](docs/cargo-source.md)); `accounts` and `graphics-test` still list theirs in a `*-sources.yml` in `os/include/`.
- **A service:** follow [docs/service.md](docs/service.md). Ours has its source in `os/services/<name>/`; another team's stays in its own repository. Either way: the element in `os/elements/services/<name>/`, its `allowed-paths` in `os/files/services/<name>/`, its line in `os/files/services/users`, and the element in `os/tools/own-elements`; while it is TEST only, in `os/files/product-absent` too.
- **A test in an existing suite:** a function in the suite. For `integrity.py`, write it in the `integrity_*.py` file of its area, add it to `TESTS` and to exactly one group in `integrity_groups.py` (a line of its own, with its note above it), or the plan job fails; add it to `NEEDS` if it needs a disk not every job makes.
- **A part of the accounts test:** its function (in `accounts.py`, or for Flatpak and the services in `accounts_flatpak.py` and `accounts_services.py`; what parts share is in `accounts_lib.py`), in `accounts.py` its row in `TABLE` (the one place: the job of the short test that runs it, the job of the full test, and its stress line or its test IDs) and the list of parts in the docstring. `accounts.yml` asks the table for its jobs, their arguments and the verdict's wanted list, so it needs no change; `python3 os/tests/accounts.py check`, run in `lint (sources)`, fails a part without a row. Then the table of measured times in [docs/ci.md](docs/ci.md), "The accounts jobs after a build".
- **A script that runs inside a test's machine:** `os/tests/<name>-guest.py`, with what it shares with the others in `os/tests/guest_lib.py`: the `Verdicts` of its checks, and `test_machine_only()`, which one that powers off, restarts, partitions or formats begins with. `Box.push` and `push_file` take `guest_lib.py` along.
- **A wait in such a script:** `guest_lib.wait_for(read, right, seconds)`, in every new script, and in an old one where its wait is changed. `read` gives everything that is judged, in one value, and `right` says whether it is so: waiting for a first sign (a new process, a unit that runs) and then judging what comes later is how a test fails a right image, and so is a fixed pause. Judge the result's `state` and do not read it again; `str()` of the result says what was there and how long it waited. A check that something does **not** happen is not a wait: it needs its whole time.
- **A part of the updates test:** in `updates.py`, its function, its option in `parser()` and its call in `main()`, its row in `TABLE` (the one place for its arguments, test IDs, runner and time limit) and its line in the docstring. `updates.yml` asks the table, so it changes only when the part needs images of its own ("Unsigned images and variants", "Seal"). `python3 os/tests/updates.py check`, run in `lint (sources)`, fails a part without a row.
- **A new suite:** `os/tests/<name>.py`, a workflow of its own that `base.yml` calls, and a row in the table below.
- **A tool:** `os/tools/`, if a workflow or a person runs it. A library used only by tests belongs in `os/tests/`, even though `vmtest.py` is not there yet.
- **A workflow step:** in the workflow that owns the job. A new check of the built image goes into [`os/tools/lint-images`](tools/lint-images), which `base.yml`'s lint job runs, not into the workflow.
- **A lab tool:** `lab/`, with a line in [lab/README.md](../lab/README.md).

## Tests

| Suite file | Workflow | Spec or task |
| --- | --- | --- |
| `cannot-start.py` | `integrity.yml` | None: [docs/cannot-start.md](docs/cannot-start.md) |
| `integrity.py` | `integrity.yml` | [21](../specs/21-boot-integrity.md), [08](../specs/08-base-build.md), [22](../specs/22-sleep-and-power.md), [24](../specs/24-performance.md), [28](../specs/28-hardware-profiles.md), [32](../specs/32-guarantees-base-system.md), [34](../specs/34-session.md) |
| `accounts.py` (with `accounts-guest.py` inside the VM) | `accounts.yml` | [26](../specs/26-account-service.md) 12, 13; [04](../specs/04-state-model.md) 14.1; [03](../specs/03-app-model.md) (Flatpak) |
| `test_harness.py`, `test_request_times.py`, `test_person_times.py` | `accounts.yml`, step "Harness rules" | [26](../specs/26-account-service.md) 12 |
| `test_kargs.py`, `test_machine_id.py`, `test_machine_secret.py`, `test_computer.py`, `test_variant_check.py`, `test_node_modules.py`, `test_setup_state.py`, `test_rouge_screen.py`, `test_esp_pieces.py`, `test_wake_holders.py`, `test_app_catalogue.py` | `base.yml`, the lint job | unit tests of tools and of files the image installs |
| `rouge-install-unit.py`, `rouge-installer-unit.py`, `test_enroll.py`, `test_setup_screen_failed.py`, `test_cable_write.py`, `test_unit_locks.py` | `base.yml`, `lint (sources)` ([`os/tools/check-sources`](tools/check-sources)) | unit tests of the installer, its keys and its screen, of `rouge-cable-write`, and of what integrity's G22 compares |
| `cargo_vendor.py` | `base.yml`, the x86_64 image job | [docs/cargo-source.md](docs/cargo-source.md) |
| `updates.py` | `updates.yml` | [29](../specs/29-image-layers.md) 13.4, 14; [08](../specs/08-base-build.md) 10.1; [docs/install.md](docs/install.md) |
| `dev-start.py` | `dev.yml`, `dev start` (aarch64) | D189, T214: the arm64 installer disk starts to a login |
| [`lint-images`](tools/lint-images) | `base.yml`, the lint job, "Lint and measure" | [08](../specs/08-base-build.md) 2.2, [28](../specs/28-hardware-profiles.md) 9, [22](../specs/22-sleep-and-power.md) 11.3 |

Which tests run in which job is written where it is decided, and not repeated here: [`integrity_groups.py`](tests/integrity_groups.py) for `integrity.py`, [`accounts.yml`](../.github/workflows/accounts.yml) and [docs/ci.md](docs/ci.md) ("The accounts jobs after a build") for `accounts.py`, the table in [`updates.py`](tests/updates.py) for `updates.py`.

Helpers in `os/tests/`: `integrity_groups.py` (which group runs which test, and the merge of their results), `verity-repro.py` (pushed into the VM for `V1`), `oci-registry.py` and `make-variant.py` (for `updates.py`). The lab tools `sleep-soak.sh` and `graphics-test.sh` test the real machine and are not run in CI.

Every suite writes `results.json` and `results.md` to its `--out` folder, with one record per ID, and exits non-zero if a result is not a pass (for `integrity.py`, `recorded` is accepted too).

## Running one test

**Without a machine of your own.** Every test needs a sealed, installed image, so the cheap way is to run the suite's workflow by hand against the images of an earlier `base.yml` run. Nothing is built; base runs keep their images for five days.

```sh
gh workflow run integrity.yml -f run-id=<base run> -f kernel=rouge -f only=B0,T1
gh workflow run accounts.yml -f run-id=<base run> -f mode=full -f parts='["O"]'
gh workflow run updates.yml -f run-id=<base run> -f fail=false -f measure=false
```

Give `kernel=rouge` for a run built with our kernel: the dispatch default is `fdsdk`, while `base.yml` builds with `rouge`. Include `B0` when you ask for `E1` or `T10`, which compare with it. If `B0` runs and does not pass, every tamper pass becomes inconclusive.

**Without a VM at all.** These run anywhere with Python 3:

```sh
cd os/tests && python3 -m unittest test_harness
python3 os/tests/integrity_groups.py plan --only B0,E1
```

**On a machine of your own.** `integrity.py` and `updates.py` boot x86_64 guests under KVM, with Ubuntu's OVMF paths (`vmtest.py`), so they need an x86_64 Linux host with KVM, QEMU, OVMF, swtpm, qemu-nbd, fsverity, sbsigntool and the `virt-firmware` Python package. The owner's Mac and its OrbStack machines are not such a host. The steps are those of `integrity.yml`, read from the workflow:

1. Get the images: download the `image-x86_64` artifact of a base run. Decompress `rouge-test-x86_64.oci.tar.zst`, `podman load` it, and tag it `localhost/rouge-test:unsigned`. Unpack `seal-tools-x86_64.tar.zst` into a folder.
2. Make keys: `os/tools/test-keys KEYDIR`.
3. Seal: `sudo SEAL_OUT=SEALDIR os/tools/seal-image TOOLSDIR localhost/rouge-test:unsigned localhost/rouge-test:sealed KEYDIR`.
4. Install: `sudo os/tools/make-disk-subvol localhost/rouge-test:sealed DISK.raw 12G 1G`.
5. Run: `sudo python3 os/tests/integrity.py --disk DISK.raw --keys KEYDIR --dump SEALDIR/rootfs.dump.zst --uki-cmdline SEALDIR/uki-cmdline.txt --tools TOOLSDIR --kernel rouge --out OUTDIR --only B0`.

`P0` and `P1` also need the product image sealed with a second set of keys and installed (`--product-disk`, `--product-keys`); `PN` needs `rouge-nvidia` the same way (`--product-nvidia-disk`); `U1` needs image B (`--image-b-disk`). `integrity.yml` shows how each is made. `accounts.py` takes `--disk`, `--keys`, `--out` and `--parts`, for example `--parts O`; its docstring says it also runs on aarch64 under HVF, which was not checked for this file.

To build the images yourself rather than download them, follow [08](../specs/08-base-build.md) section 3. In an OrbStack machine on the owner's Mac, run every build through the shared lock, `build/locks/heavy <command>` (see AGENTS.md). aarch64 was booted by hand under emulation ([08](../specs/08-base-build.md) section 9.3); in CI, the integrity, accounts and updates suites run on x86_64 only, and on aarch64 `dev-start.py` starts the dev image's installer disk to a login.
