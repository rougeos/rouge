# Opening a file from an app: the caller's interface, and where the code lives

A proposal (T625, step 1), nothing built. It is the caller's side of "One way to open a file" in
[default-apps.md](default-apps.md), written for Files (T644) and for any app of ours that opens a
file in another. What it says of our own code was read there; what it says of an app being started
is a design, not tried.

## What an app calls

A new small package, `@rouge-kit/apps`. No call shows a window in this step.

```ts
/** An absolute path. Text is passed as UTF-8, bytes exactly as they are. */
export type FilePath = string | Uint8Array;

export interface InstalledApp {
  /** Its desktop entry's file name without ".desktop". */
  readonly id: string;
  /** Its name in the session's language, cleaned and cut: safe to show. */
  readonly name: string;
}

/** Opens a file in the app that is the default for its kind: a double click, Open. */
export function openFile(path: FilePath): Promise<OpenResult>;

/** Opens a file in this app, once. Changes no default: a line of the Open With menu. */
export function openFileWith(path: FilePath, appId: string): Promise<OpenResult>;

/** The apps that declare the file's kind, for the Open With menu. Starts nothing. */
export function appsForFile(path: FilePath): Promise<AppsResult>;

export type AppsResult =
  | {
      readonly kind: "apps";
      readonly fileKind: string;
      readonly apps: readonly InstalledApp[];
      /** The default's id. None: opening asks. */
      readonly defaultId: string | undefined;
    }
  | { readonly kind: "fileMissing" }
  | { readonly kind: "fileUnreadable"; readonly code: string };
```

- **A name that is not text** is passed as bytes: Files already builds that `Buffer` from its row's
  key (`nameBytes`). No result repeats the path, so two names that look the same are never confused:
  the caller knows which call it made. A string with half of a surrogate pair is refused.
- **One file a call.** Several selected files are several calls, for now.
- **A folder** has a kind too (`inode/directory`), and Files goes on handling folders itself.
- **The promise rejects only for a mistake in the code**: a relative path, a NUL, a wrong type.
- **Nothing is asked of the caller for bringing the app forward.** The framework will take the
  token from the press being handled (T511). Until then the app may open behind.
- **Setting a default** is not here. It comes with the chooser (step 2), for it and Settings only.
- **Links** get `openLink(url)` with the same results, after files.

## What the caller learns

`OpenResult` is one of these. Only `delivered` handed anything over, and `noAnswer` may have.

| `kind` | With | What happened |
| --- | --- | --- |
| `delivered` | `app` | The running app took the file, or the app was started with it. Never "opened": the app may still decline it. |
| `cancelled` | | The person dismissed the chooser. Not given before step 2, in the type from the start. |
| `needsChoice` | `fileKind`, `apps`, `reason` | No default, several apps. `reason` is `noDefault`, or `savedAppUnavailable`: the app the person chose is gone, or no longer opens this kind. There `apps` may hold only one. |
| `noApp` | `fileKind` | No installed app declares this kind. |
| `fileMissing` | | Nothing has this path. |
| `fileUnreadable` | `code` | The person may not read it (`EACCES`), or its disk or network folder failed or did not answer. Found before any app starts. |
| `appMissing` | | `openFileWith` only: that app is no longer installed, or is disabled. |
| `kindNotOpened` | `app`, `fileKind` | `openFileWith`: the app does not declare this kind. Either call: the running app refused it for that. |
| `nameNotCarried` | `app` | This app cannot be given this name, because it is not text or is too long. |
| `refused` | `app` | The app refused the request for another reason: a folder outside what it shows (T630), too many calls. |
| `noAnswer` | `app` | The app was asked and did not answer in time. It may have the file: nothing is sent again. |
| `startFailed` | `app` | The app could not be started. |

- **Access refused is two results:** `fileUnreadable` with `EACCES` is about the file, `refused` is
  about the app.
- **No second app is ever tried,** whatever the result. Files keeps its folder and selection.
- **No result holds words to show** but an app's name. The sentences are Files', and localized.
- **`needsChoice` is this step's stand-in for the chooser.** Files can show `apps` and call
  `openFileWith`. From step 2, `openFile` shows the chooser itself and gives `delivered` or
  `cancelled` in its place; `needsChoice` then leaves the type, with an entry in `changes.md`.
- **A call can take seconds**: up to 10 for a disk that wakes slowly, 10 for the app's unit to start
  and 12 for the app's answer. The caller shows that it waits, and does not send the same open twice.
- **`fileKind` is a MIME type, for code and never to show.** A few names match two kinds equally:
  then `apps` holds those that declare either, and `fileKind` is the first.
- **On a Mac, in development,** there are no desktop entries: every file gives `noApp`.

**Our own apps cannot be given a name that is not text today**: `onLaunch` gives paths as strings, so
the app refuses (`NotText`) and Files gets `nameNotCarried`. An app started by its `Exec` line gets
the exact bytes. Changing `onLaunch` is question 4.

## Where the code lives

It runs in the calling app, with that app's permissions. No service, bus name or socket is added.

| Part | Where |
| --- | --- |
| Reading desktop entries and the default lists, the effective default, the `Exec` line made into arguments | `kit_core::apps`, new: plain functions over bytes, each file and folder read within a bound |
| The file's kind | `kit_core::opens`, as today, taking a path's bytes too. Only the matching of a name to a kind reads it as text; the file is handed by its bytes |
| `Open` on the bus, the check of who holds the app's name, starting its unit | `backend-rune/src/bus.rs`, where every use of the bus is, beside the forwarding of a second start, whose checks it shares |
| The calls for JavaScript | `node-host`, on threads of their own: never the interface thread or Node's pool. Reads stuck on a dead disk are counted and capped (`kit_core::stuck`) |
| The package | `kit/packages/apps` |

**New dependencies: none.** `kit_core` keeps `serde` and `serde_json` alone, the bus client is the
one we have, and GIO is not linked or run: this step writes no default.

**How an app is started:**
- **On the bus**, when the entry says `DBusActivatable` and is not a Flatpak's: all of ours.
- **By its `Exec` line** otherwise. A Flatpak always goes this way, with its file forwarding: on the
  bus it would get a path that its sandbox cannot see.
- **Never as part of the caller.** An app started from Files would sit in Files' own unit, and end
  when Files does. So it gets a scope of its own in `app.slice` (spec 32), asked of the user manager
  before it runs. It keeps none of the caller's open files or of the framework's variables.
- **An id that the image names is the image's entry**, as for names in the menu bar
  ([app-names.md](app-names.md), 5.2): no file in the person's folder can stand in for our Files.

**Two other places, not recommended:**
- **The system helper** (`kit-system`), which app-names.md chose for reading entries, so that a bad
  file cannot take the app down. An open also needs the check of who holds the app's name, which
  would be written a second time over another bus library. Instead the reader is one piece of code
  in `kit_core`, and the helper uses the same one for names. It adds no outside crate there.
- **A desktop service.** Any local process could call it, so it needs the outside reviews first. The
  chooser and the portal's backend will need one, and can use these same functions.

If an app of ours becomes a Flatpak (D191), `openFile` keeps its interface and goes through the
portal. `appsForFile` cannot: the portal does not list apps. That is open.

## Checks of this step

- The effective default: saved, the image's, an only app, none, a saved app removed and installed
  again, a second app installed after the first, an entry that stopped declaring the kind.
- An entry that reaches a kind only through `sub-class-of` or an alias is neither offered nor
  opened, and the refusing entry is never offered or started.
- A name that is not text reaches an `Exec` app byte for byte, and gives `nameNotCarried` for ours.
- Every result in the table but `cancelled`, each by a case that causes it.
- An app started by its `Exec` line goes on after the caller ends.
- Hostile entries and lists, with app-names.md's cases and bounds (section 9).

## For the kit coordinator to decide

1. **In the calling app, or in the helper?** Lean: in the app, the reader shared through `kit_core`.
2. **The package's name**, `@rouge-kit/apps`. Lean: yes.
3. **Text files.** By the exact rule, an editor that declares only `text/plain` is not offered for
   a `.py` or `.toml` file, though the app itself would accept it (opens.md). The image's own
   database says they are text, and no installed app can change that database. Lean: build the exact
   rule now; then let `text/plain` editors be offered for the image's text kinds, as a choice of its
   own. The interface does not change.
4. **Names that are not text, in our own apps.** Lean: a task of its own, for `onLaunch` to give
   bytes when a name is not text. Until then such a picture does not open in Preview.
5. **Outside readers.** The entries are files that any program of the person can write. Lean: the
   condition set for app-names.md holds here, both readers before the merge, once for the shared
   reader.
