# Going back to the version before, with newer databases

A proposal for the OS and apps coordinators (T2919). Not built.

A person can go back to the system they had, and its apps then meet files that newer ones wrote. So does a removed app update or a restored backup. The computer's own return after a failed start happens before anyone signs in ([D416](../../../decisions/D416-a-version-that-does-not-start-is-left.md)), so it meets none.

Images 35 and 36 build their apps from one commit. Going back from 35 to 34 changes one thing: Files refuses. Nothing is erased.

## Today's files

| File | Version, image 34 → 35, 36 | The version before meets a newer one | Seen and lost |
| --- | --- | --- | --- |
| Files `windows.sqlite` (windows, transfers) | 7 → 8 | Refuses; ignores the copy kept beside it | "Files Needs an Update", no browsing. Nothing lost |
| Files thumbnails | none | A cache, works without it | Nothing |
| Settings, Task Manager `windows.sqlite` | 1 | Leaves it, starts with defaults | Default page and size. Nothing lost |
| `desktop.db` | 1 | Leaves it, works in memory | Default dock; changes forgotten at restart; only the log says so |
| `notices.db` | 1 | The same | Earlier notices missing |
| Notes (not in an image) | 3 | Refuses | "Update Notes to open it" |
| App Store catalog (app not part of the image) | none | A cache | Nothing |

Not looked at: files other than SQLite, system services' state, the web engine's profile.

## The rule

1. **`user_version` is the number of the last change that locks older versions out.** It never goes down.
2. **A change that only adds keeps the number.** The steps a file has had are noted in a table of the kit's, `kit_steps`. A file without it has had those up to its number. A step also looks at what is there, and adds only what is missing.
3. **An app gives its highest step as `newestVersion` and its last locking step as `shapeVersion`.** Today's `LiveDb.open` then opens, refuses and copies as it should.

Images 34 to 36 decide by the number alone (too high, or not equal to their own), `rowsAtStart` included. A number that stays passes. **Passing is not working:**

- **Their desktop cannot read an added column.** It reads `SELECT *` into a table of its own shape. Tried with its `store.ts`: the file was left as it was, and none of it was shown. **Only a new table is safe in `desktop.db` and `notices.db` there.**
- **Their migrations trust the number.** Files 35 adds `run_id` whenever it reads 7. An 8 written back to 7 made it fail with "duplicate column". The rule starts with the next change; Files stays at 8.

## What "only adds" means

The test is not the SQL. **Run the older version on the newer file, then the newer one again.** All four must be yes:

1. Does every statement of the older one still succeed?
2. Does it leave alone what it does not know?
3. Is what it shows still true?
4. Is what it leaves behind true for the newer one?

| Change | Safe? |
| --- | --- |
| A new table | If nothing in it must follow rows the older one changes. A table pointing at `open_windows` left Files 35 unable to delete a window |
| A new column with a default | Only if the default is true for the older one's rows, and ignoring it shows nothing false. Files 7 → 8 fails: 34 offers a window that 35 closed |
| A column, where rows are written with `INSERT OR REPLACE` | No: it falls back to the default. Settings, Task Manager and the desktop write so; `ON CONFLICT DO UPDATE` keeps it |
| A column, where `INSERT` names no columns (App Store) or the reader takes `SELECT *` (desktop) | No |
| A new value in an old column | Only if the older one passes over it. Task Manager shows its default and saves over an unknown sort |
| A trigger | It runs inside the older one's writes: good to repair (Files' `forget_selection`), never to refuse |
| An index | Yes, unless unique |
| A new `CHECK`, `NOT NULL` without default, or `STRICT` | No |
| Data the app derives and keeps (a search index) | Only if a trigger keeps it or the newer one rebuilds it |

Nothing may need a newer SQLite than the version before has.

## A change that does lock out: two images

- **Image N** knows both shapes. It reads and writes whichever the file has, and never converts.
- **Image N+1** converts and raises the number. Back on N, the file opens, and N writes the new shape.

The kit's step has two parts, "understands" and "converts", shipped apart. A person who skips N and then goes back meets a refusal. That is what the copy and the words are for.

## Where refusing stays right

- **A person's data** (Notes, Mail, Files' transfers): refuse and change nothing. In all languages, with `<Tr>`:
  - "Saved by a Newer Version"
  - "This version of Notes is older than the one that saved your notes. Nothing was erased. If you went back to an earlier version of the system, they are there again after you update."
  - With a copy: "You can look at the copy saved on 30 December. What you did since is not in it." *Look at the Copy*, *Quit*.
- **The copy is read only.** Files' copy holds transfer requests that must not run again.
- **Files** also offers its temporary window (there today for a full disk), so files can be reached.
- **Window state** (`openState`): defaults, no words, write nothing.
- **Caches:** start empty.
- **The desktop:** say once that the arrangement is from a newer version.

## When a copy is made

Only before a locking change (lead-coordinator, 2026-12-31). Proposed line for D282's record: *"An addition that works in both directions, with the version unchanged, makes no copy and replaces none."*

## The check

In CI, for each database: the code of the **last released image** (`git show <commit>:<path>`) and today's. Old makes a file, new writes, old writes, new opens. It fails if the number went down, a statement fails, the old one refuses though the number stayed, or a value it did not know is gone. What a value means it cannot judge: the author adds that case.

It needs no image, only Node. The trial's database work took 39 ms; with fetching the old commit I expect under a minute (not measured). It needs the OS to record the released image's commit in a tracked file, and each app's database code to load without a window.

## Cost, and what comes before what

What an older version does is fixed when its image is built, so each piece is one image ahead of the change that needs it. The times are guesses.

| Piece | Who, how long | Needed |
| --- | --- | --- |
| Desktop reads named columns, keeps unknown ones | Kit, hours | An image before the first new desktop column |
| Settings and Task Manager keep unknown columns | Apps, hours | Before their first new column |
| `kit_steps` and the helper | Kit, two days | Before the next change of any database |
| The check | Kit, a day; OS records the commit | Before the image after that change |
| The words, the read-only copy, Files' window | Kit and Apps, three days | An image before the first locking change, and before daily use with real data |

## For the owner

After going back, is it enough to **look** at the older copy of your notes, or must you be able to **work** in it? D282 says you choose which one you work in. We propose looking first: working in it gives two sets of notes that are never joined.
