# Opening a file from an app: the caller's interface, and where the code lives

**State: built** but for the chooser (T625, T850, D239, T2904). How it works now is in
[packages/apps/README.md](../../packages/apps/README.md).

The design of T625's step 1. It is the caller's side of
"One way to open a file" in [default-apps.md](default-apps.md), written for Files (T644) and for any
app of ours that opens a file in another.

## What an app calls

A new small package, `@rouge-kit/apps`. No call shows a window in this step.

```ts
/** An absolute path. Text is passed as UTF-8, bytes exactly as they are. */
export type FilePath = string | Uint8Array;

export interface TargetApp {
  /** Its desktop entry's file name without ".desktop". */
  readonly id: string;
  /** Its name in the session's language, cleaned and cut: safe to show. */
  readonly name: string;
}

export interface OpenOptions {
  /** Gives the request up: the promise settles at once. */
  readonly signal?: AbortSignal;
}

/** Opens a file in the app that is the default for its kind: a double click, Open. */
export function openFile(path: FilePath, options?: OpenOptions): Promise<OpenResult>;

/** Opens a file in this app, once. Changes no default: a line of the Open With menu. */
export function openFileWith(path: FilePath, appId: string, options?: OpenOptions): Promise<OpenResult>;

/** The apps that declare the file's kind, for the Open With menu. Starts nothing. */
export function appsForFile(path: FilePath): Promise<AppsResult>;

/** Why no app is used without asking. */
export type ChoiceReason = "noDefault" | "savedAppUnavailable" | "choicesUnreadable";
/** Whose choice the default is. */
export type DefaultFrom = "person" | "system" | "onlyApp";

export type AppsResult =
  | {
      readonly kind: "apps";
      readonly fileKind: string;
      readonly apps: readonly TargetApp[];
      /** The default's id. None: opening asks. */
      readonly defaultId: string | undefined;
      /** None with no default. */
      readonly defaultFrom: DefaultFrom | undefined;
      /** Why there is no default. None with one. */
      readonly reason: ChoiceReason | undefined;
    }
  | { readonly kind: "fileMissing" }
  | { readonly kind: "fileUnreadable"; readonly code: string | undefined }
  | { readonly kind: "refused"; readonly reason: "temporaryFolder" | "sandboxed" };
```

- **A name that is not text** is passed as bytes: Files already builds that `Buffer` from its row's
  key (`nameBytes`). No result repeats the path, so two names that look the same are never confused:
  the caller knows which call it made. A string with half of a surrogate pair is refused.
- **One file a call,** for now. Several files are opened one after the other, each answer awaited: an app of
  ours takes at most 10 calls a second from one caller, and refuses more (`byApp`). One call for several
  files is a task of its own, next (T850).
- **A folder** has a kind too (`inode/directory`), and Files goes on handling folders itself.
- **The promise rejects only for a mistake in the code**: a relative path, a NUL, a wrong type.
- **Nothing is asked of the caller for bringing the app forward.** The call takes the token of the press
  being handled (T511) and passes it on, in the launch or in the program's environment. The renderer has
  one for a press in the shell only: from an ordinary window the app may open behind, for now.
- **Setting a default** is not here. It comes with the chooser (step 2), for it and Settings only.
- **Links** get `openLink(url)` with the same results, after files.

## What the caller learns

`OpenResult` is one of these. Only `delivered` handed anything over, and `noAnswer` may have.

| `kind` | With | What happened |
| --- | --- | --- |
| `delivered` | `app` | The running app took the file, or the app was started with it. Never "opened": the app may still decline it. |
| `canceled` | | The caller gave the request up before anything was handed over; from step 2, also the person who dismissed the chooser. |
| `needsChoice` | `fileKind`, `apps`, `reason` | No default, several apps. `reason` is `noDefault`; `savedAppUnavailable`, the app the person chose is gone or no longer opens this kind; or `choicesUnreadable`, the list of their choices cannot be read. In all three `apps` may hold only one. |
| `noApp` | `fileKind`, `reason` | No installed app declares this kind. |
| `fileMissing` | | Nothing has this path. |
| `fileUnreadable` | `code` | The person may not read it (`EACCES`), or its disk or network folder failed or did not answer. Found before any app starts. |
| `appMissing` | | `openFileWith` only: that app is no longer installed, or is disabled. |
| `kindNotOpened` | `app`, `fileKind` | `openFileWith`: the app does not declare this kind. Either call: the running app refused it for that. |
| `nameNotCarried` | `app` | This app cannot be given this name, because it is not text or is too long. |
| `refused` | `reason`, `app` | `notInHome`: the app opens only what is in Home, and the file is not (T630). `byApp`: the app refused for another reason, such as too many calls. With no `app`, from `appsForFile` too: `temporaryFolder`, the file is in `/tmp` or `/var/tmp`; `sandboxed`, the caller runs in a sandbox. |
| `noAnswer` | `app` | The app was asked and did not answer in time. It may have the file: nothing is sent again. |
| `startFailed` | `app` | The app could not be started, ended while it was starting, or needs a terminal. |

- **Access refused is two results:** `fileUnreadable` with `EACCES` is about the file, `refused` is
  about the app.
- **No second app is ever tried,** whatever the result. Files keeps its folder and selection.
- **No result holds words to show** but an app's name. The sentences are Files', and localized.
- **Whose choice the default is** (`defaultFrom`): "Always" is worth offering for the only app too. Once
  saved, it is the person's, and installing a second app changes nothing.
- **`savedAppUnavailable` is repaired by choosing again, `choicesUnreadable` is not:** nothing is written
  over a list that cannot be read, so "Always" is not offered there. The file can still be opened once,
  in any app that takes it.
- **`needsChoice` is this step's stand-in for the chooser.** Files can show `apps` and call
  `openFileWith`. From step 2, `openFile` shows the chooser itself and gives `delivered` or
  `canceled` in its place; `needsChoice` then leaves the type, with an entry in `changes.md`.
- **A call can take about 45 seconds**: 10 for a disk that wakes slowly, 10 for the app's unit to
  start and 22 for the app's answer, which waits for the app's code to load (T714). The caller shows that it waits, and does not send the same open
  twice. Its `signal` gives the request up: `canceled` when nothing was handed over, which then never
  is, and `noAnswer` when the file was already on its way. An app that was being started for it may still
  open, without the file.
- **A file in a temporary folder is given to no app.** A unit can have a `/tmp` and a `/var/tmp` of its own,
  so the same path can be another file for the app that opens it, on the bus or started. Whether the two
  have the same folder cannot be asked: from a private one the system does not let us look at another
  process's. So every file there is refused, before anything starts, and one that a link leads to through
  such a folder. Files says so, and that a copy elsewhere opens.
- **A sandboxed caller gets `refused`** until the way through the portal is ruled on. Nothing is read
  or started for it: what it could read is its sandbox's, not the system's.
- **`fileKind` is a MIME type, for code and never to show.** A few names match two kinds equally:
  then `apps` holds those that declare either, and `fileKind` is the first.
- **On a Mac, in development,** there are no desktop entries: every file gives `noApp`.

**An app reached on the bus is given a name that is not text** by its address, whose escapes stand for
any bytes. An app of ours gets it from `onLaunch` as a `Buffer` (T663). One started by its command line
through the user manager is not given it: that way carries text alone.

## Where the code lives

It runs in the calling app, with that app's permissions. No service, bus name or socket is added.

| Part | Where |
| --- | --- |
| Reading desktop entries and the default lists, the `Exec` line made into arguments | `kit_core::entries`, new: plain functions over bytes, each file and folder read within a bound. This is the shared reader |
| The effective default, the apps for a file, the results | `kit_core::apps`, new |
| The file's kind | `kit_core::opens`, as today, taking a path's bytes too. Only the matching of a name to a kind reads it as text; the file is handed by its bytes |
| `Open` on the bus, the check of who holds the app's name, starting its unit | `backend-rune/src/bus.rs`, where every use of the bus is, beside the forwarding of a second start, whose checks it shares |
| Starting a program: asking the user manager; without one, from this process | `backend-rune/src/bus.rs`; `backend-rune/src/start.rs`, new |
| The calls for JavaScript | `node-host`, on threads of their own: never the interface thread or Node's pool. Reads stuck on a dead disk are counted and capped (`kit_core::stuck`) |
| The package | `kit/packages/apps` |

**New dependencies: none.** `kit_core` keeps `serde` and `serde_json` alone, the bus client is the
one we have, and GIO is not linked or run: this step writes no default.

**How an app is started:**
- **On the bus**, when the entry says `DBusActivatable`, or our own `X-Rouge-OnBus=true` (all of ours;
  T1315), and is not a Flatpak's. An entry of
  the image's with no unit of the image's is not used: nothing would tell who holds its name.
- **By its `Exec` line** otherwise. A Flatpak always goes this way, with its file forwarding: on the
  bus it would get a path that its sandbox cannot see.
- **Never as part of the caller.** An app started from Files would sit in Files' own unit, end when Files
  does, and have what is Files' alone: its folders, its private `/tmp` if it has one, its open files. So the
  person's service manager starts it, as a service of its own in `app.slice` named
  `app-<id>@<number>.service` (spec 32):
  - It begins with the session's variables, as an app that the launcher starts, and with none of the
    caller's. What it prints goes to the journal under its own unit.
  - The manager says when the program has begun, or that it could not. The unit stays until its last
    process ends, so a program that hands over to another of its own is not cut short, and it is never
    run a second time (`Restart=no`).
  - `startFailed` is said only for an answer that proves that the program never ran. A job that was
    canceled or ran out of time, and an error that can come once there is a job, are `noAnswer`.
    For an app on the bus it is said too when the app ended while it was starting, or its code
    failed to load, which the app or its unit then says (T714).
  - Its arguments go as they are: the manager is told not to put variables in them.
- **On a system that has no user managers** (a test's, one that systemd did not start) the caller starts the program
  itself, out of its own session and with none of its open files, of the framework's variables or of what
  the caller's unit gave it alone (`TMPDIR` among them). A bus that is there and does not answer is a
  failure, and nothing starts. On a system that has them, a manager that is not on the bus for a moment is
  waited for, 10 seconds at most, and the caller never starts the program in its place.
- **The person's folders, when the caller has its own.** An app with a data and a cache folder of its own
  (T756) has the session's beside them, as `HOST_XDG_DATA_HOME` and the like. The person's entries and
  choices are read there, and a program that the caller starts itself gets those.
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
  opened, and the refusing entry is never offered or started. An editor of plain text is offered for the
  kinds of the image's list, and for no other.
- Whose choice the default is, and an open once in a chosen app while the choices cannot be read.
- A name that is not text reaches an app on the bus by its address (T663). An `Exec` app gives
  `nameNotCarried`, also where its address would be text; without a user manager it reaches one byte for
  byte.
- A file in a temporary folder, or reached through one by a link, is refused and starts nothing.
- Sixteen files opened at one moment, on two processors, all reach a program started for them. At most four
  files are read at once, so that a dead disk leaves no more threads than that; the others wait their turn
  within their 10 seconds. A file is refused at once only when all four have gone past theirs.
- Every result in the table but `canceled`, each by a case that causes it.
- An app started by its `Exec` line goes on after the caller ends.
- Hostile entries and lists, with app-names.md's cases and bounds (section 9).

**Run on Linux** (T625's last head, 2026-12-23, arm64 and x86_64): the reader's tests and the package's 27, with
real programs and a real session bus. 26 of the package's pass. The 27th, that a started app is in none of the
caller's namespaces, was skipped on every machine, since none lets a process make one. The same thing was
read on the image with a script, not with this code. Ten repairs were each taken out again, and the test that
holds it failed. This code has not met a real user manager or a real Flatpak yet. Two faults that the tests found, each held by one now:

- **What a program printed would have gone into its first files.** Node marks its own two outputs to be closed
  when a program starts, so the program had none, and the first files it opened took their place.
- **A program started while another one was being started could wait for ever.** The C library copies one of its
  own locks as taken into the new process, when a second thread is starting a program at that moment. The
  new process now asks the system directly for the steps that need that lock.

**What reading costs**, all folders together, optimized build:

| | Time | Held at most |
| --- | --- | --- |
| 500 ordinary entries | under 3 ms | 0.2 MB |
| 8,192 entries, the most that are read | 24 ms | 3.6 MB |
| files up to the bound on all bytes | 72 ms | 2.1 MB |
| the worst single file at its bound (512 KB) | 4 ms | 12 MB |

**Real entries,** 2,117 of them from about 1,370 Fedora packages, read on 2026-12-23. 449 declare a kind:

| | |
| --- | --- |
| 403 | have a place for a file that the rule takes |
| 39 | have no place for one |
| 7 | are refused by the rule |

- **None of the 7 is a loss for files.** Four are VLC's, for discs (`dvd://%f`); VLC's own entry is taken.
  Two are old ones with a quoted `%c`. One hands an address to a shell (`sh -c "… %u; …"`), which is what
  the rule is for.
- **The 39 with no place** are opened by GIO and KDE, which add the file at the end. Ours leaves them out.
  An app installed as a Flatpak would gain nothing by it: with no place, Flatpak passes no file on, and
  the app would get a path that its sandbox cannot see.
- The image's own three entries are all taken or have no kind (read by the OS coordinator).

**Read on the image** (x86_64, 2026-12-23, by the OS coordinator, in a person's session): a caller with
`PrivateTmp=yes` asked the user manager for exactly what our code asks. The started program had the mount
and user namespaces of an ordinary service, not the caller's; it saw nothing of the caller's `/tmp` and had
none of its variables. It ran as `app-<id>@<number>.service` in `app.slice`, and left no unit behind.

**Not run yet:** our own code against a real user manager. The build machine and the hosted runner have none
and let no process make a namespace, so there a stand-in takes the manager's part, and the check of the
namespaces is skipped. Nor a real Flatpak, nor Files as the caller: both are read once this is in an image.

## What the reader decides beyond the specification

- An entry with no place for a file in its `Exec` line, or one that needs a terminal, is not offered:
  the file would be lost, and there is no terminal of ours to open.
- **A place for a file stands alone, or ends an option** that has no quotes in it (`%f`, `--file=%f`,
  `-o%f`; `%F` and `%U`, which stand for several files, only alone). Anywhere else, or with a percent sign inside quotes, the line is unusable: in `sh -c 'view
  '%f` a shell would read the file's name as a command.
- **Nor may the name be the very thing that a shell runs:** in a line that names a shell, what follows a
  `-c` (`sh -c %f`, also behind `env` or as a Flatpak's `--command=sh`). A name that a shell only passes on
  is an argument as any other: `sh -c 'view "$1"' sh %f` is taken.
- **The person's choice is the first app of its line.** If that one is gone, the person is asked and the
  next is not taken.
- **A file whose name gives it two kinds:** each kind is answered by itself, by the person's line for it or
  else the image's, and two answers that differ ask. An app that is not there is an answer still, and a kind
  that the image refuses asks. A kind that no line names has no answer, and leaves the other's.
- **`text/plain` counts for the image's text kinds,** and for no other: scripts, JSON and the like, 37 today,
  in `/usr/share/rouge/default-apps/text-kinds.list` (T576). An editor that declares only `text/plain` is
  offered for them, as the image's own tools do. Without the list, only a kind declared by name counts.
- **A list that is there and cannot be read,** or is too long, is not taken for an empty one. The
  person's: every open asks. The image's: only the person's own choices are used.
- `type/*` in `MimeType=` counts for nothing. An app names its kinds.
- `Hidden=true` removes an app from every folder after it, but never one that the image names.
- `[Removed Associations]` and the lists under `/etc/xdg` are not read: only the person's list and the
  image's are.

## Known limits

- **A sandboxed app can change the file it is opened with,** as the owner has decided (D239). An app that
  only shows files gets reading alone ([below](#an-app-that-only-shows-files-d239)). Until the check on the
  image has passed, no app may say that it cannot change a file.
- **A name that is not text goes to no app that is started by its command line where there is a user
  manager:** the manager is given that line as text. The
  answer is `nameNotCarried`, and nothing starts. An app that takes an address (`%u`) could be given one,
  since an address is always plain letters; it is held to the same rule, so that the answer for a file does
  not hang on how an app's entry is written.
- **A display that the service manager does not know** is not passed on: in a session run inside another
  one, in development, an app started by its `Exec` line shows in the outer one.
- **An app that answers with the bus's own errors** is asked again until the 10 seconds end. The errors
  "nobody has this name" and "disconnected" mean that the app was ending, and they do not say who sent
  them. An app outside a sandbox can send them itself; it only delays its own opening.
- **A pipe or a device put in a file's place** between the look and the opening is opened, without
  waiting, and then left out. In the same way a folder can be changed for a link and entered. A pinned
  opening (T690) replaces this.
- **Only shells are known by name.** An entry that gives the file's name to another program as its code
  (`python -c %f`) is taken: its own author asked for that, and could as well run anything else.

## Several files in one call (T850)

A person selects sixteen photographs and presses Return. The kit coordinator, 2026-12-23: that "is not a corner
case".

```ts
/** Opens each file in the default app for its kind. Files that go to the same app go together, in their order.
 *  One answer for each path, in the order of `paths`. */
export function openFiles(paths: readonly FilePath[], options?: OpenOptions): Promise<readonly OpenResult[]>;

/** The same, all in this app, once. */
export function openFilesWith(paths: readonly FilePath[], appId: string, options?: OpenOptions): Promise<readonly OpenResult[]>;

/** The apps for a selection, for the Open With menu. Starts nothing. */
export function appsForFiles(paths: readonly FilePath[]): Promise<SelectionAppsResult>;

export type SelectionAppsResult =
  | {
      readonly kind: "files";
      /** What `appsForFile` says of each, in the order of `paths`. */
      readonly files: readonly AppsResult[];
      /** The apps that every file has. Empty: they have none in common. None: a file gave no list of apps. */
      readonly common: readonly TargetApp[] | undefined;
    }
  | { readonly kind: "tooMany" };

/** The most files that one call takes. */
export const MAX_FILES: number;
```

- **One handoff for each app.** An app of ours gets one launch, `{ kind: "open", paths }`, as today for one
  file, and it counts as one of the 10 calls a second. So the app knows that the files came together. How many
  windows it opens for them is its own choice.
- **An app started by its `Exec` line** gets them in one start if the line takes several (`%F`, `%U`). A line
  that takes one (`%f`, `%u`) is started once for each file, one after the other: there is no other way to
  give it a second one.
- **Each file is judged by itself first.** One that is missing, cannot be read, has no app or needs a choice has
  that answer, and the others go. Files then asks once for a kind and calls `openFilesWith` with its files.
- **An app takes or refuses its launch whole,** so its answer is the answer of each of its files. A file outside
  Home, sent to an app that opens only what is in Home, thus keeps that app's other files from opening. Nothing
  is sent a second time.
- **The promise settles when every app has answered,** after about 45 seconds at most for apps that get one
  start. The apps are asked at the same time, so one that hangs does not hold up another.
- **`signal`** gives up the whole request. Each file is `canceled`, or `noAnswer` if it was on its way.
- **`openFile(path)`** stays, and is the same code with one path.
- **How the files are looked at:** four at a time, all within the 10 seconds that one file has today. A file on a
  disk that does not answer is `fileUnreadable`, and the others open. More than three of them hold every place,
  and those after them are answered the same.
- **Then what the system has on them:** the entries, the lists and the MIME database, read once, in 3 seconds at
  least. Then the apps' programs, each looked for by itself, in 3 seconds at least.
- **The three are counted apart,** so a dead disk holds up only what is on it. Four files that never answer keep
  no app from starting, and an app whose program is on such a disk keeps no other app from its files. That app
  itself is not said to be gone: its own files are `startFailed`, and no other app is used in its place.
- **A start that fails, or that nobody answers for,** ends that app's turn: the files after it are answered
  `startFailed` and not tried, or sixteen starts would each wait their 10 seconds.
- **A name that is not text** is left out where only text can go, and that app's other files go. It takes none of
  the sixteen starts, and no app comes forward for it.
- **Giving up stops everything that has not begun:** no further file is looked at, no app is started, and one that
  answered "busy" is not asked again.

**Decided by the kit coordinator, 2026-12-23:**

1. **256 files,** for a call and for a launch, once it is measured what they cost to judge: on two processors,
   and from a cold cache too. A launch carries at most 64 today (`MAX_URIS`), a bound against a flood from
   another program; with 256 it could be about 3 MB at worst instead of 0.8.
2. **Past the bound nothing opens,** and every file's answer is `refused` with `tooMany`. Opening the first 256
   would look like all of them. Files knows `MAX_FILES` and can say so before it asks.
3. **At most 16 programs started by one call, all apps together.** An app that takes one file at a time is
   started once for each, as on every desktop; 256 starts would fill the screen. The apps are taken in the
   order of their first files. One whose files would need more starts than are left opens none of them, each
   answered `tooMany`, and the apps after it that fit still go. A launch on the bus is not counted: there is
   one for each app.
4. **One outside reader reads the code before its run,** because a launch that carries more files changes what a
   program of ours accepts from others. The code begins once step 1 is on `main`.

**What 256 files cost,** measured on 2026-12-23 at 338c60bec, on a hosted arm64 runner (job 51384777115). They are
photographs of a few bytes, all for one running app of ours, with the system's own MIME database and 121 entries. In
milliseconds: the median, and the most in parentheses.

| | 4 processors | 2 processors |
| --- | --- | --- |
| `appsForFiles`, 1 file | 2.8 (4.5) | 2.6 (4.3) |
| `appsForFiles`, 256 files | 74.5 (76.5) | 78.3 (80.0) |
| `openFiles`, 1 file | 3.6 (4.6) | 3.6 (4.4) |
| `openFiles`, 256 files | 144.2 (147.6) | 146.5 (151.6) |
| `appsForFiles`, 1 file, cache emptied | 18.0 (31.9) | 18.3 (19.6) |
| `appsForFiles`, 256 files, cache emptied | 91.4 (97.7) | 93.8 (98.7) |
| `openFiles`, 256 files, cache emptied | 157.9 (174.9) | 158.2 (158.6) |

- The first four rows are of 7 times each, the last three of 5. `openFiles` has the app's own judging in it.
- **The bound stays:** 256 files take about a seventh of a second, against the 10 seconds that the look may take and
  the 10 that the app's judging may.
- **The emptied cache is so in part.** Each of those calls read at least 584 KB from the disk, and one file read as
  much as 256 did. So the database came from the disk, and the photographs' own entries most likely did not. What 256
  files cost on a disk that has to look for each of them is not measured.
- Another runner gives other figures: compare these with each other only.

Added at the apps coordinator's word, 2026-12-23: `appsForFiles`, which tells "no app in common" from a file that
is missing or cannot be read, and the bound on all starts together.

**Checks.** In Rust (`crates/core/src/apps.rs`): one launch or one start for each app, in the order given; one missing
and one with no app among others; as many starts as there may be, one more, and an app that fits after one that
does not; 256 files and 257; an app's refusal, which is its own files' alone; a request given up between two
starts. With real processes (`packages/apps/test/openFile.test.mjs`): sixteen files in one launch, on two
processors; two apps, a missing file and one with no app in one request; an app of ours given 256 files; four
files whose disk does not answer and an app whose program is on one, beside two that open; an app that hangs
beside one that answers, and giving that up; an app that is busy, asked again until the request is given up.

**Read by one outside reader,** 2026-12-23, as the fourth decision asks: fifteen findings.

- One came from an older copy of a file. Two changed nothing: one is about the system's own disk, without which
  nothing runs, and the other is the limit below.
- Twelve are repaired, and five checks that proved less than they said now prove it. The main ones: what can wait
  for ever is counted apart; an app's answer is that of all its files at every moment; a start that was asked for
  and given up is `noAnswer`; nothing is sent again once a request is given up.

**A known limit:** 256 addresses near the longest a path may be, for a program that takes them (`%U`), are more than
the system lets a program be given. It does not start, and each file is `startFailed`.

## An app that only shows files (D239)

The owner's ruling of 2026-12-23: a file that a person gives to an app, from Files or in an Open dialog, is the
app's to read and to save. "An app that says it only shows files gets reading only."

**How it says so:** one word beside the kinds it opens.

```json
"kit": { "id": "com.rougeos.Preview", "opens": ["image/png", "application/pdf"], "opensReadOnly": true }
```

- It is for the whole app and every file it opens. Left out: reading and saving. An app that later learns to
  save takes the word out.
- It does not need `opens`: Mail only reads what a person attaches, whatever kinds it opens itself.
- It says nothing about a Save dialog. The file a person names there is the app's to write.
- **Where it is read:** `kit-react package` and `service-files` write it into the desktop entry as
  `X-Rouge-OpensReadOnly=true`, for an app of the image and one outside Flatpak. **Flatpak drops that line**
  from the entry that it installs, as it drops every key that it does not know (seen with 1.18.6, installing
  an app; its source keeps a list of keys). So `kit-react package`, a trial build too, also names the tag
  `opens-read-only` in the package's metadata (`tags=` in `[Application]`), and Flatpak writes it into the
  installed entry as `X-Flatpak-Tags`. The word can only take rights away, so nobody gains by claiming it.
  Both ways read the installed entry named after the app's id. Nobody asks the running app.

**What each way does with it:**

| | An app in a sandbox that has the word | Any other app in a sandbox |
| --- | --- | --- |
| From Files, and any `openFile` | Our code gives the document to the app itself, with the right to read alone (`AddFull` of the document portal), and starts the entry with the path it got, without Flatpak's forwarding marks | the entry as it is: Flatpak gives both |
| An Open dialog | the backend answers `writable: false` | it answers `writable: true` |

- **If the document cannot be given with reading alone, nothing starts** (`startFailed`). It never falls back to
  both rights.
- Tried on the image by the OS coordinator (T701, T576): the app reads the file, and cannot write, remove
  or change it. No patch of Flatpak is needed, and no new dependency: our bus client can pass an open file.

**How the opener does it** (built 2026-12-31, T2904):

- **Which app:** one whose entry is a Flatpak's (`X-Flatpak`) and has the line or the tag, read from the very
  entry that is started. Both are read by one function (`kit_core::entries::opens_read_only`), which the file
  dialogs' backend calls too, in the first `[Desktop Entry]` group: the line with `true` and nothing else, or
  `opens-read-only` as one whole item of `X-Flatpak-Tags`, beside `X-Flatpak`. A Flatpak's entry that the
  backend cannot read whole (not text, or over 256 KB), of which it gives reading only, gets reading only
  from the opener too.
- **Every way it is reached is its `Exec` line.** A Flatpak's is never asked on the bus, whatever
  `DBusActivatable` says. An app that runs already is given the file by a second start of that line, and has
  the right by its id, whichever of its processes reads. `%f`, `%F`, `%u` and `%U` all get the document: a
  path, or its `file:` address.
- **The document** is asked with `AddFull`, the right `read`, and no other flag than the one for a folder.
  Not "reuse existing": the portal sets an app's rights on a document and does not add to them, so reusing
  the one that an earlier opening gave would take back what it gave.
- **The file is handed over open** (by name alone, `O_PATH`), after a check that it is the one that was
  looked at: another one put in its place is not opened. The app sees the name of the file that is handed
  over, so a link is shown under the name of what it leads to. A folder is given as a folder, read only
  with all in it. A file the person may only read is given as any other. A name that is not text is given
  where the line can carry it, and is otherwise `nameNotCarried`, with nothing asked of the portal.
- **Several files** are asked one after the other, all within 10 seconds. One that is not given is
  `startFailed` and the others of its app go. With no answer none goes.
- **What a start that fails leaves:** the app keeps the right to read a document that it was given, until
  the person signs out.

**What the word does not do:**

- **An app outside a sandbox is not held to it.** It runs as the person, who can write the file.
- **An app that may see the file's folder anyway** can write there by the file's own path.
- **It takes nothing back.** A file given with saving before the app had the word can stay so.
- **A third way in is the portal's own.** When a sandboxed app asks the portal to open a file in another app,
  the *asking* app says whether it may be written, and by default it may not (read in the portal's source,
  1.22.1). So an attachment opened from a sandboxed Mail in an editor cannot be saved over, and Mail could
  give a viewer the right to write. Neither is what D239 says of the other two ways. It matters once
  `OpenURI` is served.
- **Files dropped or pasted into an app,** and a folder picked in a dialog, are not in the ruling.

**Decided by the kit coordinator, 2026-12-23:**

- The spelling. It stands with `opens` and `opensWithin`, and is right for Mail too, which
  `onlyShowsFiles` is not.
- An app that is not ours and has the line or the tag in its entry is held to it like ours. It only gives a right up.
  Whether we tell other authors about it is D239's open point.
- Files opened through the portal by another app, dropped or pasted files and a picked folder: the owner is
  asked before any of them is served.

**Checks:** the declaration's (not a boolean, an app with no window); the word in the
package's entry and metadata and in the service files' entry; a stand-in for the document portal that sees `read` alone for
an app with the word, no call for one without, and no start when it refuses or does not answer
(`packages/apps/test/openFile.test.mjs`, `crates/core/src/apps.rs`). With the real document portal and a
small Flatpak, on a hosted runner (`tests/documents/run.sh`, which packages its viewer with `kit-react package` and changes nothing in the
installed entry):
the app reads each file and folder and cannot write, shorten, replace or remove it; without the word it saves. On the image, by the OS
coordinator: the same from Files, with the real user manager, and that neither sees the file beside it.

## The chooser, and Files drawing it (step 2, not built)

The owner's answer of 2026-12-23 (T651) is that Files draws the chooser, in its own process. What
that changes here:

- **`openFile` still can ask by itself**, but over the bus: the calling app sends the question to
  Files and waits for the choice. That name is the one of the file dialogs and the portal's backend,
  so this waits for its review. The person may take any time, so the 45 seconds do not hold while a
  chooser is open.
- **`needsChoice` stays in the type.** It is the answer when no chooser can be shown, and the one
  Files itself uses: it draws the chooser in its own window, with no call to itself.
- **What `needsChoice` holds is enough to draw it** but for one thing: the kind's name in words
  ("PNG image"), for "Always open this kind with…". Step 2 adds it to the answer.
- **Setting a new default stays reachable in Files when a valid one exists**: its Open With menu
  opens the chooser itself, from `appsForFile`. Opening once with another app never changes the
  default.

## Decided

By the kit coordinator, 2026-12-23:

1. It runs in the calling app. The reader is `kit_core`'s, and the system helper uses the same one.
2. The package is `@rouge-kit/apps`.
3. The exact rule, but for text: an editor that declares only `text/plain` is offered for the kinds of the
   image's own list (scripts, JSON). At first it was not; the image's rule of the same day decided it
   (T576).
4. Names that are not text, in our own apps: a task of its own (T663, built 2026-12-23).
5. Both outside readers read the shared reader before it merges.
