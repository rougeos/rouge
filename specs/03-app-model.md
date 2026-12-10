# 03: App model, Flatpak or OCI

Status: **Proposed, awaiting owner decision.** Nothing here is decided. This spec answers open question Q5 in [open-questions.md](open-questions.md).

Research date: 2026-12-10. Facts were checked on the web on that date and are cited inline. Anything I could not confirm is marked **unverified**. Numbers labelled "measured" come from Flathub's public API (`https://flathub.org/api/v2/...`), which I queried on 2026-12-10.

## Terms used

- **Flatpak**: a Linux app packaging and sandboxing system. An app is built against a shared **runtime** (a versioned base set of libraries such as the Freedesktop, GNOME or KDE platform) and runs in a sandbox built by **bubblewrap** (`bwrap`), a small tool that sets up Linux namespaces.
- **Flathub**: the main public Flatpak repository, run by the GNOME Foundation community.
- **OSTree**: a content-addressed, git-like file store. Flathub ships apps as OSTree commits.
- **OCI**: Open Container Initiative. Here it means OCI images (layered tarballs plus a JSON manifest, stored in registries such as GHCR) and OCI runtimes (`crun`, `runc`) that start containers from them. **Podman** is the usual rootless container engine on top.
- **Portal**: a D-Bus service (`xdg-desktop-portal`) that a sandboxed app calls to get something from outside the sandbox (pick a file, open a URL, take a screenshot). The generic **frontend** checks who is calling and forwards the request to a desktop-specific **backend** that shows the UI. The desktop writes the backends.
- **Static permission**: a hole in the sandbox declared in the app's manifest at build time (for example "full home directory access"), granted at install with no prompt.
- **Document portal**: a FUSE filesystem at `/run/user/<uid>/doc` that exposes only the files the user picked to a given app.

## 1. Summary

**Recommendation: Flatpak**, run as one Flatpak installation per app under `~/apps/<app-id>/`, with a shared, garbage-collected pool of runtimes, a small carried patch (or a symlink workaround) to move per-app data out of `~/.var/app`, our own Rust portal backends, and our own store on top of Flathub's catalog.

The reasons, in order:

1. **Ecosystem on day one.** Flathub lists 3,822 desktop apps, 2,295 of them verified by their developers ([Flathub statistics](https://flathub.org/statistics)). In a random sample of 600 Flathub apps, 88% have aarch64 builds; among the 150 most popular, 80% do (measured). An OCI-only app model starts at zero apps, and nobody but us would package for it.
2. **The work we would have to do anyway is the same in both options.** Portal backends, a permission UI, a store UI and theme integration are needed for any sandboxed app on our desktop, OCI or Flatpak. OCI adds, on top of that, a sandbox profile, app identity in the portal frontend, a manifest and permission format, build tooling, signing, an update service and a catalog. That is a multi-year, multi-person effort (my estimate in section 5).
3. **`~/apps/<app>/` is reachable with Flatpak.** Flatpak's install location is configurable per installation, and runtime lookup already falls through to other installations (verified in the source, section 4). Only the per-app data directory (`~/.var/app/<id>`) is hard-coded, and it is hard-coded in three places.
4. **Flatpak is healthy again and moving toward OCI.** It stagnated in 2024 and early 2025, but has had a new maintainer team since late 2025, regular releases through November 2026, and a published plan ("Flatpak Next") that makes the storage backend swappable between OSTree, OCI and disk images ([heise, June 2026](https://www.heise.de/en/background/Linux-App-Summit-2026-Meeting-of-the-Linux-Desktop-Avant-garde-11316647.html)).

**Runner-up: OCI**, in its only realistic form: a curated catalog that we package ourselves, run with Podman/crun, plus a new xdg-desktop-portal app-identity backend upstream. It wins on uniform tooling (one runtime for apps, dev environments and agents; GHCR for everything) and on finer per-app network control, and it loses badly on catalog size and on the amount of new infrastructure.

**What would flip it to OCI:**

- The owner decides that a small curated catalog (tens to low hundreds of apps we package) is acceptable for the product, and that uniform container tooling and per-app network policy matter more than breadth.
- Flatpak's maintenance relapses, or Flatpak Next forces a disruptive migration before it is ready.
- The proof experiment (section 10) shows the per-app layout cannot be made to work without a large, uncarriable Flatpak fork.

A middle path that keeps Flatpak but uses OCI for distribution (Flatpak apps stored in an OCI registry such as GHCR, as Fedora already does) is covered in section 6. It stays one app model.

## 2. Comparison

| Dimension | Flatpak | OCI (Podman/crun, our own app layer) |
| --- | --- | --- |
| Apps available day one | ~3,800 desktop apps on Flathub, ~2,300 verified ([Flathub](https://flathub.org/statistics)) | None. Generic container images exist, but not packaged desktop apps with metadata and sandbox profiles |
| aarch64 coverage | 88% of a random sample, 80% of the top 150 (measured); gaps include Steam, Discord, Spotify, Zoom, OBS, Blender, Thunderbird | Whatever we build |
| Sandbox | Mature, bubblewrap-based, per-app; known holes from static permissions; one critical escape fixed in April 2026 | Namespaces, seccomp, SELinux/AppArmor available; no desktop-app profile exists; we would design it |
| Permission model | Exists (manifest permissions plus portals). Being tightened in Flatpak Next | Must be invented |
| Portal integration | Native: the portal frontend identifies Flatpak apps | Portal frontend sees a containerized app as a host app; needs an upstream change to identify it and to map document paths |
| Fit with `~/apps/<app>/` | Install dir configurable; per-app data dir hard-coded to `~/.var/app` (small patch or symlinks) | Fully ours to design |
| Shared dependencies | Runtimes (0.7–1.1 GB each) shared across apps | Image layers shared if images share bases; otherwise duplicated |
| Updates | Built in, OSTree deltas; OCI remotes supported | Registry pulls by layer; update service, policy and UI are ours |
| GPU / Nvidia | Mesa from the runtime; Nvidia userspace as a version-matched Flatpak extension | Nvidia via CDI from the host driver; Mesa in the image or bind-mounted from host |
| CLI apps | Flathub refuses console apps | Natural |
| Agents and dev environments | Different stack from the dev/agent containers | Same stack |
| Store / catalog | AppStream metadata and APIs exist; we write the UI | All ours, including hosting and review |
| New code we must write | Portal backends, permission UI, store UI, layout glue, GC | All of the left, plus sandbox, launcher, identity, manifest format, builder, signing, update service, catalog, and packaging every app |
| Upstream health | Recovered since late 2025; rewrite planned | Podman and crun are healthy, but there is no upstream for "desktop apps as OCI" |

## 3. Flatpak as the only app model

### How it works

An app is a directory tree mounted at `/app` inside the sandbox. Its runtime is mounted at `/usr`. Both are stored in an OSTree repository and "deployed" (checked out with hard links) under the installation directory. Flatpak also supports `oci+https://` remotes, where apps and runtimes are OCI images in a container registry; Fedora ships all its Flatpaks this way from `registry.fedoraproject.org` ([Fedora docs](https://docs.fedoraproject.org/pt/flatpak/installation/), [LWN, Nov 2025](https://lwn.net/SubscriberLink/1045247/b10b84a92c27c08a/)). Flathub itself still uses OSTree.

`flatpak run` builds the sandbox with bubblewrap. By default the app gets no network, no devices beyond `/dev/null`, no view of host processes, a filtered session bus (through `xdg-dbus-proxy`), and a writable private directory at `~/.var/app/<id>` ([Flatpak sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html)). Everything else comes from static permissions or portals.

Host fonts appear read-only at `/run/host/fonts` and `/run/host/user-fonts`, and host icons at `/run/host/share/icons` ([Flatpak desktop integration](https://docs.flatpak.org/en/latest/desktop-integration.html)).

### What our desktop must implement

- **Portal backends.** The frontend (`xdg-desktop-portal`) is reusable. We write the backends that show UI: at least FileChooser, Access (permission prompts), Settings (color scheme, accent color, reduced motion; the last was added in 1.21.0, [NEWS](https://github.com/flatpak/xdg-desktop-portal/blob/main/NEWS.md)), Screenshot, ScreenCast and RemoteDesktop (with PipeWire), Notification, AppChooser, Inhibit, Background, GlobalShortcuts, Print, DynamicLauncher, and probably Secret. COSMIC's Rust backend shows the scale and the route: its `.portal` file declares six interfaces (Access, FileChooser, RemoteDesktop, Screenshot, Settings, ScreenCast) ([xdg-desktop-portal-cosmic](https://github.com/pop-os/xdg-desktop-portal-cosmic)), and the `ashpd` crate provides Rust backend traits ([docs.rs](https://docs.rs/crate/ashpd/latest)). We can fall back to `xdg-desktop-portal-gtk` for missing interfaces during bring-up.
- **Permission UI.** Showing and editing each app's static permissions (the `overrides` file in the installation) and portal grants (the permission store).
- **A store.** Flathub publishes AppStream metadata and a public API; existing front ends (GNOME Software, KDE Discover, [Bazaar](https://github.com/kolunmi/Bazaar)) show the job is UI over `libflatpak`. A Rust store would use `libflatpak` bindings or drive the `flatpak` CLI.
- **Our layout glue** (section 4) and a garbage collector for shared runtimes and leftover portal state.

Note: all of these except the layout glue are needed in the OCI option too.

### Ecosystem (measured 2026-12-10 unless cited)

- 3,822 desktop apps, 2,295 verified, 5.16 billion downloads since 2018 ([Flathub statistics](https://flathub.org/statistics)). "Verified" means the developer proved ownership of the app ID; community-packaged apps cannot be verified ([Flathub docs](https://docs.flathub.org/docs/for-users/verification)).
- Flathub builds x86_64 and aarch64 by default; apps opt out with `flathub.json` ([Flathub requirements](https://docs.flathub.org/docs/for-app-authors/requirements)). aarch64 is 1.3% of downloads ([Flathub 2025 year in review](https://flathub.org/ja/year-in-review/2025)).
- aarch64: 527 of a random 600 apps (88%) and 120 of the 150 most popular (80%) have aarch64 builds. Popular apps without aarch64 include Steam, Discord, Spotify, Zoom, OBS Studio, Blender, Thunderbird, Lutris, Bottles, Wine, Microsoft Edge, Opera, WPS Office and Android Studio. Most are proprietary binaries or x86 game tooling, so they are missing for any app model.
- Runtime sizes from Flathub's API (installed, x86_64): Freedesktop Platform 25.08 about 671 MB, Freedesktop 26.08 about 724 MB, GNOME 51 about 1,119 MB, KDE 6.11 about 1,093 MB. A small GNOME app like Calculator is 5 MB on top of its runtime.

### Known weaknesses

**Static permission holes.** Of 3,433 apps with metadata in Flathub's permission statistics (measured):

| Permission | Apps | Share |
| --- | --- | --- |
| `--filesystem=home` (read-write) | 492 | 14% |
| `--filesystem=host` (read-write) | 300 | 9% |
| `--device=all` | 674 | 20% |
| `--socket=x11` (not only fallback) | 1,441 | 42% |
| Talk to `org.freedesktop.Flatpak` (can run commands on the host via `flatpak-spawn --host`; a deliberate full escape) | 157 | 5% |
| `--share=network` | 2,079 | 61% |

An app with home or host access can read every document and write anywhere in the home folder, which breaks both the sandbox and the "no scattered files" rule. The Flatpak maintainers acknowledge this: Flatpak Next plans a "confined mode" that disallows static permissions, plus an "unconfined mode" only for trusted remotes ([heise](https://www.heise.de/en/background/Linux-App-Summit-2026-Meeting-of-the-Linux-Desktop-Avant-garde-11316647.html)). We can override any static permission per app (`flatpak override --nofilesystem=home`), at the cost of breaking apps that assume it.

**Sandbox escapes.** In April 2026, a Codean Labs audit funded by the Sovereign Tech Agency produced CVE-2026-34078 (critical: any app could read and write host files and run code on the host through symlinks in the Flatpak portal) and CVE-2026-34079 (arbitrary host file deletion), fixed in 1.16.4 ([oss-security](https://openwall.com/lists/oss-security/2026/04/09/3)). Further fixes landed in 1.18.1 and 1.18.4 ([releases](https://github.com/flatpak/flatpak/releases)), and in the portal frontend (arbitrary host file trashing, 1.21.1). The same audit found an escape through the OpenURI portal launching an unsandboxed host app (Yelp) ([Michael Catanzaro, May 2026](https://blogs.gnome.org/mcatanzaro/2026/05/11/flatpak-sandbox-escape-via-yelp/)). That last class matters to us: every unsandboxed host app reachable from a portal is attack surface. Our base should ship as few of them as possible.

**Other structural limits** ([LWN, May 2025](https://lwn.net/Articles/1020571/)):

- No network namespace per app. Every app with network shares the host's, so it can reach services bound to localhost. Network sandboxing via `pasta` is on the roadmap ([Wick, Nov 2025](https://blog.sebastianwick.net/posts/flatpak-happenings/)).
- Audio goes through the PulseAudio socket, which grants microphone and speakers together; a microphone portal is planned.
- Nested sandboxing (browsers' own sandboxes) is fragile.
- Nvidia userspace drivers are rebuilt per runtime and downloaded per driver version.

**Runtime size and duplication.** Runtimes are large and versioned. A user with GNOME, KDE and Freedesktop apps across two runtime generations can have 4–6 GB of runtimes. OSTree deduplicates identical files within one repository only.

**CLI apps.** Flathub refuses console software ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)). That fits this project: CLI tools belong in dev containers.

**Apps that need host access.** IDEs, system tools, VPN clients, backup tools and hardware utilities either break or poke large holes. On this system most of them belong in dev containers or in the base image instead.

### Current direction and maintenance health

- **2024 to mid-2025: stagnation.** At Linux App Summit 2025, Sebastian Wick said Flatpak was "not being actively developed anymore"; reviews took months and key maintainers had left ([LWN](https://lwn.net/Articles/1020571/)).
- **Late 2025: recovery.** Wick took over maintenance with Alex Larsson, Owen Taylor, bbhtt and Adrian Vovk; the backlog shrank; 1.17.0 added declarative pre-installation and OCI pre-installation (used by bootc-based Aurora and Bluefin and planned for RHEL 10) ([Flatpak Happenings, Nov 2025](https://blog.sebastianwick.net/posts/flatpak-happenings/)).
- **2026: steady releases.** 1.18.0 (June), 1.18.1 to 1.18.4 (security and fixes, August to September), 1.18.6 and 1.19.4 (24 November 2026). The 1.19 branch leads to 1.20.0 ([GitHub releases](https://github.com/flatpak/flatpak/releases)). Flathub telemetry shows the newest versions in use across distros (measured).
- **Flatpak Next.** Announced at Linux App Summit, May 2026: a Rust rewrite, installable in parallel with current Flatpak, with swappable storage (OSTree, OCI, DDI), no bubblewrap, confined and unconfined modes, conditional permissions, isolated XWayland per X11 app, and portals moving from D-Bus to Varlink ([heise](https://www.heise.de/en/background/Linux-App-Summit-2026-Meeting-of-the-Linux-Desktop-Avant-garde-11316647.html)). App identity and permission management move to a new **systemd-appd** service. As of early October 2026 systemd-appd was being drafted for an initial pull request (reported by Phoronix, [search summary](https://www.phoronix.com/news/systemd-appd); I could not load the page, so the PR status is **unverified**). I found no official Flatpak Next code; a community experiment exists ([razzeee/flatpak-rs](https://github.com/razzeee/flatpak-rs)). Treat Flatpak Next as a 2027-or-later direction, not something to build on now.
- **Consequence for us:** systemd-appd ties future Flatpak to systemd. Every candidate base under consideration uses systemd, so this is not a blocker, but it is a constraint on the base choice (Q3).

## 4. Fitting Flatpak into `~/apps/<app>/`

### Where Flatpak puts things today

| What | Default location | Configurable? |
| --- | --- | --- |
| System installation (apps, runtimes, OSTree repo) | `/var/lib/flatpak` | `FLATPAK_SYSTEM_DIR`; extra installations in `installations.d` under `FLATPAK_CONFIG_DIR` ([command reference](https://docs.flatpak.org/en/latest/flatpak-command-reference.html)) |
| User installation | `~/.local/share/flatpak` (`$XDG_DATA_HOME/flatpak`) | `FLATPAK_USER_DIR`; or `flatpak_installation_new_for_path()` in libflatpak |
| Per-installation overrides (permission changes) | `<installation>/overrides/<id>` | Moves with the installation |
| Exported `.desktop` files and icons | `<installation>/exports/share` | Moves with the installation |
| Per-app data (config, data, cache, state) | `~/.var/app/<id>/{config,data,cache,.local/state}` | **No.** Hard-coded as `g_get_home_dir() + ".var/app"` in `flatpak_get_data_dir()` and two other places ([flatpak-context.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-context.c), [flatpak-run.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-run.c)); community answers confirm it cannot be configured ([Flathub Discourse](https://discourse.flathub.org/t/custom-home-env-variable-for-all-apps/6588)) |
| Portal permission store and document grants | `$XDG_DATA_HOME/flatpak/db` (one database for all apps) | Follows `XDG_DATA_HOME` |
| Per-app runtime files | `$XDG_RUNTIME_DIR/app/<id>` | tmpfs, gone at logout |

Two facts from the source make a per-app layout possible without forking:

1. **Runtime lookup falls through installations.** `flatpak_find_deploy_for_ref()` searches the user installation first, then every system installation ([flatpak-dir-utils.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-dir-utils.c)). So an app can live in its own installation and use a runtime from another one.
2. **Installs reuse runtimes from system installations.** The CLI transaction calls `flatpak_transaction_add_default_dependency_sources()`, which treats all system installations as sources for already-installed dependencies ([flatpak-transaction.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-transaction.c)). A per-app user installation therefore does not re-download a runtime that is already in the shared pool.

Writes to a system installation normally go through a root helper over D-Bus, but user installations never use it (`flatpak_dir_use_system_helper()` returns false for user dirs). So the shared pool is written as a *user* installation and read at run time as a *system* installation. **Unverified in practice**: that `FLATPAK_SYSTEM_DIR` pointing at a user-owned directory is read without complaint at run time. The proof experiment tests it.

### Proposed approach

- Each app is its own Flatpak user installation at `~/apps/<id>/flatpak/` (the store passes the path to libflatpak, or sets `FLATPAK_USER_DIR`).
- Runtimes, GL drivers, theme extensions and locale extensions live in one shared pool at `~/apps/.shared/flatpak/`, written as a user installation and exposed to every app through `FLATPAK_SYSTEM_DIR` (or an `installations.d` entry generated into `~/config`).
- Per-app data moves to `~/apps/<id>/data/`. There are two ways to do it:
  - **Preferred: a small patch** making the per-app data root configurable (about 3 call sites), proposed upstream as an option. Flatpak Next is a natural place to land it, since it is redesigning storage anyway.
  - **No-patch fallback:** `~/.var/app/<id>` as a symlink to `~/apps/<id>/data`. This leaves a `~/.var` directory of symlinks in home, and Flatpak has hardened symlink handling after several CVEs, so this must be tested before relying on it (**unverified**).
- The session sets `XDG_DATA_HOME`, `XDG_CONFIG_HOME` and `XDG_CACHE_HOME` for host processes to places decided in the state-model spec (Q6), so the portal permission store and document database are not scattered.
- Default policy: the store installs apps with `--nofilesystem=home --nofilesystem=host` overrides unless the user grants them. This is what keeps apps inside their folders. Whether to allow exceptions is an owner question.

### Can "delete the folder and the app is gone" be true?

Mostly yes, with one honest caveat.

- **Gone immediately:** the app's code, its private OSTree repo, its overrides, its desktop file and icons, all its data, config, cache and state.
- **Left behind until garbage collection:** the shared runtime it used (if no other app uses it), its entries in the portal permission store and document portal, and anything it handed to other services (autostart entries via the Background portal, launchers via DynamicLauncher, notifications). The store runs a collector on every start and on a file-watch of `~/apps/`. It drops runtimes no app references and portal entries for app IDs that no longer have a folder. This is the iOS model too: system frameworks are shared, and the OS cleans up app records.
- **Not covered:** files an app wrote into user documents with permission (correct, since they belong to the user), and anything an app wrote with a home or host permission the user granted.

Putting each runtime inside every app folder would make the deletion literal. It would cost 0.7–1.1 GB per app, unless the filesystem supports reflinks (btrfs, XFS) and the store copies with them. That is possible, but I do not recommend it.

## 5. OCI as the only app model

### What exists today

- **Podman with Wayland, PipeWire and portal sockets passed in.** This works and is documented: bind-mount `$XDG_RUNTIME_DIR/wayland-0`, the PipeWire socket and `/dev/dri`, and disable or relabel SELinux for the socket ([guide, Mar 2026](https://oneuptime.com/blog/post/2026-03-18-use-podman-fedora-silverblue/view)). [x11docker](https://github.com/mviereck/x11docker) packages this with a security focus but is old. [Litterbox](https://github.com/Gerharddc/Litterbox) (Rust, 2025–26) does it for developer sandboxes with Landlock, and its own slides list full compositor and clipboard access and PipeWire as open risks ([FOSS North 2026](https://foss-north.se/2026/slides/gdeclercq-litterbox.pdf)). None of these is an app platform: there is no manifest, permission model, catalog or update story.
- **Distrobox and Toolbx.** These run a whole distro in a container and export apps to the host menu. They are explicitly not sandboxes: "Isolation and sandboxing are not the main aims of the project", and the container has full home access ([distrobox.it](https://distrobox.it/)). Vanilla OS uses this (Apx) for CLI tools and still uses Flatpak for GUI apps ([Register](https://www.theregister.com/2024/07/31/vanilla_os_friendly_radical/)). Useful for dev environments, wrong for apps.
- **systemd portable services and sysexts.** Portable services are for system services, not desktop apps ([systemd.io](https://systemd.io/PORTABLE_SERVICES/)). sysexts overlay `/usr` and so extend the base. That conflicts with "nothing installs into the base". KDE Linux uses sysext only for CLI tools and developers, and Flatpak for apps ([KDE Linux docs](https://linux.kde.org/docs/apps-and-games/)).
- **Flatpak's own OCI support.** `oci+https` remotes, OCI pre-installation and OCI bundles with zstd layers (1.17+). This is OCI as a *transport* for Flatpak, not an OCI app model. It is the basis of the hybrid in section 6.
- **Linyaps (Linglong, from deepin).** The newest serious attempt at a cross-distro app format. It ships its own small OCI runtime (`ll-box`) and runtime layering, and got first-class support in xdg-desktop-portal 1.21 ([Phoronix](https://phoronix.com/news/XDG-Desktop-Portal-1.21), [Arch package](https://archlinux.org/packages/extra/x86_64/linyaps-box/)). Its catalog is small and China-focused outside deepin (**unverified** count). It shows that a new format can get portal support upstream, and also that building a catalog is the hard part.
- **ChromeOS Crostini** is the best-known product that runs Linux GUI apps from containers. It uses one shared container with a Wayland proxy (sommelier), not one sandbox per app ([guide](https://kravemir.org/how-to/run-graphical-application-in-container-with-sommelier-wayland-and-xwayland/)).

I found no project, as of December 2026, that offers per-app sandboxed desktop apps distributed as plain OCI images with a catalog.

### What we would have to invent

| Piece | What it involves | Rough size (my estimate) |
| --- | --- | --- |
| Sandbox profile and launcher | crun/Podman config per app: user namespace, seccomp, read-only rootfs, per-app writable dirs under `~/apps/<id>`, Wayland/PipeWire/portal sockets, fonts, icons, themes, locale, GPU (DRI, Nvidia CDI), a systemd scope per app | 2–4 engineer-months for a usable MVP, then ongoing |
| App identity in portals | The portal frontend identifies Flatpak, Snap and Linyaps apps; anything else is a "host app" identified only by its systemd scope name ([xdp-app-info-host.c](https://github.com/flatpak/xdg-desktop-portal/blob/main/shared/xdp-app-info-host.c)). Host apps get real file paths back from the file chooser, which a container cannot see. We need a new app-info type upstream (as Linyaps did) or systemd-appd | 1–3 months plus upstream review time |
| Manifest and permission format | Declaring sockets, devices, network, file access, D-Bus names; versioning it | 1–2 months to design, then lives forever |
| Build tooling and base images | Reproducible app builds for two architectures, shared base layers (GTK, Qt, Mesa), CVE rebuilds | 3–6 months, then a permanent team |
| Signing, update service, rollback | Image signing (cosign or similar), update checks, delta downloads (zstd:chunked), UI | 2–4 months |
| Catalog and store | Metadata (AppStream), screenshots, review, hosting, takedowns | 2–4 months for software, plus ongoing curation |
| **Packaging the apps** | Every app, both architectures, kept current | The dominant cost: plausibly 2–5 people full time to keep a few hundred apps current |

Portal backends, permission UI, store UI and theming are the same work as in the Flatpak option and are not counted above.

### The ecosystem problem

No upstream app ships an OCI desktop image with a sandbox manifest, because no such format exists. Every app would be packaged by us. Proprietary vendors (browsers, chat clients, office suites) target Flatpak, Snap, AppImage and distro packages; they would not target a new OS's private format. A day-one catalog of more than a few dozen apps is unrealistic.

### Converting or wrapping existing packages

- **Wrapping Flatpaks into OCI.** `flatpak build-bundle --oci` exports an app as an OCI image, and runtimes can be exported the same way. But running the result means mounting the app at `/app` and the runtime at `/usr`, applying its `finish-args`, setting up `~/.var/app`-style dirs, and wiring portals with Flatpak semantics. That is reimplementing `flatpak run`. If we do that, we have adopted the Flatpak app model under a different launcher, which is not a reason to avoid Flatpak.
- **Wrapping AppImages.** AppImages are unsandboxed single-file binaries that assume host libraries (glibc, often FUSE and GTK). They can be dropped onto a base image layer, but they carry no permission metadata, are often x86_64-only, and vary in quality. They would be a source of breakage, not a catalog.
- **Rebuilding from Flathub manifests.** Possible (they are open), but it means rebuilding Flathub's 3,800 apps on our infrastructure to get an OCI catalog that is a copy of Flathub with a different launcher.

## 6. Hybrids

1. **Flatpak for GUI apps; OCI only for dev environments and agents.** This is already implied by the vision: dev environments and agents run in containers regardless (pillar 6). It does honor "one app model". "App" means what the user installs from the store, and there is exactly one way to do that. Dev containers and agent environments are a different product surface with different needs: full toolchains, no store, no portal UI. The cost is two sandboxing stacks to secure (bubblewrap and crun) and two sets of GPU and Wayland plumbing.
2. **Flatpak apps distributed through an OCI registry.** Flatpak natively consumes `oci+https` remotes. Fedora runs its whole Flatpak catalog this way ([Fedora docs](https://docs.fedoraproject.org/pt/flatpak/installation/)), and RHEL 10 pre-installs Flatpaks from OCI ([Wick](https://blog.sebastianwick.net/posts/flatpak-happenings/)). We could mirror a curated subset of Flathub into GHCR next to our OS images, with one registry, one signing story and one CDN. This is still 100% Flatpak. Downsides: OCI support has been a recent source of Flatpak security fixes (token exposure, symlink and buffer bugs in 1.18.1 to 1.18.4, [releases](https://github.com/flatpak/flatpak/releases)), Fedora users hit OCI-remote update bugs ([Fedora discussion](https://discussion.fedoraproject.org/t/discover-fails-to-fetch-updates-due-to-fedora-oci-flatpak-remotes-system-oci/199734)), and mirroring means we redistribute Flathub content and take on its licensing obligations. Fedora's project leader found license-notice gaps in Flathub runtimes in 2025 ([LWN](https://lwn.net/SubscriberLink/1045247/b10b84a92c27c08a/)).
3. **Flatpak Next with OCI storage (future).** If Flatpak Next ships as described, the two options converge: Flatpak semantics on OCI storage. Picking Flatpak now puts us on that path. Picking raw OCI now means building something Flatpak Next may make redundant.

## 7. Interaction with the rest of the system

| Topic | Flatpak | OCI |
| --- | --- | --- |
| **GPU (Mesa)** | Mesa ships as a runtime extension (`GL.default`), so the driver version follows the runtime, not the host. Works on both architectures | Mesa inside each image, or bind-mount the host's. Host Mesa breaks image self-containment; image Mesa repeats Flatpak's model by hand |
| **GPU (Nvidia)** | Flatpak reads the kernel module version and needs a matching `org.freedesktop.Platform.GL.nvidia-<ver>` extension. Host driver updates break apps until it is installed ([KDE bug](https://bugs.kde.org/show_bug.cgi?id=427616), [Fedora](https://discussion.fedoraproject.org/t/nvidia-flatpak-opengl-error-after-every-driver-update/182187)). On an image-based OS we control both sides: the OS build can ship or pre-pull the matching extension atomically with the driver | Nvidia Container Toolkit generates a CDI spec and Podman injects host libraries with `--device nvidia.com/gpu=all` ([Nvidia docs](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/cdi-support.html)). Built for compute; desktop Wayland/EGL use is less trodden (**unverified** for GUI apps) |
| **Theming** | Settings portal gives color scheme, accent, contrast and reduced motion to modern GTK4/libadwaita and Qt apps. GTK3 themes must be packaged as Flatpak extensions, installed automatically if the name matches. Qt styles come from `org.kde.KStyle.*` extensions ([desktop integration](https://docs.flatpak.org/en/latest/desktop-integration.html)). 856 Flathub apps read `kdeglobals` (measured), so writing a `kdeglobals` from our theme colors reaches all KDE apps. Our GTK theme ships as a Flatpak extension | Same portal; theme files must be bind-mounted from the host or baked into images |
| **Fonts** | Host fonts are bind-mounted at `/run/host/fonts`; host fontconfig config is *not* shared, so font substitution rules differ slightly | Bind-mount host fonts; ours to wire |
| **Input methods** | GTK4 and Qt6 use the Wayland `text-input-v3` protocol, which our compositor implements. GTK3 and Qt5 use IBus through its portal or Fcitx5 modules shipped in runtimes (**unverified** per runtime) | Same protocols; IM modules must be present in each image |
| **File access to `~/`** | Document portal and FileChooser; our backend decides what to show. 492 apps want home and 300 want host (measured); the store overrides those by default | Same portal, but only once the portal can identify our containers and map document paths into them (section 5) |
| **Per-app network policy** | Only on or off today. Finer control is possible outside Flatpak: each app runs in a systemd scope `app-flatpak-<id>-<n>.scope`, which nftables can match with `socket cgroupv2` (**unverified** in this exact combination). Flatpak plans `pasta`-based network sandboxing | Natural: a network namespace per container, with Podman's `pasta` or netavark plus nftables. A real advantage of OCI |
| **Backup and migration** | Back up `~/apps/<id>/data` plus a small manifest (app ID, branch, commit, overrides). Do not back up the OSTree repo; re-download binaries on restore. The OSTree repo is full of hard links, so naive copies inflate | Same pattern: back up data and the image reference, re-pull layers |
| **Updates** | Built in, with OSTree static deltas; the store schedules and shows them. Runtime end-of-life is flagged by Flathub | Registry pulls by layer; update policy, rollback and UI are ours |
| **Agents** | Apps always run on the host, launched by the host-side agent manager with `WAYLAND_DISPLAY` pointed at the agent's virtual desktop, so the agent sees and drives the app. Running Flatpak *inside* an agent container needs nested user namespaces, which Flatpak handles poorly. An agent's file access to apps goes through the same portals, which our backends can auto-answer according to agent policy (Q7) | Same model, with one container engine for agents and apps, which simplifies tooling. Nested containers are still a bad idea |

## 8. Proposed `~/apps/` layout (Flatpak)

```
~/apps/
├── org.gnome.TextEditor/            ← one folder per app; deleting it removes the app
│   ├── app.toml                     ← our manifest: app id, remote, branch, installed commit,
│   │                                  user-granted permissions, install date (source of truth for GC and backup)
│   ├── flatpak/                     ← this app's own Flatpak user installation (FLATPAK_USER_DIR)
│   │   ├── repo/                    ← OSTree objects for this app only (code)
│   │   ├── app/org.gnome.TextEditor/x86_64/stable/<commit>/files/   ← deployed code, mounted at /app
│   │   ├── exports/share/applications/, icons/   ← launcher entry and icons our desktop reads
│   │   └── overrides/org.gnome.TextEditor        ← permission overrides set by the store or user
│   └── data/                        ← mounted as the app's private home dir (today ~/.var/app/<id>)
│       ├── config/                  ← XDG_CONFIG_HOME inside the sandbox
│       ├── data/                    ← XDG_DATA_HOME inside the sandbox (includes per-app keyring if Secret portal is used)
│       ├── cache/                   ← XDG_CACHE_HOME; safe to clear, excluded from backup
│       └── .local/state/            ← XDG_STATE_HOME
├── org.kde.kate/
│   └── ...
└── .shared/                         ← hidden, managed only by the store
    └── flatpak/                     ← one Flatpak installation for shared dependencies (exposed as FLATPAK_SYSTEM_DIR)
        ├── repo/
        └── runtime/
            ├── org.gnome.Platform/<arch>/51/
            ├── org.kde.Platform/<arch>/6.11/
            ├── org.freedesktop.Platform.GL.default/…           ← Mesa
            ├── org.freedesktop.Platform.GL.nvidia-<ver>/…      ← only on Nvidia machines
            └── org.gtk.Gtk3theme.<OurTheme>/…                  ← our GTK3 theme
```

What deleting `~/apps/org.gnome.TextEditor/` does:

- Removes the app's code, its OSTree objects, its launcher entry and icons, its permission overrides, and all its config, data, cache and state, at once.
- The desktop notices the folder is gone (file watch) and drops the launcher entry.
- The store's collector removes the GNOME 51 runtime from `.shared/` if no remaining `app.toml` references it, and deletes portal permission-store and document-portal entries for `org.gnome.TextEditor`.
- Nothing else in the home folder or the system refers to the app.

Not in `~/apps/`: the user's documents (in `~/`), and the portal permission database (location set by Q6; pruned by the collector).

Deleting all of `~/apps/` returns apps to a clean, as-new state, which pillar 5 requires.

## 9. Risks and mitigations

| Risk | Likelihood | Mitigation |
| --- | --- | --- |
| Flatpak maintenance relapses (small maintainer team; it already stalled once) | Medium | Track releases. Contribute upstream (the data-dir option, portal work). Keep the store's Flatpak calls behind one Rust interface so a future switch (Flatpak Next, or OCI) is contained |
| Flatpak Next changes formats or CLI and forces a migration | Medium, 2027+ | Upstream says it installs in parallel with current Flatpak. Our `app.toml` records intent, not Flatpak internals, so reinstalling under a new backend is scriptable |
| Future Flatpak depends on systemd-appd | High | Choose a systemd-based base (all current candidates are) |
| Sandbox escapes (one critical in 2026) | Medium | Ship Flatpak updates in OS images quickly; keep unsandboxed host apps reachable via OpenURI to a minimum; consider SELinux or Landlock confinement around Flatpak |
| Apps requesting home or host access break the per-app model | High | Store overrides deny by default, with an explicit grant UI and a warning; curate the default catalog |
| The data-dir patch is not accepted upstream | Medium | Carry it (about 3 call sites); fall back to symlinks if they prove safe |
| The shared runtime pool as a `FLATPAK_SYSTEM_DIR` misbehaves (helper, permissions) | Low–medium | Tested in the proof; fallback is a patch to add an extra *user* installation search path |
| Runtime disk usage (4–6 GB typical) | High | GC aggressively; prefer apps on current runtimes; show runtime cost in the store |
| aarch64 gaps in popular proprietary apps | Certain | Tell users; nothing in the OCI option fixes this |
| Flathub licensing and redistribution if we pre-install or mirror | Low–medium | Install from Flathub on the user's machine rather than redistribute; or mirror only verified FOSS apps after review |
| X11 apps (42% request the X11 socket) | High | Depends on Q11. If XWayland is allowed, Flatpak's per-app isolated XWayland work helps later |
| Our portal backends are immature and apps misbehave | Medium | Fall back to `xdg-desktop-portal-gtk` for missing interfaces; test against the top 100 apps |

## 10. Proposed proof experiment

Goal: prove that the `~/apps/<id>/` layout works with unmodified Flatpak on both architectures, and measure what a minimal OCI app launch lacks. One to two days.

Setup: one aarch64 Linux VM (OrbStack on the owner's Mac) and one x86_64 VM. Any distro with Flatpak 1.18.6 or newer and a nested Wayland compositor (for example `cage`, or a Smithay example compositor). Flathub remote only.

Steps:

1. Create `~/apps/.shared/flatpak` as a user installation (`FLATPAK_USER_DIR=...`) and install `org.gnome.Platform//51` and `org.kde.Platform//6.11` into it.
2. For five apps (Text Editor, Calculator, Kate, LibreOffice, Firefox), install each into `~/apps/<id>/flatpak` with `FLATPAK_USER_DIR=~/apps/<id>/flatpak FLATPAK_SYSTEM_DIR=~/apps/.shared/flatpak flatpak --user install`. Check that no runtime is downloaded twice.
3. Run each app under the compositor with the same variables. Check that it starts, renders with GPU, and opens a file through the FileChooser portal.
4. Data dir: (a) test `~/.var/app/<id>` as a symlink to `~/apps/<id>/data`; (b) build Flatpak with a three-call-site patch that reads the per-app root from an environment variable. Record which works and whether Flatpak's symlink checks object.
5. Snapshot the list of files in the home folder; use each app; diff. Any file outside `~/apps/<id>/` and the documents it saved is a leak to explain.
6. Delete `~/apps/org.gnome.TextEditor/`; run a 50-line GC script (drop unreferenced runtimes, prune the permission store); confirm the home folder diff is empty.
7. Contrast spike: run `gnome-text-editor` from a Fedora container with Podman, the Wayland and PipeWire sockets, and `/dev/dri`; try Open and Save. Record what breaks (expected: the file chooser returns host paths the container cannot see).

Success: steps 2–6 pass on both architectures with no patch, or with only the data-dir patch. Measure and report disk use per app and in total, and cold-start time compared with a default Flatpak install.

## 11. Questions only the owner can answer

1. **Is a shared, hidden runtime pool acceptable?** It is the iOS model (shared system frameworks) and saves 0.7–1.1 GB per app. The alternative, every byte inside each app folder, makes deletion literal but costs that space unless the filesystem supports reflinks.
2. **What does "100% OCI" mean to you?** Is it OCI as the *distribution format* (registry, GHCR), which Flatpak already supports, or OCI as the *runtime* (apps run as Podman containers)? If it is the former, Flatpak from an OCI registry may satisfy both.
3. **Is Flathub the default app source?** Or a curated subset of it (for example, verified apps only, or apps without home or host access), or our own mirror? This decides catalog size, legal exposure, and review work.
4. **Do we allow apps that need broad access** (home, host, `flatpak-spawn --host`, `--device=all`)? If not, which popular apps are we prepared to lose or patch by override?
5. **Are proprietary apps in scope on day one** (browsers like Chrome and Edge, Spotify, Discord, Zoom, Steam)? Several have no aarch64 build in any format.
6. **Are we willing to carry a small Flatpak patch** and work upstream on it, or must Flatpak be used unmodified?
7. **Is per-app network policy a product requirement for v1?** If yes, that weighs toward OCI or toward building nftables-by-cgroup rules ourselves.
8. **Will there ever be paid apps or a store business?** Flathub still has no payments ([heise](https://www.heise.de/en/background/Linux-App-Summit-2026-Meeting-of-the-Linux-Desktop-Avant-garde-11316647.html)), and our own catalog would change the calculation.

Related open questions this depends on: Q2 (multi-user changes whether runtimes can be shared across users), Q3 (base must use systemd, for systemd-appd), Q6 (where the portal permission database and session XDG dirs live), Q7 (how portals answer on behalf of agents), Q11 (X11 apps).
