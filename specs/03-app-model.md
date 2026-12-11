# 03: App model: Flatpak

Status: **The app model is decided: Flatpak (D21).** The layout and access rules below follow D18, D22 to D26, D28, D30 and D31 in [open-questions.md](open-questions.md), and [04-state-model.md](04-state-model.md), which is the reference for the user's folder, encryption, the runtime cache and access rules. What is still open is marked with its question ID: app source and policy (Q15), the Flatpak data-directory patch (Q16), per-app network policy (Q17), paid apps (Q18), X11 apps (Q11), and how agents use apps (Q29, a proposal in section 8).

Research date: 2026-12-10. Facts were checked on the web on that date and are cited inline. Anything not confirmed is marked **unverified**. Numbers labelled "measured" come from Flathub's public API (`https://flathub.org/api/v2/...`), queried on 2026-12-10.

## Terms used

- **Flatpak**: a Linux app packaging and sandboxing system. An app is built against a shared **runtime** (a versioned base set of libraries such as the Freedesktop, GNOME or KDE platform) and runs in a sandbox built by **bubblewrap** (`bwrap`), a small tool that sets up Linux namespaces.
- **Installation**: a directory where Flatpak keeps apps and runtimes. A **system installation** is written by Flatpak's privileged helper; a **user installation** is written by the user directly.
- **Flathub**: the main public Flatpak repository.
- **OSTree**: a content-addressed, git-like file store. Flathub ships apps as OSTree commits.
- **Portal**: a D-Bus service (`xdg-desktop-portal`) that a sandboxed app calls to get something from outside the sandbox (pick a file, open a URL, take a screenshot). The generic **frontend** checks who is calling and forwards the request to a desktop-specific **backend** that shows the UI. We write the backends.
- **Static permission**: a hole in the sandbox declared in the app's manifest at build time (for example "full home folder access"), granted at install with no prompt.
- **Override**: a permission change applied on top of the manifest, stored in an installation's `overrides/` folder.
- **Runtime cache**: the machine-level Flatpak installation that holds runtimes only, shared by all users (D31; [04](04-state-model.md) section 4.1).

## 1. Decision and summary

**Decided (D21): every app the user installs is a Flatpak.** There is one way to install an app, and it is the store. Dev environments and agent environments are containers ([05](05-agent-runtime.md)); they are a different product surface, not a second app model (section 2).

The design, in one paragraph: each user's apps live in that user's encrypted folder, one Flatpak user installation per app at `~/apps/<id>/` (D25). Runtimes, GL drivers and theme and locale extensions live in one machine-level system installation, the runtime cache, shared by all users and holding no settings or secrets (D31). A global override generated from the OS image gives every app read-write access to `~/user` and denies the rest of the home folder and the host (D24, D26). The app's private data moves from `~/.var/app/<id>` to `~/apps/<id>/data/` with a small Flatpak patch (Q16). We write the portal backends, the permission UI and the store, on top of Flathub's catalog (Q15).

What we build:

- **Portal backends** in Rust: at least FileChooser, Access (permission prompts), Settings (color scheme, accent color, reduced motion; the last added in 1.21.0, [NEWS](https://github.com/flatpak/xdg-desktop-portal/blob/main/NEWS.md)), Screenshot, ScreenCast and RemoteDesktop (with PipeWire), Notification, AppChooser, Inhibit, Background, GlobalShortcuts, Print, DynamicLauncher, and probably Secret. COSMIC's Rust backend shows the scale: its `.portal` file declares six interfaces ([xdg-desktop-portal-cosmic](https://github.com/pop-os/xdg-desktop-portal-cosmic)), and the `ashpd` crate provides Rust backend traits ([docs.rs](https://docs.rs/crate/ashpd/latest)). `xdg-desktop-portal-gtk` can cover missing interfaces during bring-up, but it needs GTK on the host, which freedesktop-sdk does not provide as an element ([07](07-from-source-base.md) section 11); so bring-up uses it only in a development image, or we add an element.
- **A permission UI**: each app's overrides and portal grants.
- **A store**: UI over `libflatpak` or the `flatpak` CLI. Flathub publishes AppStream metadata and a public API; GNOME Software, KDE Discover and [Bazaar](https://github.com/kolunmi/Bazaar) show the job is mostly UI.
- **Layout glue**: per-app installations, the runtime cache rules, the data-directory patch, and the cleanup collector (sections 4 and 9).

freedesktop-sdk provides Flatpak, bubblewrap, the portal frontend and OSTree as elements ([07](07-from-source-base.md) section 11). The Flatpak runtimes are themselves built from freedesktop-sdk, so the host and the Freedesktop runtime share their libraries' origin.

## 2. Why Flatpak and not OCI (the record)

Pillar 4 offered 100% Flatpak or 100% OCI. The comparison, kept short:

| | Flatpak | OCI as the app model (Podman/crun, our own app layer) |
| --- | --- | --- |
| Apps on day one | 3,822 desktop apps on Flathub, 2,295 verified ([Flathub statistics](https://flathub.org/statistics)) | None. No upstream ships desktop apps as OCI images with a sandbox manifest; we would package every app |
| aarch64 | 88% of a random 600 apps, 80% of the top 150 (measured) | Whatever we build |
| Sandbox, permissions, portal identity | Exist and mature; the portal frontend identifies Flatpak apps | All to invent: sandbox profile, manifest format, and an upstream portal change so a container is not treated as a host app ([xdp-app-info-host.c](https://github.com/flatpak/xdg-desktop-portal/blob/main/shared/xdp-app-info-host.c)) |
| Updates, signing, catalog | Built in; OSTree deltas; AppStream | Ours to build |
| Per-app network policy | On or off only today | Natural, with a network namespace per container |
| Tooling | A different stack from dev and agent containers | One stack for apps, dev environments and agents |
| New code beyond what both need | Layout glue | Sandbox, launcher, identity, manifest, builder, signing, update service, catalog, and packaging every app: a multi-year, multi-person effort (estimate) |

Portal backends, permission UI, store UI and theming are needed either way. OCI's real advantages, uniform tooling and per-app network namespaces, did not outweigh starting with no apps. OCI remains in two roles: as a **distribution format** for Flatpaks (Flatpak supports `oci+https://` remotes; Fedora ships its whole Flatpak catalog this way, [Fedora docs](https://docs.fedoraproject.org/pt/flatpak/installation/)), which is an option under Q15 (section 7), and as the format of dev and agent environments ([05](05-agent-runtime.md)).

## 3. Flatpak as it is today

### How it works

An app is a directory tree mounted at `/app` inside the sandbox; its runtime is mounted at `/usr`. Both are stored in an OSTree repository and deployed (checked out with hard links) under the installation directory. `flatpak run` builds the sandbox with bubblewrap. By default the app gets no network, no devices beyond `/dev/null`, no view of host processes, a filtered session bus (through `xdg-dbus-proxy`), and a writable private data directory ([sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html)). Everything else comes from static permissions, overrides or portals. Host fonts appear read-only at `/run/host/fonts` and `/run/host/user-fonts`, and host icons at `/run/host/share/icons` ([desktop integration](https://docs.flatpak.org/en/latest/desktop-integration.html)).

### Ecosystem (measured 2026-12-10 unless cited)

- 3,822 desktop apps, 2,295 verified, 5.16 billion downloads since 2018 ([Flathub statistics](https://flathub.org/statistics)). "Verified" means the developer proved ownership of the app ID ([Flathub docs](https://docs.flathub.org/docs/for-users/verification)).
- Flathub builds x86_64 and aarch64 by default; apps opt out with `flathub.json` ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)). aarch64 is 1.3% of downloads ([2025 year in review](https://flathub.org/ja/year-in-review/2025)).
- aarch64 gaps among popular apps: Steam, Discord, Spotify, Zoom, OBS Studio, Blender, Thunderbird, Lutris, Bottles, Wine, Microsoft Edge, Opera, WPS Office, Android Studio. Most are proprietary binaries or x86 game tooling, missing in every format.
- Runtime sizes (installed, x86_64): Freedesktop 25.08 about 671 MB, Freedesktop 26.08 about 724 MB, GNOME 51 about 1,119 MB, KDE 6.11 about 1,093 MB. A small GNOME app like Calculator is 5 MB on top of its runtime.
- Flathub refuses console apps ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)). That fits: CLI tools belong in dev containers.

### Known weaknesses

**Static permission holes.** Of 3,433 apps with metadata in Flathub's permission statistics (measured):

| Permission | Apps | Share |
| --- | --- | --- |
| `--filesystem=home` (read-write) | 492 | 14% |
| `--filesystem=host` (read-write) | 300 | 9% |
| `--device=all` | 674 | 20% |
| `--socket=x11` (not only fallback) | 1,441 | 42% |
| Talk to `org.freedesktop.Flatpak` (run commands on the host through `flatpak-spawn --host`; a deliberate full escape) | 157 | 5% |
| `--share=network` | 2,079 | 61% |

Our global override cancels `home` and `host` for every app (section 5). Apps that assume them may break; which ones is measured in the proof (section 11). The Flatpak maintainers plan a "confined mode" that disallows static permissions in Flatpak Next ([heise](https://www.heise.de/en/background/Linux-App-Summit-2026-Meeting-of-the-Linux-Desktop-Avant-garde-11316647.html)).

**Sandbox escapes.** In April 2026 a Codean Labs audit funded by the Sovereign Tech Agency produced CVE-2026-34078 (critical: any app could read and write host files and run code on the host through symlinks in the Flatpak portal) and CVE-2026-34079 (arbitrary host file deletion), fixed in 1.16.4 ([oss-security](https://openwall.com/lists/oss-security/2026/04/09/3)). Further fixes landed in 1.18.1 and 1.18.4 ([releases](https://github.com/flatpak/flatpak/releases)) and in the portal frontend (arbitrary host file trashing, 1.21.1). The same audit found an escape through the OpenURI portal launching an unsandboxed host app ([Catanzaro, May 2026](https://blogs.gnome.org/mcatanzaro/2026/05/11/flatpak-sandbox-escape-via-yelp/)). Every unsandboxed host app reachable from a portal is attack surface; our image ships as few as possible.

**Other structural limits** ([LWN, May 2025](https://lwn.net/Articles/1020571/)):

- No network namespace per app. Every app with network shares the host's and can reach services bound to localhost. Network sandboxing through `pasta` is on the roadmap ([Wick, Nov 2025](https://blog.sebastianwick.net/posts/flatpak-happenings/)).
- Audio goes through the PulseAudio socket, which grants microphone and speakers together; a microphone portal is planned.
- Nested sandboxing (browsers' own sandboxes) is fragile.
- Nvidia userspace drivers are rebuilt per runtime and downloaded per driver version.

**Apps that need host access.** IDEs, system tools, VPN clients, backup tools and hardware utilities either break or need large holes. On this system they belong in dev containers or in the OS image.

### Maintenance health and direction

- **2024 to mid-2025: stagnation.** At Linux App Summit 2025 Flatpak was described as "not being actively developed anymore" ([LWN](https://lwn.net/Articles/1020571/)).
- **Late 2025: recovery.** A new maintainer team (Sebastian Wick with Alex Larsson, Owen Taylor, bbhtt and Adrian Vovk); 1.17.0 added declarative and OCI pre-installation ([Flatpak Happenings](https://blog.sebastianwick.net/posts/flatpak-happenings/)).
- **2026: steady releases.** 1.18.0 (June), 1.18.1 to 1.18.4 (August to September), 1.18.6 and 1.19.4 (24 November 2026); 1.19 leads to 1.20.0 ([releases](https://github.com/flatpak/flatpak/releases)).
- **Flatpak Next**, announced May 2026: a Rust rewrite installable beside current Flatpak, with swappable storage (OSTree, OCI, disk images), no bubblewrap, confined and unconfined modes, conditional permissions, isolated XWayland per X11 app, and portals moving from D-Bus to Varlink ([heise](https://www.heise.de/en/background/Linux-App-Summit-2026-Meeting-of-the-Linux-Desktop-Avant-garde-11316647.html)). App identity and permissions move to a new **systemd-appd** service; its pull-request status as of October 2026 is **unverified** ([Phoronix](https://www.phoronix.com/news/systemd-appd)). No official code found. Treat it as a 2027-or-later direction. Its systemd dependency is not a constraint for us: freedesktop-sdk ships systemd and we choose its build options (D18).

## 4. Fitting Flatpak into the per-user layout

### Where Flatpak puts things by default

| What | Default location | Configurable? |
| --- | --- | --- |
| System installation | `/var/lib/flatpak` | `FLATPAK_SYSTEM_DIR`; extra installations in `installations.d` ([command reference](https://docs.flatpak.org/en/latest/flatpak-command-reference.html)) |
| User installation | `$XDG_DATA_HOME/flatpak` | `FLATPAK_USER_DIR`, or `flatpak_installation_new_for_path()` in libflatpak |
| Overrides | `<installation>/overrides/<id>` and `overrides/global` | Moves with the installation |
| Exported `.desktop` files and icons | `<installation>/exports/share` | Moves with the installation |
| Per-app data (config, data, cache, state) | `~/.var/app/<id>/` | **No.** Hard-coded as `g_get_home_dir() + ".var/app"` in `flatpak_get_data_dir()` and two other places ([flatpak-context.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-context.c), [flatpak-run.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-run.c); [Flathub Discourse](https://discourse.flathub.org/t/custom-home-env-variable-for-all-apps/6588)) |
| Portal permission store and document grants | `$XDG_DATA_HOME/flatpak/db` (one database for all apps) | Follows `XDG_DATA_HOME` |
| Per-app runtime files | `$XDG_RUNTIME_DIR/app/<id>` | tmpfs, gone at sign-out |

Two facts from the source make the layout possible without a fork:

1. **Runtime lookup falls through installations.** `flatpak_find_deploy_for_ref()` searches the user installation first, then every system installation ([flatpak-dir-utils.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-dir-utils.c)). An app in its own user installation can use a runtime from the system installation.
2. **Installs reuse runtimes already in system installations.** The CLI transaction calls `flatpak_transaction_add_default_dependency_sources()`, which treats system installations as sources of already-installed dependencies ([flatpak-transaction.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-transaction.c)). A runtime that is missing is, by default, installed into the same installation as the app, so the store installs the runtime into the runtime cache first and then the app (section 4.2).

### 4.1 The runtime cache (decided, D31)

- Flatpak's own system installation at `/var/lib/flatpak`, on the `@runtimes` subvolume of the machine's data partition, used for runtimes only: platforms, GL drivers, our GTK theme, locale extensions ([04](04-state-model.md) sections 1.3 and 4.1). Apps are never installed there.
- It is written only by Flatpak's privileged system helper, and objects are checked against the remote's signatures. Flatpak's polkit policy makes `runtime-install` `auth_admin_keep` for active users ([policy](https://github.com/flatpak/flatpak/blob/main/system-helper/org.freedesktop.Flatpak.policy.in)); we ship a rule that allows runtime installs and updates for any active local user without a prompt and denies app installs into this installation.
- Remotes and the global override come from the OS image (`/etc/flatpak/remotes.d`, regenerated each boot), so the cache holds no settings. Deleting it loses only download time.
- It may be updated before anyone signs in, when a shared or wired network is up ([04](04-state-model.md) section 7, H7). That is a proposal under Q50.

### 4.2 One user installation per app

- Each app is its own Flatpak user installation at `~/apps/<id>/flatpak/`. The store and the desktop's launcher pass that path (`FLATPAK_USER_DIR`, or the libflatpak path API) for every operation on that app, including `flatpak run`.
- **Install order:** the store resolves the app's runtime and extensions; installs any that are missing into the runtime cache through the system helper; then installs the app into its own installation, where the dependency is found in the system installation and not downloaded again. Step 2 of the proof (section 11) checks that no runtime ever lands in a per-app installation.
- **Several users.** Each user installs their own apps in their own folder. Two users with the same app store its code twice (tens to hundreds of MB), because encrypted folders cannot share files. Runtimes, the large part, are stored once.
- **App updates** run only while the user is signed in, because their folder is encrypted otherwise. Runtime updates run at machine level.

### 4.3 The app's private data folder (Q16)

The app's data must move from `~/.var/app/<id>` to `~/apps/<id>/data/`.

- **Proposed: a small patch** making the per-app data root configurable (about three call sites), carried until it lands upstream. Flatpak Next, which redesigns storage, is a natural place for it. Flatpak 1.20 has not shipped and has no such option, as far as could be found ([04](04-state-model.md) section 9.1).
- **The symlink fallback no longer works.** Earlier this spec offered `~/.var/app/<id>` as a symlink to `~/apps/<id>/data`. Under D25 the folder root is read-only and holds exactly `apps`, `config` and `user` ([04](04-state-model.md) section 1.1), so `~/.var` cannot exist. A remaining no-patch route is for the launcher to start each app in a private mount namespace where `~/.var/app/<id>` is a bind mount of `~/apps/<id>/data` over a tmpfs home view (**unverified**; it adds a layer under bubblewrap). In practice Q16 becomes "carry the patch".

### 4.4 Host session XDG locations

Set for host processes (our desktop, the portal frontend, Flatpak's own state) as specified in [04](04-state-model.md) section 9.3: `XDG_CONFIG_HOME=~/config/xdg/config`, `XDG_DATA_HOME=~/config/xdg/data`, `XDG_STATE_HOME=~/config/xdg/state`, `XDG_CACHE_HOME=~/config/cache`. The portal permission store and document database are therefore at `~/config/xdg/data/flatpak/db`. `~/config/xdg/config/user-dirs.dirs` points the XDG user directories into `~/user` (`XDG_DOCUMENTS_DIR=$HOME/user/documents`, `XDG_DOWNLOAD_DIR=$HOME/user/downloads`, and so on). Flatpak resolves `xdg-documents`-style permissions through it, so an app asking for "Documents" gets `~/user/documents`.

## 5. Access rules (D24, D26)

**Decided:** an app reaches its own folder and the user's `user` folder, not other apps or settings (D24). It gets read-write access to all of `~/user` by default, not per-file grants (D26).

| Need | How |
| --- | --- |
| App reaches its own folder | Its data folder `~/apps/<id>/data/` (section 4.3) is mounted into its sandbox, with `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` pointing into it. Its code is at `/app`, read-only. |
| App reaches `~/user` read-write | A global override in the runtime cache installation, `overrides/global`, generated from the image: `filesystems=~/user;!home;!host;!host-etc;!host-os`. Flatpak merges system-global, system-per-app, user-global and user-per-app overrides in that order (`flatpak-dir.c`, read 2026-12-10), so an app's own `--filesystem=home` or `host` is cancelled and `~/user` is granted to all ([04](04-state-model.md) section 9.1). |
| App does not reach other apps or `~/config` | Nothing else from the folder is mounted. Two gaps the global override does not close, handled at install by the store: (1) an app's manifest can name a specific path such as `~/config/...` or `~/apps/...`; a negation of `home` does not obviously cancel a more specific path (**unverified**; proof step 5), so the store writes a per-app override negating every requested filesystem path outside `~/user` and the `xdg-*` directories; (2) `--talk-name=org.freedesktop.Flatpak` (host command escape) is refused by store policy (Q15). Requests for other paths in the home root fail harmlessly: the root is read-only, so they cannot be created. |
| What the app sees as home | `HOME=/home/<user>`. Inside the sandbox that directory contains only `user/` and the app's own data folder. `~/config` and other apps' folders do not exist there. |
| Extra permissions | Static changes: the app's own `~/apps/<id>/flatpak/overrides/<id>`, mirrored in `~/apps/<id>/app.toml` as the source of truth. Dynamic portal grants (camera, location, background, screenshots): the portal permission store, keyed by app ID. Both are removed with the app (section 9). |
| Per-app tightening | A "files only through the picker" switch sets `!~/user` for one app. Some apps will break; that is the user's choice. |

### What D26 costs, and what limits the damage

Any installed app can read, change, encrypt or delete every document: ransomware-style damage, exfiltration (61% of Flathub apps have network access, section 3) and silent corruption. Mitigations, in order of value, as proposed in [04](04-state-model.md) section 9.1:

1. **Snapshots of `~/user`** inside the user's own filesystem: periodic (proposed hourly, plus at every app install and update), read-only, within a disk budget (Q31). The same mechanism serves agent undo ([05](05-agent-runtime.md)). Restoring one file or the whole folder is a Settings action.
2. **A per-app write journal.** Each Flatpak runs in its own cgroup (`app-flatpak-<id>-<n>.scope`). fanotify reports the writing process, so the desktop can record "files changed by app X" and offer "undo everything this app changed since …" (design idea; cost to measure).
3. **Mass-change detection.** If one app rewrites or deletes many files quickly, freeze its cgroup and ask the user.
4. **Store policy and curation:** verified apps first, network access shown at install, no host escapes (Q15).
5. **Per-app tightening**, above.
6. **Backup** of `~/user` off the machine, later.

None of these stops an app with network access from reading documents and sending them out. Only per-app tightening or per-app network policy (Q17) reduces that.

## 6. Layout

```
/home/alice/
├── apps/
│   ├── org.gnome.TextEditor/           one folder per app; deleting it removes the app
│   │   ├── app.toml                    our manifest: app id, remote, branch, installed commit,
│   │   │                                 user-granted permissions, install date (source of truth for cleanup and backup)
│   │   ├── flatpak/                    this app's own Flatpak user installation
│   │   │   ├── repo/                   OSTree objects for this app only
│   │   │   ├── app/org.gnome.TextEditor/<arch>/stable/<commit>/files/   deployed code, mounted at /app
│   │   │   ├── exports/share/applications/, icons/   launcher entry and icons the desktop reads
│   │   │   └── overrides/org.gnome.TextEditor        permission overrides set by the store or the user
│   │   └── data/                       the app's private folder (today ~/.var/app/<id>; section 4.3)
│   │       ├── config/  data/  cache/  .local/state/
│   └── org.kde.kate/ …
├── config/
│   └── xdg/data/flatpak/db/            portal permission store and document grants (all apps)
└── user/                               documents, downloads, …: read-write for every app (D26)

/var/lib/flatpak/                       runtime cache (machine level, D31): runtimes only
├── repo/
├── runtime/
│   ├── org.freedesktop.Platform/<arch>/25.08/
│   ├── org.gnome.Platform/<arch>/51/
│   ├── org.kde.Platform/<arch>/6.11/
│   ├── org.freedesktop.Platform.GL.default/…        Mesa
│   ├── org.freedesktop.Platform.GL.nvidia-<ver>/…   only on Nvidia machines
│   └── org.gtk.Gtk3theme.<OurTheme>/…               our GTK3 theme
└── overrides/global                    generated from the image: ~/user;!home;!host;…
```

Deleting all of `~/apps/` (as a user reset does, [04](04-state-model.md) section 10) returns that user's apps to a clean, as-new state.

## 7. Interaction with the rest of the system

| Topic | Design |
| --- | --- |
| **GPU (Mesa)** | Mesa ships as a runtime extension (`GL.default`), so the driver version follows the runtime, not the host. Works on both architectures. |
| **GPU (Nvidia, D13)** | Flatpak reads the kernel module version and needs a matching `org.freedesktop.Platform.GL.nvidia-<ver>` extension; host driver updates break apps until it is installed ([KDE bug](https://bugs.kde.org/show_bug.cgi?id=427616)). We control both sides: the matching extension goes into the runtime cache before the new OS deployment boots, or ships inside the OS image as a read-only extra installation (`installations.d`) updated atomically with the driver. Which one, and whether we build the extension ourselves as an element, is open (**unverified** that freedesktop-sdk's elements cover it). |
| **Theming** | The Settings portal gives color scheme, accent, contrast and reduced motion to GTK4/libadwaita and Qt apps. GTK3 themes must be Flatpak extensions, installed automatically if the name matches; ours lives in the runtime cache. Qt styles come from `org.kde.KStyle.*` extensions ([desktop integration](https://docs.flatpak.org/en/latest/desktop-integration.html)). 856 Flathub apps read `kdeglobals` (measured), so writing one from our theme colors reaches all KDE apps. See Q19. |
| **Fonts** | Host fonts are bind-mounted at `/run/host/fonts`, user fonts (`~/config/fonts/`) at `/run/host/user-fonts`; host fontconfig rules are not shared, so substitution differs slightly. |
| **Input methods** | GTK4 and Qt6 use Wayland `text-input-v3`, which our compositor implements. GTK3 and Qt5 use IBus through its portal or Fcitx5 modules shipped in runtimes (**unverified** per runtime). |
| **X11 apps** | 42% request the X11 socket. Depends on Q11; Flatpak Next's isolated XWayland per app would help later. |
| **Per-app network policy (Q17)** | Only on or off today. Each app runs in a systemd scope that nftables can match with `socket cgroupv2` (**unverified** in this exact combination). Flatpak plans `pasta`-based network sandboxing. |
| **Backup and migration** | Back up `~/apps/<id>/data` and `app.toml`, not the OSTree repo; re-download code on restore. The repo is full of hard links, so naive copies inflate. |
| **Updates** | Built in, with OSTree static deltas; the store schedules and shows them. Runtime end-of-life is flagged by Flathub. |
| **Distribution through OCI (Q15)** | Flatpak consumes `oci+https` remotes natively; RHEL 10 pre-installs Flatpaks from OCI ([Wick](https://blog.sebastianwick.net/posts/flatpak-happenings/)). We could mirror a curated subset of Flathub into our registry beside the OS image. Costs: OCI support has been a recent source of Flatpak security fixes (1.18.1 to 1.18.4), OCI-remote update bugs have been reported ([Fedora discussion](https://discussion.fedoraproject.org/t/discover-fails-to-fetch-updates-due-to-fedora-oci-flatpak-remotes-system-oci/199734)), and mirroring makes us a redistributor with Flathub's licensing obligations ([LWN](https://lwn.net/SubscriberLink/1045247/b10b84a92c27c08a/)). Installing from Flathub on the user's machine avoids redistribution. |
| **Agents** | Section 8. |

## 8. Agents and Flatpak apps (Q29, proposal for the owner)

Earlier drafts conflicted. This spec had apps run on the host, launched by the agent manager with `WAYLAND_DISPLAY` pointed at the agent's desktop. [05](05-agent-runtime.md) puts the agent's compositor inside its container and keeps the agent's apps away from the host. Under D23 and D24 the host-run version does not hold: an app run on the host for an agent uses the user's app data in `~/apps/<id>/data` (signed-in sessions, browser profiles, mail), which D23 keeps from agents without a specific permission. It also uses the host's network namespace, outside the agent's network policy ([05](05-agent-runtime.md) section 3), so an agent could reach the network through it. And a Flatpak sandbox escape would land on the host as the user, not inside the agent's container.

**Proposed, the same text in both specs:**

1. **An agent uses its own instance of an app, inside its own environment.** envd starts the app inside the agent's container: on the agent's compositor and session bus, inside its network policy and cgroup. The app's code is mounted read-only from the user's installation (`~/apps/<id>/flatpak/`, deployed code and exports only, never `data/`), and runtimes read-only from the runtime cache.
2. **What that instance reaches:** `~/user` read-write, which both the agent (D23) and the app (D26) may reach, and a fresh data folder for that app in that environment, under the environment's own home in `~/apps/<agent-manager>/envs/<env>/`. Nothing else.
3. **The user's own app data only by specific permission (D23).** A grant "this agent may use Firefox with my profile" makes envd mount `~/apps/<id>/data` into that environment. Many apps refuse to run twice on one profile, so the user's instance and the agent's cannot run at the same time; the manager says so.
4. **The user's own windows are a separate grant.** Letting an agent see or drive a window on the user's desktop is a desktop permission ([02](02-desktop-environment.md) section 4, item 9), not an app-model one.
5. **Which apps.** Proposed: the apps the user has installed, plus whatever the agent image ships. An agent asking for another app goes through the manager, and the user installs it. Whether an agent may install apps into its own environment by itself is a new question for the owner.

**Mechanism, to prove.** Flatpak inside a rootless container needs nested user namespaces, which the environment already allows for nested Podman ([05](05-agent-runtime.md) section 2), and a `/proc` that bubblewrap can mount. Unprivileged containers often prevent the latter: Claude Code's docs say bubblewrap "cannot mount a fresh /proc" there ([sandboxing docs](https://code.claude.com/docs/en/sandboxing)). Podman options that unmask `/proc` may fix it (**unverified**). If it cannot be made to work, the fallback is for envd to run `flatpak run` on the host side but inside the agent's network namespace and cgroup, pointed at the agent's compositor socket, bus and per-environment data folder (**unverified** that Flatpak runs cleanly in a foreign network namespace). The fallback keeps the same reach but is weaker against sandbox escapes.

**The owner's choice:** confirm that agents use their own instance of the user's apps, with the user's app data only by specific permission. The alternative, agents driving the user's own apps with the user's data by default, contradicts D23 as written.

## 9. Removal and cleanup

**Removing one app** (`org.example.App`, user signed in), as in [04](04-state-model.md) section 10:

1. `flatpak kill org.example.App`.
2. Delete `~/apps/org.example.App/`: code, private repository, overrides, exports, data, cache, state. The desktop sees the folder go (file watch) and drops the launcher entry.
3. `flatpak permission-reset org.example.App` against the user's permission store: portal grants and document-portal entries.
4. Delete the desktop's files keyed by the app ID: the Background portal's autostart entry, DynamicLauncher entries, notification and default-app entries in `~/config/`.
5. The runtime cache collector removes runtimes no longer needed (below).
6. Files the app wrote into `~/user` stay; they belong to the user.

So "delete the folder and the app is gone" holds for everything of the app's own. Its portal and desktop entries go in steps 3 and 4, which the collector also runs at each sign-in for app IDs that no longer have a folder (for example after a user deletes an app folder from a file manager, if `~/apps` is shown there: Q31).

**The runtime cache while users are signed out.** A signed-out user's apps are inside their encrypted folder, so the machine cannot see which runtimes they need, and recording that at machine level would reveal their apps. Rule from [04](04-state-model.md) section 4.1: remove a runtime only when no signed-in user's apps reference it and it has been unused for N days. Each signed-in user's session reports its apps' runtimes to the collector. If a runtime a user needs was removed while they were away, the store re-downloads it at sign-in before launching the app.

## 10. Risks and mitigations

| Risk | Likelihood | Mitigation |
| --- | --- | --- |
| Flatpak maintenance relapses (small team; it stalled once) | Medium | Track releases; contribute upstream (data-dir option, portal work); keep the store's Flatpak calls behind one Rust interface |
| Flatpak Next forces a migration | Medium, 2027+ | Upstream says it installs in parallel. `app.toml` records intent, not Flatpak internals, so reinstalling under a new backend is scriptable |
| Sandbox escapes (one critical in 2026) | Medium | Ship Flatpak updates in OS images quickly; keep unsandboxed host apps reachable through OpenURI to a minimum; consider Landlock around Flatpak (no SELinux by default, D18) |
| An app damages or leaks `~/user` (D26) | Medium | Section 5: snapshots, write journal, mass-change freeze, curation, per-app tightening |
| Apps break when `home` and `host` are cancelled | High | Measure against the top 100 apps in the proof; curate the default catalog; per-app exceptions only if Q15 allows them |
| The data-dir patch is not accepted upstream | Medium | Carry it (about three call sites). The symlink fallback is ruled out by D25 (section 4.3) |
| Runtime cache rules misbehave: helper prompts, runtimes landing in per-app installations, the collector removing a signed-out user's runtime | Low to medium | Polkit rule; explicit install order (section 4.2); idle period and re-download at sign-in; all tested in the proof |
| Runtime disk use (4 to 6 GB across generations) | High | Collect aggressively; prefer apps on current runtimes; show runtime cost in the store. Shared by all users (D31) |
| aarch64 gaps in popular proprietary apps | Certain | Tell users; no app model fixes this |
| Flathub licensing if we pre-install or mirror | Low to medium | Install from Flathub on the user's machine; or mirror only reviewed FOSS apps (Q15) |
| Our portal backends are immature | Medium | Test against the top 100 apps; `xdg-desktop-portal-gtk` only in a development image (section 1) |

## 11. Proof experiment

Goal: show the layout works with Flatpak on both architectures, with only the data-dir patch. One to two days. It complements step 7 of [04](04-state-model.md) section 14, which runs on our image with per-user encrypted folders; this one can run earlier in any Linux VM with Flatpak 1.18.6 or newer and a nested Wayland compositor (OrbStack is fine; no boot needed), then again on our image.

1. Create a read-only home root containing only `apps/`, `config/` and `user/`, and set the session XDG variables of section 4.4.
2. Install `org.gnome.Platform//51` and `org.kde.Platform//6.11` into the system installation through the system helper, with our polkit rule. Then install five apps (Text Editor, Calculator, Kate, LibreOffice, Firefox), each into `~/apps/<id>/flatpak` as a user installation. Check that no runtime lands in a per-app installation and none is downloaded twice, and that an app install into the system installation is refused.
3. Build Flatpak with the three-call-site patch that reads the per-app data root from an environment variable. Run each app under the compositor. Check that it starts, renders with the GPU, opens a file through the FileChooser portal, and writes nothing outside `~/apps/<id>/` and `~/user`.
4. Apply the global override. Check that an app requesting `home` sees only `~/user` and its own folder, and that `xdg-documents` resolves to `~/user/documents`.
5. Install a test app whose manifest requests `~/config/secrets` and `~/apps`. Record what it sees with the global override alone, then with the store's per-app negations (section 5).
6. Remove Text Editor by the steps in section 9; then search the folder for its ID.
7. Remove all apps, run the collector with no other user signed in, and check which runtimes it removes after the idle period, and that the next launch re-downloads what is missing.
8. Agents (Q29): inside a rootless Podman container with nested user namespaces, run one app from the user's installation read-only, on a headless compositor, with a per-environment data folder. Record which Podman options bubblewrap needs.

Measure disk use per app and in total, and cold-start time against a default Flatpak install.

## 12. Open questions

- **Q15:** all of Flathub, a curated subset (for example verified apps without home or host access), or our own mirror (section 7)? Are apps needing broad access allowed at all, given the global override? Are proprietary apps in scope on day one?
- **Q16:** carry the per-app data-dir patch and push it upstream? With the symlink fallback ruled out by D25, the alternative is the unverified mount-namespace route (section 4.3).
- **Q17:** is per-app network policy a v1 requirement?
- **Q18:** paid apps or a store business? Flathub has no payments.
- **Q11:** X11 apps through XWayland, or none?
- **Q29:** how agents use apps (section 8). Proposal above; the same text is in [05](05-agent-runtime.md).
- **Q31:** whether `~/apps` and `~/config` show in the file manager, and the snapshot disk budget.
- **Q50:** whether the runtime cache may update before anyone signs in.
- **New:** where the Nvidia GL extension comes from: the runtime cache, or a read-only installation inside the OS image (section 7).
- **New:** may an agent install apps into its own environment without the user (section 8)?
