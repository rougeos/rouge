---
id: T373
title: Fonts: the image's font preferences (Noto, the Han variant by language)
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T03:58Z
---

## Goal

The image has font preferences of its own, so that every program gets the right font for a script and a language.

Today the image has the fonts and no preferences. Measured on main's dev image by the desktop side (T251): fc-match gives DejaVu Sans for sans-serif, the Korean variant of Noto Sans CJK for every Han language (Japanese and Chinese included), FreeSerif for Thai; Arabic and Hebrew are drawn in DejaVu Sans.

The desktop side proposed the file (a fontconfig file for /etc/fonts/conf.d, numbered 50): Noto for sans-serif, serif, monospace and emoji, with Arabic, Hebrew, Thai and Devanagari following; the Han variant chosen by the text's language (Japanese, Korean, Simplified, Traditional, Hong Kong), Simplified when no language is given. It was tried on the dev image's VM through a copy of the configuration, nothing installed.

One line of it is open and is the owner's, asked by the desktop coordinator: whether system-ui is Inter first. The file ships with the line as proposed; while Inter is not in a folder fontconfig reads, system-ui gives Noto Sans either way.

Apps on our framework are not fixed by this file (their renderer's fallback goes around fontconfig); that is the desktop's T371.

## Done when

- [x] The file is in the image through an element of ours, in /etc/fonts/conf.d or the image's own equivalent, and nothing of freedesktop-sdk is patched
- [x] A test in the VM suite asks fc-match for each generic family and for ja, ko, zh-cn, zh-tw, zh-hk, bare zh, ar, he, th and hi, and fails on main's image without the file
- [x] Merged on a full run

## Log

- 2026-12-22T00:09Z started
- 2026-12-22T00:11Z Worktree build/worktrees/fonts on base/fonts from origin/main e4cbcf24. Read the proposed file (sha256 c7d9d495) and the desktop side's probe reports.
- 2026-12-22T00:33Z Test first: F1 (integrity, memory group) and its guest script pushed on base/fonts (a827f9d5) with [integrity:F1], to see it fail on main's image.
  - Tried on main's dev image in a VM (run 50915238670): 31 of 43 fc-match cases differ from the file's intent (DejaVu for the generics, the Korean Han variant for ja/zh, DejaVu/FreeSerif for Arabic, Hebrew, Thai).
- 2026-12-22T00:37Z Built: rouge/fonts.bst (file at /usr/share/fontconfig/conf.avail/52-rouge-fonts.conf, link in /etc/fonts/conf.d), listed in rouge/system.bst, so in rouge, rouge-test and rouge-nvidia. Not pushed yet: waiting for the test-first run.
  - bst show of every image, kernel rouge: 0 of 752 (aarch64) and 0 of 754 (x86_64) freedesktop-sdk keys move; ours: 15 and 20 change (system, initramfs, firmware, initial-scripts, the oci stacks), one new.
  - Two corrections to the file, both proven on the VM: number 50 to 52 (at 50 a person's or local.conf's strongly bound preference lost to ours; at 52 it wins), and rules for bare zh (with no family it gave the Korean variant).
- 2026-12-22T00:37Z Found on main's image: every font cache in /usr/lib/fontconfig/cache is stale. fontconfig's integration builds them with the font folders at time 0; the image keeps them at SOURCE_DATE_EPOCH.
  - So each program's first fontconfig call rebuilds all 11 folders into the user's cache: about 1 to 1.4 s and 1.4 MB per user (measured on the dev image), at every start where that folder is in memory.
  - Fix on the branch: the image step rebuilds the caches against the image's folder times (include/oci-image.yml; fc-cache from rouge/oci-tools.bst). Shown on the VM: caches built that way make a first call write nothing.
- 2026-12-22T01:04Z Run 50936093450 (test only, main's image content, x86_64): F1 fails as it should. 31 of 43 cases off (DejaVu for the generics, Noto Sans CJK KR for ja, zh-cn, zh-tw, zh-hk, bare zh; DejaVu or FreeSerif for Arabic, Hebrew, Thai), no link, and a first call rebuilt all 11 font caches.
- 2026-12-22T01:07Z Pushed the element, the file, the cache rebuild, the lint check and os/docs/fonts.md (eea95a83). GitHub refused the workflow (run 50941192716): the lint step's script passed the 21,000-character limit. Check moved to a step of its own (bf7d99d5); run 50941449325 with [integrity:F1] [lint] [aarch64].
- 2026-12-22T01:24Z Run 50941449325 failed in rouge/fonts.bst's own check: the build sandbox has no grep. Fixed with a shell loop, built on the Mac's build machine (aarch64), pushed.
- 2026-12-22T01:57Z Run 50944095372 (base/fonts 7dc006ab, [integrity:F1] [lint] [aarch64]): green. Images on both architectures, lint on both, integrity memory with F1 only.
  - F1 passes: 43 of 43 fc-match cases as the file means, the link and a clean read, a first call writes no cache (it rebuilt all 11 folders on main), no fontconfig line in the journal.
  - Lint, every image: link, clean read and valid caches. sans-serif is Noto Sans in rouge-test (739 fonts); DejaVu Sans in rouge and rouge-nvidia (88 fonts, no Noto in the product images).
  - Families the file names that rouge-test lacks: Inter, Inter Variable. The product images lack every Noto family.
  - Ready for the coordinator: a full run is still owed before a merge (this one named its jobs).
- 2026-12-22T01:57Z checked: The file is in the image through an element of ours, in /etc/fonts/conf.d or the image's own equivalent, and nothing of freedesktop-sdk is patched
- 2026-12-22T01:57Z checked: A test in the VM suite asks fc-match for each generic family and for ja, ko, zh-cn, zh-tw, zh-hk, bare zh, ar, he, th and hi, and fails on main's image without the file
- 2026-12-22T01:58Z Coordinator: the agent's report and the branch's diff read (base/fonts, head 7dc006ab; run 50944095372 with its jobs named is green: both images, both lints, F1). The file is in the image as rouge/fonts.bst, numbered 52 so that a person's and the machine's own preferences come first, with rules added for bare zh.
  - F1 on main: 31 of 43 match cases wrong; on the branch all 43 right.
  - A fault found on the way and fixed in the branch: every font cache in the image was stale (built with folder times of 0 while the image keeps another), so each user's first fontconfig call rebuilt 11 caches: 1.0 to 1.4 s and 1.4 MB per user. The image step now builds them against the image's own times; F1 checks that a first call writes none.
  - Owed before the merge: a full run, which this branch shares with T362's. Not verified: that the rebuilt caches are identical from build to build (the reproducibility check on main will say).
  - Found and not in this task: the product images (rouge, rouge-nvidia) carry no Noto family at all, only the TEST stack does; noted on T374
- 2026-12-22T02:16Z Coordinator: this branch and the other small one (T362's core-dump fix, T373's fonts) are merged together on base/small-1 (2cb025b3, on main at 575b47a1) for one full run, pushed with no job named. I merge both on that run
- 2026-12-22T02:21Z Coordinator: the CI cuts (base/ci-cuts, 02725f95, its own full run 50945892855 green in 41.0 min) are folded into the combined branch with the fonts and the core-dump fix: base/small-1 at ec8222c7, one full run for the three, then one merge and one run of main. The run that had started on the two alone was replaced after ten minutes. Local checks on the merged tree: the workflows parse, lab-tag's and ci-plan's self-tests pass, the harness's and the dispatcher's host tests pass
- 2026-12-22T03:06Z Coordinator: on main at 5b85fe66 (merge of base/small-1), on full run 50953214811, green in 42.7 min; read in its logs: F1, MS3, T1a and T4a ran and passed. Main's own run follows; the branches and their cache entries are deleted after it
- 2026-12-22T03:58Z checked: Merged on a full run
- 2026-12-22T03:58Z done
