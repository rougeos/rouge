---
id: T2304
title: Packing an app: the reason for the microphone and the camera goes into the package
status: in-progress
owner: t2304-app-reasons
area: kit
created: 2026-12-28
updated: 2026-12-31T07:31Z
blocked: the first app of ours that declares a permission: then its package is installed and run where nothing of ours is
---

## Goal

An app's package can say that the app records sound or films, with a reason in each language, in a section of ours beside Flatpak's (D450). The same package still runs on any other Linux.

The declaration of an app in our framework has a place for its permissions. It should carry the reason too, and our packing step should write the section, so that nobody writes it by hand.

The words are `microphone` and `camera`. `files`, `notifications` and `location` may stand there with a reason only.

## Done when

- [x] An app declares a permission with its reason, and the reason is translated as the app's other texts are
- [x] The packing step writes the section exactly as D450 says, with every language
- [ ] A package with the section installs and runs where nothing of ours is
- [x] Apps and the base know the first version that writes it

## Log

- 2026-12-28T06:59Z assigned: t2304-app-reasons
- 2026-12-28T06:59Z started
- 2026-12-28T07:06Z Built on kit/t2304-app-reasons (1987b689e, docs 1a78b8e68): kit.permissions with a reason, translated in the app's catalogs, written as [X-Rouge-Permissions]. Node tests here: cli 115 of 115, intl 64 of 64. 16 faults put back, each seen red.
  - Hosted job gh-52244925761 running: package built, read by GLib, exported and installed with Flatpak.
- 2026-12-28T07:20Z Hosted job gh-52246665661 passed (arm64): a built package with the reasons in 8 languages was exported and installed by Flatpak 1.18.6; the deployed metadata file is the package's byte for byte; GLib's key file reader reads 18 of 18 values.
  - `flatpak info --show-metadata` prints the backslashes doubled: a reader must read the file, not that printing. Running the app was not tried (no platform runtime).
- 2026-12-28T07:21Z checked: An app declares a permission with its reason, and the reason is translated as the app's other texts are
- 2026-12-28T07:21Z checked: The packing step writes the section exactly as D450 says, with every language
- 2026-12-28T07:21Z Merged main into the branch (one conflict, the list of declaration fields: `drawsLock` and `permissions` both kept). After it: cli tests 116 of 116, intl 64 of 64, `intl check --all` and the types pass. No kit workflow run: every commit is marked to skip it.
- 2026-12-28T07:39Z Left unticked on purpose (kit-coordinator): a packaged app with reasons, installed and run, waits for the first of our apps that declares one.
- 2026-12-28T08:08Z On main with the 53rd build (4646f0429). The agent is done and leaves; the worktree build/worktrees/t2304-app-reasons stays until it is removed with tools/folders.
- 2026-12-28T08:11Z checked: Apps and the base know the first version that writes it
- 2026-12-28T08:11Z On main with 4646f0429 (the 53rd build): the first packer that writes the section. Apps and the base know it. The one open item waits for the first of our apps that declares a permission: nobody works on it until then.
- 2026-12-28T08:11Z blocked: the first app of ours that declares a permission: then its package is installed and run where nothing of ours is
- 2026-12-31T07:31Z The section is called [X-Sandbox-Permissions] from the 85th build on, by the owner's choice as the store's coordinator reports it: a name that any Flatpak can carry. Our packer writes only the new name: no app of ours had declared a permission yet. Its 30 tests pass.
