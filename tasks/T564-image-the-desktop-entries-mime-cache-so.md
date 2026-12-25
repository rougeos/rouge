---
id: T564
title: Image: the desktop entries' MIME cache, so that an app's declared file kinds are found
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-25T00:39Z
---

## Goal

Asked by the desktop coordinator for its T558 (an app declares the kinds of file it opens; the declaration becomes MimeType= in its generated desktop entry, which the image installs as written).

Read on the lab PC (main's dev image, 2026-12-22):

- The MIME database is in the image: /usr/share/mime/mime.cache and globs2 from shared-mime-info, with update-mime-database. A file's kind can be read from its name.
- The desktop entries' MIME cache is not: there is no /usr/share/applications/mimeinfo.cache and no update-desktop-database in the image.
- Tried: with a desktop entry that declares MimeType= and no cache beside it, GIO finds no app for the kind ('No default applications', none registered). With a cache file naming the kind, it finds the app. So standard callers (GIO, and through it the file portal) see an app's kinds only through that cache.
- The same gap for installed Flatpak apps: Flatpak's trigger for it is in the image (/usr/share/flatpak/triggers/desktop-database.trigger) and calls a tool that is not there, so an installed app's kinds are not found either.

What to build: the tool in the image (desktop-file-utils, if freedesktop-sdk has it; else an element), the cache built over /usr/share/applications when the image is built, in a way that gives the same bytes every build, and a check that an installed Flatpak app's kinds are found after its install.

Not part of this: who opens a kind by default (a design note of the desktop's, to come).

## Done when

- [x] update-desktop-database is in the image; where it comes from is written down
- [x] The image's own entries have their cache, built with the image, the same bytes in two builds
- [x] An image test: an entry of ours that declares a kind is found for it by GIO
- [x] An image test: after a Flatpak app is installed for a person, its declared kind is found

## Log

- 2026-12-22T18:29Z started
- 2026-12-22T18:32Z Agent started on base/mime-cache (worktree build/worktrees/mime-cache, from origin/main).
- 2026-12-22T18:37Z Finding: freedesktop-sdk 26.08.6 has components/desktop-file-utils.bst (0.29), unmodified, listed available in its public cache for both architectures; it carries the integration command that builds the cache:
  - if /usr/share/applications exists, update-desktop-database runs when a compose integrates, the same way shared-mime-info's update-mime-database builds mime.cache
  - the image gets it as a dependency of rouge/system.bst: no element of ours, nothing patched
  - in the artifact: update-desktop-database (68 KiB), desktop-file-install, desktop-file-validate and desktop-file-edit (link), 0.29 also writes intent.cache beside mimeinfo.cache
- 2026-12-22T18:37Z Check: a scratch compose (not committed) of desktop-file-utils with three probe entries, aarch64, built twice with the artifact deleted between: mimeinfo.cache and intent.cache same sha256 both times, types and entries sorted.
  - the source (update-desktop-database.c, 0.29) sorts the MIME types and each type's entries with g_strcmp0 before writing, so the bytes do not depend on directory order
- 2026-12-22T18:41Z Plan for the image check: a lint step on every image, both architectures, product images included (podman run of each image, as the font and ceiling checks do), rather than a new integrity boot: GIO's lookup needs no booted machine. New os/tools/desktop-entries-check:
  - the tool is there and runs
  - /usr/share/applications/mimeinfo.cache is exactly what the tool gives now over a copy of the image's entries
  - every kind an entry of the image declares is listed for it by gio mime
  - as an unprivileged user: a probe entry in a fresh data folder is not found before its cache, and is found after the person runs the tool
- 2026-12-22T18:41Z Check: desktop-entries-check run in the local dev image (ghcr rouge-dev:latest, aarch64) with the aarch64 tool from the artifact copied in:
  - passes once the cache is built (person_before=none, person_after=org.rouge.MimeProbe.desktop)
  - fails, as it must, with no tool, with no cache, with a stale cache (an entry added after it), and for an entry whose program is missing (GIO refuses such an entry)
  - the image's own entries today (cups.desktop, org.freedesktop.Xwayland.desktop) declare no kind: its cache is the 13-byte header alone until T558's entries come
- 2026-12-22T18:45Z Check: the Flatpak path tried in a privileged container of the local dev image (aarch64), with the tool copied in and the new flatpak-repo.sh:
  - install of org.rouge.Test: Flatpak exported org.rouge.Test.desktop (Exec rewritten to flatpak run, MimeType kept), its trigger wrote exports/share/applications/mimeinfo.cache naming it for application/x-rouge-test, and gio mime with the exports on XDG_DATA_DIRS listed it as default, registered and recommended
  - uninstall: the entry gone and the cache back to its header
  - as root only there: an unprivileged install in that container failed on GPG before reaching the trigger (a container matter; F2 does this install as the user in the booted image)
- 2026-12-22T18:45Z Commit c919c5ba on base/mime-cache (signed, not pushed): rouge/system.bst depends on desktop-file-utils; lint step 'Desktop entries' MIME cache of each image' with os/tools/desktop-entries-check; accounts.py F10 with flatpak-guest.py's kinds step and the test app's desktop entry; os/docs/desktop-entries.md and os/README.md.
  - own-elements check passes (52 listed); bst show of oci/filesystem.bst, oci/test/filesystem.bst and rouge/system.bst loads on x86_64 and aarch64
  - not run: the lint step and F10 need a base run (images and a booted TEST VM); no image was built locally
- 2026-12-22T18:45Z checked: update-desktop-database is in the image; where it comes from is written down
- 2026-12-22T18:46Z Coordinator: read the agent's commit c919c5ba whole (8 files, +271 -5): the tool is freedesktop-sdk's own element, unchanged, added as a dependency of rouge/system.bst; the cache is built by that element's integration command when the image is composed; a new check tool run in every image by the lint job; F10 in the accounts tests for a Flatpak app after its install. One change of mine on top (f the probe's id under com.rougeos.test, D227). Verified by the agent on aarch64 only, with no image built: the tool's output is the same bytes in two composes, the check script passes and fails as it should in a local image, the Flatpak path as root in a container. Not run: the lint step in real images on both architectures, F10 in the VM. It goes into the next full run together with the versions branch and the desktop pin, on one integration branch, so that three landings cost one run
- 2026-12-22T19:52Z Coordinator: answered the desktop's design questions on default apps for kinds of file (kit T558, part 2). Read on the lab PC: a person's settings folder is ~/config/xdg/config, so the person's choice is the standard mimeapps.list there; XDG_CURRENT_DESKTOP is Rouge; xdg-open and gio are in the image; there is no image-wide defaults list and no portal backend at all. Mine when the design is accepted: an image-wide defaults list (when two apps of ours declare one kind) with two more lines in the lint check, and the portal frontend's configuration naming the desktop's chooser
- 2026-12-22T19:58Z Coordinator: tried on the lab PC for the desktop's default-apps design (kit T558 part 2): gio mime KIND APP sets a person's default (two lines in mimeapps.list, the default and an added association), refuses an app that is not installed (exit 1, nothing written), and the lines stay when the app is later removed. The tool has no reset. xdg-mime is not in the image. To read again on an image with this task's cache: what GIO answers when the chosen app is gone and another declares the kind
- 2026-12-22T20:16Z Coordinator: reviewed the desktop's default-apps proposal (kit T558 part 2, 8d5f3a7f) for the base's side. Asked of me once the design is accepted: the portal frontend's configuration naming the desktop's chooser; an image-wide defaults list with two lint lines when two apps declare one kind; a lint line refusing executables, shared libraries and desktop entries as kinds an image app opens (narrowed from my first proposal: an editor may open a script, a store a Flatpak reference). To try on the next image and send: what GIO answers for a kind with two capable apps and with a chosen app removed; what OpenURI does with no portal backend; that Flatpak exports only files named after the app's id
- 2026-12-23T00:16Z Coordinator, 00:16Z: still waiting on the combined run 51143501673 for its x86_64 half (the image and accounts F10); the aarch64 image and its lint, with this task's new check, passed there. That run's x86_64 build step has run since 19:21Z and the job is cut at 01:02Z
- 2026-12-23T00:32Z Coordinator: the combined run's x86_64 image is built (00:31Z); its saves and then the tests follow
- 2026-12-23T02:22Z Coordinator: the combined branch's full run 51215608652 (base/next 44ab366e) is green on every job: both images, the product images, lint on both architectures, the five account jobs, the five update jobs, the six integrity jobs and the two product ones; read job by job, and the graphics job's log for G7, G8 and G9. Merged to main as its own merge (the MIME cache element, the lint check on both architectures, the account test). In G8 of that run: gio names com.rougeos.Files.desktop the default for inode/directory and among the registered
- 2026-12-23T02:26Z checked: An image test: an entry of ours that declares a kind is found for it by GIO
- 2026-12-23T02:26Z checked: An image test: after a Flatpak app is installed for a person, its declared kind is found
- 2026-12-23T02:26Z Coordinator: the Flatpak test's verdict read in the combined run's account job O: F10 PASS, the user installation's mimeinfo.cache names org.rouge.Test.desktop for its kind and gio lists it among the registered. Left open: the item on the same bytes in two builds, which no run has measured yet (the reproducibility check on main reads it)
- 2026-12-25T00:39Z checked: The image's own entries have their cache, built with the image, the same bytes in two builds
- 2026-12-25T00:39Z done

## Result

An app's declared file kinds are found, for the image's own entries and for an app installed for a person.
- The cache is built with the image, and the image comes out the same when built again (runs 51668423135, 51683179520 and 51689640057).
