# @rouge-kit/apps

Opening files in other apps, the apps that open them, starting an app, opening Settings at a page, and matching
names against the filters of a file dialog. It runs in the calling app, with that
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
| `openFiles(paths, options?)` | Opens each file in the default app for its kind: Return on a selection. One answer for each path, in their order. |
| `openFilesWith(paths, appId, options?)` | The same, all in this app, once. |
| `startApp(appId, options?)` | Starts an app, or has the one that runs come forward: a press on its icon. The section "Starting an app" has the rest. |
| `askApp(appId, action, options?)` | Asks one of the image's apps for an action it declares, and starts it if need be. For the desktop's parts and the apps we ship; its answers are `startApp`'s. |
| `openOwnSettings(row?)` | Opens Settings at this app's own page, for an app that declares `kit.hasSettings`. The section "The app's own settings". |
| `openSettings({ page, kind? })` | Opens Settings at a page, for the person to change something there. The section "A page of Settings" has the rest. |
| `appsForFile(path)` | The apps that declare the file's kind, by name. The default's id and whose choice it is (`defaultFrom`: `person`, `system`, or `onlyApp`), or the `reason` there is none. It starts nothing. |
| `appsForFiles(paths)` | For the Open With menu of a selection: `files`, what `appsForFile` says of each, and `common`, the apps that every file has. Empty, they have none in common; `undefined`, a file has no list, being missing or not readable. |
| `appsForKind(kind)`, `openableKinds()` | For Settings: the same as `appsForFile`, for a kind with no file at hand, and for every kind that an app opens. The section "Kinds of file" has the rest. |
| `saveDefaultApp(kind, appId)` | For Settings and "Always open with…": saves the app that the person chose for a kind. The section "Saving the person's choice" has its results. |
| `matchFilters(names, filters, options?)` | Which names of a folder each filter of a file dialog lets through. The section "Filters of a file dialog" has the rest. |

- **`path`** is absolute. A string is passed as UTF-8. A `Uint8Array` is read byte for byte, for a Linux
  name that is not text: its kind and its apps are found. An app of ours opens it, and so does any app
  reached on the bus; one started by its command answers `nameNotCarried`. No result repeats it.
- **No call shows a window.** With no default, `openFile` answers `needsChoice` with the apps, and
  opened nothing: show them, and call `openFileWith`.
- **Show that it waits.** The answer comes when the app has taken the file, usually well within a
  second, but it can take about 45 seconds: 10 for a disk that does not answer, 10 for the app to
  start and 22 for its answer. Do not send the same open twice meanwhile.
- **Call it first thing in the press's handler.** The app that opens the file then comes in front with the
  keyboard, for that press. Where a check must come first, take the press in the handler
  (`const press = takePress()`) and hand it on (`openFile(path, { press })`): the app comes in front only if
  the person has pressed and typed nothing since, within 10 seconds; else it opens without taking the
  keyboard. The same `press` goes to `openFileWith`, `openFiles`, `startApp` and `openSettings`, once. One
  taken in a piece of the shell names no app, so no app is shown as opening: the shell opens at once and
  does not need it.
- **Several files go in one call,** never in one `openFile` each: an app of ours takes at most 10 calls a
  second from one caller and refuses more (`refused`, `byApp`). The section below has the rest.
- **`options.signal`** gives the request up, and the promise settles at once: `canceled` if nothing
  was handed over, which then never is, else `noAnswer`. An app that was being started for the file may
  open all the same, without it.
- **A promise rejects only for a mistake in the code**: a path that is not absolute, or a native
  module older than the package.

## Several files

- **An app gets its files together, in the order you passed them:** an app of ours as one launch,
  `{ kind: "open", paths }`. How many windows it opens for them is its own choice. With `isInNewWindow: true`
  among the options it is asked for a new one, and leaves those it has open as they are (`Launch.isInNewWindow`).
- **Each file is judged by itself.** One that is missing, has no app or needs a choice has that answer,
  and the others open. To ask once for all the files of a kind, collect those that answered `needsChoice`
  and call `openFilesWith`.
- **An app takes or refuses its files together,** so its answer is that of each of them. One file outside
  Home, sent to an app that opens only what is in Home, keeps that app's others from opening.
- **One app comes forward,** the one of the first file that goes to any.
- **At most `MAX_FILES` (256) in one call.** With more, nothing opens and every answer is `refused`, `tooMany`
  (`appsForFiles`: `tooMany`). Say it before you ask.
- **At most 16 programs are started by one call.** Some apps take one file at a time and are started once for
  each. If such an app's files would need more starts than are left, it gets none of them, and each is
  answered `tooMany`. When one start fails or is not answered, the app's next files are not tried
  (`startFailed`). Apps of ours are not concerned: they get one launch, however many the files.
- **It answers when every app has.** The apps are asked at the same time. An app that is started once for each
  file can take longer than the 45 seconds; pass a `signal`. Giving up answers for each file: `delivered` if its
  app had taken it, `noAnswer` if it was on its way, else `canceled`.

## Starting an app

`startApp(appId)` takes an id of `apps.names` ([@rouge-kit/system](../system/README.md)): the list is there. It is
for the desktop's parts and the apps we ship. You may quit or close the app's last window right after: the process
ends once the request has, 3 s at most (not when a signal ends it). Wait for the answer only to know it. So too
for `openFile` and the rest that start an app.

| `kind` | With | |
| --- | --- | --- |
| `activated` | `app` | It ran, and was asked to come forward. |
| `started` | `app` | It did not run and has been started. |
| `canceled` | | Given up through the `signal` before it was asked anything. |
| `appMissing` | | It is not installed any more, or is disabled. |
| `refused` | `reason`, `app` | `byApp`: the app refused. `sandboxed`, with no `app`: this app runs in a sandbox. |
| `noAnswer` | `app` | It was asked, or was being started, and nothing came of it in time or before you gave it up. It may still open. |
| `startFailed` | `app` | It could not be started, or needs a terminal. |

- **An app that only its command line reaches is `started` every time,** also when a copy of it runs: any
  installed as a Flatpak, for one. Only the compositor knows its windows. The dock brings one forward by
  itself, and calls this when there is none.
- **It comes in front for a press,** as with a file. With no press it opens behind, or asks for attention.
- **An app that is not listed starts too** (`isUnlisted`): what to show is the caller's.

## A page of Settings

An app cannot change a setting, such as which app opens PDF files. It can take the person to the page:

```ts
const result = await openSettings({ page: "apps.defaults", kind: "application/pdf" });
```

- **Only for a press by the person,** first thing in its handler: a button such as "Choose the app for PDF
  files…". Never by itself, at start or on a timer. Nothing checks this yet, so it is yours to keep.
- **`page`** is one of a short list: `apps.defaults`, Default Apps; `battery`; `sound`; `wifi`; `bluetooth`;
  `keyboard`. `BUILT_SETTINGS_PAGES` says which of them Settings has, for a row that offers one. `kind` is for
  `apps.defaults`: the kind of file it is about, or `x-scheme-handler/https` for the browser and `x-scheme-handler/mailto` for mail. The links of
  Settings itself (`x-scheme-handler/rouge-settings`) have no app to choose, and reject.
- **It answers `delivered` or `unconfirmed`,** and no more: not whether the page has that kind, which app is
  the default, or what the person did.
- **`unconfirmed` means that nobody confirmed it,** not that nothing happened. Settings may be missing, or it may
  have the request and still open. Say that Settings did not answer, if you say anything.
- **A page or a kind that is not well formed rejects:** a mistake in the code.
- **It goes to the system's own Settings,** whatever other app says it takes such links. Where there is none,
  or in a sandbox, the answer is `unconfirmed`. Sandboxed apps will send the same link through the portal;
  that is not built.

Settings gets the link as a launch (`{ kind: "link", uri }`) and reads it with `readSettingsLink(uri)`: the page
and the kind, or `undefined` for a page that is not on the list. It never shows the link's text, and does not say
who asked, since it cannot know. It looks the kind up with `appsForKind`.

## The app's own settings

An app with settings of its own says `"hasSettings": true` under `kit` in its package.json. They are
shown on its page in Settings (D578). The Settings command and Command-comma open it where the app
handles neither (the key only where Command is the shortcut key; where the person chose Control, the
menu's command alone); a button or an item of the app's own calls `openOwnSettings`:

```ts
const result = await openOwnSettings("text-size"); // The row is optional.
if (result.kind === "notOpened") setNotice(t`Settings could not be opened.`);
```

It works in a sandbox: the desktop sees which app asks, so there is nothing to say about oneself, and it
answers only right after the person's press in the app.

## Kinds of file

For Settings' Default Apps, which shows the default for a kind when there is no file:

```ts
const all = await openableKinds();
if (all.kind === "kinds") show(all.kinds);
const one = await appsForKind("application/pdf");
```

- **It says what `appsForFile` says of a file of that kind,** by the same rules: `apps`, `defaultId`, `defaultFrom`
  and `reason` mean the same. Each call reads everything again and changes nothing.
- **`openableKinds`** has every kind that an app opens, and every kind that the person chose an app for, also when
  that app is gone (`savedAppUnavailable`), so that the choice can be repaired. The web and mail come first and are
  always there.
- **Kinds that installed apps define** (a project file of an app's own, T3138) are among them, with the app's name for
  the kind and its endings. The system's kinds win: an app's is used only for a name that the system does not know.
  The apps service reads the definitions; without it there are none.
- **`group`** tells links from files. `web` is `x-scheme-handler/https` and `mail` is `x-scheme-handler/mailto`.
- **The browser is one choice for http and https.** Ask for https. `x-scheme-handler/http` answers `unknownKind`,
  which does not mean that there is no browser. `saveDefaultApp` saves both.
- **`name`** is the system's name for the kind in the session's language ("PDF document"), and `extensions` are the
  endings of such files. The web and mail have no name, and a kind may have none: show its endings then, or
  `fileKind`.
- **`nameLanguage`** says which language that `name` is in, as a BCP 47 tag. It need not be the interface's, and one
  list can hold two: a kind without a translation has its untranslated name. Compare and search each name by the
  rules of its own language ("İzmir" matches "izmir" by Turkish rules only), and what the app translated itself by
  the interface's. **It is missing where the system's file does not say,** as for the untranslated name (English by
  habit): the app then compares that name in the interface's language.

  ```ts
  const locale = row.nameLanguage ?? languageTag(language);
  const matches = row.name?.toLocaleLowerCase(locale).includes(query.toLocaleLowerCase(locale));
  ```

  The session's language does not change while a program runs, so there is nothing to follow: a new call gives the
  same languages. The names of apps say no language.
- **`fileKind`** is the system's own name for the kind. Asked with another one (`image/x-png`), the answer has that
  one (`image/png`), as Files does.
- **`unknownKind`** is a kind that no file here can have. One that no app opens is another thing: it is answered
  with empty `apps`, and is not in the list.
- **A kind from a link can be passed as it is.** It is checked, and nothing of the text comes back. Show what the
  answer says, never what was asked. The links of Settings itself are `unknownKind`: there is no app to choose.
- **`unavailable`:** `sandboxed`, or `timedOut` when the system's disk did not answer.

### Saving the person's choice

For Settings, and for "Always open with…" where a person picks an app:

```ts
const result = await saveDefaultApp("application/pdf", app.id);
if (result.kind !== "saved") say(result);
```

- **Only for a choice that the person makes there.** An app that wants to be the default opens Settings at the
  kind (`openSettings`), and the person decides.
- **`appId`** is one of the kind's `apps`. Another one, or one that was removed meanwhile, is `appUnavailable`.
- **Save also the app that is the default already,** when its `defaultFrom` is `onlyApp` and the person picks it:
  a second app that is installed later then changes nothing.
- **`saved`** means that the choice was read back. The next `appsForKind` and the next file opened go by it.
- **Two apps may save at the same moment,** Settings and Files say: each waits for the other, for up to 10 seconds,
  and both choices are kept. One that waited in vain is `timedOut`, and is not written later.
- **`didOthersChange`,** of `saved` and `failed`: choices for other kinds changed meanwhile. Only a program that is not
  ours can do that, since it does not wait for us, nor we for it. Nothing is put back. Read all the kinds again,
  and say it.
- **`choicesUnreadable`:** the list of the person's choices has something that would make the system's tool lose the
  others. Nothing was written. `appsForKind` may still show a default, for it passes over a damaged line.
- **`failed`:** nothing was written, or for the web only http. It can be saved again.
- **`unavailable` with `timedOut`:** it is not known whether it was saved. Say so, and read the kind again.
- **Opening a file and saving "always" are two calls.** Open the file first: the save never
  holds it back. The app tries neither again by itself.
- **There is no way back to "no choice" yet** (T575): offer another app, and no reset.
- The system's own tool (`gio mime`) writes the list, on Linux only. It drops comments that someone wrote in it.

## Filters of a file dialog

An app that asks for an Open or Save dialog can send filters: "Images" for `image/*`, "Text" for `*.txt`.
`matchFilters` says which names of a folder each of them lets through. It is for the app that shows the dialog.

```ts
const result = await matchFilters(names, filters, { signal });
if (result.kind === "matched") {
  const isShown = result.matches.fits(row, filter);
}
```

- **Pass all the filters in one call.** When the person chooses another one, the answer is already there.
- **`names`** are those of the folder's files, as text or as bytes. Leave folders out and show them always.
  Answers go by the index in your list, so your own bytes stay as they are.
- **No file is looked at.** A name is matched by its text alone, so nothing is read and no access is needed.
- **A kind** (`text/plain`, `image/*`) lets through every file of that kind, and of the kinds that belong to it:
  `text/plain` shows `x.py` too. The case of the name does not count.
- **A pattern** (`*.png`) keeps its case: `*.png` does not show `A.PNG`, and `*.[pP][nN][gG]` does.
- **A file that fits any kind or pattern of a filter is let through.** `*/*`, `application/octet-stream` and the
  pattern `*` let through every file. A filter with neither kinds nor patterns lets through none.
- **`isUnknown(row)`** is true for a name that the image's MIME database has no kind for. A filter by kind then
  cannot tell, and does not let the name through: give the person a way to choose such a file all the same.
  When no filter of the call needed the database, it is false for every name.
- **A name that is not text** is matched with a stand-in character for what is not text, so `*.png` still finds
  it. That is for the match alone and can differ from the label you show: pass the name's own bytes, and tell
  two files apart by those.
- **At most `MAX_NAMES` (65,536) names in one call,** 256 filters, and 2,048 kinds and patterns in all, each of at
  most 255 bytes. Past one of these it rejects. Pass a longer folder in several calls.
- **It runs on a thread of its own.** `signal` gives it up at once (`canceled`): use it when the person leaves
  the folder. Filters come from another app and can be made to take long, so show the folder without waiting.

## Dialogs for other apps

A sandboxed app does not draw its own Open and Save dialogs: it asks the desktop, which has Files show them.
`serveFileRequests` is Files' side of that. No other app is ever asked.

```ts
const stop = serveFileRequests({
  serves: ["openFiles", "openSeveralFiles", "openFolders", "save", "filters", "access"],
  choose: async (request, turn) => {
    const picked = await dialogs.open(request, turn.signal);
    if (!picked) return { kind: "canceled" };
    const result = await turn.pinChoice(picked);
    // …say what `changed`, and let the person go on
    return { kind: "chosen", choice: result.choice, filter: picked.filter, access: picked.access };
  },
  active: () => dialogs.all.map(({ id, isShown }) => ({ id, isWaitingForPerson: isShown })),
});
```

- **Call it once, before the first render,** and declare `runsWithoutWindow` in `package.json`: the desktop starts
  Files for a request, and no window of its own opens. What comes before the call waits for it.
- **`choose` is called once for each request.** Several can be open at once. What `serves` leaves out is refused
  before `choose` hears of it. Without `openSeveralFiles`, a request for several files asks for one.
- **When `turn.signal` is aborted, close the dialog at once.** The app that asked is gone or gave up, and nothing
  you answer goes anywhere.
- **What another app wrote is shown as text and nothing more.** `app.name` alone is safe as a name: it is that of
  the installed app. `title` and `acceptLabel` are the app's own words, `parent` is for the dialog's window alone, and
  `folder` and `file` may not exist.
- **`request.access`: the person chooses whether the app may save, or only read.** The choice begins with what it says,
  each time. Return what the person left it at as `access`; if you leave it out, the app can only read. Without
  `request.access` there is no choice: show none, and say nothing of reading only. Name `access` in `serves` only once you
  draw it: until then the app gets what the choice begins with.
- **Folders:** `request.picks` is `folders`. The folder that is shown is the item with the name `""` and the folder's own
  identity. An app gets a folder with all that is in it, so not every one can be given: `pinChoice` answers `notAllowed`
  for Home as a whole, a hidden folder in it, and what is neither in Home nor on a disk that was put in.
- **Confirm with `pinChoice`.** Pass the folder and each item as `identifyEntries` of `@rouge-kit/fs` saw them when
  the person chose. It looks at them once more and holds them. Only what it `pinned` can be sent.

| `kind` | With | |
| --- | --- | --- |
| `pinned` | `choice` | Everything is as it was shown. Return it as `chosen`, or let it go with `releaseChoice`. |
| `changed` | `items` | These are now other files, are gone, or took a name that was free. Show them again, and ask again before anything is replaced. |
| `notAllowed` | `items` | No app can be given these: a link, a pipe, a device, a folder where files are chosen, or a folder as above. |
| `folderUnavailable` | | The folder is gone, is another one, or could not be opened. |
| `nameRefused` | `items` | A save: new names that the folder's disk does not take, as FAT, exFAT and NTFS do with `what?.txt` ([the names](../fs/README.md#names-that-a-fat-exfat-or-ntfs-disk-does-not-take)). |
| `noRoom` | `items` | A save over these files on an NTFS disk with too little room. There, with none left, saving can lose the old file. |
| `roomUnknown` | `items` | The same, and the disk did not say how much room it has. Do not tell the person that it is safe. |
| `noAnswer` | | The disk stood still for 5 seconds, or it took 30 in all. The person can try again or choose another place. |
| `superseded` | | Another `pinChoice` or `releaseChoice` came after it, or the request ended. It comes at once. |

- **Many files on a slow disk can take up to 30 seconds.** Show that the dialog is at work, and keep Cancel
  working: call `releaseChoice`, and `pinChoice` answers `superseded`.
- **Hold what the person selects, where you can** (`holdEntries` of [@rouge-kit/fs](../fs)): pass the hold of the
  folder as `folderHeld` and of each item as `held`, beside the identities. A held item must then still be what has its
  name, also on a FAT or an exFAT stick, where no identity says so: another file under the name is `changed`, for Open
  and for Save over a file. Keep the holds until `pinChoice` has answered, and release them when the dialog closes: what
  is held keeps its volume from being ejected. A hold let go of by then (`releaseHeld` at an eject) answers
  `folderUnavailable`. **The dialog never refuses Replace on FAT or exFAT for lack of a hold:** an item without one
  (`holdEntries` said `unavailable` or `failed`, or a new name) is compared by its identity alone, as below.
- **On a USB stick or a network folder nothing may prove which file is which.** The choice then goes on: of what is
  not held, only a file that is gone, or one that took a free name, is `changed` there. A row that `identifyEntries`
  could not prove on another disk is `changed` if it can be proved now: ask again, and let the person look.
- **`active` says which requests you have,** when the desktop asks. One that is not in it for 15 seconds is ended.
  If it throws, the log says so, and your requests stand as you last said.
  `isWaitingForPerson` is true from the dialog's first picture until it closes, `pinChoice` included. The person has
  no time limit. What you do before and after has one: about 10 seconds from the close to the answer.
- **When Files quits,** a request that `choose` was called for has failed. One that it was not called for goes to the
  next Files.

## Show in Files

An app that measured an item (a large file, in Settings' Storage) asks Files to show it, selected, and hears
whether it did ([the design](../../docs/proposals/show-in-files.md)). Opening its folder (`openFile`) says only
that the launch was handed over.

```ts
const result = await showInFiles({ folder, name, was: { folder: folderIdentity, item: itemIdentity } });
```

- `folder` is the path from Home ("" for Home itself) and `name` the entry's name, as exact bytes where they are
  not text. Never make them from what is shown.
- `was` is what `identifyEntries` ([@rouge-kit/fs](../fs)) said of both, each `identified`. Take them before and
  after reading the size. Without both, do not offer the action.
- Call it in the press's handler. Disable the button until it answers.

| `kind` | `reason` | What to say |
| --- | --- | --- |
| `shown` | | Nothing: Files shows it |
| `changed` | | The file is no longer there |
| `refused` | `notInHome`, `notAllowed`, `notSupported` | Files cannot show it |
| `refused` | `busy` | Nothing: the first request goes on |
| `unconfirmed` | `noProof`, `noAnswer` | Not known. Never ask again by itself |

**Files' side** is `serveShowRequests`, called once before the first render; no other app is ever asked.
`turn.comeForward()` raises a window only with that request's own press, while the request lives, and returns
`false` once nobody waits: move nothing then.

```ts
serveShowRequests(async (request, turn) => {
  // Compare folder and item with request.was, by identifyEntries. Nothing of a window has changed yet.
  // Differ: return { kind: "changed" }, or { kind: "unconfirmed", reason: "noProof" }.
  turn.comeForward(windowId); // then the one visit, with the row selected and in view
  const { isShown } = await presentedIn(windowId, { signal: turn.signal });
  if (!isShown) throw new Error("the window went before it showed the item");
  return { kind: "shown" };
});
```

It has 5 seconds. After them, or once the app quits, `turn.signal` is aborted and `comeForward` does nothing.
`comeForward` brings the `<Window>` of that `id`, or with none the one used last, or else the next that opens.
`presentedIn` (`@rouge-kit/react`) is answered by that window alone, not by another that changed too.
Say `shown` only if the frame shows the folder and the item that were compared: if the person has gone elsewhere
meanwhile, throw, which answers `noAnswer`. Kit logs a failure's name and code only; log no path yourself.

## What a request came to

For a file. Only `delivered` handed the file over, and `noAnswer` may have. No second app is ever tried.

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
| `nameNotCarried` | `app` | The app cannot be given this name: it is not text and the app is started by its command, or it is too long. |
| `refused` | `reason`, `app` | `notInHome`: the app opens only what is in Home, and the file is not. `byApp`: the app refused for another reason of its own. The next two have no `app`, and `appsForFile` gives them too. `temporaryFolder`: the file is in `/tmp` or `/var/tmp`, or reached through one: no app is given it from there (below). `sandboxed`: this app runs in a sandbox, where files are not opened this way yet. `tooMany` has no `app` either (above). |
| `noAnswer` | `app` | The app was asked and gave no answer in time. It may have the file: do not send it again. |
| `startFailed` | `app` | The app could not be started, ended while it was starting, or needs a terminal. |
| `closedBeforeDelivery` | | The file's external drive was closed before the file was handed over: nothing went out. |

- **`closedBeforeDelivery`:** a drive that nobody uses is closed by itself. Open the volume again
  (`disks.open`), find the file by its place in the volume (its old path is dead), and ask anew: that
  is not sending twice. Of several files, each answer says whether it went out; ask again only for
  those that did not.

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
- **A name that is not text goes only where bytes can**: to an app reached on the bus, as an address
  whose escapes stand for them, and to one started where there is no user manager. Everywhere else it is
  `nameNotCarried`, whether the app takes a path or an address.
- **The app is given the path, not the file you looked at.** If another document takes that name while the app is
  starting, the app opens the new one, and the answer is `delivered`. Nothing is looked at again before the path is
  sent. An app of ours looks at what is there when it gets the path: a file that is gone is `fileUnreadable`, with no
  `code`, and none of the files sent with it are taken.
- **More than three files on a disk that does not answer** can keep those after them in the call from being
  looked at: all are then `fileUnreadable`, `ETIMEDOUT`, after 10 seconds. The files before them still open.
- **An app whose program is on a disk that does not answer** is listed all the same, and its files are
  `startFailed`. Whether it is there is not known, and another app is not used in its place unasked.
- **One app has at most 64 entries and 1,024 kinds,** all its entries together; the person's own folder of apps, 512
  entries. The rest is left out, the last by name first, and the log says so once. No real app comes near it, and
  one that does takes no other app's place.
- **An entry that would have a shell run the file's name is left out** (`sh -c %f`, `sh -c 'view '%f`): a
  name can hold a command. `sh -c 'view "$1"' sh %f` is taken.

## Checks

`yarn test` in this folder. The rules and hostile entries are checked in Rust
(`crates/core/src/apps.rs`, `crates/core/tests/entries_hostile.rs`). `test/openFile.test.mjs` opens
files and starts apps in real processes, on Linux, with the native module built with the checks' hooks. What a
filter lets through is checked in `crates/core/src/filters.rs`, and the call in `test/matchFilters.test.mjs`. The
dialogs of other apps are checked in `crates/core/src/file_requests.rs` and `test/serveFileRequests.test.mjs`, with a
stand-in for the desktop's portal service. That a kind has the apps of a file of it is checked in
`crates/core/src/apps/kinds.rs`.
