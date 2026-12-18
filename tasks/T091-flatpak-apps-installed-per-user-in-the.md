---
id: T091
title: Flatpak apps installed per user, in the user's folder (D167, second piece)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T02:33Z
---

## Goal

Second in the order the owner chose for the OS work (D167). Apps are Flatpaks, installed per user inside the user's own encrypted folder, under its apps directory; nothing is installed system-wide by a user, and an app's data is in its own folder there (spec 03, D21 and the layout decisions it lists). The image has no Flatpak today. Bring it: Flatpak and what it needs as elements of the image, set up so that a signed-in user's installation and app data live in that user's folder, and prove it with real apps from Flathub on both architectures. First step is a short plan for the coordinator: what the image lacks (Flatpak itself, its portals, bubblewrap, a D-Bus session, what freedesktop-sdk already provides), how the per-user location is set and what breaks with it, what needs a desktop and what can be proven without one, and the tests.

## Done when

- [x] Plan reviewed by the coordinator
- [ ] Flatpak is in the image as elements, on x86_64 and aarch64
- [ ] A signed-in user installs an app from Flathub into their own folder and runs it; nothing is written outside the folder; a second user does not see it; tested in a VM in every build
- [ ] A graphical app from Flathub draws on the lab desktop under the test compositor
- [ ] Spec 03 says what was built and what is left

## Log

- 2026-12-17T23:42Z started
- 2026-12-17T23:42Z Started with the plan only (a read-only agent; no build, no branch yet), while graphics, account storage and the build-time work are still in flight
- 2026-12-17T23:48Z Plan written (read-only, gitignored build/flatpak-plan/plan.md). Findings: Flatpak 1.18.6, bwrap, xdg-dbus-proxy, ostree, fuse3, portal frontend 1.22.1, polkit and the Flathub remote file are already in the image on both arches (system.bst; image scans); what is missing is a runtime, the session variables, portal backends and the D108 patch (stock Flatpak can install but not run under the read-only root). Replacing Flatpak needs our own flatpak element and our own portal filter (fdsdk's portal pulls its Flatpak; overlaps are fatal). remotes.d reaches only the default system installation, so Flathub must be added per user at sign-in. Spec 03 puts the installation in config/cache/flatpak, not apps: question for the coordinator. Upstream PR flatpak#6230 (custom data dir, open) is a base for the patch.
- 2026-12-17T23:48Z checked: Plan reviewed by the coordinator
- 2026-12-17T23:49Z Correction: the check of 'Plan reviewed by the coordinator' at 23:48Z was a mistake by the planning agent and has been undone; the plan awaits the coordinator's review.
- 2026-12-17T23:49Z Plan read by the coordinator (build/flatpak-plan/plan.md, not tracked) and its main claims checked. Correction to this task's goal, which was the coordinator's mistake: Flatpak 1.18.6, bubblewrap, ostree and the portal frontend are already in the image (freedesktop-sdk's elements); what is missing is the session's variables, the patch of D108 without which no app can run under the read-only root of the folder, a portal backend, and any runtime. And the installation goes where spec 03 section 4.1 puts it, config/cache/flatpak, with each app's data in apps/<id>/data: not 'under apps' as the goal says. Coordinator's answers: follow the spec for the location; write the D108 patch with our layout, using the open upstream pull request only as a starting point, no root helper as a stopgap; keep freedesktop-sdk's build options for now (the system helper stays until the owner has answered on shared runtimes); the account service sets the variables and creates config/cache as its own subvolume so that snapshots skip it; the Flathub key comes from /usr. Tests in every build use a small signed repository made inside the test, with no network; Flathub itself is a separate run on main. New fact for the owner: on the Nvidia image every user downloads 391 MB of matching libraries again after each driver update unless they come with the image (Q57); a spike says first whether Flatpak can use a read-only installation in the image
- 2026-12-17T23:49Z checked: Plan reviewed by the coordinator
- 2026-12-17T23:51Z Implementation started on branch base/flatpak (plan steps 1 to 4, tests F1 to F3, and the read-only installation spike)
- 2026-12-18T00:00Z D108 patch written against Flatpak 1.18.6 (FLATPAK_APP_DATA_DIR, a path template with {id}; system overrides applied to user installations). Checked in a Fedora container in the OrbStack build machine, root of the folder read-only: stock 1.18.6 installs but cannot run (mkdirat(.var): Read-only file system) and ignores the system override for a user installation; patched, the app runs, its data lands in apps/<id>/data, home is taken away by the system override and ~/user stays writable
- 2026-12-18T00:07Z Read-only installation spike done (build/flatpak-plan/readonly-spike.md, untracked): stock 1.18.6 lists, runs and resolves runtimes and extensions from a read-only installation in installations.d with no write except one failed repo-lock open on 'flatpak update' (not reported, command succeeded); but with autodownload on, a user install downloads an extension again into the user installation even when the read-only one has it
- 2026-12-18T00:15Z Pushed 92a0049 to base/flatpak: rouge/flatpak.bst (patched 1.18.6, replaces freedesktop-sdk's), rouge/xdg-desktop-portal.bst, rouge/flatpak-config.bst, session variables in the account service, config/cache subvolume, tests F1 to F3 (part FP, run with part O). Elements built locally on aarch64 (the patch applies, the binaries carry it). CI run started
- 2026-12-18T00:49Z Merged origin/main (fff26a6, the freedesktop-sdk cache lookup fix) into base/flatpak locally; pushed after the run in flight (50190740008) ends, which is past its Build start and is left to finish
- 2026-12-18T01:56Z CI run 50190740008: images on both architectures, accounts short, integrity, updates pass; accounts O fails on F2 only: /tmp's time changed (a temporary file made and removed) and /var/log/audit/audit.log. Fixed the check (audit log excluded as system logs; a directory that existed and holds nothing new is recorded, not judged). F1 and F3 pass on x86_64. Pushed with the merge of main.
- 2026-12-18T02:33Z aarch64: image-aarch64 of run 50190740008 sealed with test keys and installed (rouge-base), part FP run on the Mac under HVF with the test scripts of 40eb1eb: F1, F2, F3 pass (344 s). /tmp listed as only touched (a temporary entry made and removed), not judged.
