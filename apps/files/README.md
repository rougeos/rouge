# Files on the image

Files (`com.rougeos.Files`) ships directly in the OS image with Kit
([D203](../../decisions/D203-how-our-apps-are-built-and-delivered.md)).
The [development play set](../../os/elements/kit/play.bst) uses the
[Files element](../../os/elements/apps/files.bst) on the development
and test images. Select **Files** on the development strip to browse
the Files folder (`~/files`). Open folders, filter the listing by name, create a
folder or rename a file or folder.

Use **New Window** (Command+N, or Ctrl+N if Control is your shortcut key)
to open the current folder again. The new window starts with nothing
selected, an empty search field and no history. The original window
keeps its selection, search and history. On a PC keyboard the logo key
serves as Command.

Choose **Open Folder** in the dock to open that folder in a new window.
Any Files windows already open keep their place.

Right-click a single folder in Files in List view or its shortcut in the
sidebar. Choose **Add to Dock** or **Remove from Dock**. Both menus
follow the dock. Removing a shortcut leaves the folder and Favorites
alone. The action is hidden when the dock is unavailable.

In Files, use **New Folder** (Command+Shift+N or Ctrl+Shift+N) to create
a folder in the current location. Select a single item and press Return
to rename it in place in Large Icons, List or Columns. Return accepts
the name and Escape cancels.
Neither action replaces an existing item.

The field starts with the name you see. Large Icons and Columns show
the full name and select the part before the extension. If `Lake.jpg` appears
as `Lake`, entering `Shore` keeps the original extension. Entering
`Shore.png` offers `Shore.png` and `Shore.png.jpg`. When `Map.jpg` and
`Map.pdf` share a folder, both extensions stay visible even if a search
hides one of the files. Rename selects just `Map`.

On Linux, select one or several items in a folder of Files and choose
**File → Move to Trash**. With the listing focused, press Delete or Command+Backspace
(Command+Delete on a Mac keyboard). You can also right-click an item
and choose **Move to Trash**. On a selected row this moves the whole
selection. On another row it moves only that item.

Several items go one at a time. Files stops at the first one it cannot
move, and says how many went and why. It also stops before the next
item if the folder was changed by something else, or the window closed
or left the folder. What already moved stays in Trash.

Use **Edit → Undo** in the same window to put back everything from the
most recent move, last moved first. If another file has taken a name,
both items are kept and the rest stays in Trash. Rename the new file and
try Undo again. Closing the window or switching to an external
drive clears Undo.

Undo selects what it put back and scrolls to the first of them, when
their folder is still shown and you haven’t selected something else
since the move. Undo is off while items are still moving.

**Trash** under Locations in the sidebar lists what is there. Select an
item and click **Put Back**, or choose it from the row's menu. A taken
name offers to keep both. An item put back this way leaves the window's
Undo. While Trash is shown, Move to Trash is off and Delete does nothing,
and nothing is opened, copied or pasted there. Opening `~/trash` from
elsewhere shows this view.

**Delete Immediately** (the row's menu, or Option-Command-Delete) removes
one item for good, and **Empty Trash** removes all of Trash, also what a
search leaves out of the list. Both ask first, and neither can be undone.

- Only what the question was about is removed. What arrives in Trash while
  it is open stays, and so does an item that was replaced under the same
  name.
- What could not be removed is said afterwards, with whether part of it is
  gone. Nothing is tried again by itself.
- Move to Trash, Undo and Put Back are off in every window until the
  removal ends.
- Closing the window stops before the next file. What is left stays in
  Trash, and a folder that was half removed is marked as one that may be
  incomplete.

An account without a private Trash gets an explanation. Files never
deletes an item in place as a fallback. The removal itself, and what it
cannot promise, is described in
[the proposal](../../kit/docs/proposals/trash-removal.md).

## Offline build

Use the same source commit as Kit’s native module. Prepare the repository
root with [the image workspace resolver](../../os/files/kit-launcher/node-modules.mjs)
and the locked Kit build tools, including `ESBUILD_BINARY_PATH`. Every
folder matched by `apps/*` needs a package manifest, even a test workspace.

From that root, with `DESTDIR` set to the staging root, run this offline.

```sh
(
  set -eu
  cd apps/files
  node ../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  app=${DESTDIR:?}/usr/lib/rouge/apps/files
  install -d "$app/dist/app.locales"
  install -m 644 package.json "$app/package.json"
  install -m 644 dist/app.mjs "$app/dist/app.mjs"
  install -m 644 dist/app.locales/*.json "$app/dist/app.locales/"
  node -p 'require("./package.json").kit.id' > "$app/app-id"
)
```

The launcher reads `app-id` to provision this app’s own folders. Keep
`app.locales` beside `app.mjs` so Kit can find the combined Files and Kit
catalogs. Set `KIT_LANG=de` or `KIT_LANG=ko` to try the German or Korean
draft. Files uses English by default.

Files adds no external JavaScript or Cargo packages. The bundle uses the
workspace’s React, React Reconciler and Scheduler. Kit supplies their
licenses, the shared fonts and the runtime. Keep
[the Lucide and Feather notices](../../kit/packages/icons/LICENSE-lucide)
for bundled Kit icons at `/usr/share/licenses/rouge-kit/lucide/LICENSE`
even when the play set is absent. Files is licensed under
[`GPL-3.0-only`](../LICENSE) and carries no other data files.

## Runtime

Run as the signed-in user with the standard Kit Node launcher, native
module and Wayland session. The manifest sets the initial size to 980 × 600
points, the minimum to 680 × 360 and the system title bar to hidden.
The desktop entry, user unit and manual start all read those defaults.

```sh
/usr/bin/kit-react start --app /usr/lib/rouge/apps/files
```

- Read and watch directory listings under `$HOME/files`, including hidden
  entries. Linux uses inotify and `/proc/self/fd` to enumerate opened
  directories without following links. For image thumbnails, Files opens
  regular files from the listing and passes their handles to the
  [picture helper](../../os/docs/picture-helper.md) through Kit.
  JPEG, PNG, AVIF and SVG use the 16 point icon slot in List. The rows
  appear before decoding. Two background slots serve all listings.
  If the helper cannot read an image, the file icon stays in place.
  With a private folder from `appFolders().cache`, Files can reuse
  thumbnails in `thumbnails.sqlite`. One file per account grows on demand
  up to 100,000,000 bytes including indexes. The least recently used
  pictures go first. All requested pixel sizes share the limit.
  Only the Files folder reuses entries across openings. Each other root needs a fresh
  folder cache on every opening. Before displaying a hit Files rechecks
  the open file and the current directory entry. If the cache folder is
  unavailable, Files keeps thumbnails in memory alone.
- The launcher must provide a private data folder (0700) for this app ID.
  Files opens `windows.sqlite` through Kit’s `LiveDb` in `appFolders().data`.
  Kit manages the write-ahead log and its index. Keep all access to
  `windows.sqlite` on that interface. Opening and closing the file
  separately, even for a checksum, can release SQLite’s process locks.
  The installed database stays in
  `$HOME/apps/com.rougeos.Files/data`. Trial and development IDs each
  need their own folder. Files stops at startup if it has none.
  From a checkout, use `kit-react dev` for automatic provisioning under
  the development ID. A direct `kit-react start` needs `XDG_DATA_HOME`
  set to an existing data folder for the declared ID.
- Kit owns `com.rougeos.Files` on the session bus for this process.
  Activating an open window leaves its selection intact. Activation
  without a window opens the Files folder.
- Files declares `inode/directory`. For example, ask it to show a folder
  with `/usr/bin/kit-react start --app /usr/lib/rouge/apps/files --open "$HOME/files/Work"`.
  It opens one readable folder in Files. When several windows are open,
  the request stays with the one focused when it arrived, even if focus
  moves while Files reads the folder. Closing that window cancels the request.
  A request for the current folder preserves the selection.
  With `opensWithin` set to `home`, Kit refuses a folder outside the Files folder or
  a link that leads outside before raising or opening a window. The caller
  gets `com.rougeos.Launch.NotInHome` without a path. Kit also refuses
  regular files before delivery. Files still checks the location and
  readability itself and declines multiple paths, links and `..` steps.
- Closing a browser retires its key. The other windows, shared folder
  cache and transfers continue running.
  Quitting or ending the session keeps the saved rows for open browsers.

### Quit

Files runs without a window, so Quit closes its windows and the process
stays. Kit tells each window why it closes. After a Quit the rows stay,
with their folders, views, sizes and places, and Files keeps their order
from front to back in `quit_windows`, since the desktop forgets an app's
windows at a Quit. The next opening with no window brings them back:

- The dock or the launcher brings back exactly the kept windows.
- A folder asked for (the dock's Open Folder, another app) or Show in
  Files opens in its own window first, with the kept windows beside it.
- Another app's file dialog opens alone. The windows wait.

A window the person closed, and a temporary window, do not come back.
A crash and the end of the session follow the rules under Restoring a
window. `quit_windows` is made at the first Quit and is outside the
schema version: an older Files ignores it.

## The Trash in the dock

Files' process knows the state of Trash with no window open (`trashState.follow`,
[trashStatus.ts](src/trashStatus.ts)): unknown, unavailable, empty, or full with
a count from 1 to 1000, where 1000 means that many or more. It never holds a
name, a path or a size. The folder is counted and watched only while something
follows it.

Files reports it to the dock over the dock's socket
([trashReport.ts](src/trashReport.ts)), once the other end is the desktop's own
program. A lost or refused connection is tried again after 1 s, doubling to
30 s. A dock without the call is not asked again until Files starts anew.

Two launch actions serve the dock. No menu or list of apps shows them.

- `open-trash` brings forward a window that shows Trash, or opens one there.
- `empty-trash` does the same and then asks the question of Empty Trash, with no
  default button: Return answers nothing. A question already up stays as it is.
  An empty or unreachable Trash is only shown.

After a Quit either one brings the kept windows back, and a kept window on Trash
is the one in front.

## External disks

The Linux app shares Kit’s disk service across windows. The Files folder stays
available when the service is absent. Select a volume under External
Disks to browse it. Each opening gets its own folder reader and navigation
history. Closing the drive returns the window to its saved location in Files.
New Window starts in the same folder on the same opening of the drive.
It gets its own reader and starts with no selection. The saved row for
that new window points to the Files folder, so restoring it cannot reopen the drive.
Volume browsing leaves edits in the Files folder, external file requests and the
Open and Save dialogs unchanged.

Eject in the sidebar or toolbar applies to the entire drive. A spinner
stands in the button meanwhile. An ejected drive leaves the sidebar, also
a card that stays in its reader, until a volume of it is opened again.
The desktop handles a drive that an app is using. Files says in a dialog
that a drive could not be ejected or opened.

The Linux `files-home` checks include the three External disks canvas
scenes and a test service with different files in the Files folder and on the drive.
For an installed trial use disposable media. Open one partition, enter
a folder, then eject from its sibling. Check both rows and the return
to the Files folder, including a folder there with the same name. Repeat during a
write and after reconnecting a different drive with the same label.

## Restoring a window

A saved browser gets a fresh `window_key` in `windows.sqlite`. The
row holds the folder, sort direction, exact selected keys, view, sidebar
state and window size. A new browser copies the last focused browser’s
view and preferred sidebar width. The first defaults are List and 200
points. Restoring a saved browser instead keeps its own choices. Opening
a row in the background does not count as focus.

When a readable folder needs a new window and its row cannot be saved
because storage is busy or full, choose **Retry**, **Cancel** or **Open
Temporary Window**. Retry checks the folder again. A temporary browser
keeps its own visits and layout in memory and goes away on close or quit.
The next launch tries to save normally. File changes still apply and
transfers still require a record in the session’s durable database.

The store supports all three view names. Each browser currently draws List.

When a window closes explicitly, Files records its desktop placement ID
and deletes its row in one transaction. The first new window may reuse
that ID if no open or saved window holds it. The desktop can then place
the new window where the old one was. Activation still opens the Files folder and
an Open request still shows the requested folder. Callbacks from the old
window have only its retired key.

Files supplies the placement ID on the first frame. After a restart the
desktop offers IDs from front to back. Files matches them to saved keys,
skips unknown, repeated and already open placements, and creates the
matching windows together. Each folder loads independently. A late offer
can add windows without replacing a folder someone just opened
(T426, T1684, T1709).

Before the first frame of a desktop restore, Files checks the window key,
placement and saved run. It records the current run when Kit knows it.
If that write fails, Files can still show a window that Kit confirms it
has taken out of the matching crash record. Otherwise the saved row stays
untouched. A failed Close deletion blocks that key for this process and
Files tries to record Close separately for the next one. If every write
fails, the database alone cannot prove that the person closed the window.

During a visit, a refresh or a trip Back or Forward keeps a highlight
when the exact name and kind still match. A save that replaces a regular
file with another can keep the highlight. Actions must check the item
again before using it.

After a restart, restoring a highlight requires checking the identity of
its parent and the entry in that folder. An unavailable folder retains its
saved state. An unavailable entry or a replacement stays unselected.
Linux startup uses Kit’s `identifyEntries` to capture and compare opaque
identities in one batch per selection. If the volume cannot supply them,
or the app quits before capture finishes, the folder and sort order can
still return without a highlight.

The [window store](src/windowState.ts) upgrades older databases to
version 8 in one transaction.

| Version | What happens to an existing window |
| --- | --- |
| 2 | Its keys survive. Until Files has evidence of the original selection, no saved name is highlighted. |
| 3 | The sidebar starts visible with a saved width of 200 points. |
| 4 | The window uses the manifest size until a resize is saved for its key. |
| 5 | The transfer queue gains a separate table for requests, claims, progress and results. Existing windows keep their state. |
| 6 | Existing rows continue to use their window key as the placement ID. A new row may inherit the last closed placement. |
| 7 | Existing rows keep their sidebar widths and start in List. Focus identifies the browser whose choices a new window inherits. Closing it retains just those choices. |
| 8 | Existing rows have no known run. A desktop restore can give a window a new owner. A recorded Close excludes the row from restore if deletion failed. |

An already open v1 connection can still update a row. A trigger clears
an old selection proof or pending capture if the folder or ordered keys
change, even if the old values later return. Sorting alone preserves it.
A positional v1 insert fails after upgrade. New inserts name their columns.
The store refuses a newer schema on open. Window and transfer writes
[check the schema version](src/writeFilesDb.ts) under the write lock
before changing any rows.

## Show in Files

Kit’s [Show in Files request](../../kit/docs/proposals/show-in-files.md)
carries the exact names and the identities measured for both the folder
and the entry. Files checks them against the current listing before
changing the browser. If either item changed, the request leaves the
current search and selection alone.

A match clears the filter and reveals the selected row. Files answers
`shown` only after Kit reports a frame for that window and Files
confirms the same visit and listing. Back returns to the previous
search. The installed Settings action needs its own check (T802).

## Copy and Paste

Copy puts the selected files and folders on the system's clipboard, with their names as the text
(T3072). Files keeps no memory of its own: Paste takes what the clipboard holds at that press, from
any window or program, and copies what is at those paths then. Only items inside the Files folder
can be pasted; if one of them cannot be, none is. Paste is offered when the clipboard has files and
the open folder can be written to. There is no Cut.

The clipboard belongs to the app that copied: after Files has quit, there is nothing to paste. A
name that is not valid text cannot go on the clipboard, so such an item, and what is inside such a
folder, has no Copy.

## Transfer status

The transfer queue shares the window database. A reader sees progress
and results only after the write commits. A request left by another
session can still be in progress. Files retains both locations but
does not start the work again, report a live speed or offer controls
for that request. Files shows
one transfer window for all of them, or its summary at the foot of the sidebar (D550, T797).
A folder copy that an earlier run was cut off in the middle of (a crash, a sign-out) has its real
name and is not whole: Files says so at the next start, as a stopped folder with the count last
saved, until it is dismissed (T3072). Nothing is replayed. Not done yet: the rest of what an earlier
run left unfinished stays recorded here and is not shown, until its notice is approved (T1689).
Copies keep permissions, attributes and access lists (T3079). Where the destination cannot hold
some, one row says so for the whole paste. A folder whose owner may not do everything in it, a
read-only one above all, is made so only once the whole copy is there, so that what a stop or a crash
leaves can be opened and deleted. Where such a folder cannot be given its permissions (it lacks
something, its original has since been moved, or Stop came first), it stays the owner's alone and the
row says so.
A folder that stopped or is incomplete has Show in Files on its row (D549). The record holds the
made folder's identity from the moment it exists, and only that folder is shown: where it is gone,
another has its name or the record has no identity, the row says it couldn't be located. A copy
cut off before its folder was made has no button.

## Session activation

From the prepared `apps/files` directory, generate the session files
and the icon for T519 with `OUT` set to an empty staging directory.

```sh
node ../../kit/packages/cli/node/cli.mjs service-files --installed /usr/lib/rouge/apps/files --out "$OUT"
```

Install `applications/com.rougeos.Files.desktop`,
`dbus-1/services/com.rougeos.Files.service` and
`icons/hicolor/scalable/apps/com.rougeos.Files.svg` under `/usr/share`, and
`systemd/user/app-com.rougeos.Files.service` under `/usr/lib`. The
desktop entry passes paths with `--files %F`. Keep the generated fields
unchanged. Files accepts folders in the Files folder, so the entry keeps
`DBusActivatable=true`. Kit versions with T1315 also set
`X-Rouge-OnBus=true` for the desktop launcher.

Include the ID in the system app list. The [Files element](../../os/elements/apps/files.bst)
links the user unit into `graphical-session.target.wants` to start Files at
sign-in. It runs in `app.slice` with `--windowless --from-bus` and stops
with the graphical session.

## Open and Save requests inside Files

`dialogRequest` shares the process's folder cache. Each request owns its
navigation, selection, sort order and optional Save name. It creates no
saved browser window. Keep each dialog's search and Back/Forward history
in its own Files view. Wait for a snapshot before showing the first
listing. Pass the state that was shown to `update` and `confirm`, including
the state used for a replacement prompt. Only an explicit Replace passes
`"replace"`. An old choice cannot confirm a later visit.

The caller's abort signal and the dialog's Cancel both cancel the request.
Dispose of outstanding requests before closing the shared cache on shutdown.
Confirmation returns one or more Files keys, relative to the Files folder. They can
contain internal byte names. Never use a display label as a key. The cache
rechecks the directory identity and timestamps. Changes that leave these
unchanged can go undetected. The listing check alone cannot pin a file
or reserve a destination.

The [request adapter](src/fileRequests.ts) passes the exact folder and
entry bytes and their identities to Kit’s `pinChoice`. When given a
request server and an identity reader, [startFiles](src/startFiles.tsx)
registers before the first render. Each [chooser](src/fileDialog.tsx)
has its own non-restoring window. Simple Save and Browse share that
window. Its first visible frame signals `presented`. Kit checks the
input that confirms a choice. Cancel stays available immediately. Only
the winning pinned choice goes back to Kit.

Files registers for Open and Save when it starts. The image determines
whether the desktop forwards these requests. Open accepts one or more
files or one or more folders under the Files folder and returns the person’s
“Allow changes” choice when offered. You cannot select the Files folder itself,
a hidden folder directly under it or any folder beneath such a hidden
folder. Save accepts one file at a time. Both dialogs support filters.

From the repository root, run `node --test apps/files/test/fileDialog.test.mjs`
to exercise the windows and their input handlers with a recording host,
real directories and injected identity and pin results.
