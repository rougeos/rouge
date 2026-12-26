---
date: 2026-12-24
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-24

## In short

Files now rechecks the folder when opening an item. The installed window still covers browsing Home. Most other features are in previews or have only their data handling in place.

The biggest gap is copy feedback. A real transfer went almost 20 seconds without a useful speed reading. This report was reconstructed on 26 December after a session interruption.

## Landed on main

- T1426 brought fourteen changes to Files, the store and Settings in `6f1f9640f`. They include checking a copy or move destination, refreshing the store and letting storage measurements arrive independently.
- T1435 landed five Files changes in `efb00ccaa`. Both Linux targets passed 864 app tests with two skips each. All 65 Files cases passed. The first draw showed the correct 20 rows on each of three openings per target.
- Kit integrated Preview window placement and the Settings disk reader (T1367, T1384). I compared the sources with the work branches. Neither proves a working installed app.

## In progress

- I traced the installed entry points (T1453) and the 52 examples in 18 previews (T1457). Seventeen previews differ from the current framework. This was a source check.
- The Files removal and speed changes passed both Linux targets (T1446, T1462). The store selection change passed the app tests but the x86_64 two-window check failed (T1472). These results were read after the interruption.

## Waiting on the owner

At local midnight the inbox had 39 items, oldest first.

- Folder preferences T637, view lifetime T786, Storage T802, Preview windows T685, store T508, setup T497, Notes T496 and standard folders T658.
- Interrupted transfers T881, screenshots T893, search index T892, sidebar T875, document changes T929, thumbnail limits T939, failed edits T977 and folder errors T866.
- History selection T1052, PDF paging T1062, Open With T644, Save T659, catalog reader T1003, app data access T1115, installed apps T771 and Rename T634.
- Sorting T1133, Quick Look T650, Preview T643, Quit T1148, Files views T775, Task Manager T506, recovery copy T1155, folder names T1163 and partial copies T1170.
- Private documents T1082, full disk T1207, cross-disk moves T1297, Update All T1338, transfer windows T797 and replacement files T1428.

## Problems and bottlenecks

- Two copies moved 224 MiB in 22.889 seconds through a 10 MiB/s limit. The helper reported 178 MiB within 101 ms, then nothing for 19.78 seconds (T1471). The write path needs to report progress while the disk catches up.
- Stop was accepted in 0.117 ms but took 19.575 seconds to confirm. Both originals survived and the other copy finished correctly (T1478).
- A usage limit interrupted Apps at about 05:44 local time. The report and final build reviews were delayed.

## Next

Repeat the copy measurement with OS (T1474, T1482), show when Stop is still pending (T1480) and check the three pending changes together (T1624).
