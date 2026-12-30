# Swap with many idle apps: the measurement

`os/tools/idle-apps` (task T2780). How many apps stay open on a computer with 8 GB when most of them are left alone, and how long going back to one takes. For a TEST computer with test data: every swap area it makes is temporary and **not encrypted**.

## Running it

As root on the computer, with the person (`dev` unless `--person`) signed in at a Wayland session that is on the screen and not locked, and these Flatpaks installed for them: Chromium, Firefox, LibreOffice, mpv, GNOME Calculator. None of them may be running, and the computer should not be used meanwhile.

```sh
python3 -I idle-apps run                 # all four set-ups, about 40 minutes at most
python3 -I idle-apps run --setups C      # one alone
python3 -I idle-apps follow              # after a lost connection
python3 -I idle-apps undo                # only if a run says it did not put everything back
```

The work runs in a service of the system (`idle-apps.service`), not in the SSH session. Ctrl-C stops it and puts everything back; a lost connection leaves it to end by itself.

| Set-up | |
| --- | --- |
| A | As the computer is: zram (zstd) alone, swappiness 100, page-cluster 0 |
| B | zswap (zstd, shrinker on, pool 30 % of the memory left) in front of a swap file on the btrfs disk; zram off |
| C | B, and apps that have used under 1 % of a processor for 90 s are sent to the disk ahead (`memory.reclaim` of their group, 64 MiB steps, `swappiness=max`, held back under pressure) |
| D | C with page-cluster 3 |

## What it changes, and the undo

Huge pages are reserved until about 7.8 GiB is left; zswap, the two sysctls, the swap areas and a swap file (`idle-apps-swap/` on the `@machine` subvolume, without copy-on-write) are set for each set-up; the memory guard is restarted so that it only watches; each app gets a test profile of its own (`idle-apps-test` in its data folder), made anew for each set-up; the person's `screen.json` says `lockAfter: never` for the run, since a locked screen is dark and draws no frames; the scopes of the five apps may have 32768 tasks instead of the image's 4096, which a browser with a process a page reaches at about 150 pages (a drop-in in the person's runtime folder, for the run alone). The swap file is 16 GiB, or 12, 8, 6 or 4 where the disk has less. The account service gives a signed-in person's folder all free room but a reserve, so the run asks it for the room as an update does (`room`): the folder shrinks by that much (its files are moved, not touched) and grows back as soon as the run's process ends, however it ends.

The state found is written to `/run/idle-apps/state.json` before the first change, and the undo runs as the service's `ExecStopPost=`, so also after an error, a kill or the run's time limit. Nothing is written that the next start reads: after a power cut only the swap file, the test profiles and the saved "no"s can be left, and `undo` removes the file and the answers (the next run the profiles).

An app that asks for the person's files or for notifications waits at its first start for the desktop's question, which nobody would answer. For an app of the five of which nothing is kept, the run saves a "no" (they need neither) and the undo forgets it. An app of which anything is kept (an answer, a chosen kind of link) is never written to and never forgotten; where that would still leave its start waiting, the run is refused before it changes anything. The undo forgets only what is still exactly as the run saved it. What was saved is noted on the disk, so that `undo` also finds it after a power cut. The one trace left is the answers' revision number, which only rises.

## The load

In each set-up, in this order: Firefox with three pages, LibreOffice with a generated report (about 40 pages) and sheet (8,000 rows), the calculator, mpv's empty window, Chromium, then one public page after another in Chromium, one renderer a page: long encyclopedia articles and documentation pages, the list fixed in the script. The pages opened earlier are left alone.

A set-up stops at the first of: memory pressure `full avg10` at 25 % or more; something ended by the kernel's killer or systemd-oomd; a fork refused by a limit on tasks (`task limit`, which says nothing about memory); an app gone; five pages in a row that do not load; its time limit; the end of the list. 25 %: healthy loads peaked at 14 to 21 % and thrashing ones at 32 to 37 % ([spec 32](../../specs/32-guarantees-base-system.md) section 2.2.2), and the guard itself calls 25 % short of memory when room is low too.

The memory guard pauses nothing in any set-up: it counts no swap on the disk as room, so in B to D it would pause at 1 GiB available whatever the swap holds, and a paused app cannot be brought to the front. Where it **would** have paused is recorded and in the table ("open when the guard would pause"): in A that is where today's computer stops.

## Reading the result

`/var/tmp/idle-apps/results.jsonl` (in memory: copy it before a restart) has one JSON object a line, `kind` first: `memory`, `setup`, `open` (after each opening), `back`, `guard`, `killed`, `not-loaded`, `stop`, `failed`. `table.txt` beside it has a column for each set-up.

- **back**: every tenth page, the oldest page not yet visited, the middle one and the newest. `front_ms`: from asking for the tab until two frames are drawn. `scroll_ms`: through up to 30 screens, `worst_frame_ms` its longest gap. `discarded`: the browser had thrown the page away. `failed`: no answer in time.
- **to front, oldest, up to N pages**: the set-ups compared at the same number of pages. The plain medians are over different numbers when set-ups stopped at different points.
- **written to the disk**: all writes of the computer's disks, the browser's own cache included. In B to D `pswpout` is writes to the swap file; in A it is writes to zram, which stays in memory.
- **stopped by time limit**: the set-up did not reach the computer's limit; its count says only how many were opened.

## What the figures do not say

- Memory held back with huge pages is not a smaller computer: the kernel's watermarks are those of the whole memory, programs read the whole amount in `/proc/meminfo`, and there are all the processors.
- zram keeps the size it has (16 GiB on a large computer; a computer with 8 GB would have about 7.8): `--zram-mib 8000` gives A that.
- Tabs of one browser are not apps: all of Chromium's pages are in one control group, which is busy while pages open, so C and D send ahead the other apps only, not the idle pages.
- Going back is measured for browser pages only, since a script cannot bring another app's window to the front.
- Pages of the public web change from one day to the next: compare set-ups of one run.
- A person pauses, types and plays video; nothing here does.
