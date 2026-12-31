# Going back to the version before, with newer databases

Agreed by the OS and apps coordinators, 2026-12-31 (T2919). The desktop's store and the kit's helper (`LiveDb.open`'s `steps`) are built; the rest is not.

A person can go back to the system they had, and its apps then meet files that newer ones wrote. So does a removed app update or a restored backup. The computer's own return after a failed start happens before anyone signs in ([D416](../../../decisions/D416-a-version-that-does-not-start-is-left.md)), so it meets none.

"The version before" is not always one image older: who did not update for a while goes from 34 to 37 and back to 34. The released images and what each pins are listed in [`os/released-images`](../../../os/released-images): 34 has the apps and desktop of `c7b8a5e273`, 35 of `c21330eeac`. 36 will have the desktop's 85th version (`c17a633701`), which changes no version number. Going back from 35 or later to 34 changes one thing: Files refuses. Nothing is erased.

## Today's files

| File | Version, image 34 → 35, 36 | The version before meets a newer one | Seen and lost |
| --- | --- | --- | --- |
| Files `windows.sqlite` (windows, transfers) | 7 → 8 | Refuses; ignores the copy kept beside it | "Files Needs an Update", no browsing. Nothing lost |
| Files thumbnails | none | A cache, works without it | Nothing |
| Settings, Task Manager `windows.sqlite` | 1 | Leaves it, starts with defaults | Default page and size. Nothing lost |
| `desktop.db` | 1 | Leaves it, works in memory | Default dock; changes forgotten at restart; only the log says so |
| `notices.db` | 1 | The same | Earlier notices missing |
| Notes (not in an image) | 3 | Refuses | "Update Notes to open it" |
| App Store and its catalog reader (in images 34 and 35) | none | A cache | Nothing: it can be built again |

Not looked at: files other than SQLite, system services' state, the web engine's profile.

## The rule

1. **`user_version` is the number of the last change that locks older versions out.** It never goes down.
2. **A change that only adds keeps the number.** The steps a file has had are noted in a table of the kit's, `kit_steps`. A file without it has had those up to its number. A step also looks at what is there, and adds only what is missing.
A table that was there before `kit_steps` (Notes' places) works too: its step finds it and notes itself.
3. **An app gives the highest step it understands as `newestVersion`, and as `shapeVersion` the last locking step that it writes.** Today's `LiveDb.open` then opens and refuses as it should. An image that only understands a later shape leaves `shapeVersion` where it was, so that opening an older, compatible file cannot replace a kept copy.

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

## A change that does lock out: two halves

- **"Understands"** reads and writes whichever shape the file has, and never converts.
- **"Converts"** changes the file and raises the number. An image with the first half can still open it, and writes the new shape.

The second half waits until **the last three released images** have the first. Someone further behind meets a refusal. That is what the words and the copy are for.

## Where refusing stays right

- **A person's data** (Notes, Mail, Files' transfers): refuse and change nothing. In all languages, with `<Tr>`:
  - "Saved by a Newer Version"
  - "This version of Notes is older than the one that saved your notes. Nothing was erased. If you went back to an earlier version of the system, they are there again after you update."
  - With a copy: "You can look at the copy saved on 30 December. What you did since is not in it." *Look at the Copy*, *Quit*. The date is noted inside the copy when it is made; a file's own date cannot be trusted.
- **The copy is read only and never resumes a transfer.** Files' copy holds requests that must not run again.
- **Files** also offers its temporary window (there today for a full disk), so files can be reached.
- **Window state** (`openState`): defaults, no words, write nothing.
- **Caches:** start empty.
- **The desktop:** say once that the arrangement is from a newer version.

## A window that only refuses

Going back and forward must not cost the windows that were open. Measured (`restore.refused`): a version that answered the desktop's `restore` with `false` was given `a` and `b`; the desktop gave both up as it heard the answer and kept the refusing window, which has no name. The next start was given nothing.

- **An app says it by answering `restore` with `false`.** Files of images 34 and 35 does.
- **The framework keeps what it was told** in the app's `data` folder, and asks the app for those windows again at a later start: for 30 days from the first refusal, 64 at most. An app's own rows decide what opens, so a window the person closed does not come back.
- **Not in the desktop's record:** a desktop that reads a field it does not know sets the whole record aside, and going back is when an older one reads it.
- **It needs this framework on both sides.** Images 34 and 35 cannot say it, and their desktop hears only "none of these", which is also what an app says whose windows are gone.
- **For the row already lost from 35 back and forward:** it is in Files' database, and the desktop still knows its place by its name. A later Files can open the window used last (`last_active_window`) under its old `id` when it is opened and the desktop asked for none. It cannot tell this from a sign-out without reopening, so it is Apps' choice.

## When a copy is made

Only before a locking change (lead-coordinator, 2026-12-31; in [D282's record](../../../decisions/D282-an-app-keeps-its-last-database-before-a-change.md)).

**The kept copy is replaced only once the change has gone through.** Today `LiveDb.open` replaces it before the app's migration runs, so a migration that fails has already lost the good one (measured by apps, T2920). The helper makes the new copy under another name, and puts it in the old one's place after the step has committed.

## The check

In CI, for each database: the code of **every image in `os/released-images`** (`git show <commit>:<path>`, at the pin of the desktop or the apps) and today's. Old makes a file, new writes, old writes, new opens. An addition must pass them all: it fails if the number went down, a statement fails, the old one refuses though the number stayed, or a value it did not know is gone. A locking change must have its "understands" half in the last three. What a value means it cannot judge: the author adds that case.

It needs no image, only Node. The trial's database work took 39 ms for one pair; with fetching the old commits I expect about a minute (not measured). It needs each app's database code to load without a window.

## Cost, and what comes before what

What an older version does is fixed when its image is built, so each piece is one image ahead of the change that needs it.

| Piece | Who | Needed |
| --- | --- | --- |
| Desktop reads named columns, keeps unknown ones | Kit | An image before the first new desktop column |
| Settings and Task Manager keep unknown columns | Apps | Before their first new column |
| `kit_steps` and the helper | Kit | Before the next change of any database |
| The check | Kit; OS keeps `os/released-images` | Before the image after that change |
| The words, the read-only copy, Files' window | Kit and Apps | An image before the first locking change, and before daily use with real data |

## For the owner

After going back, is it enough to **look** at the older copy of your notes, or must you be able to **work** in it? D282 says you choose which one you work in. We propose looking first: working in it gives two sets of notes that are never joined.
