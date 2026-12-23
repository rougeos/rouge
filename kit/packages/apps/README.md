# @rouge-kit/apps

Opening a file in another app, and the apps that open it. It runs in the calling app, with that
app's permissions; there is no service behind it. How a default is found, and why, is in
[docs/proposals/default-apps.md](../../docs/proposals/default-apps.md); how it is built is in
[docs/proposals/open-file.md](../../docs/proposals/open-file.md).

```ts
// src/useOpenItem.ts
import { useState } from "react";
import { openFile, type OpenResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";

export interface OpenItemController {
  readonly isOpening: boolean;
  /** What the last request came to, unless the app took the file. */
  readonly failure: OpenResult | undefined;
  readonly open: (path: string) => Promise<void>;
}

export const useOpenItem = controller(function useOpenItem(): OpenItemController {
  const [isOpening, setIsOpening] = useState(false);
  const [failure, setFailure] = useState<OpenResult>();
  const open = async (path: string) => {
    setIsOpening(true);
    const result = await openFile(path);
    setFailure(result.kind === "delivered" || result.kind === "canceled" ? undefined : result);
    setIsOpening(false);
  };
  return { isOpening, failure, open };
});
```

| Call | |
| --- | --- |
| `openFile(path, options?)` | Opens a file in the default app for its kind: a double click, Open. |
| `openFileWith(path, appId, options?)` | Opens it in this app, once: a line of the Open With menu. It changes no default. |
| `appsForFile(path)` | The apps that declare the file's kind, by name. The default's id and whose choice it is (`defaultFrom`: `person`, `system`, or `onlyApp`), or the `reason` there is none. It starts nothing. |

- **`path`** is absolute. A string is passed as UTF-8. A `Uint8Array` is read byte for byte, for a Linux
  name that is not text: its kind and its apps are found, and most apps answer `nameNotCarried`. No
  result repeats it.
- **No call shows a window.** With no default, `openFile` answers `needsChoice` with the apps, and
  opened nothing: show them, and call `openFileWith`.
- **Show that it waits.** The answer comes when the app has taken the file, usually well within a
  second, but it can take about 45 seconds: 10 for a disk that does not answer, 10 for the app to
  start and 22 for its answer. Do not send the same open twice meanwhile.
- **Several files** are opened one after the other for now, each answer awaited. An app of ours takes at most
  10 calls a second from one caller and refuses more (`refused`, `byApp`).
- **`options.signal`** gives the request up, and the promise settles at once: `canceled` if nothing
  was handed over, which then never is, else `noAnswer`. An app that was being started for the file may
  open all the same, without it.
- **A promise rejects only for a mistake in the code**: a path that is not absolute, or a native
  module older than the package.

## What a request came to

Only `delivered` handed the file over, and `noAnswer` may have. No second app is ever tried.

| `kind` | With | |
| --- | --- | --- |
| `delivered` | `app` | The running app took the file, or was started with it. Never say "opened": the app may still decline it. |
| `canceled` | | Given up through the `signal` before anything was handed over. |
| `needsChoice` | `fileKind`, `apps`, `reason` | `noDefault`: several apps could, and nobody chose. `savedAppUnavailable`: the app the person chose is gone, or no longer opens this kind. `choicesUnreadable`: the list of their choices cannot be read, so none can be saved; a file can still be opened once. In all three, `apps` may hold only one. |
| `noApp` | `fileKind`, `reason` | No installed app declares this kind. |
| `fileMissing` | | Nothing has this path. |
| `fileUnreadable` | `code` | The person may not read it (`EACCES`), or its disk or network folder failed (`ETIMEDOUT` when it did not answer). No `code`: the app could not read it. |
| `appMissing` | | `openFileWith`: that app is not installed any more, or is disabled. |
| `kindNotOpened` | `app`, `fileKind` | The app does not open this kind. |
| `nameNotCarried` | `app` | The app cannot be given this name: it is not text, which few apps can be given yet, or it is too long. |
| `refused` | `reason`, `app` | `notInHome`: the app opens only what is in Home, and the file is not. `byApp`: the app refused for another reason of its own. The next two have no `app`, and `appsForFile` gives them too. `temporaryFolder`: the file is in `/tmp` or `/var/tmp`, or reached through one: no app is given it from there (below). `sandboxed`: this app runs in a sandbox, where files are not opened this way yet. |
| `noAnswer` | `app` | The app was asked and gave no answer in time. It may have the file: do not send it again. |
| `startFailed` | `app` | The app could not be started, ended while it was starting, or needs a terminal. |

- **`fileKind`** is a MIME type, for code and never to show.
- **An app's `name`** is safe to show, and is the only text of a result that is.
- **On a Mac, in development,** no app is installed this way: every file gives `noApp`.

## Limits

- **An app is offered only when its entry has a place for a file.** Of 449 real entries that declare a
  kind, 39 have none and are left out. Some systems add the file at the end of such a line; here the app
  is not offered, since nothing says that it would read it.
- **A file in `/tmp` or `/var/tmp` is given to no app.** An app can have a private folder under those
  names, and the same path is then another file for it. Say so, and that a copy in another folder opens.
  A link that leads through one of them counts too.
- **A name that is not text goes only where bytes can**, whether the app takes a path or an address: today
  to an app that is started where there is no user manager. Everywhere else it is `nameNotCarried`.
- **An entry that would have a shell run the file's name is left out** (`sh -c %f`, `sh -c 'view '%f`): a
  name can hold a command. `sh -c 'view "$1"' sh %f` is taken.

## Checks

`npm test` in this folder. The rules and hostile entries are checked in Rust
(`crates/core/src/apps.rs`, `crates/core/tests/entries_hostile.rs`). `test/openFile.test.mjs` opens
files in real processes, on Linux, with the native module built with the checks' hooks.
