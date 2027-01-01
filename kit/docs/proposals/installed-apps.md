# The installed apps, and starting one by its id

**State: built** (T773, 2026-12-23). How it works now is in
[packages/apps/README.md](../../packages/apps/README.md) (`startApp`) and
[desktop/system/README.md](../../../desktop/system/README.md), "`apps`" (the list).

Approved by the framework's coordinator on 2026-12-23. For the launcher
(T204), the dock (T780), the apps folder in Files (T771) and Task Manager (T506). It adds to
[app-names.md](app-names.md) (T613) and to the note on icons (T869), whose reader it uses, and to
[open-file.md](open-file.md) (T625), whose way of reaching an app it uses.

## In short

- **The list is not made here.** The system helper's family `apps` reads the entries, follows what is installed and
  removed, and gives each app's name and icon. `@rouge-kit/system` already has its value. A second function with the
  same list would be a second list.
- **The list is `apps.names`** (`AppNames`). It gets two more facts about each app: that its entry asks not to be
  listed, and that it is the system's own.
- **What is new is `startApp(id)`,** in `@rouge-kit/apps`: the running app comes forward, or the app is started.

## The two facts

They are added with the icons (T869), so that the reader changes once. `apps` in the value has each app once, by its own
id. A list of apps to start goes over `apps`, never over `names`, which holds the other ids of an app's windows too.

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
  | { readonly kind: "activated"; readonly app: TargetApp }
  /** It did not run, and has been started. */
  | { readonly kind: "started"; readonly app: TargetApp }
  /** Given up through the `signal` before anything was asked. */
  | { readonly kind: "canceled" }
  /** It is not installed any more, or is disabled. */
  | { readonly kind: "appMissing" }
  | { readonly kind: "refused"; readonly reason: "sandboxed" }
  | { readonly kind: "refused"; readonly reason: "byApp"; readonly app: TargetApp }
  /** It was asked and did not answer in time. It may still open. */
  | { readonly kind: "noAnswer"; readonly app: TargetApp }
  /** It could not be started, or needs a terminal. */
  | { readonly kind: "startFailed"; readonly app: TargetApp };
```

- **An app of ours, and any other that is reached on the bus,** is asked with `Activate`, by the same steps and the
  same checks of who holds its name as a file is handed over. It has one process, so the answer can say which of
  the two happened.
- **An app with a command line only** is started by the user manager with its line, the places for files left out. It is
  `started` every time: whether another copy runs, and which window is its, only the compositor knows. So the dock
  brings the windows of a running app forward by itself, and calls this when there is none.
- **Coming forward.** `startApp` asks for the token of the press being handled (`launchEnvironment()`, T511) before
  anything else, and passes it on: in the call to an app on the bus, in the environment of one that is started. Its
  caller does nothing for it. So the app comes in front with the keyboard for a press in the dock or the launcher, and
  stays where it is, asking for attention, when nobody pressed.
  - From an ordinary window there is no token yet: the app opens all the same, maybe behind.
  - `openFile` gets the same in this step.
- **Same bounds as opening a file:** 10 seconds to start, 12 for the answer, and a `signal`.
- **Asked to start, it may have it.** From that moment a start that is given up, or that nobody answers for, is
  `noAnswer`. A file is different: until the app is there and is sent the file, giving up is `canceled`.

## Settled

By the framework's coordinator, 2026-12-23:

1. **One list, in `@rouge-kit/system`.** The task's `installedApps()` is not made.
2. **`activated` and `started` are two answers,** with the limit above for apps that have a command line only.
3. **Only the desktop's parts and the apps we ship** have the list and `startApp`, until the owner says otherwise. What
   a person has installed is private.

## What a sandboxed app can reach

Not the list. Read in our sources and Flatpak's, not tried on a running image.

- **The helper** is left out of the framework's extension for sandboxed apps
  ([framework.bst](../../../os/elements/delivery/framework.bst)). The value stays unknown there. An app that brings a
  helper of its own runs it inside its own sandbox.
- **The entries** are not in its files. It has its own `/app` and the Platform's `/usr`; Flatpak hides the person's
  Flatpak folder, and the ceiling ([flatpak-ceiling.md](../../../os/docs/flatpak-ceiling.md)) gives no folder but
  `~/files`.
- **The apps service's socket** is under the person's runtime folder, where an app sees nothing without a grant.
- **`startApp` answers `sandboxed`,** as opening a file does.

A program outside a sandbox can read the entries itself. For those, the third ruling is a rule for what we write and
offer, not something the system holds.

## Checks

- An app that runs, one that does not, one that is removed between the list and the press, one that never answers, one
  that refuses, one that needs a terminal, a line whose place for a file is left out, and a request given up.
- For a press in the shell, the app is in front with the keyboard, running or not. With no press it stays behind.
- The time from the call to the first frame is measured, for a cold app and for one that runs.
