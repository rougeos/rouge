# Open, Save and Open With for every app: what stands between the portal and Files

**State: partly built** (T625, T935). Built: what Files gets in its code (section 3;
[packages/apps/README.md](../../packages/apps/README.md), "Dialogs for other apps") and the service
that answers the portal ([its page](../../../desktop/portal/docs/file-dialogs.md)). Not yet: Files'
side, and the compositor's (T664).

A design for the kit, apps and OS coordinators (T625, step 2; T659, T340, T341). Both outside readers have
read it, and their findings are worked in. "Read" means read in the source of the
image's portal, xdg-desktop-portal 1.22.1. "Tried" means seen on 2026-12-23 with a real portal, 1.22.2,
and stand-ins for Files and for the service (section 9). Nothing has been tried with Files or on the image.

The owner has decided that Files draws the Open and Save dialogs, in its own process (D508, D509).
This says who answers the portal, and what happens when Files crashes or hangs.

## 1. What the portal does by itself

A sandboxed app asks the portal, the portal asks one program of the desktop's (its backend), and that
program shows the dialog and answers.

- **It waits for ever for a backend that does not answer** (read; tried for 20 seconds). A person may take
  an hour to choose.
- **A backend that ends is noticed.** The asking app is told that the request ended (response 2, not
  the 1 of a person's cancel) (read, tried).
- **An app that goes away or gives up** makes the portal call `Close` on the request, which the backend
  must serve (read, tried).
- **It gives access itself.** The backend answers with `file:` addresses, and the portal opens each to
  the asking app alone. So a dialog that is not confirmed gives nothing.
- **An answer to Open that leaves out `writable` gives write access** (read; the interface's own text
  says the default is no). Ours always says it.

So a crash of Files is covered whoever answers the portal, and a hang is not.

## 2. Who answers the portal

| | Files itself | A process for the dialogs | The desktop's one portal service (T340) |
| --- | --- | --- | --- |
| Files crashes | requests end, by the portal | requests end, by our process | the same |
| Files hangs | **every app's Open and Save waits for ever** | requests end after a bound | the same |
| Another process to run | none | one, for this only | none of its own: the service exists for the system's appearance too |
| A fault in it takes along | nothing more than Files | the dialogs | every portal of the desktop, until it is started again |
| What must be reviewed | Files, a whole app, reached by every sandbox | a small program | a small program, reviewed once for all portals |

**Decided by the owner on 2026-12-23: the desktop's portal service** (T692, D521: "Use the shared desktop
portal service"), one service of the desktop for every portal (T340). Files draws each dialog, and the
service ends a request that Files no longer answers, without ending Files or a copy it is making. A person
who is still choosing has no time limit. Which access an app gets to an opened file is a separate question
(T625).

The service draws nothing and reads no file of the person's. The dialogs become two of its interfaces, so
this adds no process of its own, as the apps coordinator prefers. It does change the order: the service
comes with the dialogs or before them.

**No process that runs today fits.** The compositor must not: a fault there ends the session. The menu
bar and the dock are apps like Files and can hang like it. `kit-system` belongs to the app that
started it.

## 3. The names

- **To the portal:** `org.freedesktop.impl.portal.desktop.rouge`, at `/org/freedesktop/portal/desktop`,
  started by the bus as a unit of the session. Its interfaces here: `FileChooser` and `AppChooser`
  (Open With).
- **To Files:** an interface of ours on Files' own name: `Choose`, `Close` and `Alive`. Their types, limits
  and errors are in `desktop/portal/docs/file-dialogs.md` (T935), sections 3 to 6. Where the two pages differ,
  that one holds.
  - None of the three starts Files. The service has it started first, with no ordinary window, and sends them
    to the process that then holds Files' name.
  - `Alive` is answered by the app's own code, not by the framework's bus thread, which goes on answering
    when the app hangs.
  - `Alive` gives each request with a number: 0, its dialog is not on the screen yet; 1, the person has it; 2, it
    is over, and the choice is being handed over. Files' code says only whether the person has it. The framework
    makes a 2 of "no" once the code has said "yes", or has called `pinChoice`. It can turn back to 1.
  - A message holds 512 KB of arguments at most. A `Choose` past that is answered `Failed`.
- **The id is the service's own**, never used twice, and not the portal's path for the
  request. The asking app chooses the end of that path and can use it again (tried), so a late answer to
  one request could be taken for the next.
- **A request that is canceled before Files holds its name is never sent to it** (the kit coordinator,
  2026-12-23). Files may then start and find nothing to show, and it opens no window for that.

### What Files gets in its code

Decided by the kit coordinator on 2026-12-23: one `AbortSignal` for each request, each request delivered
once, and an answer after a cancellation dropped by the service. The types below fit Files' own module, as the
apps coordinator said the same day (T845, T659). What an answer holds, and `pinChoice`, are from the reading of
T935's page, and taken by the kit coordinator the same day. `Identity` and `EntryIdentity` are those of
`@rouge-kit/fs`. They are built in `packages/apps/src/fileRequests.ts`, but for the modal mark (T664).

```ts
/** Files registers this once, before its first render, as `onLaunch`. Returns what removes it. */
export function serveFileRequests(server: FileRequestServer): () => void;

export interface FileRequestServer {
  /** What Files can show. The rest is refused before `choose` hears of it. */
  readonly serves: readonly Served[];
  /** Called once for each request. It settles with what the person did. A rejection is a failure. */
  readonly choose: (request: FileRequest, turn: RequestTurn) => Promise<FileAnswer>;
  /** The requests that Files has: those it works on and those whose dialog the person has. */
  readonly active: () => readonly ActiveRequest[];
}

export interface ActiveRequest {
  readonly id: string;
  /** The dialog is on the screen and the person has it, from its first picture until it closes: also while
   *  `pinChoice` runs, for Cancel works meanwhile. The person has no time limit. Files' own work has one. */
  readonly isWaitingForPerson: boolean;
}

export type Served =
  | "openFiles" | "openSeveralFiles" | "openFolders" | "openSeveralFolders" | "save" | "saveSeveral"
  /** Requests that have filters, of whatever kind. */
  | "filters";

/** What belongs to one request, from the call of `choose` until it settles. */
export interface RequestTurn {
  readonly signal: AbortSignal;
  /** What the person confirmed: opens the folder, looks at each item in it, and holds the choice if all are
   *  still what the dialog showed. It sends nothing. A new call lets go of what the last one held, at once. */
  readonly pinChoice: (picked: Picked) => Promise<PinResult>;
  /** Lets go of what is held: the person went back to choosing. */
  readonly releaseChoice: () => void;
}

export type FileRequest = OpenRequest | SaveRequest | SaveSeveralRequest;

interface AnyRequest {
  /** Never the same twice while Files runs, also when the service was started again. */
  readonly id: string;
  /** Who asks, by the portal's word. The name is that of the installed app: safe to show. None: the app
   *  gave no id, or none is installed under it. */
  readonly app: { readonly id: string | undefined; readonly name: string | undefined };
  /** For the dialog's <Window>, and nothing else (section 7). None: a dialog of its own. */
  readonly parent: WindowParent | undefined;
  readonly isModal: boolean;
  /** The app's own words, cleaned and cut. None: Files' own. */
  readonly title: string | undefined;
  readonly acceptLabel: string | undefined;
  /** Where to begin. Not checked: it may be missing. */
  readonly folder: FilePath | undefined;
}

export interface OpenRequest extends AnyRequest {
  readonly kind: "open";
  readonly picks: "files" | "folders";
  readonly allowsSeveral: boolean;
  readonly filters: readonly FileFilter[];
  /** The filter to begin with: its index in `filters`, from 0. None: the app named none of them. */
  readonly filter: number | undefined;
}

export interface SaveRequest extends AnyRequest {
  readonly kind: "save";
  /** One name, never a path. */
  readonly name: string | undefined;
  /** The file that is being saved again. */
  readonly file: FilePath | undefined;
  readonly filters: readonly FileFilter[];
  readonly filter: number | undefined;
}

/** One folder for several files, whose names the app gives: each one name, and none twice. */
export interface SaveSeveralRequest extends AnyRequest {
  readonly kind: "saveSeveral";
  readonly names: readonly FilePath[];
}

export interface FileFilter {
  readonly name: string;
  /** MIME types ("image/*" too) and patterns of names ("*.png"). A file that fits one is shown. */
  readonly kinds: readonly string[];
  readonly patterns: readonly string[];
}

export type FileAnswer =
  | { readonly kind: "chosen"; readonly choice: PinnedChoice; readonly filter: number | undefined }
  | { readonly kind: "canceled" };

export interface Picked {
  readonly folder: FilePath;
  /** What `identifyEntries` said of the folder when it was shown. */
  readonly folderIdentity: Identity;
  readonly items: readonly PickedItem[];
}

export interface PickedItem {
  /** Its name in the folder, or "" for the folder itself. */
  readonly name: FilePath;
  /** What `identifyEntries` said of it while it was shown: `missing` for a new name. */
  readonly identity: EntryIdentity;
}

export type PinResult =
  | { readonly kind: "pinned"; readonly choice: PinnedChoice }
  /** Items that are now another file, are gone, or are there where nothing was: their indexes. Nothing is held.
   *  To go on with what is there now, ask `identifyEntries` again and call once more. */
  | { readonly kind: "changed"; readonly items: readonly number[] }
  /** The disk stood still for 5 seconds, or this took 30 in all. */
  | { readonly kind: "noAnswer" }
  /** The folder is gone, is another one, or could not be opened. */
  | { readonly kind: "folderUnavailable" }
  /** Items that no app can be given: a link, a pipe, a device. Their indexes. */
  | { readonly kind: "notAllowed"; readonly items: readonly number[] }
  /** Another `pinChoice` or `releaseChoice` came after this one, or the signal was aborted. Nothing is held. */
  | { readonly kind: "superseded" };

/** The open folder and its items. The framework's: Files only passes it on, to the same request. */
export interface PinnedChoice {
  readonly [pinned]: true;
}
```

- **The signal** is aborted when the asking app gives up or ends, when the service ends the request, and when
  the service itself goes away. It is already aborted if that came first. So Files never hears of a
  connection, and closes exactly the dialogs that nobody waits for.
- **A request that ends does not wait for Files' code.** With the signal, the framework answers the waiting
  `Choose` and takes the modal mark off the dialog, by itself and outside the app's JavaScript. So the asking
  window is free again also when Files' own code hangs. What `choose` settles with later goes nowhere.
- **`active` is Files' own list,** and `Alive` is answered with it, on the app's JavaScript thread. A request is in
  it from the call to `choose`, before any async work. The framework does not fill it in from the open
  promises: a dialog that Files lost would then be listed for ever.
  - It adds the requests that `choose` was not called for yet, which Files' code cannot know of.
  - If `active` throws, the framework answers with what the code said last. One mistake there would otherwise end
    every dialog, and all that come after.
  - When Files' code serves anew while an older part of it still has dialogs, both are asked.
- **Requests that come before Files has registered** wait for it, as launches do. A request opens no ordinary
  window and is no launch, so `onLaunch` hears nothing. The framework notes each as it comes off the bus, so a
  `Close` right behind it is not lost, and it has no answer for `Alive` until Files has registered. `choose` is
  not called for one that ended before Files' code came to it.
- **When Files is quitting,** a request it was not given yet is answered `Ending`, and the next Files gets it. One
  that `choose` was called for is `Failed`: a person who quits Files does not want it back. An `Alive` is answered
  `Ending` too, after them.
- **A request that Files cannot draw yet** is left out of `serves`. The framework answers it `NotSupported`, and
  the asking app gets response 2. Files never answers it in part or as another kind. A rejection of `choose` is
  `Failed`, whatever its reason.
- **At first Files serves** `openFiles`, `openSeveralFiles`, `save` and `filters`.
  - Folders wait for the owner: what an app may do with one is open.
  - `saveSeveral` waits for the portal's front end, which can lose which answer belongs to which name, and for a
    dialog that shows the folder and every new name before the person confirms. Nothing checks yet that its answer
    has no name twice, in capitals or not: that comes with it.
- **An Open that allows several** may be answered with one item. So one that `serves` has no
  `openSeveralFiles` for, or no `openSeveralFolders`, is not refused: Files is given it with `allowsSeveral`
  false.
- **A request with filters** (a list that is not empty) is `NotSupported` while `serves` has no `filters`. Most
  apps send them, so until Files can honor them it serves few requests, and the dialogs are not switched on
  for apps.
- **`FilePath`** is that of `@rouge-kit/apps`: text, or bytes for a name that is not text. The service passes
  `folder`, `file` and `names` byte for byte. A save's suggested name is always text, by the portal's own type.
- **`filter`** is an index in the request's own list, both ways, from 0. In an answer it is left out when the
  request had no filter or the dialog used none. The framework also leaves out one that is not in the list: the
  person's choice stands, and the log says so.
- **The items** are one for a save, and for `saveSeveral` one for each name, in the same order. Files may
  have changed a name, when the folder has a file called that already.

### From the person's choice to the answer

| | Who holds it | Until |
| --- | --- | --- |
| The identity of the folder, and of an item from when it is selected | Files, from `identifyEntries` | the dialog closes |
| The open folder | the framework, from `pinChoice` | the answer is sent, the next `pinChoice` or `releaseChoice`, the signal, or `choose` settling without it |
| The folder in the message | the service | its own look ends |

- **Files gives no descriptor and gets none.** It names the folder, and the framework opens it. So nothing has to
  be copied before Files closes a folder of its own.
- **The identity is taken when the person selects the item,** not at the confirmation (the kit coordinator,
  2026-12-23): what they chose is what they selected, not what was drawn before. Taking it for every row as the
  folder is listed waits for a measurement of 10,000 rows that shows no cost one can see.
- **A changed item is never part of a choice.** `pinChoice` answers while `choose` still waits, with what changed
  and with no choice, so that one nobody looked at cannot slip through. Files then does what the owner says of
  T929: it asks the person again, or takes the identity as it is now and calls once more. The types fit both.
- **`pinChoice` waits while the look gets on:** until no step was made for 5 seconds, and for 30 in all, its wait
  for a turn included. A step is the folder, opened and compared, and then each item; the service counts the same.
  Past either it answers `noAnswer`: the dialog stays, and says that the folder does not answer. Cancel works
  meanwhile: `releaseChoice` ends the wait at once.
- **There is one look at a time for one disk,** and four in all, so that a disk that does not answer holds up no
  dialog on another.
  - A link on the way to the folder is read from the disk that has it, in that disk's turn. So a network folder that
    hangs behind a link in Home does not hold up Home.
  - A disk is a mount here. Four mounts of one server that hangs take all four places, and every dialog's choice
    then answers `noAnswer` until it is back. This is accepted (the kit coordinator, 2026-12-23).
- **A request holds one choice at most** (the apps and the kit coordinator, 2026-12-23). A second attempt
  replaces the first, and the first one's folder is closed at once, though the dialog stays open. A slow
  `pinChoice` that a later one has overtaken answers `superseded`. `choose` fails if it settles with a choice
  that is no longer the one held, or with another request's.
- **"Cannot tell" is not "changed"** (the kit coordinator, 2026-12-23). FAT, exFAT, network folders and FUSE prove
  no item. There the choice goes on, as elsewhere in Files; stopping would refuse every file on a USB stick.
  An item that Files holds open (`holdEntries`, T2137) is compared too, and on FAT and exFAT a file that was
  replaced is `changed` then; a hold that was let go of is `folderUnavailable`.
  Whether a name is there needs no proof, so `identifyEntries` says `missing` on every disk (the same): a new name
  can be saved there, and one that is gone, or that something took, is `changed`.
- **What nothing proved when it was shown, and is proved now, is `changed`** (the same): another disk was put there,
  or the first look had failed. The person chooses again.
- **The proof is of the item that is open,** not of what has its name: another program can give a name to a second
  file, back to the first, and to the second again while it is looked at.
- **A link is never handed over,** also if the dialog lets one be chosen: any program that can write in the folder
  could have put it there, to a file it may not read. A folder reached through a link is opened as what it
  leads to, and what is chosen is in that one.
- **Between Files and the service** the item goes with its device and inode. That is a check against a mistake,
  not proof: some file systems give a number again at once.
- **Which rights the app gets** is the service's to say (section 10), so the request does not carry it.
- **It lives in `@rouge-kit/apps`,** though Files alone uses it (the kit coordinator, 2026-12-23).
- **Left out at first** (the same): the extra menus an app may ask for in the dialog (the portal's `choices`,
  such as an encoding). The service answers them with the values the app sent. The package's README says so
  when this is built. Open With is a request of its own, with step 2.

## 4. Telling a hung Files from a slow person

No time limit is ever put on the choice. While a request waits, the service asks `Alive` every 5
seconds, one question at a time, and one rule holds:

**A request lives as long as Files lists it. One that has not been listed for 15 seconds ends**, with
response 2, and Files is sent `Close` for it.

`Alive` also says of each request whether Files waits for the person or is at work on it. The work has limits of its
own: 30 seconds from the request until its dialog is shown, and 10 to hand over a choice (T935's page, section 6).

- **A person who takes an hour** is listed all along.
- **A hung Files** answers nothing, so nothing is listed. One that is paused when memory runs out is
  the same.
- **A request that Files lost** is not in its answers.
- **An answer that crosses the listing** does no harm: a new dialog may be missing from the first
  answers, and one just confirmed may be missing before its confirmation comes.
- **A cold start:** the 15 seconds begin with Files' first answer to `Alive`, which it gives once it can take
  requests. Until then the request is in the 30 seconds it has to show its dialog.

A hung Files is not killed: other windows or a copy may be at work in it. Until it answers again, a new
request ends after 2 seconds and not 15. After a crash, the next request starts Files again.

**An answer that comes too late is dropped.** Once a request has ended, by the asking app, by the bound
or by a crash, whatever Files says about it goes nowhere: the app gets no file it was not told of, and
never two answers.

**A dialog that nobody waits for is closed.** A slow Files can be sent `Close` before its dialog is up. In
the trial it then opened that dialog, for nobody. So Files keeps a `Close` for an id it has not shown yet,
and does not show it. And when `Alive` lists an id that the service does not wait for, it sends `Close`
again.

The numbers are a first guess, to be set by a measurement of Files under load.

## 5. What happens when

| | The asking app | Files |
| --- | --- | --- |
| The person confirms | the files, response 0 | the dialog closes |
| The person cancels or closes the dialog | nothing, response 1 | the dialog closes |
| The asking app closes the window that asked | it gives the request up itself (section 7) | `Close`: the dialog goes away |
| The asking app ends or gives up | nothing more, even if the person confirms at that moment | `Close`: the dialog goes away |
| It gives up while Files still starts | nothing more | the request is never sent |
| One dialog of two closes | its own answer; the other goes on | the other stays open |
| Files crashes with two dialogs open | both get response 2 | the next request starts it |
| Files hangs with a request waiting | response 2 after 15 s | the dialog stays on the screen until Files goes on or is quit |
| The service ends | response 2, by the portal | it sees the name go, and closes its dialogs |

## 6. What is not trusted

- **Who calls the service.** Only the portal: the process that holds the portal's name. Its unit is not asked
  for: a program of the person's can put itself in any unit's group (T935's page, section 3). A sandboxed app
  cannot reach this name.
- **Who calls Files' interface.** Only the service, by its name in the same way, and never a sandboxed process.
- **What the app sends:** a title, labels, filters, a folder, names. All of it is text from outside:
  bounded, cleaned before it is shown, and shown as the app's words. A suggested name is one name, never
  a path.
- **How many:** 8 waiting requests for one app and 16 in all; one more ends at once. An app that asks too often is
  refused at once.
- **A Return meant for the app** could confirm a dialog that has just appeared. No key and no click confirms in its
  first 500 ms, nor in the first 500 ms after it gets the keyboard without a press on it (the kit coordinator,
  2026-12-23). Built as `mayConfirm()`, which Files asks first in what confirms, for a double press on a file
  too ([app-structure.md](../app-structure.md), "A press that confirms", with what it does not see).
- **What Files answers** is checked before it goes back: one file unless several were asked for, for
  `saveSeveral` as many as there are names, and only `file:` addresses. For Open With, only an app that the portal offered.

## 7. The dialog above the asking window (T664)

The dialog is a window of Files', with the asking app's window as its parent. So its width is its own,
and not that of the library's `Dialog`, which is drawn inside a window.

**All of this section is proposed.** The hold is the kit coordinator's rule for this design, after the
classic Mac (D63) and the portal's own `modal` option. It and the loss of a parent are to be seen by the
owner in the dialogs' design round.

**How the two are tied.** The asking app gets a handle of its window from the compositor
(`xdg-foreign`, version 2) and gives it to the portal, which passes it on as `wayland:<handle>`. The
service gives it to Files as it came, and Files sets it as the dialog's parent before the dialog is first
shown. `xdg-dialog` marks the dialog as modal. Both are standard; no protocol of ours is needed, and the
service is no client of the compositor.

**The hold.** A modal dialog (one is, when the asking app does not say) holds its parent window: the
parent takes no clicks and no keys, and a press on it brings the dialog forward.
- The app's other windows are free. The parent can still be moved, resized and minimized from its frame,
  and the desktop's own shortcuts go on working.
- **Its close button does not close it: it brings the dialog forward** (the kit coordinator, 2026-12-23,
  T664). The app could not ask "Save changes?", because that question would be held too, or lie under the
  dialog. Nobody is stuck: the dialog can be closed, and if its app hangs the hold ends. Quitting the app
  from the menu bar or the dock is never held. If the app then asks "Save changes?", that question is under
  the file dialog, and a press on it gives it the keyboard. No window of the asking app covers the file dialog.
- The compositor keeps the hold, not the app. With `modal` off nothing is held.
- **It begins when the dialog is shown** (the kit coordinator, 2026-12-23, T664). If the person is typing in
  the parent just then, their keys still go there until the next press on either of the two.
- **A second file dialog of the same window** opens under the first, one step to the side, without the
  keyboard: the person is in the first.
- **It ends when the dialog closes, when the parent closes, or when Files does not answer.** The 15
  seconds of section 4 have no part in it: they are how the asking app learns that nobody will answer.

**When a new dialog takes the keyboard:** only if its parent has it at that moment, and the person is not
typing there. Otherwise it opens above its parent without the keyboard, and the person goes on typing. So
a slow start does not interrupt typing, and takes nothing from a draft opened later.

**Typing is two or more plain keys in the parent within the last second.** A modifier does not count. A
shortcut sets the count to zero, and so does Return, because it asks for something too: a command's name
typed in a palette, then Return, may open the dialog. So a dialog opened by Ctrl+O, or by Return on
Attach, takes the keyboard although a key was pressed just before. Escape sets it to zero too: a dialog that
is closed with it and asked for again at once has the keyboard. A Space right after a Tab is none either:
it presses the button that the person went to. The compositor keeps the count, the time and whether the last
key was a Tab, never which other. Both numbers are to be tuned (the kit coordinator, 2026-12-23; with T511's rules).

What it costs: in running text, a slow dialog that appears just after a Return, before two more letters,
takes the keyboard. The next letters then move the selection in its list. Nothing is confirmed unless
Return follows them.

It needs to know nothing of the request, which carries no activation token (read).

**When Files does not answer,** two cases:
- **Its drawing thread hangs.** The compositor pings an app when the person acts on its window, and marks
  it after 3 seconds with no answer. A press on a held window pings the dialog's app too. Once marked, the
  hold is let go; an answer takes it again if the dialog is still there.
- **Its JavaScript hangs in the worker,** the framework's default. The drawing thread still answers the
  ping, so the compositor sees nothing. The framework can: `Alive` comes in outside the app's code. If the
  app has not answered it for 3 seconds, the framework takes the modal mark off the dialog. It puts it
  back with the answer; who has the keyboard then is rule 4 of the compositor's page
  ([foreign-dialogs.md](../../../desktop/compositor/docs/proposals/foreign-dialogs.md)). That is 8 seconds
  at most, with a question every 5. The protocol lets a shown window change its mark (`unset_modal`, read).

**What the compositor does with the parent.** The dialog opens centered over it, is kept above it, and is
raised, minimized and moved to another desktop with it. When it closes, the keyboard goes back to the
parent only if the dialog had it and the parent is still open. If the person has gone to another window
meanwhile, nothing is raised and the keyboard stays where it is.

**The dialog that a hung Files leaves on the screen** is a window of an app that does not respond. T662
says how that is shown and ended.

**A second press on Attach** before the dialog shows would ask twice. Our own package refuses a second
request for one window; other apps see to it themselves, as everywhere.

**When the parent is missing or goes away.**
- No handle, a wrong one or one of an X11 window gives a dialog of its own, in the middle of the screen,
  that holds nothing.
- **A handle that expires does not end the request:** an app may let it go early. The dialog stays, with
  no parent.
- **A document window that its app closes** is another matter: its request should end, and only the app
  knows. Mail with two drafts open closes one, and must give up that draft's Attach. In our own apps the
  framework's package does it by itself when the window that asked is closed. An app that is not ours and
  forgets leaves its dialog open until the person cancels it or the app ends.

| Part | Today |
| --- | --- |
| The renderer, in Files | reads the portal's form and sets the parent before the first frame (read in our fork, at the pin); for a window that is there already, by a patch of ours (T1070) |
| The framework | `<Window parent isModal>`, and the mark taken off while the app is stuck ([several-windows.md](several-windows.md), section 9; T1070) |
| The compositor | offers neither protocol, and does not look at a window's parent at all: to add, with the hold. Its library has both, at our pin (read). For `xdg-foreign` it remembers one dialog for each handle: with two on one window, the first keeps its parent when the handle goes. **To repair before the protocol is offered** (T664): remember them all, let go of them all, and hold the parent as long as one modal dialog of it is left |
| Our own apps as the asking app | the renderer cannot get a handle of its window: to add. Until then their dialogs have no parent |

**Trust.** A handle is 32 random characters, so an app cannot name another's window by a guess, and so
cannot hold it. The dialog says which app asks, by the portal's word for it and not by the window.

Its contents (the wide list, Quick Look inside, what Escape does) are T664's and Files'.

## 8. What is needed beside it

- **Base system (T341):** the service's element and unit, and `rouge-portals.conf`, which names it for
  these two interfaces.
- **Our own apps** ask in the same way, through the portal, with a call of the framework's. Not sandboxed,
  they get plain paths. Its interface is a design of its own.
- **Open With from our own `openFile`** goes to the same service ([open-file.md](open-file.md)).

## 9. Checks

**Tried on 2026-12-23,** on the build machine: the real portal, 1.22.2, and stand-ins for Files and the
service, with the bounds of section 4 at a third (asked every second, ended after 5).

| | The asking app got |
| --- | --- |
| Files answers the portal itself, and hangs | nothing for 20 s; response 2 once it was killed |
| **With the service between:** a person takes three times the bound | the file |
| Files starts slowly and lists the dialog 3 s after the request came | the file |
| Files never lists the dialog within the bound | response 2 after 5.1 s |
| One dialog of two closes, the other stays open for 12 s | both files |
| A request given up, then confirmed late; the app's next request has the same path | nothing, on either |
| Files crashes with two waiting | response 2 for both, at once; the next request starts Files and gets its file |
| Files hangs with one waiting | response 2, 3.9 s after it hung; the next request, 2 after 2 s |
| Files goes on and confirms the first late | nothing more; the request after that gets its file |
| The service is killed | response 2, at once |

Not tried: a sandboxed app and the access it gets, the check of who calls, and everything of the
compositor's.

**To be held by checks when it is built.** With the portal of the image and a real Files:
- a hung Files with a request waiting, the request after it, and a confirmation that comes once Files
  goes on;
- a cold start of Files, slow to list the dialog, and a `Close` that comes before the dialog is up;
- a request given up just as the person confirms, and the app's next one under the same name;
- one dialog that closes while a second stays open longer than the bound;
- two callers when Files crashes, and the request after it;
- an hour's wait with a dialog that answers (the clock moved, not waited);
- a caller that ends, and one that gives up;
- a caller that is not the portal, and one that claims another app's name;
- an Open that is confirmed, with the access it gives, read and write apart.

Once the compositor has its part (T664):
- Files stopped with a dialog open, and the asking window usable again; the same with only its JavaScript
  stuck;
- a press on a held window, and the app's other window meanwhile;
- a slow start, with typing going on in the asking window, and with a second draft opened meanwhile;
- a dialog opened by Ctrl+O, by Return on a button and by a command typed in a palette, which shows at
  once and takes the keyboard;
- two drafts of Mail, each with an Attach dialog, one draft closed;
- a handle that expires, with one dialog on it and with two; two dialogs of one window, closed in either order;
- Files' JavaScript stuck just before the request is closed: the asking window is free again;
- Return pressed again and again in the asking window as the dialog appears: nothing is confirmed;
- a dialog that ends after the person went to another window, and one whose window is closed.

Both outside readers have read this design, and read the code before anything merges.

## 10. Decided by the owner

**What an Open gives a sandboxed app** (D239, 2026-12-23): reading and saving. An app that says it only shows
files gets reading only. The service reads that word from the installed app's entry, by the id the portal
names, and answers `writable` in every case ([open-file.md](open-file.md), "An app that only shows files").

- **Why not reading only for all:** the editors people have could not save. The portal refuses to open the
  file for writing, and GNOME's text editor then says "Failed to save document" (read).
- **What it costs:** a person who picks a file for a look has let that app change it, unless the app has the
  word.

**What stays:** a dialog of a hung Files is on the screen until Files goes on or is quit, since Files draws
it (D509). An app that is not ours can also leave its dialog open, if it closes the window that asked and
does not give up the request.
