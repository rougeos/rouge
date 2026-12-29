---
id: T2542
title: Menus declared in a package: built
status: in-progress
owner: t2542-press
area: kit
created: 2026-12-29
updated: 2026-12-29T05:46Z
parent: T2537
---

## Goal

An app that shows no menus gets them from a file in its package, or in our image for apps that we do not package (T2537).

The format is in kit/docs/proposals/declared-menus.md. It is built in this order: the reader, the press in the compositor, the bar and the launcher, a package's desktop actions, then the files for common apps.

## Done when

- [ ] The desktop's reader of menus finds a declared file, in the package or in the image, checks it by the rules and hands the bar its rows
- [ ] Choosing a row presses its shortcut once in the window that was in front, and nowhere else; with a dialog in front the rows are gray
- [ ] The bar and the launcher show them, and an app's own menus win whole
- [ ] Chrome has its menus on an image, each row tried

## Log

- 2026-12-29T04:59Z assigned: t2542-reader
- 2026-12-29T04:59Z started
- 2026-12-29T05:00Z The file's name and folder in a package may still change: the owner is asked in T2543. The reader keeps it in one place, so the answer is a change of one line.
- 2026-12-29T05:05Z reader, checks and packager command written (9d8b5dc5d2); hosted job gh-52453676430 on arm64 runs them with three faults
- 2026-12-29T05:24Z reader done at 9d8b5dc5d2: system checks 955 PASS 0 FAIL on arm64 (gh-52453676430), x86_64 gh-52455140659; three faults seen red. Not landed; next is the compositor's press
- 2026-12-29T05:25Z The reader and its validator are built and green on both processors (kit/t2542-reader, gh-52453676430, gh-52455140659: 955 checks each; three faults red). Three small repairs, then it joins the 70th. The press in the compositor begins now.
- 2026-12-29T05:25Z assigned: t2542-press
- 2026-12-29T05:32Z coordinator's three repairs and the own-menus-kept change at 6b33824b07, hosted arm64 gh-52456391955
- 2026-12-29T05:35Z press: code at 5ad1b59c96 (compositor chord.rs, the reader's rows, the bar's hand-over with the shortcut); hosted checks starting
- 2026-12-29T05:38Z The press is written (5ad1b59c96) and its checks are running. Both outside readings have started, over the press and the reader of the packages' files together.
- 2026-12-29T05:46Z Both outside readings received, judged. One repair round on the press and the reader; it joins the seventy-first, the reader with gray rows is in the seventieth.
