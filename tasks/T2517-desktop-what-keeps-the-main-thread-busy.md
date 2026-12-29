---
id: T2517
title: Desktop: what keeps the main thread busy as an item of the dock changes
status: done
owner: t2414-reader-press
area: kit
created: 2026-12-29
updated: 2026-12-29T03:05Z
---

## Goal

In the first seconds of a desktop, and at some first uses, a reading of its tree waits for 0.3 to 1.1 s. The desktop's program draws nothing in that time.

Seen on hosted runners, which draw in software. How it is on a machine with a graphics card is not known.

It looked as if the main thread were busy. It waits: the graphics driver compiles, on a thread of its own, what is drawn for the first time.

First a profile: what happens in that time, which part of it is drawing and which is not. What is not drawing is ours to repair.

## Done when

- [x] A profile says what the main thread does as an item of the dock changes, drawing and the rest apart, on both processors
- [x] What is not drawing is repaired, or it is said why it stays, with the times before and after

## Log

- 2026-12-29T02:24Z The first profile runs: gh-52432736976 (x86_64). It samples where the main thread is, each few milliseconds of its own time, while the item opens and gets its mark, with and without a check that reads meanwhile.
- 2026-12-29T02:37Z The mark itself is not it: pressed, opened and marked ten times by itself, the item costs the main thread 2 ms for the mark (gh-52432736976). The busy times come about once in a desktop's life in the check, so the next profile looks at every busy stretch through that whole part, and what came before it: gh-52434551073, gh-52434567963.
- 2026-12-29T02:52Z The two profiles (gh-52434551073, gh-52434567963): the longest busy stretch of the main thread, 110 and 150 ms, 9 to 11 s after the start, is all in the graphics driver. It makes the pipelines of the first layer that is drawn with a blur. T577 found the same cause for the menu bar's first pill.
  - That is less than the 0.3 to 0.8 s that a reading waits. The next round also samples the other threads while a reading waits, and tries a driver's cache that is kept from one desktop to the next: gh-52436401058, gh-52436409731.
- 2026-12-29T03:05Z reworded the goal; it was:
  - As the dock's item for Mail changes (it opens, or gets its red mark), the main thread of the desktop's program is busy for 0.3 to 0.8 s. Whoever asks that program something meanwhile waits: a check's reading of the tree took 0.6 to 1.1 s.
  - Seen on hosted runners, which draw in software (gh-52422038411, gh-52422057833). How it is on a machine with a graphics processor is not known.
  - First a profile on a hosted runner: what the thread does in that time, which part of it is drawing and which is not. What is not drawing is ours to repair.
- 2026-12-29T03:05Z Found, on both processors (gh-52436401058, gh-52436409731): all of it is drawing. The main thread waits in the present of a frame while a thread of the graphics driver compiles the programs of what is drawn for the first time.
  - About 1.6 s (x86_64) and 2.6 s (arm64) after the start, as the first window opens: 0.28 and 0.5 s.
  - 9 to 11 s after it, at the first layer with a blur: up to 1.1 s on arm64. 0.1 s of that is the main thread itself, making the pipelines.
  - With the driver's cache kept, x86_64 waits only in the first desktop (276 ms). On arm64 it was 497, 662 and 165 ms; the second is not explained.
  - Nothing of it is ours to repair here. Having it ready before a person needs it is T1046's, and its agent has the figures.
- 2026-12-29T03:05Z checked: A profile says what the main thread does as an item of the dock changes, drawing and the rest apart, on both processors
- 2026-12-29T03:05Z checked: What is not drawing is repaired, or it is said why it stays, with the times before and after
- 2026-12-29T03:05Z Both profiles say the same: while a reading waits, the program stands in present, and the graphics driver compiles on a thread of its own what is drawn for the first time (gh-52436401058, gh-52436409731, drawing in software). The marks of an app's menu are not it. What is left, having the first pictures ready ahead, is T1046's.
- 2026-12-29T03:05Z done

## Result

The slow readings are the first drawing of a thing, not the menu's marks: the graphics driver compiles it, up to about a second where the computer draws in software. Having that ready ahead is T1046, which has the measurements.
