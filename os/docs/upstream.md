# Changes we carry that their projects should have

The running list the owner asked for on 2026-12-21, answering whether the updater's power-cut fix should be reported to its project (task T270):

> "Not now; But let's keep a running list of patches that we should upstream, with this one in it."

It lists every change the base system carries on someone else's source, and says for each whether it belongs in that project. Nothing here has been sent anywhere.

## How the list is kept

- A patch that is added, changed or dropped under `os/` changes its row here in the same commit. A patch is under its project's license, and its folder has a `NOTICE` that says which ([D423](../../decisions/D423-patches-to-lgpl-and-mpl-projects-stay-here.md)).
- Reporting to an outside project is the owner's call each time: nobody files an issue, a pull request or a comment in another project without it. When the owner says yes for a row, the row gets the date and the link.
- A row that its project has fixed is dropped from the tree at the next move of that pin, and moved to "Dropped" below with the release that fixed it.
- Each time a pinned version moves, the rows of that project are read again: a patch may no longer apply, or no longer be needed.

## To offer upstream

| Project (version we pin) | Patch | What it fixes | Size | Carried since | State |
| --- | --- | --- | --- | --- | --- |
| bootc (1.17.6), composefs backend | `os/files/bootc/patches/0002-composefs-sync-esp-around-renames.patch` | A power cut seconds after a rollback, or inside the restart that applies an update, left a machine that could not start; a cut just after staging left every later update refused. The boot entries on the EFI partition (FAT) were not on the disk when the updater went on. The patch syncs the partition around each exchange and each removal. | 278 changed lines | 2026-12-20 | Not reported. The owner, 2026-12-21: not now. |
| bootc (1.17.6), composefs backend | `os/files/bootc/patches/0001-composefs-remove-stale-state-dir.patch` | An update back to an image the machine ran before failed ("Failed to create symlink for /var: File exists") on the state directory a dropped deployment left behind. | 29 changed lines | 2026-12-15 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0001-app-data-dir-and-system-overrides.patch` | Two general options: where each app's data directory lives (a variable, default unchanged), and the system's overrides applied to per-user installations too. Written to be offered (D108). | 215 changed lines | 2026-12-17 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0002-do-not-pass-host-home-paths.patch` | Four variables that name files in the host's home (`GNUPGHOME`, `HISTFILE`, `PYTHON_HISTORY`, `SQLITE_HISTORY`) were passed into the sandbox, where the paths are hidden or mean something else. | 10 changed lines | 2026-12-18 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0005-app-folders-of-their-own.patch` | Builds on 0001. Each of an app's directories is a mount of its own, so that nothing else kept beside them is seen; `tmp` is the app's `TMPDIR` and `/var/tmp`; on btrfs `cache` and `tmp` are subvolumes, left out of snapshots, and so is `reserved`, marked no-copy-on-write and named in `ROUGE_RESERVED_DIR` (the name is ours; upstream would choose its own). Nothing changes when the variable is unset. | 284 changed lines | 2026-12-27 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0008-config-file-targets.patch` | A single file of the config directory given read-only (`xdg-config/gtk-4.0/gtk.css:ro`) is not mounted into an app's own config directory when the folder around it is not there, as for every new app, and nothing says so; a link that the app put in the folder's place is followed. The folder is made, and the mount left out with a warning when something else stands there. In the person's config, a link is not followed: the entry gives this file and no other. | 115 changed lines | 2026-12-24 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) with fontconfig 2.18 on the host | `os/patches/flatpak/0009-no-host-user-font-cache.patch` | An app was shown the person's font cache, which a new fontconfig also writes under older versions' names; an older library in the app's runtime reads it and can crash at its start. The app is given an empty folder there and makes its own cache. Upstream may rather choose by the runtime's version, or fontconfig may stop linking the names. | 30 changed lines | 2026-12-24 | Not reported; the owner has not been asked. |
| xwayland-satellite (0.8.3) | `os/patches/xwayland-satellite/0003-handle-queued-x-events-before-waiting.patch` | An X event read while the program waited for a reply stayed unhandled until something else woke it: a paste in an X11 app from a Wayland app could wait until something else happened, such as a move of the pointer. Its test among the project's (T919). | 85 added lines, its test among them | 2026-12-26 | Not reported; the owner decides. |
| Flatpak (1.18.6) | `os/patches/flatpak/0010-sound-socket-only.patch` | The sound permission (`pulseaudio`) gives the sound server's socket and no longer the devices under `/dev/snd` (T1740). A program that speaks ALSA goes through the sound server by its runtime's default. Upstream gives the devices on purpose, for ALSA. | 10 changed lines | 2026-12-26 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0011-set-aside-twice.patch` | A build of a running app that is set aside a second time fails with "Directory not empty": only `EEXIST` is taken for "the folder is there", and `rename()` says `ENOTEMPTY`. A plain upstream fault. | 3 changed lines | 2026-12-27 | Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0015-bus-proxy-ignores-sigterm.patch` | A stop of an app's scope sends SIGTERM to all its processes at once, the D-Bus proxy included, so an app that uses the bus while it ends finds it gone (seen: a browser crashed at a sign-out). The proxy is started with SIGTERM ignored; it ends by itself after the app (T2292). | 11 added lines, 1 changed | 2026-12-27 | Not reported; the owner has not been asked. |
| Linux (7.4), `kernel/sched/` (carried in `rougeos/linux-apple`, `rouge-apple-7.4.0-rev7`) | `sched/uclamp: notify cpufreq when fair enqueue raises rq uclamp_min` (`f1c9d59735`) | When a fair task with non-zero `uclamp_min` wakes on the same CPU after a sleep shorter than one PELT window, `update_load_avg()` can observe `decayed == 0` and return without calling `cpufreq_update_util()`. On shared-policy clusters where a sibling CPU lowered the policy clock while the run queue was idle, `uclamp_rq_inc()` raises `rq->uclamp[UCLAMP_MIN]` without notifying `schedutil`, leaving the task at the lowered clock until an unrelated update arrives. The commit notifies `cpufreq` with `SCHED_CPUFREQ_UCLAMP_MIN` when a fair enqueue raises the run queue's `UCLAMP_MIN`, bypassing only `sugov_should_update_freq()`'s rate-limit delay without touching `need_freq_update`. | 34 changed lines across 3 files | 2026-12-27 | Not reported; the owner decides. |
| `aurora-silicon/linux` (7.4), `drivers/block/zram/` and `arch/arm64/crypto/` (carried in `rougeos/linux-apple`, `rouge-apple-7.4.0-rev7`) | `zram/wkdm: zero scratch tail and validate input bounds before decompression` (`005b00ff71`) | The scratch buffer starts zeroed, and the length and the destination are checked before a page is unpacked. | 11 changed lines across 2 files | 2026-12-28 | Not reported; the owner decides. |

What a report of the first row would rest on is in task T270's log: the table of cuts on both architectures (10 cuts a row, with and without the patch), the block traces that show which write is late, and the two outside readings' findings. The patch's own header says what it does not cover.

One more finding in Flatpak waits for the owner's answer on task T277 (whether it is reported to its project first). Nothing about it is written here until then.

## Observed, no patch

Behaviour we work around without changing the project's source. Each could be reported; none has been.

| Project (version we pin) | What we saw | What we do instead |
| --- | --- | --- |
| systemd (261), a person's manager | A unit with `PrivateNetwork=` or `PrivateIPC=` and an `ExecStartPre=`: the main command cannot join the namespaces the first one made, and runs in the host's network, with a warning only ("proceeding without"). | One command in such a unit (`os/docs/service.md`; task T919). |
| freedesktop-sdk (26.08.6), `components/locales.bst` | It leaves out `C.UTF-8` with `grep -v -e "C.UTF-8"`, which also matches the end of `es_EC.UTF-8` and `en_SC.UTF-8`: Spanish in Ecuador and English in the Seychelles are missing. A `^` before the `C` is the repair. | An element of ours makes the two, `os/elements/rouge/locales-left-out.bst` (task T172). When freedesktop-sdk has them, the build stops at the overlap: drop ours. |
| xdg-desktop-portal | It translates an app's `/var/data` and `/var/config` to `~/.var/app/<id>`, a path written into it (`src/xdp-app-info-flatpak.c`), whatever Flatpak's data directory is. With ours that path does not exist. | Nothing. It matters only to an app that hands a portal one of those two paths; the paths in its variables are right. |
| bootc (1.17.6), composefs backend | Its check of free space before an update asks for the sum of the compressed sizes of all the target's layers (2.1 GB on 2026-12-21), whatever the update will fetch or write: an update that fetched 214 MB and wrote 485 MB was held to 2.1 GB, and one that changed most of the image wrote 4.4 GB after passing the same check. The number is too large for a small update and too small for a large one. | `rouge-update` asks the account service for the room before it starts the updater (task T262; `specs/31-folders-and-free-space.md`). |
| ICU4X, `icu_experimental` (0.7.0) | It writes a percent in Arabic and Persian digits with the sign `%`, where Unicode's data has `٪` for those digits. | Nothing: the percent is readable. `kit-intl` shows it so (`kit/crates/intl/README.md`, "The checks"; task T171). |
| fontconfig (2.18.4, read by 2.17.1) | `fc-cache` links its version 12 caches to the names of versions 9 to 11 (`cachemincompat`), so that older versions read them. The older reader's text form of a font's languages (`FcNameUnparseLangSet`) bounds the language bits by whole words of 32 and not by its number of languages. 2.18 added languages, and the first seven of them fall in the last word's free bits: 2.17.1 reads past the end of `fcLangCharSetIndicesInv` and often crashes. The project's own cross-version test compares lists of fonts; whether it covers such a language was not looked at. | The image step removes the links (T1169, [fonts.md](fonts.md)). A repair would be a bound in the reader, or no links across a change of the language list. |
| Linux (7.4), `drivers/acpi/x86/s2idle.c` | On Intel computers the sleep notifications that Microsoft defined are sent with revision 1; Microsoft's page gives 0. One desktop's fans stand still after a sleep, likely for this reason (not proven). | The firmware is not told of a sleep on the listed models (spec 22, section 12.7; T1574). |
| Qt (6.11.3), `QFontEngine::initializeHeightMetrics` | For a font of color pictures in an `sbix` table it reads the line's height from the font's tables and divides by the size of a picture in pixels instead of the font's em: a line of 12 px text with an emoji became 176 px high with the published Noto 3D. It leaves the step out for the other tables of pictures (`EBLC`, `CBLC`, `bdat`). | Our emoji font carries an empty `bdat` table (`os/files/emoji-font/emoji-font.py`; T131). |
| Noto 3D (v2026-09-24-unicode18_0) with HarfBuzz and GTK 4 (4.22) | The font counts a picture's height from the lower edge of an outline that lies half an em under the baseline. FreeType adds that edge, HarfBuzz gives the picture's bounds without it, and GTK's GL renderer cuts off the lower two fifths of each emoji. Which of the three should change is not looked into. | Our emoji font writes the pictures' places from the baseline (the same file). |

## Changes of others that we carry until they are merged

| Project (version we pin) | Patch | What it is | Size | Carried since | State |
| --- | --- | --- | --- | --- | --- |
| xwayland-satellite (0.8.3) | `os/patches/xwayland-satellite/0001-wayland-to-x11-drag-and-drop.patch` | A change of others that we carry until it is merged: the project's change 534 (commit 390df894), drag and drop from a Wayland client into an X11 window (T346, T919). | 858 added lines, its own tests among them | 2026-12-26 | Not merged there. Nothing for us to report. |
| xwayland-satellite (0.8.3) | `os/patches/xwayland-satellite/0002-tests-allow-requests-dispatched-before-polling.patch` | The project's own commit b5690b56, tests only: the harness that change 534's test was written on (T919). | 22 lines of a test | 2026-12-26 | Merged there after 0.8.3; dropped with the next release. |

At each move of the satellite's pin or of these patches, the project's tests are run by `os/tests/satellite-upstream.sh` (not by the image's build).

## Ours to carry

Changes that are a design of ours and not a fault of the project. Each could be proposed as a feature one day; none is a patch to send as it is.

| Project | Patch | What it is |
| --- | --- | --- |
| Flatpak (1.18.6) | `os/patches/flatpak/0003-permission-ceiling.patch` | The ceiling on what an app may be granted, read from a list in the image (D190; `os/docs/flatpak-ceiling.md`), with the second names an app may own (D414). Holds names of ours; not a general feature as it is. |
| Flatpak (1.18.6) | `os/patches/flatpak/0004-no-start-without-a-scope.patch` | An app that got no scope of its own does not start (T686; `os/docs/service.md`); upstream starts it all the same, by design. About 90 changed lines, since 2026-12-23. One part is a fault that could be offered alone: the scope's job is waited for without an end and without a look at its result. Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0012-tell-the-standard-folders.patch` | An app that is given the person's folder `~/user` is told where the standard folders in it are, as one with the whole home (T1958, D407). Ours: the layout is ours. |
| Flatpak (1.18.6) | `os/patches/flatpak/0013-video-decoder-with-the-graphics-card.patch` | An app that may use the graphics card is also given the files of the video decoder that the system's device rules link in `/dev/rouge/video-decoder` (T1737, D442). Ours as it is: the folder is ours. Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0006-permissions-before-the-install.patch` | What an app would get on this machine, told before it is installed, and what is refused: `remote-info --show-permissions`, `--show-refused` and a library call (T782; `os/docs/flatpak-ceiling.md`). Builds on 0001 and 0003. 326 changed lines, since 2026-12-23. Without the ceiling it would hold as a general feature. Not reported; the owner has not been asked. |
| Flatpak (1.18.6) | `os/patches/flatpak/0014-the-persons-answer.patch` | A start asks two services of ours what the person allowed the app, and waits for the answer; an exit status for each way in which it does not start; the library tells which of our words an app's package asks for (T1733, `os/docs/flatpak-ceiling.md`). Builds on 0003 and 0006. Ours: the services and their words are. |
| Smithay's example compositor (the test compositor of the TEST image only) | `os/graphics-test/patches/0001` to `0003` | Three conveniences for our tests: the output's scale from a variable, software drawing allowed by a variable, and a build without a library the image does not have. |
| systemd (261.5), `src/shared/bootspec.c` | No patch: the screen's program carries an empty `.linux` section instead (T2113). | Reading `EFI/Linux`, systemd goes on to the next profile, up to 256, when a file is not a unified kernel image at all, and writes a line each time. It should stop at the first. | None | 2026-12-27 | Not reported; the owner has not been asked. |

## Dropped

Nothing yet.

## Other parts of the repository

This file covers `os/`. The desktop's changes to its renderer are commits on our fork, kept by the desktop's coordinator (`kit/patches/rune/README.md`); the Mac variant's kernel changes are commits on our kernel fork, kept by the Mac hardware's coordinator (D195). Whether each keeps such a list is theirs to say.
