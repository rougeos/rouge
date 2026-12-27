---
id: T2051
title: Files — Keep cached thumbnails with the correct external volume
status: done
owner: apps-disk-thumbnails
area: apps
created: 2026-12-27
updated: 2026-12-27T12:38Z
parent: T2031
---

## Goal

When one drive replaces another, the new drive can have the same filenames. Check which picture appears if Files still has thumbnails from the first drive, including across a restart.

Compare the current reader and the private T1735 cache with generated pictures. Keep the choice of persistent storage and its size separate.

## Done when

- [x] Use two volume openings and a Home folder to exercise a delayed cache hit or save and a fresh process. Count which pictures reach each reader and which inputs required decoding.
- [x] Try keeping reusable thumbnails separate across openings while preserving Home reuse. Record what the private comparison proves and what remains for a real disk.

## Log

- 2026-12-27T12:33Z started: Comparing current thumbnails and the private cache with a fresh folder per opening. I will hold a cache operation across a change of drive, then reopen in a fresh process.
- 2026-12-27T12:34Z Current List rows decode the visible files. The private store checks folder-relative names, sizes and file details. A fresh root can therefore produce the same lookup for two generated pictures.
  - I will hold both a hit and a save across removal, then compare another visit, Home and a fresh process. The pictures include a control with different file details.
- 2026-12-27T12:36Z In the first generated comparison, current List rows showed the correct pictures. Sharing the private store across roots returned pictures from the first opening even after restart when all file details matched.
  - The control with different details and the Home window stayed correct. I will repeat with a delayed write inside the actual store to include its fallback while saving.
- 2026-12-27T12:37Z While a save from the first drive was paused, both new pictures decoded correctly. After the save completed, four of 14 views showed the old drive. Four of eight did so in the fresh process.
  - The current reader showed all 22 pictures correctly with 23 decode starts, including a canceled one. The shared cache used nine decodes. The canceled row never published in either case.
- 2026-12-27T12:37Z checked: Use two volume openings and a Home folder to exercise a delayed cache hit or save and a fresh process. Count which pictures reach each reader and which inputs required decoding.
- 2026-12-27T12:38Z Replayed with the current List reader and the experimental store. Of 22 displayed thumbnails per run, the current reader showed all correctly. Sharing the store across drives gave four wrong displays after the switch and four after restart.
  - Separating the openings kept all 22 correct, using 13 decodes. Home needed no new decode after restart. All 45 tested file handles closed in each run.
- 2026-12-27T12:38Z Separating reusable pictures by opening gave 22 correct pictures with 13 decodes. In the fresh process each new file decoded once. Home reused its correct picture twice without decoding.
  - Replay with python3 -B build/t2051/replay. Two runs matched with generated pictures and matching file details. Real drives and installed behavior remain untested. Retention and size remain open.
- 2026-12-27T12:38Z checked: Try keeping reusable thumbnails separate across openings while preserving Home reuse. Record what the private comparison proves and what remains for a real disk.
- 2026-12-27T12:38Z done

## Result

The current List reader and a cache that separated volume openings each showed all 22 generated thumbnails correctly. The shared trial cache showed old pictures eight times.

For a future cache, keep the original opening with both reads and saves. It must stay distinct across restarts while entries survive. Check on real media before enabling reuse.
