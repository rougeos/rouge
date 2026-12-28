---
id: T1730
title: Licenses: the texts of every part of the base are in the image
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T03:55Z
parent: T1595
---

## Goal

Every part of the base has its license texts in the image, in one place, so that the list of notices (T1595) can be checked against it.

Read on the test PC's image on 2026-12-26: /usr/share/licenses holds 383 folders of the project we build on, and folders for most of our own parts, each with the texts of the Rust crates in it.

Some parts of ours are not there. Seen so far: the kernel and the account service, with its crates. The others are found by comparing the elements with the folders.

## Done when

- [x] Each element of ours that installs something has its texts under /usr/share/licenses, or a word on why it needs none
- [x] A check of the build fails when a new element brings none
- [x] The lines of the base are in the list of T1595

## Log

- 2026-12-26T17:55Z started
- 2026-12-26T17:56Z Branch base/licenses. Read every element: cargo services have their texts; accounts, both kernels, nvidia's modules and the Node apps need a look.
- 2026-12-26T18:05Z Edits made: accounts, bootc, anvil, btvirt and two new kernel-licenses elements; own-elements check now refuses an element with no license text and no word why. Checking cache keys and building.
- 2026-12-26T18:16Z Committed on base/licenses (not pushed). Kernel, accounts, bootc crates, anvil, btvirt now bring texts; own-elements check refuses a new element without them.
  - Built for real on the Linux machine: kernel-licenses, accounts, btvirt. bootc and anvil: their install step run on the fetched sources, not built.
  - Kernel cache keys unchanged.
- 2026-12-26T18:27Z Read and accepted. In base/joint-4; the image build with the new texts is running now. The two kinds of license entries for crates that ship no text are settled together with T1738.
- 2026-12-26T19:10Z Agreed with Kit on one form for the license texts of crates that bring none (T1738): one folder in the repository with an index, the texts, and a script that every element runs. Kit's lines come first, ours after them.
- 2026-12-26T19:23Z Kit's script and folder for the license texts of crates that bring none are built (T1738). They come with the thirty-second desktop, and our own lines and elements follow with that change of version.
- 2026-12-26T19:51Z First build of the image with the license texts: green on x86_64 (51989779103), the product images too. A check on every element holds it from here on.
- 2026-12-26T22:25Z Pushed base/license-texts with [image]: collect step in bootc, anvil, power, portal, secrets, power modes, idle guard and xwayland-satellite; 17 lines added to the index. Each element's step passed on its fetched sources; waiting for the hosted build.
- 2026-12-26T22:29Z checked: A check of the build fails when a new element brings none
- 2026-12-26T22:29Z checked: The lines of the base are in the list of T1595
- 2026-12-26T22:29Z On main: every element that installs something brings its license texts or says why it needs none, and a check fails a new one that does neither. Left: the crates that bring no text themselves, on a branch of its own.
- 2026-12-27T00:09Z base/license-texts at 840f93854: hosted run 52017808448 is green (both x86_64 image jobs), all ten collect steps ran in the sandbox, and the TEST image holds 42 standard texts (15 bootc, 11 test anvil, 10 compositor, 5 node host, 1 Xwayland). No lint or boot test ran; the last run before a merge is still a full one.
- 2026-12-27T00:15Z Pushed base/license-texts: each element reads its own file of license lines (files/license-texts/index.d). A line added to Kit's index changes none of the ten keys; one added to bootc's file changes bootc alone. Waiting for the hosted run.
- 2026-12-27T01:19Z base/license-texts at b730f7e69: hosted run 52030143552 is green; the eight elements that read their own lines built with the same counts as before. No lint or boot test ran.
- 2026-12-27T01:20Z The hosted image run is green (52030143552), read. In the eighth joint branch, whose full run (52037241345) has started.
- 2026-12-27T03:55Z checked: Each element of ours that installs something has its texts under /usr/share/licenses, or a word on why it needs none
- 2026-12-27T03:55Z done

## Result

On main with the eighth joint branch, after its full run. Every element of ours brings its license texts or says why it needs none, and a check stops one that does neither.
