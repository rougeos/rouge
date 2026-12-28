---
id: T1595
title: Notices: a list of everything whose license must be shown in Settings
status: done
owner: t1595-notices
area: kit
created: 2026-12-26
updated: 2026-12-26T20:29Z
---

## Goal

Much of what we ship asks that its notice goes with it: fonts, icons, word lists, libraries. They will be shown on a page in Settings, and nothing says today what belongs there.

The owner, 2026-12-26, answering T876: "Let's start an inventory in the repo of all the notices that will need to go in settings and that can get updated over time. Not with the actual notices, but the list to include."

So this is the list, not the texts.

## Done when

- [x] One list in the repository names everything whose notice must be shown in Settings: what it is, its license, where its text lies, where it is used, and who keeps the line; first the framework's and the desktop's part
- [x] The base system's part and the apps' part are in it, by their coordinators or with their word
- [x] A check fails when a license or notice file, or a dependency, is in the repository and not on the list
- [x] How it is kept up to date is one sentence in the working rules that cover adding a dependency; T372 (Settings) knows where the list is

## Log

- 2026-12-26T17:21Z assigned: t1595-notices
- 2026-12-26T17:22Z started
- 2026-12-26T17:22Z Branch kit/t1595-notices from origin/main (ec8168156). Reading what is in the repository and what is compiled into the framework and the desktop.
- 2026-12-26T17:49Z Branch kit/t1595-notices at 609ef9919: notices.toml, its check (kit/tests/ci/notices.py), the page kit/docs/notices.md.
  - On a hosted runner: 32 lines, 27 lock files, 530 packages of what ships, all pass; 9 faults of 9 seen red (gh-51984390034).
  - Merging main brought two new OS programs, and the check failed for both until they were added.
  - The OS coordinator read the base's lines and they are in. The kit run is started.
- 2026-12-26T18:15Z The first kit run (51985169647) was red in two places.
  - The packaging of an app took a root file named notices.toml for a license file, so the list is now settings-notices.toml (app-packaging tests 90 of 90 again).
  - slow-press.surface-chosen failed once of five tries; this branch changes no runtime code.
  - Main is merged; a second kit run is started (51988307244).
- 2026-12-26T19:05Z The second kit run (51988307244, on c842e679a) passed: every job, arm64 and x86_64 and macOS.
- 2026-12-26T20:25Z checked: One list in the repository names everything whose notice must be shown in Settings: what it is, its license, where its text lies, where it is used, and who keeps the line; first the framework's and the desktop's part
- 2026-12-26T20:25Z checked: A check fails when a license or notice file, or a dependency, is in the repository and not on the list
- 2026-12-26T20:25Z checked: How it is kept up to date is one sentence in the working rules that cover adding a dependency; T372 (Settings) knows where the list is
- 2026-12-26T20:25Z On main (186cef199): settings-notices.toml, its check and the page kit/docs/notices.md. The rule for adding a dependency is in the review checklist.
  - Left: the word of the apps' coordinator on the apps' part. Today the apps add no license file, font or lock file of their own.
- 2026-12-26T20:26Z Apps is comparing the five app packages and their shipping assets at 186cef199 against the inventory, including the Files icon and image helpers.
- 2026-12-26T20:28Z Apps confirmed there is no extra entry at 186cef199. All five manifests match the root lock. The sole artwork, the Files icon, is identical to Kit’s original drawing (T224). The picture helper and its dependencies are already covered by the OS inventory.
  - Checked the Files element and test-only Store bundle. The file check passed for all 27 license and notice files and 27 lock files. T1738 still covers delivery of the shared Tailwind text. This was a source and packaging check.
- 2026-12-26T20:29Z checked: The base system's part and the apps' part are in it, by their coordinators or with their word
- 2026-12-26T20:29Z done

## Result

On main (186cef199). settings-notices.toml at the repository's root names everything whose notice the Settings page has to show: 60 entries, with the license, where its text lies, where it is used and who keeps the line.

- A check in the framework's and the desktop's runs fails when a license file, a lock file or a package is not on the list.
- The base's part was read by its coordinator, and the apps' coordinator confirmed that the apps add nothing of their own.
- The rule for adding a dependency is in the review checklist; the page kit/docs/notices.md explains the list.
- The page in Settings itself comes with T372, the license texts on the image with T1738.
