# Swap with many idle apps: the measurement

`os/tools/idle-apps` (task T2780). How many apps stay open on a computer with 8 GB when most of them are left alone, and how long going back to one takes. For a TEST computer with test data: every swap area it makes is temporary and **not encrypted**.

## Running it

As root on the computer, with the person (`dev` unless `--person`) signed in at a Wayland session that is on the screen and not locked, and these Flatpaks installed for them: Chromium, Firefox, LibreOffice, mpv, GNOME Calculator. None of them may be running, and the computer should not be used meanwhile.

```sh
python3 -I idle-apps run                 # A to D, about 40 minutes at most
python3 -I idle-apps run --setups B,E,F --limit-s 600   # about 33 minutes at most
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
| E | B with a small pool: about 700 MiB, so that the disk carries the load |
| F | E, apps sent ahead as in C, and the browser's idle **pages** sent ahead too |

### Why E and F are as they are (Linux 7.4, `mm/zswap.c`, `mm/vmscan.c`)

Nothing writes zswap's entries out by age or on a timer. Three things do: the pool at its limit (every new page is then refused and goes to the disk itself, while a worker writes the oldest entries out, group by group, down to `accept_threshold_percent`); the shrinker, which runs only as much as memory is being reclaimed, gives every entry a second chance, holds back as many as were lately read from the disk, and scales what is left by the compression ratio (at 4 to 1, a quarter); and a group's `memory.zswap.max`. A group's `memory.zswap.writeback=0` only forbids it. So old pages go on steadily only from a pool that is full early (a `zswap.max` on every group would also do it, group by group): E sets `max_pool_percent` and leaves the shrinker on and the threshold at 90 %, since a lower one only lengthens the time in which new pages pass the pool by.

In F, `memory.reclaim` alone would not ask a page's age. The run reads the multi-generational LRU's generations of the browser's group (`/sys/kernel/debug/lru_gen_full`): a page still in an older one was not seen in use since the next was made. It reclaims, in 16 MiB steps and held back under pressure, only as much as lies in generations left alone for 90 s; the kernel takes the oldest first and checks each page's accessed bit again. A generation cannot be made from outside here: the file that could (`lru_gen`) does not open under the image's kernel lockdown. Instead, where the group is down to the two generations that are never evicted, any reclaim request makes the kernel age it, so the run asks for 1 MiB once the youngest is 45 s old. The kernel's own reclaim ages it too, sooner, once memory is short. `setup` records `lru_gen/enabled` and `min_ttl_ms` (on, and 0, on this image); `open` has the group's generations (`[age in s, MiB]`), `pages_sent_mib` and `agings_asked`; `stop` has `pages_why` if the generations could not be read, and then F sent no pages.

## One program at once (G to J)

For the memory guard (task T2841): swap as in E, the five apps and 30 pages open, then one program in `app.slice` that fills the memory. It is only traced; the guard watches and pauses nothing.

| Set-up | Fills at | Its pages |
| --- | --- | --- |
| G | 150 MiB/s | compress about four to one |
| H | 500 MiB/s | compress about four to one |
| I | 150 MiB/s | random |
| J | 500 MiB/s | random |
| K | 500 MiB/s | as H, to the true end; the run freezes it when room is under 1 GiB, holds 20 s and ends it |
| L | 500 MiB/s | as H, to the true end; nothing of ours acts |

In G to J the program's unit has `MemorySwapMax=8G`, **a cap of ours**: it stopped the swapping with swap still free, so those runs say nothing about swap running out (the table names a cap as such). K and L have no such cap and nothing of their own to stop at. Their rule looks once a second; `rule` in the table is the first look with room under 1 GiB, with the rate at which free swap was falling.

```sh
python3 -I idle-apps run --setups E,G,H,I,J --limit-s 600   # E beside them, for a normal day's figures
python3 -I idle-apps run --setups K,L --limit-s 300         # about 10 minutes
```

The program ends by the first of: the kernel or systemd-oomd; its unit's limits (7 GiB in memory, 130 s, and in G to J 8 GiB swapped); 14 GiB filled and 120 s past; the probe in the session silent for 10 s. The probe is a service in `session.slice` that every 100 ms reads 100 MiB it holds and takes and writes 8 MiB, and says how late it woke and how long that took. Every 0.5 s a `trace` record has the `full` totals of the system, `session.slice`, the compositor's group, `app.slice` and the person's slice, available memory, swap, the pool, disk writes and the probe. The table's second part has the worst share of 5 s and of 20 s for each, and when the two proposed rules would have fired. The run holds its own memory locked, so that it can end the program while memory is short.

**If SSH does not answer** during such a run: wait. The program's own limits, the kernel and the run's time limit end it, and the run then puts everything back. If nothing answers for five minutes, cut the computer's power: nothing this run changes is read at the next start (the swap file and the test profiles stay until `undo`), and the results, held in memory, are lost.

## What it changes, and the undo

Huge pages are reserved until about 7.8 GiB is left; zswap, three sysctls (swappiness, page-cluster, delay accounting), the swap areas and a swap file (`idle-apps-swap/` on the `@machine` subvolume, without copy-on-write) are set for each set-up; the memory guard is restarted so that it only watches; each app gets a test profile of its own (`idle-apps-test` in its data folder), made anew for each set-up; the person's `screen.json` says `lockAfter: never` for the run, since a locked screen is dark and draws no frames; the scopes of the five apps may have 32768 tasks instead of the image's 4096, which a browser with a process a page reaches at about 150 pages (a drop-in in the person's runtime folder, for the run alone). The swap file is 16 GiB, or 12, 8, 6 or 4 where the disk has less. The account service gives a signed-in person's folder all free room but a reserve, so the run asks it for the room as an update does (`room`): the folder shrinks by that much (its files are moved, not touched) and grows back as soon as the run's process ends, however it ends.

The state found is written to `/run/idle-apps/state.json` before the first change, and the undo runs as the service's `ExecStopPost=`, so also after an error, a kill or the run's time limit. Nothing is written that the next start reads: after a power cut only the swap file, the test profiles and the saved "no"s can be left, and `undo` removes the file and the answers (the next run the profiles).

An app that asks for the person's files or for notifications waits at its first start for the desktop's question, which nobody would answer. For an app of the five of which nothing is kept, the run saves a "no" (they need neither) and the undo forgets it. An app of which anything is kept (an answer, a chosen kind of link) is never written to and never forgotten; where that would still leave its start waiting, the run is refused before it changes anything. The undo forgets only what is still exactly as the run saved it. What was saved is noted on the disk, so that `undo` also finds it after a power cut. The one trace left is the answers' revision number, which only rises.

## The load

In each set-up, in this order: Firefox with three pages, LibreOffice with a generated report (about 40 pages) and sheet (8,000 rows), the calculator, mpv's empty window, Chromium, then one public page after another in Chromium, one renderer a page: long encyclopedia articles and documentation pages, the list fixed in the script. The pages opened earlier are left alone.

A set-up stops at the first of: memory pressure `full avg10` at 25 % or more; something ended by the kernel's killer or systemd-oomd; a fork refused by a limit on tasks (`task limit`, which says nothing about memory); an app gone; five pages in a row that do not load; its time limit; the end of the list. 25 %: healthy loads peaked at 14 to 21 % and thrashing ones at 32 to 37 % ([spec 32](../../specs/32-guarantees-base-system.md) section 2.2.2), and the guard itself calls 25 % short of memory when room is low too.

The memory guard pauses nothing in any set-up: it counts no swap on the disk as room, so in B to F it would pause at 1 GiB available whatever the swap holds, and a paused app cannot be brought to the front. Where it **would** have paused is recorded and in the table ("open when the guard would pause"): in A that is where today's computer stops.

## Reading the result

`/var/tmp/idle-apps/results.jsonl` (in memory: copy it before a restart) has one JSON object a line, `kind` first: `memory`, `setup`, `open` (after each opening), `back`, `guard`, `killed`, `not-loaded`, `stop`, `failed`. `table.txt` beside it has a column for each set-up.

- **back**: every tenth page, the oldest page not yet visited, the middle one and the newest. `front_ms`: from asking for the tab until two frames are drawn. `scroll_ms`: through up to 30 screens, `worst_frame_ms` its longest gap. `discarded`: the browser had thrown the page away. `failed`: no answer in time.
- **to front, oldest, up to N pages**: the set-ups compared at the same number of pages. The plain medians are over different numbers when set-ups stopped at different points.
- **written to the disk**: all writes of the computer's disks, the browser's own cache included. In B to F `pswpout` is writes to the swap file; in A it is writes to zram, which stays in memory.
- **on the disk alone**: slots of the swap area in use, less the pages held in zswap's pool. **written to the swap area** is what passed to the disk, written back or refused by a full pool; **read from the swap area** is what had to be read from it. `open` records have all three at each opening.
- **kswapd processor time**, **apps' system processor time**, and the **waiting** rows: the last are the kernel's delay accounting, summed over the threads of the apps' processes (those that ended are lost): in direct reclaim (compressing included), swapping in (from the pool, so decompressing, or from the disk), for a disk read (files too). Sums over threads are not the pressure's stall time; they say what it is made of. `kernel.task_delayacct` is on for the run.
- **stopped by time limit**: the set-up did not reach the computer's limit; its count says only how many were opened.

## What the figures do not say

- Memory held back with huge pages is not a smaller computer: the kernel's watermarks are those of the whole memory, programs read the whole amount in `/proc/meminfo`, and there are all the processors.
- zram keeps the size it has (16 GiB on a large computer; a computer with 8 GB would have about 7.8): `--zram-mib 8000` gives A that.
- Tabs of one browser are not apps: all of Chromium's pages are in one control group, which is busy while pages open, so C and D send ahead the other apps only, not the idle pages (F does).
- Going back is measured for browser pages only, since a script cannot bring another app's window to the front.
- Pages of the public web change from one day to the next: compare set-ups of one run.
- A person pauses, types and plays video; nothing here does.

## Results

30 and 31 December, a test PC (24 threads, 32 GB held to 7.8 GiB, NVMe). "Pages" are browser pages open at the stop, with five apps beside them.

| Run, set-up | Pages | Stopped by | Guard would pause at (apps and pages) | Memory full stall | On the disk alone | Back to the oldest page |
| --- | --- | --- | --- | --- | --- | --- |
| 1, A: zram | 139 | systemd-oomd (zram nearly full) | 132 | 18 s | none | 38 ms |
| 2, B: zswap, pool 30 % | 166 | pressure | 44 | 39 s | 0.6 GiB | 68 ms |
| 2, C: B, idle apps ahead | 161 | pressure | 59 | 34 s | 1.4 GiB | 73 ms |
| 2, D: C, page-cluster 3 | 152 | pressure | 58 | 30 s | 1.5 GiB | 76 ms |
| 3, B | 150 | pressure | 42 | 30 s | 0.7 GiB | 53 ms |
| 3, E: pool about 640 MiB | 236 | time limit, not memory | 44 | 50 s | 11.8 GiB | 186 ms (94 ms up to 150 pages) |
| 3, F: E, apps and pages ahead | 219 | pressure | 53 | 45 s | 11.6 GiB | 109 ms |

Run 1's B to D are left out: they ended at the apps' task limit, which says nothing about memory.

- **B to D measured compressed memory with a small overflow**, not swap on a disk: at B's stop in run 2 about 11 GiB were swapped, 10.4 of them still in the pool, 0.45 GiB written back and 1 MiB read from the disk.
- **E is where the disk carries the load.** It wrote 19 GiB to the swap area and read 6 GiB back in 10 minutes.
- **Nothing sent ahead earned its place** in these runs (C and D against B, F against E).

### What the waiting was made of

Seconds. The "threads" figures are summed over the threads of the apps, so they are not parts of the stall.

| Run 3 | B (397 s) | E (608 s) |
| --- | --- | --- |
| memory full stall | 30 | 50 |
| `kswapd` processor time | 51 | 94 |
| threads swapping in (mostly decompressing) | 7 | 8 |
| threads waiting for a disk read (files too) | 11 | 96 |
| threads in direct reclaim | 2 | 7 |

- **B** did not wait for the disk (4 MiB read from swap): its stall is compressing, in `kswapd`, and decompressing (4.3 GiB read back from the pool). About 6 s of its disk reads were files, before anything was swapped.
- **E's apps waited mostly for the disk**, but `kswapd` had as much processor work as that. Per second of run the stall of the two was about the same (7.5 and 8 %): E did not stall more, it went on for longer.
- **Pressure's `full` counts `kswapd`'s own work** when nothing else runs (a reclaiming thread is not a productive one, `kernel/sched/psi.c`), so on a computer with idle apps it can rise while nobody waits.

### What these results do not say

- One run of each set-up. B gave 166 and 150 pages in two runs, so differences of a tenth mean nothing.
- The swap areas were not encrypted. Encryption costs time on every read and write of the disk.
- A fast PC: 24 threads and a fast disk. A laptop will compress, decompress and read more slowly.
- Public web pages as they were that day, left idle by a script.
- A is from another run than E.
- E did not reach its limit, and nothing here says what comes after it. It had used 14.4 of its 16 GiB of swap: with a smaller swap area it would have stopped much sooner.

### One program filling the memory (G to L), and what the guard should look at

31 December, the same PC, swap as in E.

| Run | Pace | Ended by | System full stall, worst 20 s | Session's | Longest frame of the probe |
| --- | --- | --- | --- | --- | --- |
| E, 239 apps and pages, nothing wrong | | | 22 % | 1 % | 49 ms |
| G, H (compresses) | 150, 500 MiB/s | **our cap** `MemorySwapMax=8G`, then the kernel | 29, 37 % | 1, 2 % | 106, 263 ms |
| I, J (random) | 150, 500 MiB/s | **our cap**, then the kernel | 22, 35 % | 1, 4 % | 144, 267 ms |
| K | 500 MiB/s | the run, which froze it at room under 1 GiB (1 ms to frozen) | 40 % | 6 % | 132 ms |
| L | 500 MiB/s | `systemd-oomd`, 3.2 s after that rule would have acted, with 369 MiB of swap free | 43 % | 5 % | 140 ms |

- In K and L nothing but the program was ended.
- A stall does not tell a runaway from an ordinary day here, so the proposal for the memory guard is to look at room alone: [spec 32](../../specs/32-guarantees-base-system.md) section 2.2.3 (proposed, not decided), with its figures and what is not known.
- What these say no more than the runs above: one run each, unencrypted, a fast PC, a program of at most 500 MiB/s, and a probe that stands in for the desktop.

