# The installed apps, and starting one by its id

**Status: proposed, nothing built** (T773). For the launcher (T204), the dock (T780), the apps folder in Files (T771)
and Task Manager (T506). It adds to [app-names.md](app-names.md) (T613) and to the note on icons (T869), whose
reader it uses, and to [open-file.md](open-file.md) (T625), whose way of reaching an app it uses.

## In short

- **The list is not made here.** The system helper's family `apps` reads the entries, follows what is installed and
  removed, and gives each app's name and icon. `@rouge-kit/system` already has its value. A second function with the
  same list would be a second list.
- **The value gets two more facts about each app:** that its entry asks not to be listed, and that it is the system's own.
- **What is new is `startApp(id)`,** in `@rouge-kit/apps`: the running app comes forward, or the app is started.

## The two facts

| Field | From | Who needs it |
| --- | --- | --- |
| `isUnlisted` | `NoDisplay=true` in the entry | The launcher leaves such an app out. Task Manager still names it. |
| `isSystem` | the entry that counts is the one in the image's folder | Files offers no removal for one. An app that is in the image and also installed by the person counts as the system's. |

- **Nothing for removing an app is in the list.** What tells one installation from the next is the base system's apps
  service's own (T807), and a removal must name what that service says at that moment, not what a list said earlier.
- **The kinds an app opens are not in it** either: `appsForFile` reads them for a file.
- **Not known, not available and empty** stay the three things they are in that value.

## Starting one

```ts
/** Brings the app forward, or starts it: a press on its icon. */
export function startApp(appId: string, options?: OpenOptions): Promise<StartResult>;

export type StartResult =
  /** It ran, and was asked to come forward. */
  | { readonly kind: "activated"; readonly app: InstalledApp }
  /** It did not run, and has been started. */
  | { readonly kind: "started"; readonly app: InstalledApp }
  /** Given up through the `signal` before anything was asked. */
  | { readonly kind: "canceled" }
  /** It is not installed any more, or is disabled. */
  | { readonly kind: "appMissing" }
  | { readonly kind: "refused"; readonly reason: "sandboxed" }
  | { readonly kind: "refused"; readonly reason: "byApp"; readonly app: InstalledApp }
  /** It was asked and did not answer in time. It may still open. */
  | { readonly kind: "noAnswer"; readonly app: InstalledApp }
  /** It could not be started, or needs a terminal. */
  | { readonly kind: "startFailed"; readonly app: InstalledApp };
```

- **An app of ours, and any other that is reached on the bus,** is asked with `Activate`, by the same steps and the
  same checks of who holds its name as a file is handed over. It has one process, so the answer can say which of
  the two happened.
- **An app with a command line only** is started by the user manager with its line, the places for files left out. It is
  `started` every time: whether another copy runs, and which window is its, only the compositor knows. So the dock
  brings the windows of a running app forward by itself, and calls this when there is none.
- **Coming forward** needs the token of the person's press (T511). Until it is there, the app's window may
  stay behind, as with a file.
- **Same bounds as opening a file:** 10 seconds to start, 12 for the answer, and a `signal`.

## To settle

1. **The list stays in `@rouge-kit/system`,** and the task's `installedApps()` is not made. Recommended, for one list.
2. **`activated` and `started` as two answers.** The task asks that the result says which. Recommended, with the limit
   above for apps that have a command line only.
3. **Which apps may read the list, and start another:** the owner's. What a person has installed is private. Until the
   owner says otherwise, only the desktop's parts and the apps we ship have either. In a sandbox `startApp` answers
   `sandboxed`, as opening a file does. Whether a sandboxed app can reach the helper's list has not been read for
   this note; it is to be read, and closed if it can, before the list has a caller outside the desktop.

## Checks

An app that runs, one that does not, one that is removed between the list and the press, one that never answers, one
that refuses, one that needs a terminal, a line whose place for a file is left out, and a request given up. The time from
the call to the first frame is measured, for a cold app and for one that runs.
