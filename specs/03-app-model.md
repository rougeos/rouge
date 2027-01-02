# 03: App model: Flatpak

Status: **The app model is decided: Flatpak (D21).** The layout and access rules below follow D18, D22 to D26, D28, D32, D34, D36 (btrfs, on which snapshots rest), D39 (history covers everything in the user's folder) and D100 (off-machine backup at launch) in [open-questions.md](open-questions.md), and [04-state-model.md](04-state-model.md), which is the reference for the user's folder, encryption and access rules. Where app code and runtimes live (one Flatpak user installation per user, section 4.1) is the orchestrator's placement under D32 and D34. Decided on 2026-12-11: we carry a small Flatpak patch for the app data directory and offer it upstream (D108, which closed Q16); X11 apps run through an optional XWayland in a separate process (D118, which closed Q11). Decided on 2026-12-21: the desktop's own pieces, Settings and Files ship in the image, not as Flatpaks, and apps on our framework depend on one framework Flatpak of ours (D203); an app may give a reason for each permission (D204). The catalog includes all of Flathub (D124), reached through Flathub's own servers at first, beside our own registry, with mirroring later (D127). What is still open is marked with its question ID: app policy (Q15), further Flatpak patches (Q112), per-app network policy (Q17), paid apps (Q18), how agents use apps (Q29, a proposal in section 8), where Nvidia's libraries come from (Q57), and, later, sharing app code and runtimes between users (Q58).

Research date: 2026-12-10. Facts were checked on the web on that date and are cited inline. Anything not confirmed is marked **unverified**. Numbers labelled "measured" come from Flathub's public API (`https://flathub.org/api/v2/...`), queried on 2026-12-10.

**Proof results.** A first proof experiment ran in December 2026 ([proofs/file-plan.md](proofs/file-plan.md), step 3 for Flatpak, step 6 for containers). It used stock Fedora 45 with Flatpak 1.18.6, aarch64, in QEMU on a heavily loaded host, with no graphical session; nothing ran on our own image. Results are marked **(proof, step N)** and summarized in section 11.

## Terms used

- **Flatpak**: a Linux app packaging and sandboxing system. An app is built against a shared **runtime** (a versioned base set of libraries such as the Freedesktop, GNOME or KDE platform) and runs in a sandbox built by **bubblewrap** (`bwrap`), a small tool that sets up Linux namespaces.
- **Installation**: a directory where Flatpak keeps apps and runtimes. A **system installation** is written by Flatpak's privileged helper; a **user installation** is written by the user directly.
- **Flathub**: the main public Flatpak repository.
- **OSTree**: a content-addressed, git-like file store. Flathub ships apps as OSTree commits.
- **Portal**: a D-Bus service (`xdg-desktop-portal`) that a sandboxed app calls to get something from outside the sandbox (pick a file, open a URL, take a screenshot). The generic **frontend** checks who is calling and forwards the request to a desktop-specific **backend** that shows the UI. We write the backends.
- **Static permission**: a hole in the sandbox declared in the app's manifest at build time (for example "full home folder access"), granted at install with no prompt.
- **Override**: a permission change applied on top of the manifest, stored in an installation's `overrides/` folder.
- **App record**: our own file `~/apps/<id>/app.toml`, which says that the user installed an app and which permissions they gave it (section 4.2).

## 1. Decision and summary

**Decided (D21): every app the user installs is a Flatpak.** There is one way to install an app, and it is the store. Dev environments and agent environments are containers ([05](05-agent-runtime.md)); they are a different product surface, not a second app model (section 2).

**Decided (D413, 2026-12-23): no program runs outside a sandbox except the system's own.** A downloaded AppImage or executable file does not start, and nothing is built to make one work. A small rule that the kernel loads will enforce it (D438). At first that rule only writes down what it would stop (Q170).

**Decided (D203, 2026-12-21): our own apps.** D21 covers what the user installs. The desktop's own pieces, Settings and Files ship in the OS image and are not Flatpaks; they are not installed, not in the store and not removable, and update with the OS. Such a system app runs as the user with no privilege of its own (anything privileged goes through a service that checks its caller), parses no content the user did not write inside its own process (a sandboxed helper does), and has the unit protections that cost nothing on by default (the base system's conditions, agreed 2026-12-19). Its folder is still `~/apps/<id>/`, and its data goes in `~/apps/<id>/data/`, the place a Flatpak app's data is put (section 4.4), so that an app keeps its data whichever way it ships; the app creates that folder itself at its first start. Most of our apps ship individually as signed Flatpaks from our registry (T118). They share a signed framework Flatpak with Node, the native module, launcher and fonts. The base system proposes its form, name, registry format and signing process (T245), using the image's Node element (T231).

[D191](../decisions/D191-core-apps-start-in-the-image-as-flatpaks.md) replaced the earlier installer-only plan for core Flatpaks. Section 4 describes the read-only copy in the image and updates in each account. Whether the store can ship this way depends on the permission trial (T288, Q212).

**Decided (D459, owner, 2026-12-28, answering T1600): three sources of apps, in one order.** A new computer of a person's own knows Rouge's own source, Flatport and Flathub. Where two have the same app, the first in that order is installed; an installed app stays with its source. The order is written once, in the image. On `main` since 2026-12-28 (T1600). See [D459](../decisions/D459-three-sources-of-apps-in-one-order.md).

**Decided (D579, owner, 2027-01-01): the same order counts for what apps share.** A runtime, and what goes with it, comes from Flatport first and from Flathub when Flatport has not got it, whichever source the app is from. What is installed stays with its source. Built (T3093). See [D579](../decisions/D579-shared-parts-come-from-flatport-first.md).

**Decided (D402, owner, 2026-12-22, answering T245): the form of the shared framework, and where the platform comes from.** Our apps run on the stock Freedesktop Platform, with the framework as one Flatpak extension each of them declares ("Let's go with 1"); the platform is published by us too, from the freedesktop-sdk release the image is built from ("we'll host the platform ourselves too. I don't want a dependency on flathub for the core system."). What we publish is signed with a key that starts as a workflow secret, with a second signature on everything so that keys can be rotated ("We'll start with a secret, but we'll double sign so that we can rotate keys over time and move to a more secure system once the user base grows."). Decided on 2026-12-23 ([D406](../decisions/D406-app-source-native-format-keys-in-the-image.md)): they are served in Flatpak's native format, as plain files on Cloudflare storage, and the keys a machine trusts live in the OS image only, never in an account ("Native format + keys directly in image."). Not decided: where the second private key lives. No real key exists. The record of the form is [D402](../decisions/D402-first-party-apps-shared-framework-own-platform.md); the measurements are in T245.

The design, in one paragraph: each user has one ordinary Flatpak user installation, inside their own encrypted folder at `~/config/flatpak/`. It holds the code of that user's apps and the runtimes they use, shared between that user's apps as Flatpak normally does, and nothing that cannot be downloaded again (D34). `~/apps/<id>/` holds that app's data and our record of the app, nothing else (D32). Nothing is shared between users (D34; Q58 later). A global override generated from the OS image gives every app read-write access to `~/files` and denies the rest of the home folder and the host (D24, D26); per-app negations close the paths it does not cover. The app's private data moves from `~/.var/app/<id>` to `~/apps/<id>/data/`. Unpatched Flatpak cannot run at all under the read-only folder root, so we carry a small Flatpak patch (D108, section 4.4); a root helper that starts each app in its own mount namespace is the fallback. We write the portal backends, the permission UI and the store, on top of all of Flathub's catalog (D124), reached directly at first (D127).

What we build:

- **Portal backends** in Rust: at least FileChooser, Access (permission prompts), Settings (color scheme, accent color, reduced motion; the last added in 1.21.0, [NEWS](https://github.com/flatpak/xdg-desktop-portal/blob/main/NEWS.md)), Screenshot, ScreenCast and RemoteDesktop (with PipeWire), Notification, AppChooser, Inhibit, Background, GlobalShortcuts, Print, DynamicLauncher, and probably Secret. COSMIC's Rust backend shows the scale: its `.portal` file declares six interfaces ([xdg-desktop-portal-cosmic](https://github.com/pop-os/xdg-desktop-portal-cosmic)), and the `ashpd` crate provides Rust backend traits ([docs.rs](https://docs.rs/crate/ashpd/latest)). `xdg-desktop-portal-gtk` can cover missing interfaces during bring-up, but it needs GTK on the host, which freedesktop-sdk does not provide as an element ([07](07-from-source-base.md) section 11); so bring-up uses it only in a development image, or we add an element.
- **A permission UI**: each app's overrides and portal grants.
- **A store**: UI over `libflatpak` or the `flatpak` CLI. Flathub publishes AppStream metadata and a public API; GNOME Software, KDE Discover and [Bazaar](https://github.com/kolunmi/Bazaar) show the job is mostly UI.
- **Layout glue**: the installation's location, the app records and the sign-in check that keeps the installation in line with them, and the data-directory patch (D108), with the launch helper as fallback (sections 4 and 9).

freedesktop-sdk provides Flatpak, bubblewrap, the portal frontend and OSTree as elements ([07](07-from-source-base.md) section 11). The Flatpak runtimes are themselves built from freedesktop-sdk, so the host and the Freedesktop runtime share their libraries' origin. In the image, bubblewrap, OSTree and the portal frontend are freedesktop-sdk's own artifacts; Flatpak is our element `rouge/flatpak.bst` (freedesktop-sdk's source and options plus the patch of D108), and the portal frontend comes through `rouge/xdg-desktop-portal.bst`, a copy of freedesktop-sdk's filter that depends on it (section 11, "On our image").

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

- No network namespace per app. Every app with network shares the host's and can reach services bound to localhost. Network sandboxing through `pasta` is on the roadmap ([Wick, Nov 2025](https://blog.sebastianwick.net/posts/flatpak-happenings/)). Rouge changes this: the apps of each signed-in person share a network of their own ([D454](../decisions/D454-each-persons-apps-share-a-network-of-their-own.md), not built yet).
- Audio goes through the PulseAudio socket, which grants microphone and speakers together; a microphone portal is planned.
- Nested sandboxing (browsers' own sandboxes) is fragile.
- Nvidia userspace drivers are rebuilt per runtime and downloaded per driver version.

**Apps that need host access.** IDEs, system tools, backup tools and hardware utilities either break or need large holes. On this system they belong in dev containers or in the OS image. VPN clients are the exception: they are sandboxed apps that get their tunnel from an interface of the system ([D412](../decisions/D412-vpn-apps-in-the-sandbox.md)). A VPN carries its person's whole session and nobody else's ([D455](../decisions/D455-a-vpn-carries-one-persons-whole-session.md)). Any app may offer one, after the person's yes; each person has one on at a time and picks it in Settings ([D466](../decisions/D466-choosing-and-losing-a-vpn.md)).

**Apps that want to know where the computer is.** They get "about here", after the person's yes to that app. The place is the one that the person typed, or, with location services switched on, what a service of ours works out ([D467](../decisions/D467-finding-where-the-computer-is.md)). The first start offers the switch. No app and no part of the system asks an outside service directly. Not built (T2056).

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
| Per-app data (config, data, cache, state) | `~/.var/app/<id>/`, created on every run | **No** (also confirmed in 1.18.6 by the proof). Hard-coded as `g_get_home_dir() + ".var/app"` in `flatpak_get_data_dir()` and two other places ([flatpak-context.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-context.c), [flatpak-run.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-run.c); [Flathub Discourse](https://discourse.flathub.org/t/custom-home-env-variable-for-all-apps/6588)) |
| Portal permission store and document grants | `$XDG_DATA_HOME/flatpak/db` (one database for all apps) | Follows `XDG_DATA_HOME` |
| Per-app runtime files | `$XDG_RUNTIME_DIR/app/<id>` | tmpfs, gone at sign-out |

### 4.1 One Flatpak user installation per user (D34)

- **Where:** `~/config/flatpak/`, a btrfs subvolume of its own. The session sets `FLATPAK_USER_DIR` to it, so it is simply "the user installation" for every Flatpak tool: the store, the launcher, `flatpak run`. Its `exports/share` is on the session's `XDG_DATA_DIRS`, so the desktop finds launchers and icons as usual.
- **What it holds:** the deployed code of every app the user installed, and the runtimes and extensions (platforms, GL drivers, locale and theme extensions) those apps use. Two apps on the same runtime share one copy, as in any Flatpak user installation.
- **Why there.** Home holds only `files`, `apps`, `config` and `trash` (D25, D577). `apps/` holds one folder per app, each being that app's data (D32), so a non-app entry there would break "one folder per app, delete it and the app is gone". `~/config/cache` is already the session's `XDG_CACHE_HOME` ([04](04-state-model.md) section 9.3): the place for things that can be deleted and rebuilt, excluded from snapshots and backup. That is exactly what the installation is: deleting it loses nothing but download time (section 4.2). It sits beside `~/config/cache`, not inside it (review of T091, 2026-12-18): inside, an app granted the `xdg-cache` permission would reach the installation, its `overrides/` and the deployed code of every app. As its own subvolume it is left out of a snapshot of `config`, as `~/config/cache` is. Flatpak's default user location, `$XDG_DATA_HOME/flatpak` (`~/config/xdg/data/flatpak`), is not used, because the portal permission store sits inside it at `flatpak/db`, and those grants are settings, not cache.
- **Proven** (proof, step 3): with `FLATPAK_USER_DIR=~/config/cache/flatpak`, Calculator and Text Editor installed from Flathub, shared one GNOME 51 runtime, and everything landed under `~/config/cache/flatpak`.
- **Nothing is installed system-wide.** There is no machine-level installation; the store never installs there, and Flatpak's polkit rule for system installs is set to deny. With the patch (D108), the default system installation path carries the global override (section 5).
- **Remotes** come from files in the OS image; the session adds any that are missing to the user installation at sign-in.
- **The installation is disposable by design.** What it holds can be downloaded again; what the user chose (which apps, their overrides) is in `~/apps/<id>/app.toml` (section 4.2), and the store's reconciliation, a later step, installs apps and writes their overrides from those records. Until that exists, a restored snapshot of `config` shows an empty installation (its subvolume is left out of the snapshot and made again empty at sign-in) while `~/apps` still holds every app's record and data. Any clean-up of orphaned data (`flatpak uninstall --delete-data`, or the store's own) must not run before reconciliation has run, or it would take the data of apps that are only waiting to be installed again.

**Decided since (D191, the owner, 2026-12-21; a direction, with two trials before anything is built):** our core apps are Flatpaks that ship inside the image, in an installation nobody can write to (the runtime, its graphics extension, our framework and the apps), shared by every account and verified with the rest of the image. An account's own installation, as above, holds what the account installs and the updates of a core app that arrive between OS releases. When a core app starts, the newer of the two copies runs: Flatpak itself chooses the account's copy whatever its version, so an account's copy that is not newer than the image's is deleted at sign-in, data kept, by a step of ours, and the store installs into the account only what is newer than the image's (D403, the owner, 2026-12-22: "Can't we just delete it?"; Flatpak is not changed; not built). After going back to an older image the deleted copy is not restored: the store installs the newer one again. Removing a core app removes only the account's update of it. The store is to be one of these Flatpaks if one signed app can safely be given more permissions than the rest (second trial). Open points: Q176.

### 4.2 The app record and the list of installed apps

- `~/apps/<id>/app.toml` is the source of truth for "this user installed this app": app ID, remote, branch, installed commit, the permissions the user granted, install date. The list of the user's installed apps is the list of `~/apps/*/app.toml`.
- The installation's own state (which apps are deployed, its `overrides/<id>` files) is derived from the records. At each sign-in, and when a folder under `~/apps` appears or disappears, the store reconciles the two: it installs apps that have a record but no deployment, uninstalls apps whose folder is gone, rewrites overrides from the records, and removes runtimes no app needs (`flatpak uninstall --unused`).
- So deleting `~/config/flatpak/` loses nothing: at the next sign-in the store downloads the apps again and rewrites their overrides. App data, records and portal grants are elsewhere.
- `app.toml` sits beside the app's folders, not inside one, so the app cannot read or change its own permissions: only those folders are mounted into its sandbox, never `~/apps/<id>` itself (section 4.4).

### 4.3 What this costs (D34)

- **Disk per user.** Every user stores their own copy of every app and runtime they use. Runtimes are large: 0.67 to 1.12 GB each (section 3), roughly 2 to 4.5 GB per user with a few apps, before the apps themselves. Two users with the same apps store everything twice. In the proof (aarch64), Calculator and Text Editor took 2.5 GB, almost all of it the runtime and its extensions: the GNOME platform 1.2 GB, two GL extensions at 461 MB each, codecs 34 MB. Calculator with its runtime took 282 s to install on a loaded host; Text Editor then took 12 s.
- **Downloads per user.** Each user downloads their own copies, at install and at every update.
- **A signed-out user's apps do not update.** Their folder is encrypted, so nothing can be written there. Apps and runtimes update after the user signs in; an app started before its update finishes runs the old version, including any runtime security fix not yet applied.
- Sharing between users is deferred (Q58). The earlier machine-level design and its protection options are kept on record in [04](04-state-model.md) section 4.1.

### 4.4 The app's private data folder (decided: D108)

The app's data must move from `~/.var/app/<id>` to `~/apps/<id>/data/`. Moving app code out of `~/apps` changes nothing here: the data location is hard-coded whatever installation the app is in.

**What the proof showed** (proof, step 3). With the folder root read-only, no app starts: Flatpak creates `~/.var/app/<id>` on every run and stops with `mkdirat(.var): Read-only file system`. So unpatched Flatpak, run directly, does not work under D25 at all. Flatpak 1.18.6 has no data-directory option. Three routes were tried or weighed:

- **A per-app fake `HOME=~/apps/<id>`: fails.** Data lands at `~/apps/<id>/.var/app/<id>/`, `~` in overrides then means the fake home so `~/files` is lost, and the app sees the fake `HOME`.
- **The symlink fallback: ruled out.** `~/.var` would be a fourth entry in the root, which D25 forbids ([04](04-state-model.md) section 1.1).
- **A root helper with a mount namespace per app: works.** For each launch, a helper running as root makes a private mount namespace (slave propagation, so the document portal's mount, which arrives later, still appears), moves the real home aside with `rbind` (a plain bind loses the read-write subvolumes), puts a tmpfs over the home, binds `apps`, `config` and `user` back, binds `~/apps/<id>/data` at `.var/app/<id>`, makes the tmpfs read-only, then drops to the user and runs `flatpak run`. The app's data landed in `~/apps/<id>/data/` and `~/files` stayed writable. Not tested with a graphical session.

So two routes remain. The choice was Q16; the owner chose route A (D108):

| | **A. Carry a Flatpak patch** | **B. Root helper, a mount namespace per app** |
| --- | --- | --- |
| What it is | A data-directory option (about three call sites, estimate), plus applying the system-wide override to user installations (section 5); optionally a "nothing outside `~/files`" policy instead of per-app negations | Our own small launcher, run as root on every app start, as above |
| Proven | No: not built yet | Yes, without a graphical session |
| Where the global override lives | In the system installation, in memory, generated from the image; out of the user's reach | In the user installation, under `~/config`, which the user owns; the helper mounts the image's copy read-only over it in each app's namespace (not tested) |
| Costs | A patch to carry and rebase on every Flatpak release until upstream takes it; Flatpak Next, which redesigns storage, is the natural place for it upstream | A root process on every app launch, which is attack surface; one more layer under bubblewrap; every way an app is started (launcher, D-Bus activation, portals) must go through it (to check) |

**Decided (D108, 2026-12-11): route A, the patch**, offered upstream. The orchestrator recommended it because it adds no root process to every launch and keeps Flatpak's own launch paths. Route B is the fallback, and the one that works today; it can carry bring-up until the patch exists. The owner expects further Flatpak patches, for example for installing from OCI remotes; that is not verified and is Q112.

**Built (T091, 2026-12-18).** The patch is `os/patches/flatpak/0001-app-data-dir-and-system-overrides.patch`, against Flatpak 1.18.6, written to be offered upstream (not offered yet): 218 lines added and 25 removed in seven files, documentation included. Its two parts:

- `FLATPAK_APP_DATA_DIR`: each app's data directory, as a canonical absolute path in which exactly one whole component, not the first, is `{id}` (no empty, `.` or `..` component, no trailing slash, `{id}` nowhere else; any other value is ignored with a warning); the session sets it to `~/apps/{id}`. Unset, Flatpak keeps `~/.var/app/<id>`. Every place that hard-coded `.var/app` goes through it (the run, `--persist`, the dconf migration, the migration of a renamed app's data, `flatpak uninstall --delete-data`), and the directory before `{id}` (`~/apps`) is hidden from apps as `~/.var/app` is, so an app sees only its own folders, not its `app.toml` or another app's folder. `--delete-data` with an app's id removes the app's whole folder, its record included; without an id it must not be run (section 4.1). Sub-sandboxes started through the Flatpak portal get the same layout: the portal starts them with the calling instance's environment.
- The default system installation's overrides (`overrides/global` and `overrides/<id>`) apply to the apps of every installation, before the user installation's own overrides. `flatpak override --user --show` shows only the user's; `flatpak info --show-permissions` shows the result.

A second patch, `os/patches/flatpak/0002-do-not-pass-host-home-paths.patch` (T091, 2026-12-18; ten lines in two files, also written to be offered upstream, not offered yet), adds `GNUPGHOME`, `HISTFILE`, `PYTHON_HISTORY` and `SQLITE_HISTORY` to the variables Flatpak clears in every sandbox (its default exports, documented in `flatpak-run(1)`). The session sets all four to paths under `~/config` ([04](04-state-model.md) section 9.3), which the sandbox does not have, so before it an app's gpg, bash, Python or sqlite pointed at a hidden path; an app that wants one sets it with `--env` or in its metadata, as before (test F3).

The open upstream pull request flatpak#6230 (a configured default data directory, `<dir>/<id>`) was read for where the code changes; its layout was not taken. The root helper (route B) was not built.

**Built (T756, D513).** With patches 0005 and 0016 an installed app has eight folders in `~/apps/<id>/`, each a mount of its own:

| Folder | The app finds it as |
| --- | --- |
| `data` | `XDG_DATA_HOME` |
| `config` | `XDG_CONFIG_HOME` |
| `.local/state` | `XDG_STATE_HOME` |
| `sandbox` | the files it shares with a sub-sandbox |
| `cache` | `XDG_CACHE_HOME` |
| `tmp` | `TMPDIR`, `/var/tmp` and `/tmp` |
| `reserved` | `ROUGE_RESERVED_DIR` |
| `home` | its Home, in the place of the person's ([D448](../decisions/D448-every-app-has-a-home-of-its-own.md), T2297) |

`cache`, `tmp` and `reserved` are btrfs subvolumes, so history and backups leave them out. `reserved` is also marked no-copy-on-write, to hold room set aside for the small database that remembers windows ([D554](../decisions/D554-window-state-reserve.md)). `tmp` is emptied at the first sign-in after a restart, and while the app is not running a file untouched for 10 days is deleted (a running app's folder is left alone as a whole); closing the app, a crash, or signing out and in again deletes nothing ([D474](../decisions/D474-temporary-files-in-one-folder-for-ten-days.md)). It is a sandboxed app's `/tmp` too.

**Ids kept for the image's own apps (T527).** Every id under `com.rougeos` is ours ([D227](../decisions/D227-app-ids-under-com-rougeos.md)). The list is a file of the image, `/usr/share/rouge/flatpak/reserved-ids`. A Flatpak under such an id starts only from the installation that the image carries; a copy from anywhere else is neither installed nor started, and the person reads why. The rule and what it means for tests and developers are in [os/docs/apps.md](../os/docs/apps.md#the-ids-kept-for-the-images-own-apps).

An app of the image has `data`, `cache`, `tmp` and `reserved` there too, made and named to it by the image's launcher at each start; its settings and state stay the session's. It has no sandbox, so the folders are a convention and not a barrier. The rules for both kinds of app are in [os/docs/apps.md](../os/docs/apps.md#the-folders-of-an-app).

### 4.5 Host session XDG locations

Set for host processes (our desktop, the portal frontend, Flatpak's own state) as specified in [04](04-state-model.md) section 9.3: `XDG_CONFIG_HOME=~/config/xdg/config`, `XDG_DATA_HOME=~/config/xdg/data`, `XDG_STATE_HOME=~/config/xdg/state`, `XDG_CACHE_HOME=~/config/cache`, plus `FLATPAK_USER_DIR=~/config/flatpak` (section 4.1). The portal permission store and document database are therefore at `~/config/xdg/data/flatpak/db`, outside the installation. `~/config/xdg/config/user-dirs.dirs` points the XDG user directories into `~/files` (`XDG_DOCUMENTS_DIR="$HOME/files/Documents"`, `XDG_DOWNLOAD_DIR="$HOME/files/Downloads"`, `XDG_PROJECTS_DIR="$HOME/files/Projects"`; D407). Flatpak resolves `xdg-documents`-style permissions through it, but the permission ceiling refuses those names today, and a sandboxed app is not told where Documents is (recorded by the image test F3); it reaches the files through `~/files`, or through the file dialog. The session also sets the extra variables the proof found necessary for host tools (`GNUPGHOME`, `HISTFILE` and others), through `pam_env` and a user environment generator ([04](04-state-model.md) section 9.3).

### 4.6 Temporary files

A sandboxed app's `/tmp`, `/var/tmp` and `TMPDIR` are its `tmp` folder, on disk, private to the app (section 4.4; [D474](../decisions/D474-temporary-files-in-one-folder-for-ten-days.md)). One given the host's `/tmp` has that there, and a copy started with `--sandbox` has a `/tmp` of its own in memory. An app of ours in the image has its `tmp` folder in `TMPDIR` (section 4.4). Any other program that runs as an app's service gets a folder of its own at each start, `$XDG_RUNTIME_DIR/app-tmp/<unit>`, mode 0700, named in `TMPDIR` and removed when it stops. Apps use the system's calls for temporary files and never write a `/tmp` path themselves: in an image app, that still reaches the system's `/tmp`. The system's `/tmp` and that folder are in memory, so in an app of the image large work goes in the app's cache folder. This is not a barrier between image apps, which are not sandboxed.

### 4.7 Installing and updating (D410)

- **One service installs, updates and removes** (`rouge-apps`, for each signed-in person). The App Store is a sandboxed app that asks it.
- **The system shows no question at an install.** It checks that the request comes from our store: the kernel says which sandbox the calling program is in, and the store's code and runtime are the image's or carry our signature. Anything else is refused.
- **Apps update by themselves, the store included.** That is the default, and a setting turns it off. A new version is put beside the running one, and the next start of the app uses it.
- **A request from the store never erases an app's data.** That is asked in Files or Settings.
- **Other sources and downloaded app files** are not in the first release.

Built so far: the part that reads (T807).

## 5. Access rules (D24, D26)

**Decided:** an app reaches its own folder and the user's `files` folder, not other apps or settings (D24). It gets read-write access to all of `~/files` by default, not per-file grants (D26).

| Need | How |
| --- | --- |
| App reaches its own folder | Its data folder `~/apps/<id>/data/` (section 4.4, by the patch or the launch helper) is mounted into its sandbox, with `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` pointing into it. Its code is at `/app`, read-only. |
| App reaches `~/files` read-write | A global override generated from the image. **Built (T091, review 1):** `filesystems=!host:reset;!host;~/files;`, written at build time by the image's own Flatpak (`flatpak override --nofilesystem=host:reset --filesystem=~/files`). The reset drops every filesystem entry of the app's own metadata (`home`, `host`, the `xdg-*` names, `~/` and absolute paths alike; checked in Flatpak 1.18.6's `flatpak_context_merge`), then grants `~/files` to all. Cancelling entries one by one, as first written (`~/files;!home;!host;!host-etc;!host-os`), left every other entry an app asked for. The reset also drops `xdg-run/…` entries (for example `xdg-run/pipewire-0`): an app that needs one gets it back through its own per-app override. **Where it lives was the plan's weak point** (proof, step 3): in the system installation (`/var/lib/flatpak/overrides/global`), Flatpak 1.18.6 shows it but does not apply it to apps from a user installation, even with nothing installed system-wide. In the user installation's `overrides/global` it works, but that is under `~/config`, which the user owns and can edit. With the patch (D108, section 4.4), Flatpak applies the system override to user installations and it stays in `/var/lib/flatpak`, in memory, regenerated from the image at each boot, out of the user's reach; with the launch helper, it sits in the user installation and the helper mounts the image's copy read-only over it in each app's namespace (not tested). |
| App does not reach other apps or `~/config` | Nothing else from the folder is mounted. Two gaps the global override does not close, handled at install by the store: (1) **specific paths an app requests survive `!home`** (proof, step 3: a test app's `~/config/secrets` and `~/apps` were still mounted), so the store writes a per-app override negating every requested filesystem path outside `~/files` and the `xdg-*` directories (`!~/config/secrets;!~/apps`), which the proof verified works; (2) `--talk-name=org.freedesktop.Flatpak` (host command escape) is refused by store policy (Q15). Requests for other paths in the home root fail harmlessly: the root is read-only, so they cannot be created. The per-app overrides are in the user installation too, so they share the global override's placement question. **Since the reset (T091):** gap (1) is closed by the global override itself (test F5); gap (2), and `sockets=session-bus` and `devices=all`, are not covered by it: what an app gets of them is measured by F5. **Stated limit:** the user's own overrides are applied after the system's (stock Flatpak order, kept by the patch), and Flatpak reads the system's from `$FLATPAK_SYSTEM_DIR` when that is set, so a user-level process on the host can undo the policy for that user. Accepted for now: users have no host terminal. |
| What the app sees as home | `HOME=/home/<user>`. Inside the sandbox that directory contains only `user/` and the app's own data folder. `~/config` and other apps' folders do not exist there. |
| Extra permissions | Static changes: recorded in `~/apps/<id>/app.toml`, the source of truth, and written by the store into the installation's `overrides/<id>` (section 4.2). Dynamic portal grants (camera, location, background, screenshots): the portal permission store, keyed by app ID. Both are removed with the app (section 9). |
| Per-app tightening | A "files only through the picker" switch sets `!~/files` for one app. Some apps will break; that is the user's choice. |

**Decided since (D184, the owner, 2026-12-21):** the default is not what the app's manifest declares. "I refuse the existing Linux behavior as the default. Let's start from a "block everything" philosophy. We'll audit every permission and decide whether: A. It's acceptable to restore current flatpak behavior. B. It's acceptable to keep the permission, but the behavior should be tweaked. or C. We should remove it altogether." The audit is task T277 (Q171); until its rulings are built, what follows is what the image does today, and it is no longer the intended state.

**Decided since (D190, the owner, 2026-12-21), the first rulings on the audit's groups:**

- No way out of the sandbox, for any app: not the whole session or system bus, not commands on the host, not another program's bus name.
- Given without a question: Wayland, the graphics card, sound playback, the network, the network's status.
- On the person's yes: sound recording, notifications (in the first-launch dialog, and once more alone if refused there), the user's folder (yes or no; single files through the file chooser). An app's own home is inside its sandbox.
- Refused: the raw PipeWire socket (for now), changing the network's settings, debugging other processes (it may come back inside dev environments), the person's SSH agent, GPG agent and shared keyring (an app keeps its keys in its own sandbox).
- The computer's video decoder comes with the graphics card, without a question ([D442](../decisions/D442-apps-decode-video-in-hardware.md), 2026-12-27; T1737, not built). On a Mac it is a device of its own. The goal is that every video app uses it, on every kind of computer (T2071). What VLC and mpv need between them and that device is a library of our own ([D444](../decisions/D444-our-own-translator-to-a-macs-video-decoder.md), T2078, not built). Where an app's makers left hardware decoding off, our store switches it on at the install, and a person's own setting wins ([D446](../decisions/D446-our-store-switches-hardware-decoding-on.md), T2083, not built).
- Devices: "all devices" becomes the graphics card only; a specific input device after the person has approved that device in a dialog of the system's (Q175); storage through the file chooser or a special permission.
- What an app sees about the machine with no permission (the network card's address, the model, the disks, the machine's ID) is hidden wherever it is not needed.
- X11 apps are to work by the first release, through an X server for them; not built, and its form is open.
- Our own apps: what they need is allowed without a question; whether one of ours may have what is refused to all others is not decided.
- Not ruled, so blocked: virtual machines, Bluetooth, raw USB.
- 32-bit code stays blocked. A [translator of our own](../decisions/D568-32-bit-programs-through-a-translator.md) in the app's sandbox may run it later; it is off in every image, and on trial (D568).

**Decided since (D196, the owner, the same day), the five points that were left:**

- Media players' names (D408, the owner, 2026-12-23): an app may publish its media controls under the player names its own package declares, one name or a family of them, and never under all of them. Whoever shows a player shows the app behind it, found from the process that holds the name.
- A second name on the bus (D414, the owner, 2026-12-27): at once when it begins with the app's own id, as LibreOffice's does; any other from a short list in the OS that ties it to one app. The computer's password store, a sound card for itself and all of KDE's names at once stay refused.
- Other bus names ([D451](../decisions/D451-the-list-of-what-a-sandboxed-app-may-reach.md), the owner, 2026-12-27, who reviewed the full list): the app menu, the status icons and "show in folder", and nothing else beside the portals. An app that names anything else starts and loses that one feature. Nothing answers the three yet (T2300, T2301, T2302).
- X11 apps: one X server per app, so that X11 apps cannot read each other's keys and windows.
- Secrets: the per-app secret store is kept (the system gives each app a key of its own). Smart cards will be needed at some point. A synchronized keychain, "an equivalent of iCloud Keychain", is to exist, and apps may store data in it if they want (Q180).
  - **Decided ([D418](../decisions/D418-an-apps-own-secret.md)), built in the test and development images (T1536):** the per-app secret store is the Secret portal. An app gets 64 bytes of its own, kept in `~/apps/<id>/secret` where the app cannot see the file, and locks its own saved sign-ins with them ([os/services/secrets](../os/services/secrets/README.md)).
- The settings portal (the appearance: light or dark, the accent colour, fonts) is given; what it hands out was read on the image. An app may move a file to the trash that it could already change or delete (D451).
- The first-launch dialog's switches: where each starts depends partly on where the app comes from (the store, signed by us as verified), and dangerous permissions could start off. "Everything defaults to yes for now" (D143) no longer holds as a rule.

None of it is enforced yet (Q171). Asked again on T277: other bus names, one X server or one per app, smart cards and the per-app secret store, the settings portal and the trash, and whether the first-launch dialog's switches start on or off.

**What the policy does not cover today** (review 2 of T091, recorded, not changed). The global override governs files only. The session bus, the system bus, the ssh and gpg agent sockets, X11, devices and D-Bus names such as `org.freedesktop.Flatpak` are merged separately by Flatpak and the override leaves them as the app's metadata asks. Measured by F5 for an app that asks for `sockets=session-bus`, `devices=all` and `--talk-name=org.freedesktop.Flatpak`: it gets the session bus (through `/run/flatpak/bus`), reaches Flatpak's session helper (a way out of the sandbox), and sees every device node (166 entries in `/dev`, the disk `/dev/vda` and the TPM, `tpm0` and `tpmrm0`, among them). Which of these an app keeps is the owner's choice, with the first-launch dialog (section 5.1, Q141); until then, store policy (Q15) is the only check. The reset also drops every `xdg-run/…` grant an app asks for, and with it what that grant serves: PipeWire's socket (`xdg-run/pipewire-0`: audio and screen capture through PipeWire), gvfs (`xdg-run/gvfsd`: network and device mounts in the file chooser), speech-dispatcher (`xdg-run/speech-dispatcher`: text to speech), p11-kit (`xdg-run/p11-kit`: smart cards and the system's certificate modules) and any per-app socket under `xdg-run`. Which are granted back, per app or to all, is decided with the dialog.

**Measured: what an app gets for each of these** (T091, test F8, 2026-12-18, aarch64 VM locally and x86_64 in CI run 50274433225, the same results but for devices; recorded on every build). One test app per row asks for that one thing and nothing else; from inside, a probe looks at what it was given and tries to reach two markers the file policy hides, the user's `~/config/fg-ask-marker` and another app's `~/apps/<other>/data/fg-ask-marker`: directly, through the session's systemd (`StartTransientUnit`, a process on the host as the user), through Flatpak's session helper (`HostCommand`, the same) and through the system's systemd. In the test machine no ssh agent or X server runs: the image's GnuPG agent is started, a socket file stands in for the ssh agent, and PipeWire's socket is the one the session has (a socket file stands in if there is none), so those rows show whether the socket is handed in, not what a real service then allows. No policy is changed by this; it is what the owner decides from.

| Asked for | Got | Markers, directly | A process on the host | What that reaches |
| --- | --- | --- | --- | --- |
| Nothing (baseline) | The filtered session bus (portals only), 8 device nodes, no system bus | Hidden | No: systemd and Flatpak's helper are not on the filtered bus | Nothing outside the app's files |
| `sockets=session-bus` | The whole session bus | Hidden | **Yes, two ways**: the session's systemd starts any command as the user, and so does Flatpak's session helper | Everything the user can read and write: both markers were read, so all of `~/config`, every app's data, the user's keys |
| `org.freedesktop.Flatpak` (talk) | That one name on the filtered bus | Hidden | **Yes**: `HostCommand` runs any command on the host as the user | As above: both markers read |
| `sockets=system-bus` | The system bus (46 names listed, among them login1 and Flatpak's system helper) | Hidden | No: the system's systemd refused (`InteractiveAuthorizationRequired`) | What each system service grants an unprivileged caller; not measured service by service |
| `devices=all` | All of `/dev` (151 nodes against 8) | Hidden | No | Readable: `/dev/autofs`, `/dev/fuse`, `/dev/kmsg` (the kernel log), `/dev/rfkill`, `/dev/vhost-net`, `/dev/vhost-vsock`, `/dev/vsock`; writable: `fuse`, the `vhost` nodes, `vsock`. On x86_64 (CI run 50274433225) also `/dev/kvm`, readable and writable (an app can run virtual machines), and `/dev/ptp0`. The disk (`/dev/vda`) and the TPM were not readable. On a desktop, add the camera, input devices and the GPU, by their groups (not measured here) |
| `sockets=x11` | Nothing in this machine (no X server, no `DISPLAY`) | Hidden | No | With an X server: every other X client's windows and keystrokes (X11 has no isolation); not measurable here |
| `sockets=ssh-auth` | The user's agent socket, at `/run/flatpak/ssh-auth` | Hidden | No | With a real agent: signing with every key it holds (logging in as the user wherever those keys work) |
| `sockets=gpg-agent` | The user's GnuPG agent socket, at `/run/user/<uid>/gnupg/S.gpg-agent` | Hidden | No | The agent's operations on the user's secret keys (signing, decrypting), passphrase prompts aside |
| `filesystems=xdg-run/pipewire-0` | **Refused**: the reset drops it, and no socket appears | Hidden | No | Nothing; with it granted back, audio, and screen and camera capture through PipeWire |

So two of these are each a complete way out of the sandbox, the session bus and `org.freedesktop.Flatpak`: with either, an app reads all of `~/config` and every app's data through a host process, whatever the file policy says.

### 5.1 How an app asks for more: one dialog at first launch (D143)

**Decided (D143).** The record is [D143](../decisions/D143-one-permission-dialog-at-first-launch.md); the owner calls it something to try.

- The first time an app is launched, one dialog shows where the app comes from, whether there is a potential risk, and every permission it requests. The user can block each one. The switches start on when the app's publisher is confirmed and off when not; the microphone, the camera and the location always start off (D196, D443), and asking whether it is you starts on (D475).
- It asks for everything the app's package declares, the microphone and the camera included ([D443](../decisions/D443-what-the-first-dialog-asks.md)). Flatpak has no word for either, so a package says it in a section of its own, `[X-Sandbox-Permissions]`, with the reason ([D450](../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md), [D574](../decisions/D574-a-neutral-name-for-the-permission-section.md)). Other systems pass over that section, so the package stays an ordinary Flatpak. The system carries a list of the well-known apps that do not say it. An app in neither asks once, when it first wants one.
- **Its look (D269):** the warning stands with the app, before the switches. Each permission is one line, with the app's reason under it in quotation marks. A press counts half a second after the dialog appears, and Return opens the app only when the person started it and the publisher is confirmed ([D269](../decisions/D269-the-first-dialogs-look.md)).
- An app that names one of the person's folders is asked about that folder and gets it alone (T2882). One that the person does not have is made when they say yes, and the dialog says so; a folder that the app may only read is not made ([D586](../decisions/D586-a-folder-that-an-app-names-is-made-after-a-yes.md); being built).
- Other devices on the same network are two permissions, asked for in one line: the app goes to them, and they come to the app. A package says which it needs ([D587](../decisions/D587-other-devices-two-permissions-asked-together.md); not built).
- It warns when nobody has confirmed who publishes the app. An app that asks for nothing opens without a dialog, unless there is a risk to tell (D443).
- After that the app causes no permission dialogs: what was allowed is allowed, what was blocked is refused without asking. Two exceptions, by rule:
  - an update that requests new permissions shows the dialog again, with the new ones;
  - an app may ask once more, by itself and at the moment it needs it, for one permission that was blocked.
- "Files" is one yes/no switch for the app's access to the `files` folder (D26's default). It replaces the "files only through the picker" switch in the table above.
- The microphone must be blockable on its own.
- **Whether it is you** ([D475](../decisions/D475-apps-may-ask-whether-it-is-you.md)): an app that declares that it talks to polkit has one more line, with its switch on, also where nobody confirmed the publisher. A yes lets it ask polkit and nothing else of polkit's; a no leaves it no way to ask. The base's half is built (T2530, [flatpak-ceiling.md](../os/docs/flatpak-ceiling.md#whether-it-is-you)); the prompt and the dialog's word are not.
- The file picker is outside all of this: opening a file or folder the user chose is the user's own act.
- **An app may state why it wants each permission, and the dialog shows the reason beside it when the app gives one (D204, owner, 2026-12-21: "Yes, when provided").** The reason stands in the package's section of ours (D450). How the dialog marks it as the app's own words is part of T1734.
- Apps verified in our own registry (D144) are treated differently in the dialog and in the store. How is open (Q142). Possible, not decided: Flathub's own mark shown as a lower tier.

The owner's reason is to interrupt the user once, between macOS's repeated prompts and Flatpak's default of granting whatever the manifest declares.

**Not built, and open (Q141).** What carrying it out on Flatpak involves:

- **Two kinds of permission feed one list.** Static permissions come from the app's manifest; blocking one becomes a per-app override, recorded in `app.toml` (section 4.2). Portal permissions (camera, location, screen capture, background) are normally asked at the moment of use; here the answer is written into the portal permission store at first launch, so the portal has nothing to ask. The single second request is the one case where our portal backend shows a prompt, and the system keeps the count per app and permission.
- **The launch is ours to intercept.** The dialog runs before the app's sandbox starts, from the launcher, when `app.toml` has no recorded answer or the installed version requests more than the record holds.
- **The microphone.** Microphone and sound output share one socket on current Flatpak (section 3), so blocking the microphone alone needs work of ours (T2299): a rule in WirePlumber, the part beside the sound server that connects each app's sound to a device. Until the person answers, the app is given a microphone that is silent: an app that sees none, such as a page in Chromium, never tries to record, and then nothing could ask. After a no it sees none. The sound server itself is not patched, and the app calls nothing of ours (D450). A yes gives the microphone alone, never what the computer plays ([D452](../decisions/D452-the-microphone-does-not-give-what-the-computer-plays.md)); that is a permission of its own, to come (T2320).
- **What can be listed.** Only what a manifest declares or a portal mediates.
- **The risk line.** A risk is told when nobody has confirmed who publishes the app (D443). An app from our own registry is confirmed by its signature; Flathub's own "verified" mark says that the developer controls the app ID (section 3).
- **Later changes** are made in Settings (the permission UI, section 1).

### What D26 costs, and what limits the damage

Any installed app can read, change, encrypt or delete every document: ransomware-style damage, exfiltration (61% of Flathub apps have network access, section 3) and silent corruption. Mitigations, in order of value, as proposed in [04](04-state-model.md) section 9.1:

1. **Continuous snapshots** inside the user's own filesystem, covering `files`, `apps` and `config` (D39), read-only, including one before every app install and update. The same mechanism serves agent undo (D38). Schedule, retention and disk budget are proposed in [09](09-agent-safety-snapshots.md) sections 1.4 and 5 (Q100). Restoring one file or the whole folder is a Settings action.
2. **A record of who changed which file.** Each Flatpak runs in its own cgroup (`app-flatpak-<id>-<n>.scope`). fanotify reports the writing process, so the change record kept beside the snapshots says "files changed by app X" and allows "undo everything this app changed since …" ([09](09-agent-safety-snapshots.md) section 3; cost to measure).
3. **Mass-change detection.** If one app rewrites or deletes many files quickly, a snapshot is taken at once, the app's cgroup is frozen and the user asked (proposed thresholds in [09](09-agent-safety-snapshots.md) section 5.3, Q100).
4. **Store policy and curation:** our own verified program (D144: apps we scanned, or whose source we validated, or both; criteria open, Q142), verified apps first, permissions shown at first launch (D143), no host escapes (Q15).
5. **Per-app tightening**, above.
6. **Off-machine backup**, a launch feature (D100); the design is proposed in [20](20-backup.md) (Q102).

None of these stops an app with network access from reading documents and sending them out. Only per-app tightening or per-app network policy (Q17) reduces that.

## 6. Layout

```
/home/alice/
├── apps/
│   ├── org.gnome.TextEditor/           one folder per app, its data only (D32); deleting it removes the app
│   │   ├── app.toml                    our record: app id, remote, branch, installed commit,
│   │   │                                 user-granted permissions, install date (section 4.2)
│   │   └── data/                       the app's private folder (today ~/.var/app/<id>; section 4.4)
│   │       ├── config/  data/  home/  cache/  .local/state/
│   └── org.kde.kate/ …
├── config/
│   ├── flatpak/                        this user's Flatpak installation: re-downloadable, its own subvolume (section 4.1)
│   │   ├── repo/                       OSTree objects
│   │   ├── app/<id>/<arch>/stable/<commit>/files/      deployed app code, mounted at /app
│   │   ├── runtime/org.gnome.Platform/<arch>/51/ …     runtimes and extensions (GL, locale, theme)
│   │   ├── exports/share/applications/, icons/         launcher entries and icons the desktop reads
│   │   └── overrides/<id>              written by the store from app.toml
│   └── xdg/data/flatpak/db/            portal permission store and document grants (all apps)
└── user/                               Documents, Downloads, Projects (D407): read-write for every app (D26)

/var/lib/flatpak/overrides/global       with the patch (D108): in memory, linked from the image each boot: !host:reset;~/files
                                        with the launch helper: mounted read-only over the user installation's overrides/global
```

A user reset deletes `~/apps` and `~/config` ([04](04-state-model.md) section 10), which removes every app's data and records and the installation with them: that user's apps return to a clean, as-new state.

## 7. Interaction with the rest of the system

| Topic | Design |
| --- | --- |
| **GPU (Mesa)** | Mesa ships as a runtime extension (`GL.default`), so the driver version follows the runtime, not the host. Works on both architectures. |
| **GPU (Nvidia, D13)** | Flatpak reads the kernel module version and needs a matching `org.freedesktop.Platform.GL.nvidia-<ver>` extension; host driver updates break apps until it is installed ([KDE bug](https://bugs.kde.org/show_bug.cgi?id=427616)). Two routes (Q57): each user's installation downloads the matching extension, which leaves that user's GPU apps broken after a driver update until they sign in and it arrives; or the extension ships inside the OS image as a read-only extra installation (`installations.d`), updated atomically with the driver. Flatpak looks up runtimes and extensions in the user installation and then in every system installation ([flatpak-dir-utils.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-dir-utils.c)), so apps in the user installation would find it. Whether we build the extension ourselves as an element is open (**unverified** that freedesktop-sdk's elements cover it). |
| **Theming** | The Settings portal gives color scheme, accent, contrast and reduced motion to GTK4/libadwaita and Qt apps. GTK3 themes must be Flatpak extensions, installed automatically if the name matches; ours goes into each user's installation like any extension, or into the image by the same route as Nvidia's (Q57; where ours is published depends on Q15). Qt styles come from `org.kde.KStyle.*` extensions ([desktop integration](https://docs.flatpak.org/en/latest/desktop-integration.html)). 856 Flathub apps read `kdeglobals` (measured), so writing one from our theme colors reaches all KDE apps. See Q19. |
| **Fonts** | Host fonts are bind-mounted at `/run/host/fonts`, user fonts (`~/config/fonts/`) at `/run/host/user-fonts`; the person's own font cache is not shown, and each app makes its own (T1176); host fontconfig rules are not shared, so substitution differs slightly. |
| **Input methods** | GTK4 and Qt6 use Wayland `text-input-v3`, which our compositor is to implement: it does not yet (2026-12-23), and its design comes with the emoji picker's (T616), since that is its first user. GTK3 and Qt5 use IBus through its portal or Fcitx5 modules shipped in runtimes (**unverified** per runtime). |
| **X11 apps** | 42% request the X11 socket. Allowed, through an optional XWayland in a separate process (D118; [02](02-desktop-environment.md)). Flatpak Next's isolated XWayland per app would help later. |
| **Per-app network policy (Q17)** | Only on or off today. Each app runs in a systemd scope that nftables can match with `socket cgroupv2` (**unverified** in this exact combination). Flatpak plans `pasta`-based network sandboxing. |
| **Backup and migration** | Back up `~/apps/<id>/` (data and `app.toml`), not the installation; the store re-downloads code on restore (section 4.2). The repo is full of hard links, so naive copies inflate. |
| **Updates** | Built in, with OSTree static deltas; the store schedules and shows them, per user and only while that user is signed in (section 4.3). Runtime end-of-life is flagged by Flathub. |
| **Distribution through OCI (Q15)** | Flatpak consumes `oci+https` remotes natively; RHEL 10 pre-installs Flatpaks from OCI ([Wick](https://blog.sebastianwick.net/posts/flatpak-happenings/)). We could mirror a curated subset of Flathub into our registry beside the OS image. Costs: OCI support has been a recent source of Flatpak security fixes (1.18.1 to 1.18.4), OCI-remote update bugs have been reported ([Fedora discussion](https://discussion.fedoraproject.org/t/discover-fails-to-fetch-updates-due-to-fedora-oci-flatpak-remotes-system-oci/199734)), and mirroring makes us a redistributor with Flathub's licensing obligations ([LWN](https://lwn.net/SubscriberLink/1045247/b10b84a92c27c08a/)). Installing from Flathub on the user's machine avoids redistribution. **Decided:** the catalog includes all of Flathub (D124); at first, Flathub's own servers are added directly beside our own registry, and mirroring into our registry comes later (D127). |
| **Agents** | Section 8. |

## 8. Agents and Flatpak apps (Q29, proposal for the owner)

Earlier drafts conflicted. This spec had apps run on the host, launched by the agent manager with `WAYLAND_DISPLAY` pointed at the agent's desktop. [05](05-agent-runtime.md) puts the agent's compositor inside its container and keeps the agent's apps away from the host. Under D23 and D24 the host-run version does not hold: an app run on the host for an agent uses the user's app data in `~/apps/<id>/data` (signed-in sessions, browser profiles, mail), which D23 keeps from agents without a specific permission. It also uses the host's network namespace, outside the agent's network policy ([05](05-agent-runtime.md) section 3), so an agent could reach the network through it. And a Flatpak sandbox escape would land on the host as the user, not inside the agent's container.

**Proposed, the same text in both specs:**

1. **An agent uses its own instance of an app, inside its own environment.** envd starts the app inside the agent's container: on the agent's compositor and session bus, inside its network policy and cgroup. The app's code and its runtimes are mounted read-only from the user's Flatpak installation (`~/config/flatpak/`: downloaded code only, no user data), never the app's `~/apps/<id>/data`. This is the one part of `~/config` an agent's environment sees, read-only, as part of this proposal.
2. **What that instance reaches:** `~/files` read-write, which both the agent (D23) and the app (D26) may reach, and a fresh data folder for that app in that environment, under the environment's own home in `~/apps/<agent-manager>/envs/<env>/`. Nothing else.
3. **The user's own app data only by specific permission (D23).** A grant "this agent may use Firefox with my profile" makes envd mount `~/apps/<id>/data` into that environment. Many apps refuse to run twice on one profile, so the user's instance and the agent's cannot run at the same time; the manager says so.
4. **The user's own windows are a separate grant.** Letting an agent see or drive a window on the user's desktop is a desktop permission ([02](02-desktop-environment.md) section 4, item 9), not an app-model one.
5. **Which apps.** Proposed: the apps the user has installed, plus whatever the agent image ships. An agent asking for another app goes through the manager, and the user installs it. Whether an agent may install apps into its own environment by itself is part of Q29.

**Mechanism, to prove.** Flatpak inside a rootless container needs nested user namespaces, which the environment already allows for nested Podman ([05](05-agent-runtime.md) section 2), and a `/proc` that bubblewrap can mount. Unprivileged containers often prevent the latter: Claude Code's docs say bubblewrap "cannot mount a fresh /proc" there ([sandboxing docs](https://code.claude.com/docs/en/sandboxing)). The proof answered this (proof, step 6; no compositor, so no app was shown on screen). In a rootless container with `--userns=keep-id` and the user's installation mounted read-only, `flatpak run` works only with both `seccomp=unconfined` and `systempaths=unconfined` (which removes Podman's masks over `/proc`), or with `--privileged`. `--cap-add=SYS_ADMIN` alone does not help, and with `--userns=auto` Flatpak cannot read the installation. Those options make the agent's container weaker; whether agents may run Flatpak apps at that price belongs with Q29 and [05](05-agent-runtime.md). If it is not accepted, the fallback is for envd to run `flatpak run` on the host side but inside the agent's network namespace and cgroup, pointed at the agent's compositor socket, bus and per-environment data folder (**unverified** that Flatpak runs cleanly in a foreign network namespace). The fallback keeps the same reach but is weaker against sandbox escapes.

**The owner's choice:** confirm that agents use their own instance of the user's apps, with the user's app data only by specific permission. The alternative, agents driving the user's own apps with the user's data by default, contradicts D23 as written.

## 9. Removal and cleanup

**Removing one app** (`org.example.App`, user signed in), as in [04](04-state-model.md) section 10:

1. `flatpak kill org.example.App`.
2. Delete `~/apps/org.example.App/`: the app's record and data (config, data, cache, state).
3. `flatpak uninstall org.example.App`, then `flatpak uninstall --unused`, in the user's installation: the app's code, its override and exports go, and so do runtimes no other app of this user needs. The desktop drops the launcher entry with the exports.
4. `flatpak permission-reset org.example.App` against the user's permission store: portal grants and document-portal entries.
5. Delete the desktop's files keyed by the app ID: the Background portal's autostart entry, DynamicLauncher entries, notification and default-app entries in `~/config/`.
6. Files the app wrote into `~/files` stay; they belong to the user.

So "delete the folder and the app is gone" holds: if only step 2 happens (for example a user deletes the folder from a file manager, if `~/apps` is shown there: Q31), the store's reconciliation (section 4.2) runs steps 3 to 5 for app IDs that no longer have a folder, when it sees the folder go or at the next sign-in.

**Reset one user** deletes `~/apps` and `~/config`: app data, records, the installation, portal grants and desktop entries all go together. **Removing a user** deletes their folder; nothing about their apps exists anywhere else.

## 10. Risks and mitigations

| Risk | Likelihood | Mitigation |
| --- | --- | --- |
| Flatpak maintenance relapses (small team; it stalled once) | Medium | Track releases; contribute upstream (data-dir option, portal work); keep the store's Flatpak calls behind one Rust interface |
| Flatpak Next forces a migration | Medium, 2027+ | Upstream says it installs in parallel. `app.toml` records intent, not Flatpak internals, so reinstalling under a new backend is scriptable |
| Sandbox escapes (one critical in 2026) | Medium | Ship Flatpak updates in OS images quickly; keep unsandboxed host apps reachable through OpenURI to a minimum; consider Landlock around Flatpak (no SELinux by default, D18) |
| An app damages or leaks `~/files` (D26) | Medium | Section 5: snapshots, change record, mass-change freeze, curation, per-app tightening |
| Apps break when `home` and `host` are cancelled | High | Measure against the top 100 apps in the proof; curate the default catalog; per-app exceptions only if Q15 allows them |
| Unpatched Flatpak does not start apps under the read-only folder root | Certain (proof, step 3) | The patch (D108), with the launch helper as fallback (section 4.4). The symlink fallback is ruled out by D25 |
| The data-dir patch is not accepted upstream | Medium | Carry it (about three call sites, plus the system-override change), or fall back to the launch helper (section 4.4) |
| The user, or a host process running as them, edits the override files under `~/config` | Medium, without the patch | Keep the override in the system installation with the patch, or mount it read-only in the launch helper (section 5) |
| Runtime disk use (4 to 6 GB across generations), per user (D34) | High | `flatpak uninstall --unused` after every removal and update; prefer apps on current runtimes; show runtime cost in the store. Sharing between users is Q58 |
| A signed-out user's apps miss security fixes until they sign in | Certain | Update first thing at sign-in; show apps with pending updates; accepted cost of D34 |
| aarch64 gaps in popular proprietary apps | Certain | Tell users; no app model fixes this |
| Flathub licensing if we pre-install or mirror | Low to medium | Install from Flathub on the user's machine; or mirror only reviewed FOSS apps (Q15) |
| Our portal backends are immature | Medium | Test against the top 100 apps; `xdg-desktop-portal-gtk` only in a development image (section 1) |

## 11. Proof experiment

Goal: show the layout works with Flatpak on both architectures, with only the data-dir patch. One to two days. It complements step 7 of [04](04-state-model.md) section 14, which runs on our image with per-user encrypted folders; this one can run earlier in any Linux VM with Flatpak 1.18.6 or newer and a nested Wayland compositor (OrbStack is fine; no boot needed), then again on our image.

1. Create a read-only home root containing only `apps/`, `config/` and `user/`, and set the session variables of section 4.5, including `FLATPAK_USER_DIR`.
2. Install five apps (Text Editor, Calculator, Kate, LibreOffice, Firefox) with the plain `flatpak --user` CLI. Check that everything lands in `~/config/flatpak/` (the proof used `~/config/cache/flatpak/`), that runtimes are shared between the apps, and that nothing is written to the folder root.
3. Build Flatpak with the three-call-site patch that reads the per-app data root from an environment variable. Run each app under the compositor. Check that it starts, renders with the GPU, opens a file through the FileChooser portal, and writes nothing outside `~/apps/<id>/data/` and `~/files`.
4. Apply the global override in the otherwise empty system installation. Check that it applies to apps in the user installation, that an app requesting `home` sees only `~/files` and its own folder, and that `xdg-documents` resolves to `~/files/documents`.
5. Install a test app whose manifest requests `~/config/secrets` and `~/apps`. Record what it sees with the global override alone, then with the store's per-app negations (section 5).
6. Remove Text Editor by the steps in section 9; then search the folder for its ID. Delete another app's folder by hand and check that reconciliation removes the rest.
7. Delete `~/config/flatpak/`, sign in again, and check that reconciliation restores every app with its overrides, and that app data and portal grants are intact.
8. Agents (Q29): inside a rootless Podman container with nested user namespaces, run one app from the user's installation mounted read-only, on a headless compositor, with a per-environment data folder. Record which Podman options bubblewrap needs.

Measure disk use per app and in total, and cold-start time against a default Flatpak install.

**Status after the first run** ([proofs/file-plan.md](proofs/file-plan.md), steps 3 and 6). Stock Fedora 45, aarch64, Flatpak 1.18.6, under QEMU on a heavily loaded host; no compositor, so no app was shown on screen.

| Step | Verdict | What remains |
| --- | --- | --- |
| 1. Read-only root, session variables | Done. **No app starts** with the root read-only (section 4.4) | — |
| 2. Install apps | **Pass** for two apps (Calculator, Text Editor): everything under `~/config/cache/flatpak/`, one shared runtime, 2.5 GB | Kate, LibreOffice, Firefox |
| 3. Data-dir patch | Not built. The launch helper (route B) was proven instead, without graphics | Build the patch; run every app under a compositor with GPU and the FileChooser portal, with the patch (D108) |
| 4. Global override in the system installation | **Fail:** ignored for apps in a user installation. In the user installation it works; `xdg-documents` resolves to `~/user/documents` | The override's protected place (section 5) |
| 5. Specific paths | Done: they survive `!home`; per-app negations close them | — |
| 6. Removal and reconciliation | Not run | All of it |
| 7. Deleting the installation | Not run | All of it |
| 8. Agents | Done in a rootless container: needs `seccomp=unconfined` and `systempaths=unconfined`, or `--privileged` (section 8) | A run on a headless compositor |

**Steps added by the first run.** New work is proven on x86_64 first (D104).

9. Route B with a graphical session: the document portal, D-Bus activation and the desktop's launchers all start apps through the helper.
10. The read-only override: with the launch helper, check that an app cannot see or change it; with the patch, that the system override applies to the user installation.
11. Measure how many of the top 100 apps break with `home` and `host` cancelled (section 10).

**On our image (T091, 2026-12-18).** These checks run in the accounts suite, part FP (tests F1 to F3 and F5 to F8), on every build. Each one uses a small signed repository built inside the machine, with no network. Part F4, in the same job, is the one with the network. No compositor is used, so no graphics are checked.

- **F1:** a session started by the account service, and a PAM session of `rouge-signin`, both have the variables of section 4.5. `config/flatpak` and `config/cache` are subvolumes of the user's, and the user's installation has the Flathub remote, keyed from `/usr`. The system's global override is linked by `systemd-tmpfiles-setup`, before `sysinit.target`, so before any session.
- **F2:** two apps and their runtime install into `~/config/flatpak`, as a signed-in user, and run (F3, F5). The folder root stays `apps config user`. Every path written since a marker made before the install is listed: all of them are inside the user's folder, and outside it (`/etc`, `/var`, `/tmp`, `/run`, `/home`, `/root`, `/srv`, `/opt`, `/mnt`, `/media`; `/usr` is the read-only image) nothing is new or changed but the system's own logs, state and the user's runtime directory. A second user's installation, in their own folder, holds and lists nothing, their remotes do not include the first user's, and they cannot read the first user's folder.
- **F3:** with the patch (section 4.4), the app runs under the read-only root and keeps its data in `~/apps/<id>/data`. The system's global override applies to the user's installation: an app that asks for `home` gets only `~/files`. Malformed values of `FLATPAK_APP_DATA_DIR` are refused. `--delete-data` behaves as section 4.4 says, and with no app ID lists an entry of `~/apps` only if its name is a valid app ID and its data path a real directory (a name that is not an app ID, with a data file or directory, and a data path that is a link, are tested). GNUPGHOME and the three history variables are unset inside the sandbox (the second patch) and `--env` still sets one. Steps 3 (without graphics) and 4 (without `xdg-documents`) are covered here. Step 10 is covered for the patch. The removal in step 6 leaves no file that names the app.
- **F4:** the same proof as F2 against Flathub: one small real app (`io.mpv.Mpv`, without related refs) installs from the image's `flathub` remote into the user's folder and `--version` runs; every path written is inside the folder; a second user sees nothing. It needs the network, so a failure whose cause is the network or Flathub is reported as UNJUDGED, which does not fail the run, and drift shows without red runs. The cause is told apart by a probe before the install (the name of Flathub's download host, then one HTTPS fetch with the system's certificates: a name or connection failure is the network, an HTTP 5xx or 429 is Flathub, a refused certificate is ours) and, if the install fails, the same probe again and the install's error read for libcurl's and Flatpak's transfer errors. Anything else, and everything after a successful install, is judged. First run (local, aarch64, 2026-12-18): passed; mpv 0.42.0 and the Freedesktop Platform 26.08 installed in 47 s and took 855 MB of `config/flatpak` (x86_64 in CI run 50274433225: passed, 17 s, 824 MB); 18 paths were written, all inside the folder. mpv's own launcher tries to link `~/.var/app/io.mpv.Mpv/Pictures` and fails without harm: some apps hard-code `~/.var` themselves, which the patch cannot redirect.
- **F5:** an app whose manifest asks for `home`, `host`, `xdg-cache`, `xdg-config`, `xdg-data`, `xdg-documents`, `~/config`, `~/apps`, `/home` and `/var` reaches none of them, only `~/files` and its own data folder. Sub-sandboxes started through the Flatpak portal keep the layout. What it gets of the session bus, Flatpak's bus name and devices is recorded. The test calls the portal's `Spawn` with `busctl` (sd-bus). It used GLib's `gdbus call` until T091 found, by watching the session bus, that the test's own call sometimes sent its 2-byte working folder `b'/'` as `"0"` or as garbage (11 of 180 calls), which the portal passed on as `--cwd=0` and bwrap refused: `gdbus call` rebuilds each argument from its children after dropping it, and GLib keeps values of a few dozen bytes inline in the value itself, which its children point into without holding it (`gio/gdbus-tool.c`, `glib/gvariant-core.c`, read at GLib's main branch on 2026-12-18). The portal and Flatpak are not at fault; a program that builds its call with a typed API, such as zypak for Electron and Chromium apps, does not take this path. Reporting it to GLib is open.
- **F6:** the account service makes `config/flatpak` as the user; after a snapshot of `config` is put in its place, it removes the placeholders of both subvolumes as the user and makes them again; it leaves (and reports) anything else, an empty directory or subvolume of root's included.
- **F7:** the image's remotes are added once; a remote the user already has, disabled or filtered, is left alone. The unit is `Type=exec`, bounded (`RuntimeMaxSec=5min`, each fetch cut at a minute and killed 5 seconds later), and the session's `default.target` is reached before its first run ends.
- **F8** (recorded, not judged): the table in section 5 of what an app gets for each kind of access the file policy does not govern.

## 12. Open questions

- **Q15:** all of Flathub, a curated subset (for example verified apps without home or host access), or our own mirror (section 7)? **Decided:** all of Flathub (D124), through Flathub's own servers at first, mirrored later (D127). Still open: are apps needing broad access allowed at all, given the global override? Are proprietary apps in scope on day one?
- **Q16 (closed by D108):** we carry the Flatpak patch (data directory, system override applied to user installations) and offer it upstream (section 4.4).
- **Q112:** which further Flatpak patches we need, for example for installing from OCI remotes. Not verified.
- **Q141:** building the first-launch permission dialog (D143, section 5.1): what counts as a risk in the source line, blocking the microphone alone, portal answers written ahead of time, and where an app's reason for a permission lives (that it may give one is D204).
- **Q142:** the verified program (D144): what scanning and source validation mean, the treatment in the store and the dialog, and apps reached through Flathub directly.
- **Q17:** is per-app network policy a v1 requirement?
- **Q18:** paid apps or a store business? Flathub has no payments.
- **Q11 (closed by D118):** X11 apps are allowed through an optional XWayland in a separate process.
- **Q29:** how agents use apps (section 8). Proposal above; the same text is in [05](05-agent-runtime.md).
- **Q31:** whether `~/apps` and `~/config` show in the file manager.
- **Q100:** the snapshot schedule, retention and disk budget ([09](09-agent-safety-snapshots.md)).
- **Q57:** where the Nvidia GL extension (and possibly our GTK3 theme) comes from: each user's installation, or a read-only installation inside the OS image (section 7).
- **Q58 (later):** sharing app code and runtimes between users (section 4.3).
- **Q29, related:** may an agent install apps into its own environment without the user (section 8)?
