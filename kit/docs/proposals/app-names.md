# An app's name in the menu bar, from what it installed (T613, step 2)

**State: built** (T613, 2026-12-23). How it works now is in
[desktop/system/README.md](../../../desktop/system/README.md), "`apps`".

The kit coordinator accepted it as the direction on 2026-12-23, with the rulings of section 8.
Section 10 says what was built otherwise than written here, and gives the numbers section 9 asks for.
Step 1 of T613 named every app the image ships in the bar's own table
(`desktop/apps/shell-menubar/src/focusedAppName.tsx`). This note is how the table goes.

**How claims are marked.**
- **(R)** read in our files at the commit this was written on.
- **(D)** another project's public documentation or behaviour, as I know it; not re-read for this.
- **(C)** conjecture: a design not tried, or an estimate.

## 1. In short

- **What is read:** for an app of ours, its installed declaration (`kit.name`); for any other
  app, its desktop entry's `Name`, in the session's language. An app is found by its id: the
  entry named `<id>.desktop`, then an entry whose `StartupWMClass` is the id.
- **Who reads it:** the system helper, in a new family, `apps`. Its one value is the map of every
  installed app's id to its name. The bar looks the focused window's id up in it, with no round
  trip at a focus change.
- **When:** once when the family starts, then again for each file that changes in the folders it
  watches. An app installed or removed while the session runs shows its name, or stops showing it,
  within the helper's bound (100 ms).
- **While it is not known:** no name for the first second at most, then the id as the window gave
  it, as today. An id with no entry also shows that id.
- **A client that lies about its id** can borrow the name of any installed app, as it can today
  with the table. It can make the bar show any text through an id with no entry, as it can today.
  What is new is who may write a name. An id that the image names takes the image's name, so
  nothing written in the person's folders can rename one of ours.
- **How long:** the helper cleans a name as the compositor cleans an id (feed.rs) and cuts it at
  64 characters. The bar truncates it in its place, which gives way first when room is short.

## 2. What is read

### 2.1 Our apps: the installed declaration

Each app of ours is a folder directly under `/usr/lib/rouge/apps`, holding its `package.json`
**(R)** (`os/docs/apps.md`, "The element"). Its `kit` section has the `id` and the `name`
(`"Files"`). The helper reads every `/usr/lib/rouge/apps/*/package.json` and takes `kit.id` to
`kit.name`. A declaration without a `kit.name` is skipped: its entry, if any, is read instead.

Why the declaration as well as desktop entries:
- Only Files installs a desktop entry today (`/usr/share/applications/com.rougeos.Files.desktop`,
  written from the same declaration, `Name=` its `kit.name` **(R)**, `service-files.mjs`).
- Tasks, the demo, the Messages prototype and the development strip are installed by
  `os/elements/kit/play.bst` as their declaration and bundle only, with no entry **(R)**.
- For Files, the two say the same thing.

Our names are one string today. A declaration has no localized name, and `service-files` writes
no `Name[ll]=`. Localized names for our apps belong to the declaration (section 8, first
question). Until they exist, the bar shows `kit.name` in every language.

### 2.2 Any other app: its desktop entry

These rules follow the Desktop Entry Specification and the XDG Base Directory Specification
**(D)**:

- **The folders,** in the specification's order: `$XDG_DATA_HOME/applications`
  (`~/.local/share/applications`), then `applications` under each folder of `$XDG_DATA_DIRS`.
  Flatpak puts its two export folders in `XDG_DATA_DIRS`, the system's
  (`/var/lib/flatpak/exports/share`) and the person's
  (`~/.local/share/flatpak/exports/share`) **(D)**. Section 5.2 changes this order for the ids
  that the image names.
- **The match:** a window's app id is meant to be its desktop file id, the file's name without
  `.desktop`, with `/` turned to `-` for an entry in a subfolder **(D)**. The helper therefore
  looks for `<id>.desktop` first. Many apps from before Wayland set an id that is not their
  file's name, Electron apps among them. For those, the second match is an entry whose
  `StartupWMClass` equals the id. If several entries match that way, the first in folder order
  wins.
- **The entries:**
  - only `Type=Application`;
  - `Hidden=true` means removed, so the entry is skipped and a later folder's entry for the same
    id counts;
  - `NoDisplay=true` still names its app, because the window is there.
- **The key:** `Name`, in the session's language, matched as the specification says from
  `LC_MESSAGES`, then `LANG`: `Name[ll_CC@mod]`, `Name[ll_CC]`, `Name[ll@mod]`, `Name[ll]`, then
  `Name`. The escapes (`\s`, `\n`, `\t`, `\r`, `\\`) are read. `GenericName` and other keys are
  never shown.

## 3. Who reads it, and when

**The reader is the system helper,** `desktop/system/helper`, with a family `apps` beside `power`,
`sound` and `player` **(R)**. The bar reads its value as `useSystemValue(apps.names)` in a
controller of its own.

Why the helper and not the bar's own TypeScript, which already reads the battery's files:
- parsing files that any installer or any process of the person may write stays out of the
  bar's process, so a fault there cannot take the bar down;
- Settings, the strip's opener and Files' "open with" will want the same names, and icons after
  them, from one reader;
- the helper already waits on its sources with no wakeup at rest **(R)**; a watch of the folders
  with inotify keeps that **(C)**. The helper has no inotify today, so this is a new dependency
  or a small binding of its own.

**The value** is `{ names: Record<id, name> }` for every installed app, plus the state every
family has (unknown, unavailable, present).

Why a map and not a source per id:
- a source per id would be a new shape in `@rouge-kit/system`, which today has sources with no
  argument **(R)**;
- it would also cost a round trip at each focus change, so the name would arrive a moment after
  the window took the focus.

Size of the map:
- a desktop with a few hundred apps gives a map of about 20 KB **(C)**;
- the helper caps it at 1,000 apps, ids of at most 255 characters (the feed's cut is 512
  **(R)**, but a desktop file id longer than 255 bytes cannot be a file's name), and names of 64
  characters;
- so the largest line is under 400 KB, and it is sent only when something changes.

**When it is read:**
- the first subscriber starts the family, which scans every folder;
- then inotify watches each folder for files created, written, moved or deleted, and re-reads
  only those files (built otherwise: section 10);
- changes in one bound (100 ms) are coalesced into one new map;
- a folder that does not exist yet (the person's before their first install) is watched from its
  nearest parent, and scanned once it appears;
- a change to the session's language restarts the family **(C)**.

Cost: a first scan of a few hundred small files takes a few milliseconds **(C, to measure)**,
and at rest nothing runs.

## 4. What is shown while it is not known

| Case | The bar shows |
| --- | --- |
| The helper has not answered yet (the bar's first moments) | no name, for 1 s at most |
| That second has passed, or the helper is absent or failed | the id, as the window gave it (today's form) |
| The map has no entry for the id | the id, as the window gave it |
| The map has a name for the id | the name |
| An app installed while its window is in front | the id, then the name when the map changes, in place with no animation |

**The whole id when there is no name** (the coordinator's ruling, section 8). The alternative was
to show its last part (`Files` for `org.example.Files`). It is prettier, but it would make any
client's `x.y.Files` read exactly like our Files, and an id is at least true.

## 5. What a client that lies about its app id can make the bar show

### 5.1 What does not change

- **The id is the window's claim** **(R)** (feed.rs): any client may set any app id, and the
  compositor sends it cleaned and cut.
- **A client may borrow a name.** A window that claims `com.rougeos.Files` reads "Files" in the
  bar, as it does today with the table. It can borrow the name of any installed app the same way.
- **A client may show any text.** An id with no entry is shown as given, which is any text of up
  to 512 characters with the controls taken out **(R)**.
- **So the name is a hint and never an identity,** as today. Nothing is decided from it: no
  permission, no action, no trust, nothing remembered under it. A prompt that has to say who is
  asking takes the name from what the system knows of the caller (spec 32's caller check), never
  from the window's id.

### 5.2 What is new: who may write a name

- **The risk.** Any process that runs as the person can write a desktop entry in
  `~/.local/share/applications`. By the specification's order that folder comes first, so such a
  process could rename one of ours, for example making a window of Files read "Bank".
- **The rule proposed.** An id that the image names takes the image's name, and nothing else's.
  The image's names are those in our declarations under `/usr/lib/rouge/apps` and the entries in
  `/usr/share/applications`. The person's folder and Flatpak's two export folders may name only
  ids that the image does not.
- **What a process of the person can still do** is name an id of its own, for example
  `org.example.Bank`, and set that id on its window. That is no more than the id itself already
  allows today, so it is no new power.
- **Flatpak.** It exports only files named after the app's own id **(D)**, so an app from the
  store can name only its own id.

### 5.3 What would make it stronger (not in this step)

**Built since (T2065).** The feed gives a sandboxed window's app id as its sandbox gave it, in place of
the window's claim. What sections 5.1 and 5.2 say of a window's claim holds for programs in no sandbox.

The compositor could know which Flatpak app a connection belongs to through
`wp_security_context_v1`, set by Flatpak for every sandboxed app **(D)**. Our compositor does not
offer it today **(R)** (`desktop/docs/proposals/other-toolkits-size.md`).

With it, the feed could carry the sandbox's own id beside the window's claim. The bar would then
show the name of the app the window really belongs to, and a sandboxed window could no longer
borrow another app's name. A process outside a sandbox runs as the person and could do anything
the person can, so for those the name stays a hint.

When the compositor does learn a sandboxed client's id, the bar takes that id over the one the
window claims (the coordinator's ruling, section 8). Until then the rule of section 5.2 stands.

### 5.4 The text itself

- The helper cleans every name as the compositor cleans an id: control characters, the line and
  paragraph separators and the explicit bidirectional controls are taken out **(R)** (feed.rs,
  `clean`). Then the name is cut.
- The bar draws the name as it draws the id today: in a text element of its own, laid out alone,
  so it cannot reorder its neighbours, and clipped, so a pile of combining marks stays inside its
  box **(R)**.
- An empty name, or one that is empty once cleaned, counts as no name.

## 6. How long a name may be

- **The helper's cut** is 64 characters, by character as the feed cuts, so it can end inside a
  cluster as the feed's can. It is a bound on what is sent, not a look. The longest names in
  common entries are around 40 characters **(C)**, so 64 leaves room.
- **The bar** truncates the name in its place, as it does the id today (`truncate`). That place,
  the bar's start, gives way first when the bar is short of room: the name is cut and the status
  is not **(R)** (`topBar.tsx`).
- At the bar's 12 pt semibold, 64 characters are about 450 pt **(C)**, so a long name can take a
  third of a laptop's bar until the app menus come. When they do, the name may want a width of
  its own. That is a question for the menus' design, not this step.

## 7. The bar's side, and the checks

- **The bar.** `focusedAppName.tsx` loses its table. A controller, `useAppName(appId)` over
  `apps.names`, gives:
  - the name;
  - or the id, once the map is known or the second has passed;
  - or nothing before that.
  
  The canvas fakes the controller, and the bar's check drives it as today through the feed's
  focus.
- **The helper's own checks** run in `desktop/system/tests`, over a folder made for the check and set
  as `XDG_DATA_HOME` and `XDG_DATA_DIRS`, with a stand-in for `/usr/lib/rouge/apps` (an
  environment variable the helper reads only in its tests). They cover:
  - finding an entry by its file's name;
  - finding one by `StartupWMClass`;
  - a subfolder's id;
  - `Name[fr]` chosen under `LANG=fr_FR.UTF-8`;
  - `Hidden=true` skipped;
  - a person's entry unable to rename an id of the image;
  - an entry added, changed and removed while the helper runs;
  - the cleaning, the cut and the map's cap;
  - no wakeup at rest.
- **The bar's check** gains a line: Files' name read from its installed declaration in the
  headless session, through the same stand-in folder.

Cost:
- a desktop entry reader of about 200 lines **(C)**, with the format's keys, locales and escapes;
- watches on about six folders;
- one more family in the helper and in `@rouge-kit/system`, with its type and its README section;
- the bar's table goes.

## 8. The coordinator's rulings (2026-12-23)

1. **No entry:** the whole id, as recommended. The last part alone would let `x.y.Files` read as
   our Files.
2. **Localized names for our apps** belong to the declaration, through the intl package's
   catalogs (D217), not as `Name[ll]` lines written by hand. The apps coordinator and the kit
   coordinator agree the form. Until then, `kit.name` in every language.
3. **A sandboxed app's real id** waits for the compositor's security-context work (T609, and the
   base system's half at an app's start). Until then an id the image names keeps the image's
   name (section 5.2). When the compositor does learn a sandboxed client's id, the bar takes that
   id over the one the window claims.
4. **Icons:** later, in the same family; nothing now.

## 9. Conditions for the build

The build (step 2 of T613) starts only on the coordinator's word, after the now-playing round and
step 1. Two conditions, set by the coordinator:

- **Hostile files.** The reader parses files that any process of the person can write. So:
  - it goes to both outside readers before it merges (`agents/outside-reviews.md`);
  - its parser gets a property test over hostile entries, each with a bound on time and memory,
    stated here as numbers once measured: very long lines, a file with no newline, NULs, invalid
    UTF-8, a million keys, a symlink loop in a folder, a FIFO named `x.desktop`, and a file that
    grows while it is read.
- **inotify.** The crate and its license are named here before it is added, or the calls are
  bound by hand. The first scan is measured on the build machine with 500 entries, and the time
  written here.

## 10. As built

What was built otherwise than written above:

- **A folder with a change in it is read again whole,** not the one file that changed. One path
  through the code, and what is named cannot drift from what a fresh start would give.
- **Each folder has a thread of its own,** the only one that touches it, so that a file system that
  never answers stops its own folder and nothing else.
- **Every folder is read again every five minutes.** No watch sees all that can change what a folder
  says, a folder above it replaced among them. It is the one thing done by the clock.
- **Flatpak's folders are found with no variable.** The compositor starts the bar without
  `XDG_DATA_DIRS`, so the list the session has never reaches it. What starts an app has the same rule,
  from the same file (`crates/core/src/app_folders.rs`, T1284), so a listed app can be started.
- **The order of the folders is ours, not the specification's (T2164):** the image's, then those of the
  installed apps (`XDG_DATA_DIRS` and Flatpak's), then the person's own. Apps come from Software here, so
  an id's entry is the one of its installation. An entry of the person's own folder is used where no other
  folder has its id; it neither renames an installed app nor removes it. The same rule, from the same
  file, gives the name, the icon, the list and the program that is started.
- **`/usr/lib/rouge/apps` is not watched.** The image does not change while it runs.
- **No crate is added for inotify.** The calls are `rustix`'s (Apache-2.0 WITH LLVM-exception, or
  Apache-2.0, or MIT), which zbus already brings and the artwork program already uses.

**Measured** on 2026-12-23 by `desktop/system/tests/apps.py` on a hosted runner (aarch64, the
workflow's unit job, run 51361166153):

| What | Time | Memory |
| --- | --- | --- |
| 500 entries of 7.9 KB, from the helper's start to the names | 10 ms (11 ms of a core) | 5.4 MB resident, 2.7 MB anonymous |
| The same 500, read again with nothing changed | 8.4 ms of a core and 26 switches | the same |
| One more entry installed among them, until its name is told | 110 ms, 100 of them the wait for the end of a burst; 9 ms of a core | the same |
| 200 entries written at once | one line, after 100 ms | |
| A folder that never answers, until the others' names | 101 ms | |
| A folder of hostile files, from the start to the names | 7 ms | 5.8 MB at most, against 5.1 MB without them |
| More files than are read, 1,000 of them named | 36 ms | 7.4 MB at most |
| An entry replaced without end, among 1,900 | 1.6% of a core; a change beside it told in 3.8 s at most, the last of its million files 4.1 s at most after it (three runs on the build machine) | |
| Written to without end, with nothing in it changed | 1.2% of a core | |
| At rest, 10 s, 8 threads | no wakeup | 5.3 MB resident, 2.5 MB anonymous |

An entry replaced without end may be missing from the names while that goes on. Each replacement puts it
at another place in the folder, and 299 of 300 listings of such a folder did not have it, while none
missed another file. It is named again once the writing stops.

The reading by the clock is 8.4 ms of a core in every five minutes with 500 apps: 0.003% of it.

One hostile entry alone is parsed in under 1 ms: a line with no end, a name with no end, keys and
groups without end, empty lines, zeros.
