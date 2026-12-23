# An installed app's icon, beside its name (T869)

**Status: a design note, for the kit coordinator. Nothing of it is built.** It adds to
[app-names.md](app-names.md) (T613), whose reader it uses. Three pieces wait for it: the menu bar's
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
- **On the image it goes nowhere.** `kit-react service-files` writes Files' entry with no `Icon=`, and
  the element installs no drawing **(R)** (`service-files.mjs`, `os/elements/apps/files.bst`).

So, first: `service-files` writes `Icon=<id>` and the drawing at
`icons/hicolor/scalable/apps/<id>.svg`, the same place as in a Flatpak. The app's element then installs
one more file, which is the OS coordinator's to take. The reader needs no case of its own for our apps.

An app that has a declaration on the image and no entry (Tasks and the demos **(R)**) has no icon until
it has an entry.

Files' drawing today is the template's placeholder **(R)**. The icons themselves are design work, with
the owner.

## 4. Which file

**Where a name is looked for.** Only in the theme `hicolor`, the one every app installs into **(D)** and
the only one of app icons in the image **(R)**. An icon theme of ours or of the person's would be looked
at before it, in the same place in the code, if the owner ever wants one.

| The entry is in | Its icon is looked for in |
| --- | --- |
| the image's folder | the image's icons only |
| another folder of data | that folder's own icons, then the image's |

The specification looks in the person's folder first, for every app. Followed to the letter, any process
of the person could give our Files, or Settings, another app's icon.

**Which size.** One file for each app, since the decoder makes it any size:

1. `scalable/apps/<name>.svg`;
2. else the largest PNG of `512x512` down to `16x16`, their `@2` folders included.

A size drawn by hand for small use (a 16-pixel one) is passed over. At 32 pixels and more, which is what
a display at scale 2 asks for, there is little left of the difference **(C)**.

**A path** is taken if it is absolute, ends with `.svg` or `.png`, and is a regular file.

## 5. The value

```ts
export interface InstalledApps {
  readonly names: ReadonlyMap<string, string>;
  /** Not every app has one. */
  readonly icons: ReadonlyMap<string, AppIcon>;
}

export interface AppIcon {
  readonly folder: string;
  readonly file: string;
  /** Another when the file is: its size and its time of change. */
  readonly stamp: string;
}
```

- **A folder and a name,** since that is what `openRegularFile` takes **(R)**.
- **The stamp** is there because an update of an app changes the drawing and not its path.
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

A hook beside the component, for every piece of the shell: `useAppIcon(id, size)`, over `apps` and
`readPicture`, and `<AppIcon>` that draws it. The parts of the desktop are one program (D236), so there
is one store of decoded icons.

- **Opened as an untrusted file:** `openRegularFile` in the folder, only `svg` and `png` taken, square,
  at the size of the place times the display's scale.
- **Kept** by file, stamp and size while anything shows it, and for the session at the dock's and the
  launcher's size. 128 × 128 pixels are 64 KB, so 200 apps are 13 MB **(C)**. `noRoom` cannot come from
  icons alone.
- **The time.** The base measured 9 ms for the smallest PNG and 32 ms for an SVG with text at a large
  size **(R)**. A launcher of 40 visible apps, four at a time, would have its icons in about 0.2 s the
  first time **(C)**. So they are decoded after the first frame that needs the shell's thread, in the
  background, and the visible ones first. If the measurement is worse, a store on the disk is a step of
  its own.
- **Meanwhile, and for an app with none,** the caller draws its stand-in. What it looks like is a
  question for the launcher's design round.
- **In the canvas and on macOS** nothing is decoded **(R)**: entries fake the controller.

`readPicture` needs the display's scale, which an app cannot read yet: `useDisplayScale` is a task of its
own **(R)** (`pictures.md`, section 2). This waits for it too.

## 8. The steps

1. `service-files` writes our apps' icon and its line; the element installs it (with the OS coordinator).
2. The reader: `icons` in the value, with its checks and its numbers. T613's checks are extended: who
   gives an id's icon, a name and a path, the size chosen, an icon that comes late or changes, one that
   is a pipe, a device or a link to nowhere, the bound, the time.
3. `useAppIcon` and `<AppIcon>`, once `useDisplayScale` is there.

T868's sign can start with step 2 and the name alone.

## 9. For the coordinator to rule

1. **One value with two maps** (recommended), or a source of its own, `apps.icons`? One value cannot show
   an app's new name with its old icon, and it is one line to read. The bar, which uses the names alone,
   is then told of a change of icon too: rare, and cheap.
2. **The image's apps keep the image's icon** (recommended), against the specification's order. The price:
   a person who puts their own drawing for Files in their folder sees no change.
3. **A path anywhere** (recommended), or only inside the entry's own folder of data? Apps installed by
   hand and a browser's web apps name such paths **(D)**. The file is opened with the person's own rights,
   decoded in the sandbox, and shown to the person alone.
4. **Where `useAppIcon` and `<AppIcon>` live:** a package of the shell's, or the component library, for
   Files' list of apps too (T771)?
