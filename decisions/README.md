# Decision records

This folder holds one record per core decision about Rouge: what was decided, why, what else was considered, and what it costs. Each record is written for a reader who was not part of the discussion. Decisions that were later changed keep their record, marked superseded or refined, so the history of the thinking can be followed: for example from a Fedora base ([D9](D009-fedora-bootc-base.md)) to a from-source base ([D18](D018-from-source-base.md)), or from no machine-wide settings ([D22](D022-multi-user.md)) to a small shared config ([D30](D030-shared-config.md)), to a shared runtime cache ([D31](D031-runtime-cache.md)), to no shared cache ([D34](D034-no-shared-cache.md)).

## How decisions are made

Rouge is run by its owner, who makes the product decisions, working with AI agents. An orchestrator agent plans the work, writes the specs and proposes options; other agents research and implement. A record says who decided:

- **owner:** the owner decided, often after an analysis in the specs;
- **owner on the orchestrator's proposal:** the owner accepted a specific proposal;
- **orchestrator:** a working rule or plan set by the orchestrator within what the owner had approved;
- **kit coordinator**, or another area's coordinator: a design within that area, settled by the agent that coordinates it. The owner may change it.

Where the owner chose among a coordinator's proposals, or gave the direction and left the mechanism to a coordinator, the record says that in the same field.

The analysis behind most decisions lives in the specs, in [../specs/](../specs/README.md). The records point to them rather than repeat them. The one-line list of every decision and every open question is [../specs/open-questions.md](../specs/open-questions.md); the IDs here are the IDs there. Open questions are referred to by their ID (Q4, Q12 and so on) and are listed in that file.

Records D1 to D39, D100 and D101 were written after the fact, on 2026-12-10, from the specs and from the owner's words as recorded when each decision was made. Where no reason was recorded, the record says so rather than supplying one.

## Format

File name: the ID padded to three digits, then a short slug, for example `D018-from-source-base.md`.

Each file starts with a YAML front matter block:

| Field | Meaning |
| --- | --- |
| `id` | The decision's ID, as in `open-questions.md` |
| `title` | A one-line statement of the decision |
| `status` | `decided` (in force), `refined` (in force, but narrowed by a later decision) or `superseded` (replaced by a later decision) |
| `date` | When it was decided |
| `decided_by` | `owner`, `owner on the orchestrator's proposal`, `orchestrator`, `kit coordinator` (or another area's), or a few words where it was shared |
| `supersedes` | IDs this decision replaces |
| `superseded_by` | IDs that replace it |
| `refined_by` | IDs of later decisions that narrow it or make it more precise |
| `refines` | IDs of earlier decisions that this one narrows or makes more precise |
| `specs` | The spec files that hold the detail, from the repository root |

A record stays `decided` while it holds: `refined_by` names what was made more precise later, and `refined` is for a decision that was narrowed.

A text with a colon in it, or one that begins with a quotation mark, goes in quotation marks, so that the block stays valid YAML.

The body follows the same order in every record:

1. The decision, in one or two sentences, then its status, date and who decided.
2. **Context:** the problem and what was known.
3. **Options considered.**
4. **Why:** the reasons actually given. A preference, a constraint or a bet is called what it is.
5. **Costs and accepted consequences.**
6. **Supersedes and superseded by.**
7. **Where the detail lives:** links to the specs.

Operational decisions (how work is delegated, who commits, which machine runs builds) have short records.

## Index

Each group is in the order of the IDs. A row is the title, the state and the date of the record's own header.

Run `python3 tools/decisions` before you commit a record. It names each record whose row is missing or differs, prints the row to paste, and names each header that is not valid YAML. Most records land with `[skip ci]`, which no workflow sees; a push without it that changes this folder is checked by the workflow `decisions`.

### Project and process

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D2](D002-product-for-others.md) | A product for others to install, probably open source | refined | 2026-12-10 |
| [D3](D003-desktop-style.md) | The desktop draws on Olo, with a modern style, and not on COSMIC | decided | 2026-12-10 |
| [D7](D007-github-builds-orbstack.md) | Builds run on GitHub; OrbStack for local Linux machines | decided | 2026-12-10 |
| [D8](D008-agent-delegation.md) | Delegated work goes to Claude 5.5 agents; Codex is the escape hatch | decided | 2026-12-10 |
| [D12](D012-repository-name.md) | The repository is rougeos/rouge | refined | 2026-12-10 |
| [D14](D014-qemu-boot-tests.md) | Boot tests on the Mac use QEMU with swtpm | decided | 2026-12-10 |
| [D15](D015-public-repository.md) | The repository is public | decided | 2026-12-10 |
| [D16](D016-who-commits.md) | The orchestrator commits; delegated agents do not | refined | 2026-12-10 |
| [D17](D017-local-build-machine.md) | Local builds and boot tests run on the development Mac for now | decided | 2026-12-10 |
| [D29](D029-work-branches.md) | Delegated agents may push to a named work branch | decided | 2026-12-10 |
| [D73](D073-one-repository-for-now.md) | One repository for the OS, the shell and the framework, for now | decided | 2026-12-15 |
| [D77](D077-a-task-board.md) | A task board, one Markdown file per task that agents keep current, and an app built with our framework to watch them | decided | 2026-12-16 |
| [D78](D078-the-task-board-routes-work.md) | The task board routes work, by area to a coordinator, and to the owner's inbox when a task waits on them | decided | 2026-12-16 |
| [D79](D079-kit-checks-on-github-actions-asynchronously.md) | The framework's full checks run on GitHub Actions, on standard runners, and nobody waits for them | decided | 2026-12-16 |
| [D122](D122-mit-license.md) | The license is MIT, for now | superseded | 2026-12-11 |
| [D139](D139-open-source-product-standard.md) | Open source, held to the standard of a commercial product; cloud services may be closed | decided | 2026-12-14 |
| [D162](D162-github-team-plan-and-50-gb-cache.md) | The GitHub organization is on the Team plan, with a 50 GB build cache | decided | 2026-12-17 |
| [D163](D163-continuous-improvement-agents.md) | Continuous improvement agents that stress-test the desktop and report bugs | decided | 2026-12-17 |
| [D167](D167-order-of-the-next-os-work.md) | The order of the next OS work: graphics, Flatpak apps, snapshots, the installer, hardening alongside | decided | 2026-12-17 |
| [D194](D194-versions-follow-the-reference-apps-scheme.md) | Versions follow the reference app's scheme, 1.<UTC date>.<N>, with the date and N taken from the commit | decided | 2026-12-21 |
| [D221](D221-attribution-licensed-data-with-notices.md) | Three sets of data under Creative Commons Attribution licences go in the repository, each with a notice; the product will show the notices | decided | 2026-12-22 |
| [D401](D401-github-enterprise-plan.md) | The GitHub organization is on the Enterprise plan, for 500 jobs at once | decided | 2026-12-22 |
| [D477](D477-gpl3-with-permissive-kit-and-cla.md) | The repository is GPL-3.0-only, with kit under MIT OR Apache-2.0, external GPL kept separate, and a CLA for relicensing | decided | 2026-12-29 |
| [D478](D478-a-screen-reader-in-the-first-release.md) | The first release has a screen reader of the system's own, built on Orca and eSpeak NG | decided | 2026-12-29 |
| [D479](D479-video-formats-chip-first-then-the-systems-decoders.md) | Video plays on the video chip where there is one, and otherwise with decoders that the system provides | decided | 2026-12-29 |
| [D480](D480-keeping-a-window-out-of-captures.md) | Our apps can keep a window out of captures, and kept pictures of windows are deleted at once | decided | 2026-12-30 |
| [D481](D481-accents-are-made-by-the-desktop.md) | The desktop makes the accents in every app, and a held letter offers its accents | decided | 2026-12-30 |
| [D482](D482-the-screen-reader-runs-in-setup.md) | The screen reader itself runs in setup and in the installer, and sign-in remembers that it was on | decided | 2026-12-30 |
| [D483](D483-the-terminal-is-built-on-ghosttys-engine.md) | The Terminal is built on Ghostty's text engine | decided | 2026-12-30 |
| [D484](D484-a-small-floating-piece-of-an-app.md) | Any installed app may keep a small piece over the other windows, within tight limits | decided | 2026-12-30 |
| [D485](D485-an-app-with-no-window-is-not-shown-as-running.md) | An app that stays running without a window quits, and looks closed, like any other app | decided | 2026-12-29 |
| [D486](D486-room-for-a-small-write.md) | App databases keep room for a small write on a full disk | decided | 2026-12-30 |
| [D487](D487-an-app-may-hold-the-pointer.md) | An app may hold the mouse pointer, and the person always gets it back | decided | 2026-12-30 |
| [D488](D488-the-menu-bar-comes-down-over-full-screen.md) | The menu bar comes down over an app in full screen, and no app can keep it away | decided | 2026-12-31 |
| [D600](D600-feature-names-across-languages.md) | Which feature names stay in English across languages | decided | 2026-12-30 |

### Base and build

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D1](D001-both-architectures.md) | Target both x86_64 and aarch64 | refined | 2026-12-10 |
| [D9](D009-fedora-bootc-base.md) | The base is Fedora image mode (bootc) | superseded | 2026-12-10 |
| [D10](D010-reproducibility-definition.md) | "Reproducible" means pinned inputs now, bit-for-bit as a measured goal | decided | 2026-12-10 |
| [D11](D011-built-upon-fedora.md) | Being "built upon Fedora" is accepted | superseded | 2026-12-10 |
| [D13](D013-nvidia-day-one.md) | Nvidia is supported on day one | decided | 2026-12-10 |
| [D18](D018-from-source-base.md) | The base is built from source with BuildStream on freedesktop-sdk | decided | 2026-12-10 |
| [D19](D019-from-source-checkpoint.md) | The from-source switch is tested against a two-week plan and exit criteria | decided | 2026-12-10 |
| [D20](D020-public-build-caches.md) | Builds start on public caches only; our own cache is deferred | decided | 2026-12-10 |
| [D27](D027-image-on-ghcr.md) | The OS image is published to GHCR for now | decided | 2026-12-10 |
| [D101](D101-disk-layout.md) | Disk layout: an EFI partition plus one btrfs partition | decided | 2026-12-10 |
| [D102](D102-os-integrity-guarantee.md) | A hard guarantee that the OS is exactly what was shipped | refined | 2026-12-10 |
| [D103](D103-integrity-guarantee-scope.md) | What the integrity guarantee covers, and what it cannot | refined | 2026-12-10 |
| [D104](D104-x86-first-aarch64-on-mac.md) | x86_64 first for now; aarch64 boot-tested on the owner's Mac | decided | 2026-12-10 |
| [D105](D105-github-cache-for-our-elements.md) | Our own build results are cached with GitHub's built-in cache | decided | 2026-12-10 |
| [D106](D106-secure-boot-encouraged.md) | Secure Boot is strongly encouraged, not mandatory | decided | 2026-12-11 |
| [D107](D107-separate-debug-key.md) | Debug builds are signed with a separate key that product machines never trust | decided | 2026-12-11 |
| [D109](D109-stay-on-from-source-base.md) | The from-source base stays, with some exit criteria not yet met | decided | 2026-12-11 |
| [D121](D121-signing-keys.md) | Signing starts with a key held as a GitHub secret; machines trust two keys so keys can be rotated | refined | 2026-12-11 |
| [D123](D123-keep-systemd.md) | systemd stays as the init and service manager, behind our own interfaces | decided | 2026-12-11 |
| [D125](D125-second-key-offline.md) | The second trusted signing key is generated and kept offline by the owner | decided | 2026-12-11 |
| [D132](D132-performance-like-cachyos.md) | Performance tuning takes inspiration from CachyOS | decided | 2026-12-12 |
| [D133](D133-lab-test-keys.md) | Lab machines trust one long-lived test key; the real keys wait for the signing job | decided | 2026-12-14 |
| [D138](D138-telemetry-and-error-reporting.md) | Rouge will have telemetry and error reporting | decided | 2026-12-14 |
| [D140](D140-fast-start-no-performance-left.md) | The OS starts as quickly as possible and leaves no performance on the table | decided | 2026-12-15 |
| [D141](D141-own-layer-cutting-tool.md) | The image is cut into layers by our own tool, inspired by chunkah | decided | 2026-12-15 |
| [D142](D142-base-and-nvidia-images.md) | A base image and an Nvidia image, built and released together; small hardware differences by detection in every image | decided | 2026-12-15 |
| [D156](D156-nvidia-files-in-published-images.md) | Nvidia's proprietary driver files may be included in the images we publish | decided | 2026-12-16 |
| [D157](D157-restart-after-kernel-stop.md) | After a kernel stop the product restarts by itself and keeps a record of what happened | decided | 2026-12-16 |
| [D160](D160-no-third-image-for-older-nvidia-cards.md) | No third image for older Nvidia cards, for now | decided | 2026-12-17 |
| [D176](D176-one-aarch64-image-4k-disk-formats.md) | One aarch64 image for 4 KiB and 16 KiB page kernels; disk formats use 4 KiB blocks everywhere | decided | 2026-12-19 |
| [D178](D178-nothing-from-outside-the-signed-image.md) | Product images take no credentials, add-ons or extension images from outside the signed image | decided | 2026-12-19 |
| [D179](D179-published-javascript-packages-as-sources.md) | A published JavaScript package may be a build input when it is text, pinned by hash, and holds no machine code | decided | 2026-12-19 |
| [D180](D180-machine-id-without-a-tpm.md) | Without a TPM, the machine ID is a random ID kept on the machine's own subvolume | decided | 2026-12-19 |
| [D181](D181-machine-secret-seam.md) | The machine's secret comes through one seam, with one program per kind of keeper | decided | 2026-12-19 |
| [D185](D185-after-going-back-the-version-left-is-set-aside.md) | After a rollback, the version left is never taken automatically again; it is still offered with a warning, the failure is reported, and automatic updates resume with a later version | decided | 2026-12-21 |
| [D188](D188-no-security-chip-the-product-refuses-a-variant-installs.md) | Without a security chip the product image refuses to install; a separate, harder-to-find variant installs with a passphrase at start or with no protection | decided | 2026-12-21 |
| [D189](D189-the-dev-image-is-published-as-rouge-dev.md) | The TEST/dev image is published for anyone as rouge-dev, for both architectures, with its installer disk in a rolling release | decided | 2026-12-21 |

### Hardware and power

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D117](D117-first-hardware.md) | First real hardware: two Apple Silicon Macs, a Framework 13 and probably an Alienware desktop | refined | 2026-12-11 |
| [D119](D119-sleep-and-power.md) | Sleep and power management on laptops are paramount | decided | 2026-12-11 |
| [D130](D130-framework-13-sleep-reference.md) | The Framework 13 is the reference machine for sleep, for now; the board is the Intel Core Ultra X7 358H | decided | 2026-12-11 |
| [D135](D135-sleep-choices.md) | Sleep and power: the targets, the key in memory during sleep, a closed lid sleeps, power fixes in our kernel | decided | 2026-12-14 |
| [D136](D136-certified-for-rouge.md) | There will be a "certified for Rouge" programme for hardware | decided | 2026-12-14 |
| [D137](D137-hardware-profiles.md) | One image, with a profile per machine, instead of an image per hardware configuration | refined | 2026-12-14 |
| [D165](D165-disk-swap-and-hibernation.md) | Rouge will have swap on disk and hibernation | decided | 2026-12-17 |
| [D166](D166-three-sleep-rules.md) | Three sleep rules from the lab desktop: a wake list, back to sleep after an idle wake, a mark before each sleep | decided | 2026-12-17 |
| [D177](D177-hardware-variants-in-our-tree.md) | A hardware variant is a build option of our image, with its element files in our tree and its sources in its own project | decided | 2026-12-19 |
| [D186](D186-hardware-variants-the-owners-calls.md) | Hardware variants: the Mac project's kernel sources become public, its coordinator owns its folders here, Apple's firmware is taken from the Mac at install, and a variant is sealed with the product's keys | decided | 2026-12-21 |
| [D187](D187-two-arm64-kernels.md) | Two arm64 kernels: ours for arm64 machines in general, the Mac project's for Macs; a Mac image for development may be published on the hardware project's own start tests | decided | 2026-12-21 |
| [D192](D192-sound-tuned-per-hardware.md) | Sound is to be tuned for each hardware model, with signal processing that gets more out of its speakers | decided | 2026-12-21 |
| [D193](D193-the-mac-work-lives-in-this-repository.md) | The Mac hardware work lives in this repository, its kernel patches in a folder under the GPL; notes on Apple's interfaces stay in a private repository | refined | 2026-12-21 |
| [D195](D195-the-mac-kernel-lives-in-a-fork-of-our-own.md) | The Mac variant's kernel lives in a fork of our own, with our patches as commits there; this repository stays MIT only | decided | 2026-12-21 |
| [D300](D300-power-brightness-defaults.md) | Automatic brightness and keyboard backlight defaults | decided | 2026-12-24 |
| [D301](D301-apple-silicon-x86-containers-deferred.md) | Defer x86_64 container translation on Apple Silicon Macs | decided | 2026-12-26 |
| [D302](D302-rouge-only-apple-silicon-firmware-source.md) | Offline firmware source for Rouge-only Apple Silicon installs | decided | 2026-12-29 |
| [D405](D405-only-the-protection-service-unlocks-the-speakers.md) | On the Mac variant only the sound protection service may unlock the speakers, by a small check in our kernel fork | decided | 2026-12-23 |

### Users, files and state

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D22](D022-multi-user.md) | Multi-user, with no machine-wide shared settings | refined | 2026-12-10 |
| [D25](D025-three-folders.md) | Each user's folder holds exactly apps, config and user | refined | 2026-12-10 |
| [D28](D028-verified-os-encrypted-users.md) | A verified, unencrypted OS; each user's folder encrypted and unlocked at sign-in | refined | 2026-12-10 |
| [D30](D030-shared-config.md) | A small shared config store for the machine | refined | 2026-12-10 |
| [D31](D031-runtime-cache.md) | Beyond the OS, the machine holds shared values and a runtime cache | superseded | 2026-12-10 |
| [D33](D033-hostname-in-shared-config.md) | The hostname is stored in shared config | decided | 2026-12-10 |
| [D35](D035-share-wifi-bluetooth.md) | Shared config holds all Wi-Fi networks and all Bluetooth devices | refined | 2026-12-10 |
| [D36](D036-btrfs.md) | The filesystem is btrfs | decided | 2026-12-10 |
| [D110](D110-machine-area.md) | Shared config sits in one small encrypted area, opened by the TPM or by any user signing in | decided | 2026-12-11 |
| [D111](D111-account-cards.md) | Account cards are kept at machine level, readable before sign-in | decided | 2026-12-11 |
| [D112](D112-administration.md) | Administrators manage the machine; each user can wipe their own account; only an administrator can factory-reset | refined | 2026-12-11 |
| [D113](D113-before-sign-in.md) | Before anyone signs in, only time sync and OS updates run | decided | 2026-12-11 |
| [D114](D114-homed-behind-our-front-end.md) | Accounts build on systemd-homed behind our own front end, if it passes a stress test | superseded | 2026-12-11 |
| [D120](D120-tpm-bound-user-folders.md) | Each user's folder key is bound to the TPM as well as the password, with a recovery key | decided | 2026-12-11 |
| [D128](D128-wipe-own-account.md) | Wiping one's own account removes it and all its data | refined | 2026-12-11 |
| [D131](D131-last-administrator.md) | The last administrator cannot wipe their own account; a machine no administrator can open is reinstalled; wiping leaves backups alone | decided | 2026-12-11 |
| [D134](D134-own-account-service.md) | We own the account service end to end; systemd-homed is replaced | decided | 2026-12-14 |
| [D155](D155-folders-sized-to-set-aside-space.md) | A user's folder is never larger than the disk space set aside for it | decided | 2026-12-16 |
| [D158](D158-no-cross-user-data-access.md) | No access to another user's data | decided | 2026-12-16 |
| [D169](D169-great-built-in-smb.md) | Great, bulletproof SMB support built into the OS | decided | 2026-12-17 |
| [D198](D198-subordinate-ids-from-a-fixed-rule.md) | An account's subordinate IDs, for its rootless containers, come from a fixed rule on its ID and are stored nowhere; 1,023 accounts on a machine | decided | 2026-12-22 |
| [D404](D404-a-folders-shrink-is-made-cheap-and-leaves-the-sign-out.md) | A folder's resizing is kept and made cheap, the giving back leaves the sign-out, and the limit by quota keeps being tested | decided | 2026-12-23 |
| [D407](D407-the-standard-folders-of-a-person.md) | A new account has Documents, Downloads and Projects, with capitalized English names on disk | decided | 2026-12-23 |
| [D528](D528-first-setup-handoff.md) | Hand off first setup at sign-in | decided | 2026-12-24 |
| [D529](D529-files-transfer-requests.md) | Record transfer requests before copying or moving files | decided | 2026-12-26 |
| [D530](D530-files-window-views.md) | Remember the Files view and sidebar width per window | decided | 2026-12-26 |
| [D531](D531-files-visible-selection.md) | Keep a highlight by name and kind within an open Files window | decided | 2026-12-26 |
| [D532](D532-open-latest-matching-document.md) | Open the latest matching document in the chosen folder | decided | 2026-12-26 |
| [D533](D533-files-thumbnail-eviction.md) | Evict older Files thumbnails by space used | decided | 2026-12-26 |
| [D534](D534-app-data-account-switch.md) | Allow changes to app data by account | decided | 2026-12-26 |
| [D535](D535-authorized-recovery-copy.md) | Let a recovery copy finish from the file already opened | decided | 2026-12-26 |
| [D536](D536-folder-copy-name.md) | Give a copied folder its requested name from the start | decided | 2026-12-26 |
| [D537](D537-productivity-suite.md) | Add word processing, spreadsheets and presentations to the first-party apps | decided | 2026-12-26 |
| [D538](D538-store-sqlite-index.md) | Reuse the Store’s search index across launches | decided | 2026-12-26 |
| [D539](D539-store-screenshots.md) | Serve Store screenshots through the registry | decided | 2026-12-26 |
| [D540](D540-store-update-now.md) | Let people start app updates while using the computer | decided | 2026-12-26 |
| [D541](D541-task-manager-quit-scope.md) | Quit one running copy or the whole app group | decided | 2026-12-26 |
| [D542](D542-preview-document-windows.md) | Open another document in a new Preview window | decided | 2026-12-26 |
| [D543](D543-notes-defer-recovery-file.md) | Defer a second recovery file for Notes | decided | 2026-12-26 |
| [D544](D544-standalone-apps.md) | Publish Cosmos and Apple ecosystem support as standalone apps | decided | 2026-12-26 |
| [D545](D545-refuse-temporary-home-writes.md) | Start by refusing writes at the top of a temporary Home | superseded | 2026-12-27 |
| [D546](D546-files-folder-sort.md) | Remember a folder’s sort order for future visits | decided | 2026-12-27 |
| [D547](D547-quick-look-pdf-pages.md) | Read every page of a PDF in Files Quick Look | decided | 2026-12-27 |
| [D548](D548-files-verified-move.md) | Remove the unchanged original after a verified move to another disk | decided | 2026-12-27 |
| [D549](D549-files-stopped-folder.md) | Keep completed files and show the stopped result in the same transfer | decided | 2026-12-27 |
| [D550](D550-files-transfer-window.md) | Keep all Files transfers in one window | refined | 2026-12-27 |
| [D551](D551-first-setup-appearance.md) | Finish first setup with appearance | decided | 2026-12-27 |
| [D552](D552-software-name.md) | Call the app for finding and managing apps Software | decided | 2026-12-27 |
| [D553](D553-files-folder-grouping.md) | Remember grouping per folder and start Applications grouped by status | decided | 2026-12-27 |
| [D554](D554-window-state-reserve.md) | Reserve space for app window state | decided | 2026-12-27 |
| [D555](D555-cosmos-window.md) | Choose tab placement and the address control independently in Cosmos | superseded | 2026-12-27 |
| [D556](D556-files-new-window-folder.md) | Open a new Files window in the current folder | decided | 2026-12-27 |
| [D557](D557-software-streaming-reader.md) | Read Software catalogs with our own streaming parser | decided | 2026-12-27 |
| [D558](D558-files-thumbnail-budget.md) | Share up to 100 MB of Files thumbnails per account | decided | 2026-12-27 |
| [D559](D559-files-crash-recovery.md) | Offer once to reopen windows after a confirmed Files crash | decided | 2026-12-27 |
| [D560](D560-files-rename-visible-name.md) | Start a rename with the name shown in Files | decided | 2026-12-28 |
| [D561](D561-files-temporary-window.md) | Offer a temporary Files window or Retry when window storage fails | decided | 2026-12-28 |
| [D562](D562-usb-writer-hosts.md) | Prepare a PC installer on Windows, Linux and macOS | decided | 2026-12-28 |
| [D563](D563-files-drag-between-disks.md) | Copy by default when dragging between disks | decided | 2026-12-28 |
| [D566](D566-files-finished-transfers.md) | Clear successful Files transfers after a short pause | decided | 2026-12-29 |
| [D567](D567-yarn-package-manager.md) | TypeScript workspaces use Vite+ (vp) over Yarn 4 in node_modules mode with exact versions, zero warnings, lint/format, and Vitest | decided | 2026-12-29 |
| [D569](D569-an-external-drive-asks-once-and-then-opens-by-itself.md) | An external drive asks once and then opens by itself | decided | 2026-12-29 |
| [D570](D570-a-ready-made-web-engine-on-the-development-image.md) | The development image may carry a ready-made web engine until ours is built | decided | 2026-12-30 |
| [D571](D571-swap-and-hibernation-of-our-own.md) | Swap and hibernation of our own, in encrypted files on the main partition | decided | 2026-12-30 |
| [D572](D572-models-that-run-on-the-computer.md) | Help from models that run on the computer itself is part of the vision, with one shared copy and nothing sent away by itself | decided | 2026-12-30 |
| [D573](D573-an-administrator-may-add-a-certificate.md) | An administrator may add a company's or school's certificate to a computer, with their password each time | decided | 2026-12-31 |
| [D574](D574-a-neutral-name-for-the-permission-section.md) | The section in which a package says that its app records has a name that is not ours | decided | 2026-12-31 |
| [D575](D575-command-escape-or-a-swipe-up-returns-to-the-desktop.md) | Command-Escape, or a swipe up on the touchpad, always returns to the desktop | decided | 2026-12-31 |
| [D576](D576-first-setup-privacy.md) | Start all three privacy switches on during first setup | decided | 2026-12-31 |
| [D577](D577-home-holds-files-apps-config-and-trash.md) | A person's Home holds four folders, files, apps, config and trash, and cannot be changed itself | decided | 2026-12-31 |
| [D578](D578-settings-of-our-apps-inside-settings.md) | The settings of our own apps stand inside Settings, under Apps and the app's name | decided | 2027-01-01 |
| [D579](D579-shared-parts-come-from-flatport-first.md) | The parts that apps share come from Flatport first, and from Flathub when Flatport has not got them | decided | 2027-01-01 |
| [D580](D580-one-small-machine-for-x86-programs-on-apple-silicon.md) | Programs for Intel and AMD processors run on Apple Silicon Macs in one small hidden machine of the system's | decided | 2027-01-01 |
| [D581](D581-two-layouts-for-cosmos.md) | Cosmos has two layouts, tabs on top with an address bar or tabs on the left with a palette | decided | 2027-01-01 |
| [D582](D582-pinned-tabs-and-bookmarks-in-cosmos.md) | In Cosmos a pinned tab is one lasting item, and a bookmark is too when the tabs are on the left | decided | 2027-01-01 |
| [D583](D583-how-much-disk-swap-may-take.md) | How much of the disk swap may take | decided | 2027-01-01 |
| [D584](D584-dev-environments-do-not-reach-the-computers-programs.md) | A dev environment does not reach the programs of the computer, nor another environment | decided | 2027-01-02 |
| [D585](D585-apps-that-need-to-run-commands-on-the-computer.md) | An app that is useless without running commands on the computer needs Developer Mode, and opens only when it is linked | decided | 2027-01-02 |
| [D586](D586-a-folder-that-an-app-names-is-made-after-a-yes.md) | A folder that an app names and the person does not have is made when they say yes to it | decided | 2027-01-02 |
| [D587](D587-other-devices-two-permissions-asked-together.md) | Finding other devices and being found by them are two permissions, asked for together | decided | 2027-01-02 |
| [D568](D568-32-bit-programs-through-a-translator.md) | 32-bit programs go on through a translator of our own, and Steam is tried with it | decided | 2026-12-29 |

### Apps

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D21](D021-flatpak.md) | The app model is Flatpak | refined | 2026-12-10 |
| [D24](D024-app-access.md) | Apps reach their own folder and the user's files, not other apps or settings | decided | 2026-12-10 |
| [D26](D026-apps-read-write-user-files.md) | Apps get read-write access to all of the user's files | decided | 2026-12-10 |
| [D32](D032-app-folders-hold-data.md) | An app's folder holds its data, not necessarily its code | refined | 2026-12-10 |
| [D34](D034-no-shared-cache.md) | No shared cache for now; each user's apps and runtimes are their own | decided | 2026-12-10 |
| [D108](D108-flatpak-app-data-patch.md) | We carry a small Flatpak patch so app data lives in apps/<app>/, and offer it upstream | decided | 2026-12-11 |
| [D118](D118-x11-through-xwayland.md) | X11 apps are allowed through an optional XWayland in a separate process | decided | 2026-12-11 |
| [D124](D124-all-of-flathub.md) | The app catalog includes all of Flathub | refined | 2026-12-11 |
| [D127](D127-flathub-direct-first.md) | Flathub is added through its own servers at first, beside our own registry | decided | 2026-12-11 |
| [D143](D143-one-permission-dialog-at-first-launch.md) | An app asks for its permissions once, in one dialog at first launch | decided | 2026-12-15 |
| [D144](D144-verified-program.md) | A "verified" program in our own Flatpak registry, shown in the store and in the permission dialog | decided | 2026-12-15 |
| [D145](D145-drm-media-playback.md) | Full DRM support for media playback; the target is full Netflix support in the browser | decided | 2026-12-15 |
| [D149](D149-cloud-sync-for-apps.md) | Cloud services for apps to sync their data, in the manner of iCloud sync | decided | 2026-12-15 |
| [D150](D150-self-hosted-server.md) | A self-hosted server for people who want the cloud services without going through us | decided | 2026-12-15 |
| [D153](D153-payment-services-for-apps.md) | Payment services for apps, without a 30% cut | decided | 2026-12-15 |
| [D159](D159-drm-launch-bar-and-first-steps.md) | DRM: at launch, the best quality any Linux browser gets; our own Widevine agreement; no hardware-level DRM for now | decided | 2026-12-17 |
| [D164](D164-chatgpt-and-claude-desktop-apps.md) | The ChatGPT and Claude desktop apps run on Rouge; the project makes a Flatpak where the vendor has none | decided | 2026-12-17 |
| [D170](D170-seamless-app-updates.md) | Apps that restore their exact state can be updated in the background, behind a picture of their window | decided | 2026-12-18 |
| [D183](D183-an-apps-name-only-restricts.md) | A service trusts an app's identity only to restrict, never to grant; an unsandboxed program is the person | decided | 2026-12-21 |
| [D184](D184-app-permissions-start-from-block-everything.md) | An app's permissions start from "block everything"; each one is audited and kept, changed or removed | decided | 2026-12-21 |
| [D190](D190-app-permissions-first-rulings.md) | App permissions, the first rulings: no way out of the sandbox, the graphics card and sound playback given, recording, notifications and the user folder on a yes, nothing exposed that need not be | decided | 2026-12-21 |
| [D191](D191-core-apps-start-in-the-image-as-flatpaks.md) | Our core apps start in the image as Flatpaks; the newer of the image's copy and an account's own copy is the one that runs | decided | 2026-12-21 |
| [D196](D196-app-permissions-second-rulings.md) | App permissions, the second rulings: a short list of bus names that we serve, one X server per X11 app, the per-app secret store, the appearance settings given, and switches that start by where the app comes from | decided | 2026-12-21 |
| [D199](D199-virtual-input-devices-stay-with-their-app.md) | An app allowed input devices may create virtual ones; they stay with the app that made them; no separate line in the first-launch dialog | decided | 2026-12-22 |
| [D203](D203-how-our-apps-are-built-and-delivered.md) | Our apps live in this repository; installed apps share one framework Flatpak; the desktop, Settings and Files ship in the OS image | decided | 2026-12-21 |
| [D204](D204-an-app-may-give-a-reason-for-each-permission.md) | An app may give a reason for each permission it asks for, and the first-launch dialog shows it | decided | 2026-12-21 |
| [D227](D227-app-ids-under-com-rougeos.md) | Our apps' ids live under com.rougeos, for now | decided | 2026-12-22 |
| [D234](D234-an-app-invites-to-a-page-of-settings.md) | Any installed app may open Settings at a page, on a press by the person, and changes nothing itself | decided | 2026-12-23 |
| [D239](D239-a-file-given-to-an-app.md) | An app reads and saves the file a person gives it; one that only shows files gets reading only | decided | 2026-12-23 |
| [D240](D240-what-every-app-may-do-on-the-desktop.md) | What every app may do on the desktop without asking | decided | 2026-12-23 |
| [D241](D241-an-app-keeps-the-screen-on.md) | An app may keep the screen on while its window can be seen, and the menu bar shows which one does | decided | 2026-12-23 |
| [D402](D402-first-party-apps-shared-framework-own-platform.md) | First-party apps share the stock platform and one framework extension, the platform is hosted by us too, and the first signing key is a workflow secret with a second signature | decided | 2026-12-22 |
| [D403](D403-older-account-copy-deleted-at-sign-in.md) | An account's copy of a core app that is not newer than the image's is deleted at sign-in; Flatpak is not changed | decided | 2026-12-22 |
| [D406](D406-app-source-native-format-keys-in-the-image.md) | First-party apps are served in Flatpak's native format as plain files on Cloudflare, and the keys that machines trust live in the OS image only | decided | 2026-12-23 |
| [D408](D408-player-names-an-app-declares.md) | A media app may use the player names its own package declares | decided | 2026-12-23 |
| [D410](D410-the-store-installs-without-a-system-question.md) | The App Store installs an app without a question from the system, which checks that the request comes from our signed store | decided | 2026-12-23 |
| [D411](D411-networkmanager-now-our-own-later.md) | NetworkManager now, hidden behind a service of our own, while a manager of our own is built beside it | decided | 2026-12-27 |
| [D412](D412-vpn-apps-in-the-sandbox.md) | VPN apps such as Tailscale run as sandboxed apps, through an interface of the system | decided | 2026-12-23 |
| [D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md) | No program runs outside the sandbox except the system's own | decided | 2026-12-23 |
| [D414](D414-a-second-name-for-an-app.md) | An app may use names that begin with its own id, and any other only from a list in the OS | decided | 2026-12-27 |
| [D415](D415-the-trash-beside-the-files.md) | The Trash stands beside a person's files, not inside them | superseded | 2026-12-24 |
| [D416](D416-a-version-that-does-not-start-is-left.md) | A new version that does not start is left by the computer itself | decided | 2026-12-26 |
| [D417](D417-some-versions-may-not-be-skipped.md) | Some versions may not be skipped, and the update command takes them by itself | decided | 2026-12-26 |
| [D418](D418-an-apps-own-secret.md) | A sandboxed app gets one secret of its own, kept beside its data | decided | 2026-12-26 |
| [D419](D419-a-woken-thread-runs-at-once.md) | A thread that wakes runs at once, so the desktop needs no real-time priority | decided | 2026-12-25 |
| [D420](D420-dev-mode-and-host-commands.md) | Dev environments appear once an administrator turns on dev mode, and a linked app's host commands run inside the environment | decided | 2026-12-26 |
| [D421](D421-the-computer-keeps-its-language-keyboard-and-time-zone.md) | The computer remembers its own language, keyboard and time zone | decided | 2026-12-26 |
| [D422](D422-a-restart-with-someone-else-signed-in.md) | A restart or a shutdown while someone else is signed in needs an administrator | decided | 2026-12-26 |
| [D423](D423-patches-to-lgpl-and-mpl-projects-stay-here.md) | Our patches to projects under the LGPL or the MPL stay in this repository, each folder with a notice | decided | 2026-12-26 |
| [D424](D424-a-picture-of-ours-from-before-the-kernel.md) | A picture of ours is on the screen from before the kernel starts until the desktop draws | decided | 2026-12-26 |
| [D425](D425-one-screen-when-a-computer-cannot-start.md) | A computer that cannot start says so on one screen, in plain words, with a way to get help | decided | 2026-12-26 |
| [D426](D426-room-for-swap-is-set-aside-at-installation.md) | Room for swap is set aside when Rouge is installed, as large as the computer's memory | decided | 2026-12-26 |
| [D427](D427-a-closed-lid-with-a-monitor-and-the-charger.md) | A laptop stays on with its lid closed while a monitor and the charger are both connected | decided | 2026-12-26 |
| [D428](D428-the-first-installer.md) | The first installer erases one whole disk, works from one USB stick for every PC, and leads a person through protection at start-up | decided | 2026-12-26 |
| [D429](D429-the-public-test-image-is-signed.md) | The public test image is signed with a lasting test key, and the test PC follows it like any other computer | decided | 2026-12-26 |
| [D430](D430-when-an-unused-computer-sleeps.md) | A computer that nobody uses sleeps after 10 minutes on battery and 30 plugged in | decided | 2026-12-26 |
| [D431](D431-the-power-modes-are-a-service-of-our-own.md) | The power modes are a small service of our own | decided | 2026-12-26 |
| [D432](D432-a-person-links-an-app-and-a-server-in-each-environment.md) | An app is linked to a dev environment only by the person, and each environment runs a server for our own terminal | decided | 2026-12-27 |
| [D433](D433-organizations-set-up-and-manage-computers-easily.md) | Setting up and managing the computers of a company or a school is very easy | decided | 2026-12-27 |
| [D434](D434-rich-parental-controls.md) | Rich parental controls for accounts that are not administrators | decided | 2026-12-27 |
| [D435](D435-an-environments-programs-never-read-the-clipboard.md) | A program in a dev environment never reads what was copied by itself; an app with a window pastes after a press | decided | 2026-12-27 |
| [D436](D436-accessories-are-set-up-in-settings.md) | Accessories can be customized in Settings, first those that lack good support on Linux | decided | 2026-12-27 |
| [D437](D437-an-agent-uses-the-persons-apps-without-disturbing.md) | An agent uses the person's own apps, signed in, on a desktop of its own that nobody sees, and never disturbs the person | decided | 2026-12-27 |
| [D438](D438-a-kernel-rule-of-ours-keeps-downloaded-programs-from-running.md) | A small rule of ours, loaded by the unchanged kernel, keeps downloaded programs from running | decided | 2026-12-27 |
| [D439](D439-an-app-that-opens-the-camera-directly-waits-for-the-answer.md) | An app that opens the camera directly is held until the person answers, and closed when the yes is taken back | decided | 2026-12-27 |
| [D440](D440-computers-trust-two-offline-keys.md) | Computers trust only two offline keys, and the key in GitHub is issued by one of them | decided | 2026-12-27 |
| [D441](D441-games-a-game-mode-and-no-exception-for-anti-cheat.md) | A game mode gives the game more of the computer, and no game maker's program runs outside the sandbox | decided | 2026-12-27 |
| [D442](D442-apps-decode-video-in-hardware.md) | An app that may use the graphics card may also use the computer's video decoder, and every video app should | decided | 2026-12-27 |
| [D443](D443-what-the-first-dialog-asks.md) | The first dialog asks for everything an app declares, the microphone and the camera included, and warns when nobody has confirmed who publishes the app | decided | 2026-12-27 |
| [D444](D444-our-own-translator-to-a-macs-video-decoder.md) | The piece between apps and a Mac's video decoder is a library of our own, under MIT | decided | 2026-12-27 |
| [D445](D445-our-chromium-opens-a-macs-video-decoder.md) | Our build of Chromium decodes video in hardware on a Mac, and the change is offered to the Chromium project | decided | 2026-12-27 |
| [D446](D446-our-store-switches-hardware-decoding-on.md) | Our store switches hardware decoding on where an app's makers left it off | decided | 2026-12-27 |
| [D447](D447-the-development-image-has-offline-root-keys-of-its-own.md) | The development image has two offline root keys of its own, and its signing keys are made afresh | decided | 2026-12-27 |
| [D448](D448-every-app-has-a-home-of-its-own.md) | Every app has a Home folder of its own on the disk, from the start | decided | 2026-12-27 |
| [D449](D449-an-image-name-for-each-kind-of-computer.md) | Each kind of computer has an image name of its own | decided | 2026-12-27 |
| [D450](D450-a-package-names-the-microphone-in-a-section-of-ours.md) | A package says that its app records in a section of ours, which other systems pass over | decided | 2026-12-27 |
| [D451](D451-the-list-of-what-a-sandboxed-app-may-reach.md) | The full list of what an app in a sandbox may reach on the session bus is approved | decided | 2026-12-27 |
| [D452](D452-the-microphone-does-not-give-what-the-computer-plays.md) | A yes to the microphone gives an app the microphone alone, never what the computer plays | decided | 2026-12-27 |
| [D453](D453-a-small-server-says-whether-a-computer-is-online.md) | A computer asks a small server of ours whether it is online, and the setup may ask too | decided | 2026-12-28 |
| [D454](D454-each-persons-apps-share-a-network-of-their-own.md) | Each person's apps share a network of their own | decided | 2026-12-28 |
| [D455](D455-a-vpn-carries-one-persons-whole-session.md) | A VPN carries the whole session of the person who turned it on, and nobody else's | decided | 2026-12-28 |
| [D456](D456-two-people-use-an-external-disk-together.md) | Two people use an external disk together, each after opening it at the computer | decided | 2026-12-28 |
| [D457](D457-a-linked-app-opens-in-its-environment.md) | A linked app opens in its environment and shares it, and its first command brings the question | decided | 2026-12-28 |
| [D458](D458-organizations-what-comes-first.md) | For organizations, Rouge aims at four things first, on computers that the organization owns and manages whole | decided | 2026-12-28 |
| [D459](D459-three-sources-of-apps-in-one-order.md) | A new computer knows three sources of apps, Rouge's own, Flatport and Flathub, and prefers them in that order | decided | 2026-12-28 |
| [D460](D460-families-what-comes-first.md) | For families, Rouge aims at four things first, asks for an age group and never watches in secret | decided | 2026-12-28 |
| [D461](D461-networkd-for-the-plumbing-our-own-choosing.md) | Our own network manager chooses, and systemd-networkd does the plumbing under it | decided | 2026-12-28 |
| [D462](D462-who-forgets-a-network-and-whose-wifi-switch.md) | Only an administrator forgets a saved network, and each account keeps its own Wi-Fi switch | decided | 2026-12-28 |
| [D463](D463-installing-beside-windows.md) | Beside Windows, Windows makes the room, our system starts after a short list, and 40 GB is the least | decided | 2026-12-28 |
| [D464](D464-an-administrator-can-give-a-new-password.md) | An administrator can give a person a new password, unless that person turned on advanced protection | decided | 2026-12-28 |
| [D465](D465-who-saved-a-network-may-forget-it.md) | Whoever saved a network may forget it, and an administrator any | decided | 2026-12-28 |
| [D466](D466-choosing-and-losing-a-vpn.md) | Any app may offer a VPN, one is on at a time, and Settings has a page for it | decided | 2026-12-28 |
| [D467](D467-finding-where-the-computer-is.md) | Finding where the computer is goes through a service of ours, offered at the first start | decided | 2026-12-28 |
| [D565](D565-small-services-on-one-cloudflare-worker.md) | Our small services run on one Cloudflare Worker for now | decided | 2026-12-29 |
| [D468](D468-zigs-one-compiled-file.md) | Our build may start from the one compiled file in Zig's own source package | decided | 2026-12-28 |
| [D469](D469-programs-may-take-text-from-a-typing-method.md) | A program may take text from the typing method a person has added | decided | 2026-12-28 |
| [D470](D470-folders-on-a-server-first-version.md) | Using folders on a server comes first; serving folders and company accounts come later | decided | 2026-12-28 |
| [D472](D472-first-network-only-adds-routes-and-name-endings.md) | Only the first network adds further routes and name endings | decided | 2026-12-28 |
| [D473](D473-a-browser-may-lead-back-into-an-app.md) | A browser may lead back into an app by the app's own link | decided | 2026-12-28 |
| [D474](D474-temporary-files-in-one-folder-for-ten-days.md) | An app's temporary files are in one folder, until a restart or for ten days | decided | 2026-12-29 |
| [D475](D475-apps-may-ask-whether-it-is-you.md) | Every app may ask the computer whether it is really you, as one of its permissions | decided | 2026-12-29 |
| [D476](D476-the-development-images-roots-are-kept-in-a-password-manager.md) | The development image's root keys are kept in a password manager, and one command makes them | decided | 2026-12-29 |

### App state and integrations

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D152](D152-built-in-multiplexing-terminal.md) | A built-in multiplexing terminal, in the manner of Rex | decided | 2026-12-15 |
| [D168](D168-quick-look-and-preview.md) | Equivalents of Quick Look and Preview | decided | 2026-12-17 |
| [D500](D500-account-providers-and-protocol-adapters.md) | Account packages and reusable protocol adapters | decided | 2026-12-21 |
| [D501](D501-restoring-work-in-apps.md) | Restore apps, windows and unfinished work on restart | decided | 2026-12-21 |
| [D502](D502-terminal-and-development-images.md) | Terminal and the boundary between development and product images | decided | 2026-12-22 |
| [D503](D503-offline-protocol-adapters.md) | Signed protocol adapters with an offline copy in the image | decided | 2026-12-22 |
| [D504](D504-files-refused-folder-requests.md) | Return a refused folder request to the calling app | decided | 2026-12-23 |
| [D505](D505-rename-without-overwriting.md) | A Kit operation for renaming without overwriting | decided | 2026-12-23 |
| [D506](D506-choosing-default-apps.md) | Choose default apps in Settings and Files | decided | 2026-12-23 |
| [D507](D507-files-thumbnail-storage.md) | Files keeps thumbnails in its own app storage | refined | 2026-12-23 |
| [D508](D508-files-quick-look-and-dialogs.md) | Files ships Quick Look and the native Open and Save dialogs | refined | 2026-12-23 |
| [D509](D509-file-dialogs-in-the-files-process.md) | The Files process hosts Open and Save | refined | 2026-12-23 |
| [D510](D510-preview-starts-with-viewing.md) | Preview starts with viewing images and PDFs | refined | 2026-12-23 |
| [D511](D511-bootable-usb-app.md) | Make a bootable USB drive with a first-party Kit app | decided | 2026-12-23 |
| [D512](D512-agent-manager-scope.md) | Usage, system actions and background work in the agent manager | decided | 2026-12-23 |
| [D513](D513-app-data-cache-and-temporary-folders.md) | Each app has data, cache and temporary folders | decided | 2026-12-23 |
| [D514](D514-files-folder-views.md) | Files offers large icons, a list and columns | decided | 2026-12-23 |
| [D515](D515-first-apps-in-parallel.md) | Start five first-party apps in parallel | decided | 2026-12-23 |
| [D516](D516-private-home-trash.md) | Keep discarded items private from apps with general Home access | decided | 2026-12-23 |
| [D517](D517-restoring-files-selection.md) | Restore a selection only for the same item at the same location | decided | 2026-12-23 |
| [D518](D518-files-transfer-speeds.md) | Show transfer speeds in Files | refined | 2026-12-23 |
| [D519](D519-settings-storage.md) | Explain disk usage in Settings | refined | 2026-12-23 |
| [D520](D520-files-app-removal.md) | Ask what to keep when an app goes to Trash | decided | 2026-12-23 |
| [D521](D521-file-dialog-portal.md) | The shared desktop portal service handles Open and Save requests | decided | 2026-12-23 |
| [D522](D522-preview-image-scale.md) | Preview uses one screen point per image pixel at 100% | decided | 2026-12-23 |
| [D523](D523-task-manager-delivery.md) | Ship Task Manager with the desktop | decided | 2026-12-23 |
| [D524](D524-files-transfer-lifetime.md) | Keep unfinished transfers visible in Files | refined | 2026-12-23 |
| [D525](D525-show-app-data.md) | Confirm before showing app data in Files | refined | 2026-12-23 |
| [D526](D526-storage-by-account.md) | Who can see storage totals by account | decided | 2026-12-24 |
| [D527](D527-confirm-extension-changes.md) | Confirm a filename extension change in Files | refined | 2026-12-24 |
| [D564](D564-adapter-process-lifetime.md) | Reuse an adapter process for one app and source until idle | decided | 2026-12-28 |

### Agents and safety

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D4](D004-agent-first-desktop.md) | The desktop is agent-first | decided | 2026-12-10 |
| [D5](D005-invisible-agent-desktops.md) | Virtual, invisible desktops for agents | decided | 2026-12-10 |
| [D6](D006-agent-harnesses.md) | The agent manager hosts Claude Code, Codex and Antigravity | decided | 2026-12-10 |
| [D23](D023-agent-access.md) | Agents reach the user's files, not their settings or apps | decided | 2026-12-10 |
| [D37](D037-safe-agent-work.md) | The OS makes agent work safe; continuous snapshots are one means | decided | 2026-12-10 |
| [D38](D038-live-files-with-undo.md) | Agents work on live files, with continuous snapshots and undo | refined | 2026-12-10 |
| [D39](D039-history-covers-everything.md) | History covers the whole user folder | refined | 2026-12-10 |
| [D115](D115-snapshot-schedule.md) | For now, a snapshot every 15 minutes, kept for 14 days | refined | 2026-12-11 |
| [D126](D126-snapshot-retention-tiers.md) | Snapshot retention is tiered by age, shorter locally and longer on a backup destination | decided | 2026-12-11 |
| [D129](D129-agent-identity-and-tokens-deferred.md) | No separate GitHub identity for agents and no hardware tokens for now; the first keys are provisional | decided | 2026-12-11 |
| [D400](D400-containers-first-choices.md) | Containers are for dev environments first, per person, with Docker's tools working, and no terminal on the desktop is assumed | decided | 2026-12-22 |
| [D409](D409-apps-and-dev-environments.md) | An app is linked to a dev environment by being given that environment's own container engine | decided | 2026-12-23 |

### Backup

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D100](D100-off-machine-backup.md) | Off-machine backup is a launch feature | refined | 2026-12-10 |
| [D116](D116-backup-design.md) | One encrypted backup format, read from snapshots; external drive and S3-compatible storage at launch | refined | 2026-12-11 |

### Desktop

Most of the desktop's and the UI framework's decisions are D40 to D99 and D200 to D299. D46 is a working rule for the owner's machine, recorded in `AGENTS.md`, and has no record.

| ID | Title | Status | Date |
| --- | --- | --- | --- |
| [D40](D040-gpu-first-rendering.md) | GPU-first rendering, with CPU rendering as a required fallback | decided | 2026-12-10 |
| [D41](D041-react-like-ui-framework.md) | The UI framework is React-like, with UI in code and data driving the UI | refined | 2026-12-10 |
| [D42](D042-text-internationalisation-accessibility.md) | Full text, internationalisation and accessibility support is required | decided | 2026-12-10 |
| [D43](D043-typescript-app-code.md) | App code can be written in TypeScript, in the style of React Native | refined | 2026-12-10 |
| [D44](D044-node-or-bun-process.md) | A TypeScript app is an ordinary Node.js or Bun process | refined | 2026-12-10 |
| [D45](D045-typescript-and-rust.md) | Support both TypeScript and Rust for app code, unless Rust alone can match hot reload | decided | 2026-12-10 |
| [D47](D047-lighter-javascript-runtime.md) | A lighter JavaScript runtime is acceptable if Node.js is too heavy | decided | 2026-12-10 |
| [D48](D048-native-ui-state-of-the-art-performance.md) | The UI system is native, with state-of-the-art performance | decided | 2026-12-10 |
| [D489](D489-every-app-shows-its-menus-without-asking.md) | Every app shows its menus in the bar and the launcher, with no question | decided | 2026-12-30 |
| [D491](D491-links-into-apps-schemes-ask-once-verified-domains-never.md) | Links into apps: a scheme asks the first time, a verified domain never asks | decided | 2026-12-31 |
| [D492](D492-commit-mono-is-the-monospace-font.md) | Commit Mono is the monospace font | decided | 2026-12-31 |
| [D493](D493-volume-follows-the-macos-curve.md) | The volume follows macOS's curve on every output | decided | 2026-12-31 |
| [D49](D049-we-are-the-platform-vendor.md) | We are the platform vendor, with our own UI style | decided | 2026-12-14 |
| [D50](D050-an-app-framework-ideally-cross-platform.md) | We ship a framework for building apps, ideally cross-platform | decided | 2026-12-14 |
| [D51](D051-state-of-the-art-platform.md) | The platform is state of the art for app developers | decided | 2026-12-14 |
| [D52](D052-ui-languages-tsx-and-checked-rust.md) | UI is written in TSX or Rust; separate UI languages are disfavoured | decided | 2026-12-14 |
| [D53](D053-native-text-controls-on-macos.md) | On macOS, text handling uses the platform's native controls | decided | 2026-12-14 |
| [D54](D054-no-gtk-dependency-optimise-for-speed.md) | The framework does not depend on GTK and is optimised for speed | decided | 2026-12-14 |
| [D55](D055-linux-platform-pieces-are-ours.md) | On our platform, controls and accessibility are built by us, not inherited | decided | 2026-12-14 |
| [D56](D056-accessibility-on-macos-is-required.md) | Accessibility on macOS is required of the framework | decided | 2026-12-15 |
| [D57](D057-styled-components-with-tailwind-classes.md) | Styling is written as styled components with Tailwind classes, in TypeScript and in Rust | decided | 2026-12-15 |
| [D58](D058-our-own-developer-interface-over-rune.md) | Our own developer interface, with Rune as the renderer underneath | decided | 2026-12-15 |
| [D59](D059-node-runs-the-react-side-for-now.md) | Node is the runtime for the React side, for now | decided | 2026-12-15 |
| [D60](D060-a-component-library-from-a-reference-look.md) | A rich component library, starting from the look of a reference app | decided | 2026-12-15 |
| [D61](D061-a-canvas-app-for-review.md) | A canvas app is where prototypes and the design system are reviewed | decided | 2026-12-15 |
| [D62](D062-design-language-first-choices.md) | The design language: first choices | decided | 2026-12-15 |
| [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md) | The classic macOS interface guidelines are the user-experience reference | decided | 2026-12-15 |
| [D64](D064-the-rust-interface-is-react-like-for-now.md) | The Rust interface is React-like, for now | decided | 2026-12-15 |
| [D65](D065-tiwi-itself-with-a-patch-and-a-tiwi-macro-in-rust.md) | Tiwi itself, with a patch, in TypeScript; a tiwi macro in Rust | decided | 2026-12-15 |
| [D66](D066-the-shell-is-rust-eventually-prototyped-in-typescript.md) | The desktop shell is written in Rust eventually, and prototyped in TypeScript | decided | 2026-12-15 |
| [D67](D067-rune-changes-are-patches-on-our-own-fork.md) | Changes to Rune are carried as patches on our own fork | decided | 2026-12-15 |
| [D68](D068-lucide-with-our-own-filled-twins.md) | The icon set is Lucide, with filled twins and overrides we draw ourselves, for now | decided | 2026-12-15 |
| [D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md) | The framework ships a Chromium-based web view, and our browser is built on it | decided | 2026-12-15 |
| [D70](D070-consistency-before-responsiveness.md) | A synchronous design that sometimes slows down, over an asynchronous one that can be inconsistent | decided | 2026-12-15 |
| [D71](D071-app-javascript-on-the-interface-thread-for-now.md) | The app's JavaScript runs on the interface thread, for now | superseded | 2026-12-15 |
| [D72](D072-a-stuck-app-shows-its-last-frame-under-a-loader.md) | A window whose app is not answering shows its last frame under a loader | decided | 2026-12-15 |
| [D74](D074-our-own-look-on-every-platform-for-now.md) | An app built with the framework keeps our look on every platform, for now | decided | 2026-12-15 |
| [D75](D075-localization-is-a-design-goal-of-the-app-framework.md) | Localization is a design goal of the app framework | decided | 2026-12-15 |
| [D76](D076-app-javascript-on-a-worker-updates-in-one-pass.md) | The app's JavaScript may run on a worker, as long as an update reaches the interface in one pass | decided | 2026-12-16 |
| [D80](D080-a-global-menu-bar-and-a-dock.md) | The desktop starts with a Mac layout, a global menu bar at the top of the screen and a dock at the bottom, with window controls at the top start | decided | 2026-12-17 |
| [D81](D081-two-lists-chosen-case-by-case.md) | Both lists stay, the React list and the template list, and an app chooses between them case by case from documented trade-offs | decided | 2026-12-17 |
| [D82](D082-react-development-build-in-development-production-build-in-releases.md) | React's development build while developing, its production build in released apps; no mode in between | decided | 2026-12-17 |
| [D83](D083-cursors-are-vector-drawings-the-compositor-draws.md) | Cursors are vector drawings that the compositor draws; apps choose a kind, and supply a picture only when it is not a standard cursor | decided | 2026-12-17 |
| [D84](D084-the-way-back-to-the-desktop-always-works.md) | The way back to the desktop always works; no app can keep the user stuck | decided | 2026-12-17 |
| [D85](D085-no-app-runs-in-the-background-unseen.md) | No app runs in the background without the user being shown | decided | 2026-12-17 |
| [D86](D086-the-desktop-always-takes-priority.md) | The desktop always takes priority; no single app can crash it or take it over | decided | 2026-12-17 |
| [D87](D087-camera-and-microphone-use-is-always-shown.md) | The camera and the microphone never run unseen: the desktop shows when an app uses them | decided | 2026-12-17 |
| [D88](D088-in-use-messages-name-the-responsible-app.md) | A message that something is in use names the app that holds it | decided | 2026-12-17 |
| [D89](D089-a-built-in-agent-mode.md) | The desktop will have a built-in agent mode: the desktop steps back and the agent works a window on a canvas of its own | decided | 2026-12-17 |
| [D90](D090-the-files-app-has-no-hidden-files.md) | The Files app has no hidden files | decided | 2026-12-17 |
| [D91](D091-opening-a-folder-is-instant.md) | Opening a folder in the Files app is instant, from a cache kept current even when no window is open | decided | 2026-12-17 |
| [D92](D092-the-starting-set-of-first-party-apps.md) | The starting set of first-party apps, built on adapters and accounts shared through Settings | decided | 2026-12-17 |
| [D93](D093-server-side-window-frames-and-no-stuck-windows.md) | The compositor draws window frames for apps that accept it, and a window whose app draws its own can never leave the user stuck | decided | 2026-12-18 |
| [D94](D094-one-structure-for-every-component.md) | Every component is written to one structure, and styled only through Tiwi components | decided | 2026-12-18 |
| [D95](D095-localization-from-the-first-release-our-own.md) | Localization ships with the first release, on an implementation of our own: English written in the code with Tr, t and t! | decided | 2026-12-18 |
| [D96](D096-on-macos-an-app-window-has-no-title-bar.md) | On macOS an app's window has no title bar, and the system's window buttons sit where our own are drawn | decided | 2026-12-18 |
| [D97](D097-the-fonts-are-committed-to-the-repository.md) | The framework's font files are committed to the repository | decided | 2026-12-18 |
| [D98](D098-text-lines-as-tall-as-macos.md) | A line of text is as tall as macOS makes it for the same font and size | decided | 2026-12-18 |
| [D99](D099-one-launcher-apps-and-search-in-one-panel.md) | One launcher: the app grid and the quick search in a single panel | decided | 2026-12-18 |
| [D146](D146-built-in-local-dictation.md) | Dictation is built into the OS and runs on a local model | decided | 2026-12-15 |
| [D147](D147-systemwide-emoji-picker.md) | A system-wide emoji picker that works in every text field | decided | 2026-12-15 |
| [D148](D148-autofill-and-password-manager.md) | Autofill: one-time codes from the messaging app, an API for third-party password managers, and our own password manager | decided | 2026-12-15 |
| [D151](D151-global-menus.md) | Global, macOS-style menus for apps, by supporting the proposed desktop protocol early | refined | 2026-12-15 |
| [D154](D154-localization.md) | Localization across many languages | decided | 2026-12-15 |
| [D161](D161-screenshot-and-screen-capture.md) | A screenshot and screen capture tool, as flexible as macOS's; a window capture includes its shadow | decided | 2026-12-17 |
| [D171](D171-monitors-do-not-flash-on-hotplug.md) | Connected monitors do not flash when another one is plugged in | decided | 2026-12-18 |
| [D172](D172-window-layout-principles.md) | Window layouts are remembered per monitor, a window is never fully off screen, with snapping and a tiling mode; principles first | decided | 2026-12-18 |
| [D173](D173-how-the-guarantees-are-kept-eight-choices.md) | How the system keeps the guarantees to the user: eight choices (devices by permission, an automatic restart of a stalled desktop, a dialog when memory runs out, and five more) | decided | 2026-12-18 |
| [D174](D174-quick-launcher-with-fast-search.md) | A quick launcher with very fast search: apps first, then files through an index service, with arithmetic and unit conversion | decided | 2026-12-18 |
| [D175](D175-file-search-names-first.md) | File search in the quick launcher: names first, contents later, and a result never changes under the user's hand | decided | 2026-12-18 |
| [D182](D182-the-compositor-and-our-interface-come-first.md) | The compositor and our own interface always come first for the machine's time; a game mode may be needed | decided | 2026-12-21 |
| [D197](D197-out-of-memory-nothing-ended-without-an-answer.md) | When memory runs out, agents and development environments are paused and listed with the apps, and everything stays paused until the person answers | decided | 2026-12-21 |
| [D200](D200-trackpad-and-scrolling-owned-by-the-compositor.md) | Trackpad feel and scrolling are the compositor's, the same for every app | decided | 2026-12-21 |
| [D201](D201-controls-to-build-first.md) | Which controls the library gains first, from the inventory against SwiftUI | decided | 2026-12-21 |
| [D202](D202-stuck-windows-minimize-and-not-answering.md) | Moving a stuck window, minimize before the dock, and what a window that is not answering looks like | decided | 2026-12-21 |
| [D205](D205-display-scale-exact-drawing-and-whole-pixel-lines.md) | Between 1x and 2x, apps that can draw at any scale draw at the exact scale, and a 1 pt line is the nearest whole number of device pixels (both as trials) | decided | 2026-12-21 |
| [D206](D206-drags-follow-the-pointer-with-declared-constraints.md) | A dragged element may follow the pointer on the interface thread, within constraints the app declares; code on that thread to be studied first | decided | 2026-12-21 |
| [D207](D207-notifications-top-end-and-a-column-on-black.md) | Notifications at the top end, kept in a column on the black, their controls shown on hover | decided | 2026-12-21 |
| [D208](D208-display-scales-offered-default-and-x11-switch.md) | The display scales offered, the default from the screen's density, and a per-app switch for X11 apps; exact drawing and drawing at 2 and shrinking are both kept to compare | decided | 2026-12-21 |
| [D209](D209-an-apps-logic-lives-in-controller-hooks.md) | An app's logic lives in controller hooks that the canvas can replace with fakes, keeping all of the interface's logic | decided | 2026-12-21 |
| [D210](D210-status-items-classic-plus-a-control-center.md) | The menu bar's status items, classic items with their own menus, plus a Control Center | decided | 2026-12-21 |
| [D211](D211-the-mpl-spell-checker-ships-unchanged-for-now.md) | The spell checker under MPL-2.0 ships unchanged in the framework's module for now, and is replaced by our own later | decided | 2026-12-21 |
| [D212](D212-pressable-controls-take-what-a-parent-gives.md) | Pressable controls take what a parent injects through one context; the one spread in the library | decided | 2026-12-21 |
| [D213](D213-the-first-click-acts-as-macos-does-today.md) | The first click on an inactive window acts, as macOS does today, except placing the caret in text, web content, terminals and destructive buttons, which only bring the window forward | decided | 2026-12-21 |
| [D214](D214-a-standard-blur-cross-fade-for-content-that-changes.md) | Content that changes in place cross-fades with a blur, through one standard control (CrossFade); the blur fade is the framework's standard fade | decided | 2026-12-21 |
| [D215](D215-the-renderer-s-upstream-is-followed-behind-a-gate.md) | The renderer's upstream is followed behind a gate; the pin moves every two to four weeks, not weekly | decided | 2026-12-21 |
| [D216](D216-autocorrect-for-typing-slips-with-one-spelling-prop.md) | Text fields correct typing slips when the correction is near certain; one `spelling` prop; Apple's correction on macOS | decided | 2026-12-21 |
| [D217](D217-localization-message-syntax-ids-values.md) | Localization's first four choices: MessageFormat 2, ids generated from the English, named values only, and a message value from t | decided | 2026-12-21 |
| [D218](D218-pixel-cursors-get-our-real-cursors-recognized.md) | A program that sends a cursor as pixels gets our real cursors as a bitmap theme, and the compositor recognizes them and draws the vector one | decided | 2026-12-21 |
| [D219](D219-an-app-gets-one-bounded-last-moment.md) | An app gets one bounded last moment as its process ends, and must be correct without it | decided | 2026-12-22 |
| [D220](D220-the-command-system-shortcuts-apart-conflicts-throw-in-development-camelcase-ids.md) | The command system's three choices: shortcuts in a table apart, two handlers throw in development, ids are dotted with camelCase parts | decided | 2026-12-22 |
| [D222](D222-the-touchpad-is-read-by-our-own-library.md) | The touchpad is read by our own library from raw contacts, built in eight stages; other toolkits' scroll distance is to be made the same; tap to click is on by default | decided | 2026-12-22 |
| [D223](D223-other-toolkits-apps-take-our-settings-and-colors.md) | Other toolkits' apps take our settings everywhere and, behind a switch that starts off, our colors in libadwaita apps; their size beside ours matters more than their look | decided | 2026-12-22 |
| [D224](D224-hybrid-apps-later.md) | Hybrid apps are not built for now; an app is all TSX or all Rust | decided | 2026-12-22 |
| [D225](D225-an-app-may-outlive-its-last-window.md) | An app may outlive its last window, and a launch reaches the running app; any other app ends with its last window unless it shows a status icon | decided | 2026-12-22 |
| [D226](D226-one-material-for-chrome-and-popups.md) | One translucent material for menus, bars, sidebars, window chrome, the menu bar and the dock; the window's content area in dark gets a darker color of its own | decided | 2026-12-22 |
| [D228](D228-system-values-through-a-helper.md) | A TSX app reads system values from typed sources, fed by a helper process of ours | decided | 2026-12-22 |
| [D229](D229-motion-standard.md) | The standard motion is a set of springs with no bounce, one per purpose; the switch keeps its own | decided | 2026-12-23 |
| [D230](D230-no-window-opens-blank.md) | No window of ours opens blank; until an app has content, nothing is shown, however long | decided | 2026-12-23 |
| [D231](D231-the-macs-own-menus-on-a-mac.md) | On a Mac, our apps use the Mac's own menus | decided | 2026-12-23 |
| [D232](D232-rouge-system-the-interface-font.md) | The interface font is one name, Rouge System: Inter, then Inter Thai, then Pretendard for Korean, then Noto for everything else | decided | 2026-12-23 |
| [D233](D233-draggable-with-declared-constraints.md) | An element is made draggable by starting from Draggable, with an ordered list of declared constraints | decided | 2026-12-23 |
| [D235](D235-gtk-apps-at-three-quarters.md) | GTK apps are shown by the compositor at three quarters of their size, with their font raised so that text keeps the system's size | decided | 2026-12-23 |
| [D236](D236-the-desktops-parts-are-one-program.md) | The desktop's parts are one program, and Files is an app of its own | decided | 2026-12-23 |
| [D237](D237-apps-call-our-services-through-one-client.md) | Apps call our own services through one typed client in the framework | decided | 2026-12-23 |
| [D238](D238-window-edge-and-wallpaper-tint.md) | Every window has a double line at its edge, and its chrome takes a tint of the wallpaper | decided | 2026-12-23 |
| [D242](D242-apps-and-windows-come-back.md) | After a restart, the apps and their windows come back, each behind a picture of its window until it is ready | decided | 2026-12-24 |
| [D243](D243-every-app-may-read-two-gtk-style-files.md) | Every sandboxed app may read the account's two GTK style files, and only read them | decided | 2026-12-24 |
| [D244](D244-every-app-may-have-its-menus-fade.md) | Every app may have its menus fade as they close, drawn by the desktop | decided | 2026-12-26 |
| [D245](D245-a-window-opened-again-is-where-it-was.md) | A window that is opened again is where it was, always where it can be reached | decided | 2026-12-26 |
| [D246](D246-every-app-may-say-a-window-is-a-dialog.md) | Every app may say that a window is a dialog, and lend its window to the system's dialogs | decided | 2026-12-26 |
| [D247](D247-an-app-gets-what-was-copied-only-after-a-press.md) | An app gets what was copied only right after a press in it | decided | 2026-12-26 |
| [D248](D248-an-app-of-ours-asks-for-a-password-and-never-has-it.md) | An app of ours asks for a password and never has it | decided | 2026-12-26 |
| [D249](D249-a-short-click-is-seen.md) | A short click on a button is seen, and a menu blinks the item that was chosen | decided | 2026-12-26 |
| [D250](D250-text-has-two-grays.md) | Text has two strengths, what cannot be used has one color, and words are never in the accent | decided | 2026-12-26 |
| [D251](D251-a-large-controls-text-is-13-points.md) | The text of a large control is 13 points, as a regular one's | decided | 2026-12-26 |
| [D252](D252-a-second-person-signs-in-beside-the-first.md) | A second person signs in beside the first, from the first version | decided | 2026-12-26 |
| [D253](D253-emoji-are-noto-3d.md) | Emoji are Noto 3D, in two picture sizes, drawn as large as on a Mac | decided | 2026-12-27 |
| [D254](D254-a-window-opens-and-closes-with-the-standard-motion.md) | A window opens and closes with the standard motion, every app's alike | decided | 2026-12-27 |
| [D255](D255-web-pages-inside-apps.md) | A web page inside an app does less than one in the browser | decided | 2026-12-27 |
| [D256](D256-notifications-stay-a-week.md) | A notification stays a week, its app can take it back, and a cleared one can be found for a little longer | decided | 2026-12-27 |
| [D257](D257-command-or-control-for-shortcuts.md) | The key for shortcuts is Command or Control, as the person chooses | decided | 2026-12-27 |
| [D258](D258-the-desktop-draws-from-one-database.md) | The desktop draws from one database, and the compositor stays outside it | decided | 2026-12-27 |
| [D259](D259-an-apps-database-is-its-own.md) | An app's database is its own, and the app may change it as it needs | decided | 2026-12-27 |
| [D260](D260-online-accounts-belong-to-the-system.md) | Online accounts belong to the system, and an adapter gets only what it needs | decided | 2026-12-27 |
| [D261](D261-a-persons-settings-are-one-readable-file.md) | A person's settings are one readable file with what they changed | decided | 2026-12-27 |
| [D262](D262-the-languages-of-the-first-release.md) | The languages of the first release | decided | 2026-12-27 |
| [D263](D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md) | Chinese and Korean are typed with fcitx5, in our look, and Control-Space switches | decided | 2026-12-28 |
| [D264](D264-a-row-of-icons-switches-between-apps.md) | A row of icons switches between apps, and a second key between one app's windows | decided | 2026-12-28 |
| [D265](D265-the-sound-of-a-desktop-behind-stops.md) | The sound of a desktop behind stops, and an administrator may sign its person out | decided | 2026-12-28 |
| [D266](D266-one-menu-holds-restart-and-the-windows-close-first.md) | One menu at the bar's start holds Restart and Sign Out, and the windows close before a session ends | decided | 2026-12-28 |
| [D267](D267-a-menu-that-turns-something-off-starts-with-a-switch.md) | A menu that turns something on or off starts with a switch | decided | 2026-12-28 |
| [D268](D268-bluetooths-menu-connects-what-is-paired.md) | Bluetooth's menu connects what is paired, and pairing is only in Settings | decided | 2026-12-28 |
| [D269](D269-the-first-dialogs-look.md) | The first dialog puts its warning before the switches and keeps each permission to one line | decided | 2026-12-28 |
| [D270](D270-the-docks-look.md) | The look of the dock: roomy, able to hide by itself, with folders that open in a card | decided | 2026-12-28 |
| [D271](D271-the-desktops-corners-are-rounded.md) | The desktop's corners are rounded by default, as a window's are | decided | 2026-12-28 |
| [D272](D272-the-offer-to-open-apps-again-is-a-notification.md) | The offer to open the apps again is a notification | decided | 2026-12-28 |
| [D273](D273-a-refused-value-says-why-beside-its-field.md) | A refused value has a red border, and says why in a bubble while the field has the keyboard | decided | 2026-12-28 |
| [D274](D274-the-segmented-controls-selection-moves.md) | The selection of a segmented control moves to the chosen segment | decided | 2026-12-28 |
| [D275](D275-a-table-row-that-holds-rows-opens-by-its-chevron.md) | A table's row that holds rows opens by its chevron, and its rows are indented | decided | 2026-12-28 |
| [D276](D276-apps-menus-go-one-common-way.md) | Our apps give their menus to the desktop the way Qt apps do, and no app reads another's | decided | 2026-12-28 |
| [D277](D277-command-works-in-other-makers-apps.md) | With Command chosen, apps of other makers get it too, and a new computer starts by its keyboard | decided | 2026-12-28 |
| [D278](D278-one-set-of-spaces.md) | One set of spaces for the framework and the apps, with a recipe for each kind of place | decided | 2026-12-28 |
| [D279](D279-accent-by-one-rule.md) | Our apps and the desktop follow the accent a person chose, by one rule | decided | 2026-12-29 |
| [D280](D280-declared-menus-have-a-neutral-place.md) | A package declares its app's menus in a file under a neutral name | decided | 2026-12-29 |
| [D281](D281-the-computers-services-keep-small-files.md) | Each of the computer's own services keeps small files, and no database | decided | 2026-12-29 |
| [D282](D282-an-app-keeps-its-last-database-before-a-change.md) | An app keeps its last database before it changes its shape | decided | 2026-12-29 |
| [D283](D283-no-effect-in-the-framework-and-the-apps.md) | The framework and our apps do not use Effect | decided | 2027-01-01 |
| [D284](D284-every-capable-touchpad-is-read-by-our-library.md) | Every touchpad that gives what our library needs is read by it, external ones too | decided | 2027-01-01 |
| [D285](D285-display-sizes-are-real-resolutions-drawn-at-twice-and-shrunk.md) | The sizes a display is offered are real resolutions, drawn at the next whole scale and shrunk; 1440x900 is the default on the M1 Air | decided | 2027-01-01 |
| [D286](D286-settings-areas-and-layout.md) | Settings is a sidebar of areas, each about one subject, with an area's parts on tabs | decided | 2027-01-02 |
