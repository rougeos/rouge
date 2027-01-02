# The desktop's one database (T1864)

**State: built are** the package, the notices, what a person sets for the dock and the first live value, the sound output; the other values are not moved. [D258](../../../decisions/D258-the-desktop-draws-from-one-database.md) decides that the desktop's program draws from one database in memory, with two files behind it, and that the compositor stays outside. This page says what is in it.

## How it works

- `@rouge-kit/shell-db` (`desktop/apps/shell-db`) makes the database in memory when the first part gives it its tables, before that part's first query. Importing a part starts nothing.
- It is the one place in the desktop's process that calls `setDb`: `isForGood` has any other call refused.
- A part that gives its tables later makes no query of another run again.
- A table is behind one file, or behind none. A change goes to memory first, then the rows that changed go to their file. A write that fails ends nothing and is tried again. A broken file is put aside, never deleted, and a new one made. A full disk leaves what is on it. A file that another process holds (a desktop started a second time by hand) is never moved: the second runs from memory.
- A sound file whose tables cannot be made or read (a column that the program does not know, say) is left as it is, for **every** part that has a table in it, the first or a later one: what it would hold is in memory, one line says so, and each part has its store all the same. Each file is opened, written and put aside by itself.
- One writer a table. A change that must appear at once is made `together`: told once, and undone as a whole where it throws. Across the two files it is two writes, which a crash can part.
- `rowsAtStart` reads one table's rows straight from the file, before the file is opened for good, in a few milliseconds and with nothing changed in it. It is only for what the program's first commit needs: the space a surface keeps from the windows (the dock's size, T2434). Where the file cannot be read at once it says so, and the part waits for its store.
- Table names are one space, for all parts and both files.

## The files

| File | What is in it | Backed up |
| --- | --- | --- |
| `~/config/cache/desktop/notices.db` | what the notices say and what goes with it, as today | no |
| `~/config/desktop/desktop.db` | what a person arranged: dock pins, the Control Center's layout, the launcher's history | yes, with history |
| none | every copy of a live value | no |

The second file is there for the dock (T780). The Control Center's layout and the launcher's history are not built.

## The tables now

| Table | Columns | Writer | File |
| --- | --- | --- | --- |
| `notices` | `id`, `kind`, `app`, `appKey`, `title`, `body`, `actions`, `picture`, `data`, `posted`, `isSeen` | the notices' rules | notices |
| `told` | `id`, `value` | the notices' rules | notices |
| `settings` | `id`, `value` (Do Not Disturb) | the notices' rules | notices |
| `dockApps` | `id` (an app kept in the dock), `position` | the dock (`tables.ts`) | desktop |
| `dockSettings` | `id`, `value` (`size` in points; `isHiding`; `isArranged`: the person has changed which apps are kept, and until then `dockApps` is empty and the first ones are the program's) | the dock | desktop |
| `soundOutput` | `id`, `kind` (what `useSystemValue` would say), `isPresent`, `name`, `volume`, `isMuted` | `useSoundOutput.ts` | none |

The file that people have today is read as it is: nothing in it changes.

## A table's new version

A file has **one version**, SQLite's `user_version`, and the package keeps the number that this program knows beside the file's path. Today each is 1.

- A file of a newer version is left byte for byte, what it would hold is in memory, and the log says so once. This is so from the first day: a system rolled back must not harm what the newer one wrote.
- **A column more needs no new version** (T2919, [going back](databases-going-back.md)). The store reads and writes by the columns it knows, so an unknown one keeps its value. A known column that the file lacks is added to it, so it has a default or may be empty; otherwise the file is left and the log says why. The same goes for an unknown column that a row cannot be added without. The desktop of images 34 to 36 does not read a column it does not know, so the first new column waits for an image with this store to be behind it.
- **A change that an older version cannot read raises the file's version**, in two images, with the statement that brings an older file up to it.
- A new table needs no new version: it is made where it is missing, and an older program does not look at it.
- Where several parts share a file, each table also records how far it has been brought, so that one part's statements do not depend on another's being there.

T2072 takes it for `notices` (`ALTER TABLE notices ADD COLUMN …`, the file to version 2). The code for the statements comes with that first use; today a file of a version that is neither known nor newer is put aside.

## The live values

The system's service stays the source of truth. A change is a request to it (`useSystemWrite`), and the table shows what comes back. One writer follows the value and writes its table.

A table of one value has its row from before the first read on, and `kind` says which it is: **not known** (`unknown`), no service to ask (`noService`), or a `value`, where `isPresent = 0` says there is **none** (no output, no battery). No reader makes a value of its own from a missing row. A list has a one-row table beside it, written with it, so that an empty list is told apart from one not known. When a helper ends, its value is not known again, and the row says so.

| Value | Read today by | In? |
| --- | --- | --- |
| Sound output | column, volume bar, the bar's middle, the levels | **in** |
| Battery (power service) | column, tile, notices | later: see below |
| Battery (kernel files) | the bar | later: see below |
| Appearance settings | the tiles, column, levels | later; the settings file stays the truth |
| Display brightness | its bar | later |
| Installed apps (names, icons) | launcher, bar, Keep Awake, notices | later |
| What plays | the bar | later (its picture stays a file, not a row) |
| Focused app | the bar | no: it is private; memory only, and no table |
| Desktops | the dots | later |
| What keeps the screen on | its tile | later, memory only |
| Running apps and their ends | the start of last session's apps, notices | no: no part draws it, and an end is an event. With the dock |
| Storage report, session messages | notices | no: read into a notice, which is what is kept |
| Screen locked | notices, levels | no: it must never be late (D258) |
| Caps Lock | the bar's middle | no: one reader, which shows a change |
| Keys, launcher opening, apps to start | several | no: events, not state |
| Sound levels (20 a second), the edge's movement, pictures | bar, column | no: they move too fast or are large |
| The time | the clock | no |

**The battery has two readers.** The bar reads the kernel's files (`/sys/class/power_supply`), once a minute; the tile, the column and the notices ask the power service. Without that service the bar still shows the battery, and the column has no tile and no notice comes. One writer comes with the battery's own step, which decides between them.

## What the first live value costs

The sound output through the database, against the same program reading the helper directly. One hosted arm64 runner, headless, a stand-in for the helper that says a new volume every 300 ms; the two "main" columns are the same program measured twice (run gh-52171768721).

| | main | main again | through the database |
| --- | --- | --- | --- |
| Helper's line to commit, median / 95th, ms | 1.21 / 1.82 | 1.20 / 1.82 | 1.37 / 2.12 |
| The same, worst, ms (392, 392, 400 changes) | 2.12 | 2.89 | **5.08** |
| Start to the first shown frame, median, ms (40 starts) | 2574 | 2591 | 2568 |
| Resident memory, median, MB | 411.9 | 412.2 | 412.4 |

- **The first change of the volume after the program starts costs about 2 ms more**: 3.84 ms in the middle and 4.75 at worst over 12 starts, against 1.86 to 1.91 and 3.64 on main. Every later change costs about 0.2 ms more, and **one in about 300 costs 3 ms more**: 5.07 ms against 2.15 at worst on main (run gh-52180700339). Taking the path once after the first frame did not help, so it is not done.
- To the shown frame the medians are 27 to 30 ms in all three. The headless compositor's own timing spreads this figure up to 1.6 s on main itself, so it cannot tell 1 ms apart.
- Not measured: a real key, sound service or screen, and x86_64.

This is accepted: both figures are less than the 8.3 ms of one frame at 120 a second, and nothing moves while the volume changes.

## Never written

- What a notice says is in no log line, no backup and no temporary file.
- The focused app and the running apps are in memory only. The launcher's history is a record of what a person uses as well; D258 puts it in the backed-up file, and it is for the piece that builds it to say what it holds.

## Open

- The bar's battery moving to the power service changes what a machine without that service shows. Decided when the battery moves.
