---
id: T1277
title: Now playing: a picture in an app's own data, cache or temporary folder is not shown
status: done
owner: t1277-artwork-home
area: kit
created: 2026-12-24
updated: 2026-12-24T18:18Z
parent: T882
---

## Goal

A sandboxed player that names a picture in its data folder, its cache or its TMPDIR gets no picture: the answer is `none`.

Found by the image's own test of the picture program (G14, run 51511654341). Its /tmp and its runtime folder work.

The cause is in `kit/system/artwork/src/folder.rs`, `walk`: the folder it starts from must be the account's (`filter(is_ours)`). On the image the top of the person's home folder is root's on purpose, group the person, 0750 (spec 26); only the folders in it are the person's. Read on the lab PC as well.

The start may be root's or the account's; each folder below it stays the account's, with no link followed. The program's own check has a home that the tester owns, so it could not see this.

## Done when

- [x] The start of the walk may be root's or the account's; every step below it is the account's, as now
- [x] The program's own check has a home whose top is not the account's
- [x] The image's test shows the three pictures, with the pin that brings it

## Log

- 2026-12-24T06:23Z assigned: t1277-artwork-home
- 2026-12-24T06:23Z Handed out, from the next batch (a52f4ea76). For the home folder alone the start may be root's; the runtime folder and every step below stay as strict as now.
- 2026-12-24T06:23Z started
- 2026-12-24T06:24Z Repair and check committed on kit/t1277-artwork-home (5337de23b5): home's start may be root's; a root-owned-home case on /var/tmp; unit test of the owner rule. Hosted jobs gh-51526294512 (arm64, with faults) and gh-51526314210 (x86_64) started.
- 2026-12-24T06:39Z Result, head 5337de23b5 on kit/t1277-artwork-home.
  - arm64 gh-51526294512: run.sh 420 PASS, 0 FAIL, unit test of the rule ok.
  - Fault, old walk: artwork 131 PASS, 1 FAIL (root-home.folders, three none).
  - Fault, any owner at the start: artwork 132 PASS, 0 FAIL; unit test a_home_is_the_accounts_or_roots FAILED, as it should.
  - x86_64 gh-51526314210: run.sh 420 PASS, 0 FAIL, unit test ok.
  - Not checked: the image's own test and pin (OS coordinator).
- 2026-12-24T06:39Z checked: The start of the walk may be root's or the account's; every step below it is the account's, as now
- 2026-12-24T06:39Z checked: The program's own check has a home whose top is not the account's
- 2026-12-24T06:40Z Accepted at 5337de23b and merged into the next tree (d801d0ff5). Read by the coordinator: only the home folder's own start may be root's; the runtime folder and every step below stay the account's alone.
  - The last item is the image's test of the three pictures, once the pin has this tree.
- 2026-12-24T07:44Z On main in 5b137ca60; kit run 51534947132 and desktop run 51534951840, read job by job. Left: the image's test shows the three pictures, with the pin that brings it.
- 2026-12-24T09:29Z blocked: On main. Its test in the image waits for the image that takes the eighth desktop build (T1321).
- 2026-12-24T18:16Z Seen on the test PC with the desktop's eighth build: Chromium from Flathub plays a web page with a picture of its own, and the helper gives title, artist, app id and the picture (128 by 128, the right colours).
- 2026-12-24T18:18Z unblocked
- 2026-12-24T18:18Z checked: The image's test shows the three pictures, with the pin that brings it
- 2026-12-24T18:18Z done

## Result

A picture in a player's own folders is shown: G14 in the image's test has no exception for it any more (T1321, full run 51550371743). On a real machine Chromium from Flathub gives title, artist, app and the picture in its right colors.
