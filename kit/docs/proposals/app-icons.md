# An installed app's icon, beside its name (T869)

**State: built** (T869, 2026-12-23). How it works now is in
[desktop/system/README.md](../../../desktop/system/README.md), "`apps`".

The kit coordinator's rulings of 2026-12-23 are in section 9. It adds to
[app-names.md](app-names.md) (T613), whose reader it uses. Three pieces need it: the menu bar's
sign for an app that keeps the screen on (T868), the launcher (T204) and the dock (T780).

**How claims are marked.**
- **(R)** read in our files at the commit this was written on.
- **(D)** another project's public documentation or behavior, as I know it; not read again for this.
- **(C)** conjecture: a design not tried, or an estimate.

## 1. In short

- **The reader is the one that gives the names,** the system helper's family `apps`. Its value gets a
  second map, `icons`, in the same line as `names`: an app and its icon come and go together.
- **It gives a file, never pixels:** the folder, the file's name in it, and a stamp that changes when
  the file does. The helper opens no picture.
- **Whoever draws it has it decoded** at the size it needs, by `readPicture` (T681), in the base's
  sandbox. No process of the shell reads the file's content.
- **Whoever names an id gives its icon.** An app of the image keeps the image's icon, whatever the
  person's folders hold, as it keeps its name.
- **An app with no icon is not in the map.** What is drawn then is the caller's.
- **Our own apps have none on the image yet** (section 3). That is the first piece to build.

## 2. What an entry says

`Icon` in a desktop entry is one of two things **(D)** (the Desktop Entry Specification, the Icon
Theme Specification):

- **A name,** with no folder and usually no ending: `org.example.Player`. It is looked for in the
  folders of icons. Nearly every app does this, and a Flatpak's exported icon must begin with its app's
  id.
- **A path,** absolute, to the file.

`Icon` can be localized. Nobody is known to use it, so it is not read **(C)**.

## 3. Our own apps

- The declaration has the drawing: `kit.icon`, one square SVG **(R)** (`making-an-app.md`).
- `kit-react package` puts it in a Flatpak at
  `export/share/icons/hicolor/scalable/apps/<id>.svg`, with `Icon=` in the entry **(R)**.
- **On the image it went nowhere** when this was written: `kit-react service-files` wrote Files' entry with
  no `Icon=`, and the element installed no drawing **(R)** (`service-files.mjs`,
  `os/elements/apps/files.bst`). The command's part was built on 2026-12-26.

So `service-files` writes `Icon=<id>` and the drawing at `icons/hicolor/scalable/apps/<id>.svg`, the same
place as in a Flatpak, for an app with `kit.icon`; for one with none, neither. A drawing that is not
there, or no square SVG, is refused with its name. The app's element installs one more file, which is the
OS coordinator's to take. The reader needs no case of its own for our apps.

An app that has a declaration on the image and no entry (Tasks and the demos **(R)**) has no icon until
it has an entry.

Files' drawing is the set's ([../../design/app-icons.md](../../design/app-icons.md)), which the owner took
as a starting point on 2026-12-26 (T224).

## 4. Which file

**Where a name is looked for.** Only in the theme `hicolor`, the one every app installs into **(D)** and
the only one of app icons in the image **(R)**. An icon theme of ours or of the person's would be looked
at before it, in the same place in the code, if the owner ever wants one.

| The entry is in | A name is looked for in | A path |
| --- | --- | --- |
| the image's folder | the image's icons only | taken |
| the person's own folder (made by hand, a browser's web apps) | that folder's icons, then the image's | taken |
| any other, Flatpak's folders among them | that folder's icons only; for a Flatpak's app, a name that is its id or begins with it | not taken |

An installed app gives its icon by name, from what it exports itself: we are the ones who export it, so
it has no need of a path, and cannot name another app's drawing.

The specification looks in the person's folder first, for every app. Followed to the letter, any process
of the person could give our Files, or Settings, another app's icon.

**Which size.** One file for each app, since the decoder makes it any size:

1. `scalable/apps/<name>.svg`;
2. else the largest PNG of `512x512` down to `16x16`, their `@2` folders included.

A size drawn by hand for small use (a 16-pixel one) is passed over. At 32 pixels and more, which is what
a display at scale 2 asks for, there is little left of the difference **(C)**.

**A path,** where one is taken, is absolute, ends with `.svg` or `.png`, and leads to a regular file.

## 5. The value

```ts
export interface AppNames {
  /** Each app once, by its own id. */
  readonly apps: ReadonlyMap<string, NamedApp>;
  /** By every id its windows may give, its own among them. */
  readonly names: ReadonlyMap<string, string>;
  /** By the same ids. Not every app has one. */
  readonly icons: ReadonlyMap<string, AppIconFile>;
}

export interface NamedApp {
  readonly isSystem: boolean;
  /** Left out of a list of apps to start. */
  readonly isUnlisted: boolean;
}

export interface AppIconFile {
  readonly folder: string;
  readonly file: string;
  /** Another when the file is, or what is in it. */
  readonly stamp: string;
}
```

- **A folder and a name,** since that is what `openRegularFile` takes **(R)**. It follows no link, and
  every icon that Flatpak exports is one **(D)**. So the reader follows the links and gives the file they
  lead to.
- **The stamp** is there because an update of an app changes the drawing and not its path. It is the
  file's number on the disk, its size, and the time of its last change, which no program can set.
- **The bound.** A line is at most 1 MiB **(R)** and the names can take 645,000 characters of it. The
  icons get 256 KB, the image's first; an app past that has none. A folder is written once and named by
  its number, so 500 apps take about 40 KB **(C)**.

## 6. When

The icon is looked for in the pass that reads the entry, on that folder's own thread, within its time
and its rest. So a hung file system stops one folder's icons with its names, and nothing else.

- **The cost.** The folders of a theme are listed once a pass and the names looked up in the lists, not
  asked of the kernel one app and one size at a time. About ten listings for each folder of data that has
  icons, and one `stat` for each app **(C)**. Measured before it lands, with T613's 500 apps.
- **An icon that comes after its entry.** Flatpak writes its list of kinds last, which reads the folder
  again **(D)**. Others may not. So the listed icon folders are watched like the others: an event there is
  news if it names a file that ends with `.svg` or `.png`.
- What no watch sees is read within five minutes, as for the names.

## 7. The one who draws

In the component library: `<AppIcon>`, and the hook behind it, over the reader's value and `readPicture`.
The launcher, the dock, the bar and Files' list of apps (T771) draw it, and so may an app that is no part
of the shell. What is closed to an app that may not ask is the source alone (T773). The parts of the
desktop are to be one program (D236, not built yet), so with one store of decoded icons.

- **Opened as an untrusted file:** `openRegularFile` in the folder, only `svg` and `png` taken, square,
  at the size of the place times the display's scale.
- **Kept** by file, stamp and size while anything shows it. What nothing shows any more is kept too, up to
  16 MiB for the process, the first left let go first: 256 icons of 128 × 128 pixels, 64 KB each. So a
  launcher opens again with its icons in its first frame, and no size is a case of its own.
- **Read again after a failure.** A file that could not be opened or decoded just then is read again when
  the list of apps comes again, three times at most while it is shown. One that is no picture is not.
- **Two at a time,** the number that `readPicture` asks of its callers for thumbnails, in the order in
  which they were first shown. One that is left before its turn is not read; one that is left while it is
  read is kept.
- **Read ahead** (T972): an app that will show many, as the launcher does, has them read before that, with
  `readAppIconsAhead(reader, icons, size, scale)`. They wait for every icon that is shown, take no place from
  one, stop at the 16 MiB, and are read once each, a broken one too. An icon that is no longer among them goes.
- **Several readers in one program** (T1641): the desktop's launcher and its row of open apps both read ahead,
  at 48 and at 87 points, from the one store. Each names itself and has a list of its own, which the other
  neither ends nor lets go of. The smaller pictures come first. At scale 2 the two take 37 and 147 KB an app
  **(C)**: 7.4 MB for 40 apps, and from some 90 apps on the last of the row's are read as they are shown.
- **One picture for two sizes** (T972): `<AppIcon size={22} decodedSize={48}>` draws the picture of a larger
  place that shows the same apps, instead of having each decoded twice.
- **The time.** The base measured 9 ms for the smallest PNG and 32 ms for an SVG with text at a large
  size **(R)**. A launcher of 40 visible apps would have its icons in 0.2 to 0.6 s the first time
  **(C)**, after its first frame. If the measurement on the image is worse, a store on the disk is a step
  of its own.
- **One that cannot be drawn** is tried again the next time it is shown, never while it is.
- **A table's row** takes a decoded picture and no component (Task Manager, T506; Files' list of apps,
  T771): `useAppIcons(ids, icons, size)` gives them by id, from the same store. The map and its pictures
  stay the same objects through a new reading or another order of the rows. An app with no icon, or a
  broken one, is not in it, and holds up no other: a decode ends within 10 s, and has one place of two.
- **Meanwhile, and for an app with none,** the caller's `standIn` is drawn. What it looks like is a
  question for the launcher's design round.
- **In the canvas and on macOS** nothing is decoded **(R)**: entries fake the controller.

`readPicture` needs the display's scale, which `useDisplayScale` gives (T762).

## 8. The steps

1. `service-files` writes our apps' icon and its line (built, 2026-12-26); the element installs it (the OS
   coordinator's, with the move of the pin that brings the command). Step 2 does not wait for it.
2. The reader: `icons` in the value, with its checks and its numbers. T613's checks are extended: who
   gives an id's icon, a name and a path, the size chosen, an icon that comes late or changes, one that
   is a pipe, a device or a link to nowhere, the bound, the time.
3. `<AppIcon>` and its hook, once `useDisplayScale` is there.

T868's sign can start with step 2 and the name alone.

## 9. The coordinator's rulings (2026-12-23)

1. **One value with two maps,** as recommended, and no source of its own. One value cannot show an app's
   new name with its old icon.
2. **The image's apps keep the image's icon,** as with names, against the specification's order. The
   price: a person who puts their own drawing for Files in their folder sees no change.
3. **A path only in an entry of the person's own folder or of the image.** The note had recommended a path
   in any entry. An installed app gives a name, looked for in what it exports. In each case a regular
   file only, opened by the side that draws, and decoded in the sandbox.
4. **`<AppIcon>` lives in the component library.** Only the source stays closed to an app that may not ask.
