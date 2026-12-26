---
id: T1169
title: Fonts: apps on an older platform crash on the image's font cache (Firefox on aarch64)
status: done
owner: t576-default-apps
area: os
created: 2026-12-24
updated: 2026-12-24T03:01Z
parent: T1147
---

## Goal

Firefox 162 ends at its start on our aarch64 image in most tries: it stayed up in 6 of 23. Zen, on the same platform, ends too.

Found in the trials for T1138. It is no rule of ours for apps: with every permission opened Firefox ended as well. The image offers its font cache, made by a new version of the font library, also under the names of older versions, as links. The older library in the app's platform (25.08) reads it and crashes. With the links hidden Firefox stayed up in 6 of 6 and Zen in 3 of 3.

On the x86_64 lab PC, with the same links, Firefox stayed up in 13 of 13. Seen on aarch64 only so far, so it matters first for the Mac.

It goes with T1147: that repair makes apps leave their own old caches, and more of them would then read these links.

## Done when

- [x] The image offers its font cache only under the version that wrote it, checked in the tests
- [x] An app with an older font library makes its own cache once, in its own folder, and finds every font
- [x] Firefox and Zen stay up in ten starts of ten on an aarch64 image with the repair

## Log

- 2026-12-24T01:58Z started
- 2026-12-24T02:02Z Why the older library crashes, read in the source and shown with a memory checker (2.17.1 built here, over the dev image's real caches):
  - 2.18.4 links its version 12 caches to the names of versions 9 to 11, on purpose, for older readers.
  - 2.18 knows 339 languages, 2.17.1 knows 281. The first seven new ones fall in the free bits of the older version's last word of 32.
  - When 2.17.1 writes a font's languages as text (FcNameUnparseLangSet, fclang.c:784) it takes those bits too, and reads beyond its table. What lies there depends on how the program is laid out, so x86_64 has the same fault and may only be lucky.
  - On our caches: a crash at the 20th font. Without the links: all 713 faces, no wrong read.
  - So leaving the links out is right.
  - The cost for an app with an older library, once: 11 files, 1.4 MB, 95 to 788 ms (the last with nothing in memory). The next call takes 10 ms.
  - The image step removes the links. F1 and lint ask that the caches have one version's name. The row is in os/docs/upstream.md. Pushed together with T1147; Firefox and Zen are next.
- 2026-12-24T02:12Z Firefox 162 and Zen on aarch64, in T1138's VM, with the repaired set laid over the image (dates from the content, no links). Each start had fresh data; one that was still up after 7 seconds counts.
  - Firefox as today: 0 of 5.
  - Repaired: Firefox 10 of 10, Zen 10 of 10. Each made 13 caches of its own.
  - Firefox with that own cache kept: 3 of 3.
  - A first round showed nothing alive because no desktop was running in the VM; it does not count.
  - Not repaired, the same cause: fonts a person adds. The host's fontconfig writes their cache with the same links into the person's cache folder, and Flatpak shows that folder to every app (/run/host/user-fonts-cache).
  - With 685 own fonts (copies of ours): Firefox 0 of 6, and the platform's own fc-list crashes 3 of 3.
  - With those links removed: Firefox 6 of 6.
  - With only 6 files of Noto Sans Mono: 6 of 6, so it depends on the font.
  - The VM is shut down and the slot given back.
- 2026-12-24T02:58Z checked: The image offers its font cache only under the version that wrote it, checked in the tests
- 2026-12-24T02:58Z checked: An app with an older font library makes its own cache once, in its own folder, and finds every font
- 2026-12-24T02:58Z checked: Firefox and Zen stay up in ten starts of ten on an aarch64 image with the repair
- 2026-12-24T02:59Z Lands on main now with T1147. Firefox and Zen were tried in a VM on aarch64, with the repaired folders laid over an image; the same on an image built with the repair comes with main's next one.
- 2026-12-24T03:00Z Run 51487610730, with T1147: green. F1 and lint read one cache version's name, 12, in every image. Details are in T1147's log.
- 2026-12-24T03:01Z done
