# The desktop's portal backend

`rouge-portal` is the one session service behind the portals that show or hold something of the desktop's (T340). An app, sandboxed or not, asks the portal's front end (`xdg-desktop-portal`, in the image); the front end asks this program. Four interfaces are in it: the settings portal, an app's Open and Save dialogs, an app's word that it keeps the screen on, and the opening of web links. The window in which a person chooses an app comes later (T644).

**The dialogs are not offered yet.** This program's half is built and checked with a stand-in for Files (T935); `rouge.portal` names them once Files shows them. All about them is in [docs/file-dialogs.md](docs/file-dialogs.md): the messages, the limits, the threats and the checks. The rest of this page is about the program, and the settings portal.

**Keeping the screen on** (T1119, D241) has its own page too, [docs/screen-on.md](docs/screen-on.md). This program only says which apps ask; the compositor has the rule and the list.

**Web links** are below ("Web links"). `rouge.portal` does not name the interface yet: the base system adds it with its change to the front end.

**Notifications** are a second program's, `rouge-portal-notices` (T1832), with a unit and a bus name of its own, so that what apps write and how much of it cannot touch the rest: [docs/notifications.md](docs/notifications.md). It is not offered to apps yet, and nothing starts it.

**Files on external disks** (T2034, T2325): while an app runs that was given a file on such a drive, this program keeps the volume from being closed for a rest, and at an eject it lets go ("Files on external disks" below). No portal of ours is behind that, and no app sees anything of it.

It is a Cargo workspace of its own, a member of neither `kit/`'s nor the compositor's.

## What it serves

The bus name is `org.freedesktop.impl.portal.desktop.rouge` on the session bus, the object `/org/freedesktop/portal/desktop`, the interface [`org.freedesktop.impl.portal.Settings`](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.impl.portal.Settings.html): `ReadAll`, `Read`, the signal `SettingChanged`, and `version` (1). Nothing in it writes.

| Namespace | Key | Value |
| --- | --- | --- |
| `org.freedesktop.appearance` | `color-scheme` | 0 no preference, 1 dark, 2 light |
| | `accent-color` | red, green and blue, 0 to 1 |
| | `contrast` | 0 normal, 1 high |
| | `reduced-motion` | 0 no preference, 1 reduced |
| `org.gnome.desktop.interface` | `enable-animations` | the opposite of `reduced-motion`, for GTK 3 and GTK 4 before 4.20 |
| | `font-name`, `document-font-name`, `monospace-font-name`, `text-scaling-factor`, `font-antialiasing`, `font-rendering`, `font-hinting`, `icon-theme`, `cursor-theme` | fixed: our font and size (D223) |
| `org.gnome.desktop.wm.preferences` | `button-layout` | fixed: `close,minimize,maximize:`, our side and order (D223) |
| `com.rougeos.desktop.keyboard` | `shortcut-key` | `command` or `control`: the key for shortcuts (D257). Ours; the front end passes it on to apps, in a sandbox too |

**`font-rendering` "manual" and `font-hinting` "none" belong together, and stay** (T761). Left to its own choice, which is "slight", GTK 4 cuts the top row off the words in its buttons at some sizes, and `test/letters.py` fails. Other values were not tried. Firefox reads the second one too, and draws its letters with slightly softer top and bottom edges, as our own apps do. That was measured and accepted.

The fixed values are not decoration. Once the portal answers a single value, GTK 4 takes all of its settings from the portal, and has values of its own for what is missing. With the four appearance keys alone, a GTK 4 window's text grew from 10 to 11 pt and its minimize and maximize buttons went (seen, GTK 4.22.5).

**KDE's names** (T2534): `org.kde.kdeglobals.` `General`, `WM`, `Icons` and seven `Colors:` groups, 93 values that Qt's and KDE's apps ask for, the same as in our `kdeglobals` ([gtk-style.md](docs/gtk-style.md#qts-and-kdes-apps)). They are answered only while that file is in the account and holds the look now served; otherwise the portal knows no such names.

## Where the setting lives

The key for shortcuts is in `keyboard.json`, beside the file below, `{"shortcutKey": "command"}` or
`"control"`, written by `kit-system keyboard`. Not there or not said is `command`. It is read by the
same rules as the appearance's file.

`~/config/desktop/appearance.json`, in the folder [specs/04-state-model.md](../../specs/04-state-model.md) (9.3) gives the desktop's own settings. Settings and the desktop's program write it, through the framework's helper (`kit-system appearance`, [desktop/system](../system/README.md)): a new file renamed over the old, under a lock on the folder. This program only reads it. The compositor reads `colorScheme` in it by the same rules, for the title bar of an app that it does not know to be light or dark yet (T1534); our own apps and the shell ask the portal like any other app.

```json
{ "colorScheme": "dark", "accentColor": "#f0b100", "contrast": "high", "isMotionReduced": true, "isColoringOtherApps": true }
```

- `colorScheme`: `"dark"` or `"light"`. `accentColor`: `#rrggbb`. `contrast`: `"high"` or `"normal"`. `isMotionReduced`: `true` or `false`.
- `isColoringOtherApps`: `true` gives our colors to the apps built on libadwaita (T482, D223). No app is told: `rouge-gtk-style` reads it ([gtk-style.md](docs/gtk-style.md#our-colors)).
- An absent key, or `null`, is the default: no preference, our light accent `#f0b100`, normal contrast, motion on, other apps in their own colors.
- `accentFollowsWallpaper` and `accentMatchedTo` are the system helper's ([desktop/system](../system/README.md)): the accent follows the wallpaper. This program passes them over.
- A key this version does not know is passed over, so that an older image still reads the file after a rollback. For the same reason a key never changes its meaning: a new meaning is a new key.

What happens when the file is not as it should be:

| The file | While it runs | At the start |
| --- | --- | --- |
| is not there, or its folder is not | the defaults, and its coming is followed | the same |
| has a value that is not understood | the default for that key only; the log names the key | the same |
| is cut short or not JSON, over 16 KB, a link, a pipe, a folder, or not readable | what was last understood stays; the log says why | the defaults |
| is rewritten without end | read ten times a second at most | the same |
| is on a disk that does not answer | answers go on from memory | the defaults after half a second, then the change is signaled |

The log never quotes the file. The program never repairs or replaces it.

Apps hear a change through the front end, which keeps no values of its own. So every value is signaled as this program starts, for what changed while it was away, and again when a front end takes its name, for what changed while there was none.

Two cases are left to the reader. An app of ours whose first reads are answered that there is no portal at all stops listening, and follows nothing until it starts again; in a session the first question starts the portal, so this is a session without one. A first read that takes more than 10 s is given up: the app keeps listening, and takes the value at its next change or at the next front end.

The folder above it, `~/config`, has to be there: it is where the folder's coming is seen. Without it the program looks again every 30 s. The base system makes `~/config/desktop` at each sign-in.

## How it is made

- `main.rs`: starts the rest, takes the name, and ends when the bus does.
- `appearance.rs`: the file's text to values, and the values to the portal's keys. No input or output.
- `store.rs`: reads and watches the file, on a thread of its own. At rest nothing wakes.
- `lib.rs`: what `rouge-portal-notices` shares. The connection to the bus, which reads past what is too long before it is kept, is `os/bus`. `app.rs` is the form of an app's id.
- `ways.rs`: hands to each module what concerns it, in the bus's order.
- `dialogs.rs`: the requests' life, in one task. `dialogs/request.rs`: what an app asks, into what Files is told. `dialogs/look.rs`: the last look at the chosen files and folders, and which folders no app is given. `dialogs/entry.rs`: what an app's installed entry says of its right to save. Where an id has an entry in several folders, the image's counts first, then an installed app's, then one of the person's own folder (T2164). The last two run on threads of their own, for a disk may never answer.
- `awake.rs`: the requests to keep the screen on, in one task. `awake/compositor.rs`: what the compositor is told of them, and the few messages of Wayland that takes.
- `disks.rs`: follows the file of `rouge-disks`, on a thread of its own; holds volumes for apps and renews the grants at an eject, in one task. `disks/holds.rs`: what is held, for whom. `disks/running.rs`: which apps run.
- `settings.rs`: the settings interface, and its signals. What readers are given is the state whose signals have begun, never a newer one of the file: so an app is told of every change to what it has read.

**An answer waits for nothing.** The front end calls this program and waits: once as it starts itself, and once for each read by an app. GTK 4 then waits for the front end with no limit of time. So whatever holds up an answer here holds up the start of apps. The one wait is at the program's own start: half a second at most, for the first read of the file.

**It does not stay up half working.** When the bus is gone, a signal cannot be sent, or the file's thread has ended, the program ends with an error, and the service manager starts it again. It then signals every value once.

**It says that it is alive** (`alive.rs`), twice in the 30 seconds that the unit allows, from the one thread that answers. When it stands still, the service manager ends it and starts it again.

**A third program**, `rouge-gtk-style` (`src/bin/`), shares with it the reading of how the system looks and nothing else: it raises the text of GTK apps at the session's start, writes KDE's file of ours, and ends ([docs/gtk-style.md](docs/gtk-style.md)).

**A new interface** is a module with its own state and its own task, served beside the others in `main.rs`:

- No lock is shared with another interface, and no handler reads a file, starts a program and waits, or does any other blocking work: one thread answers for all of them.
- What asks another program or a person has, from its first version, a limit on the requests under way and a time after which the caller gets an error. That is what the owner's choice in T692 rests on: a stalled Files ends in an error for the app, never in a wait.
- What a caller sends is bounded as it is read. Its words go neither into the replies of our methods nor into the log. (The bus library answers a question about a property that is not there by itself, and names the property.)

## Web links

A sandboxed app calls `org.freedesktop.portal.OpenURI`, and the front end asks `org.freedesktop.impl.portal.AppChooser.ChooseApplication` here (`links.rs`). The answer is the person's web browser and an activation token, or "canceled". There is no window.

- **Only the front end is answered**, and only for links. Web links are the content types `x-scheme-handler/http` and `x-scheme-handler/https`. Files and folders are "canceled" at once.
- **Only right after the person's press in that app** (D234, D255). The compositor is asked by the app's id (`rouge_press_v1`, `links/press.rs`), and before anything else is looked at: the last key or button press asked for something (a click, Return, a shortcut, Space on a control that Tab went to; no key that types) and went to a window of that app in Flatpak's sandbox (the sandbox's own id; a program in no sandbox does not count, whatever its unit is named), at most 10 s ago, has not brought a window forward, and was not asked about before. The 10 s are the compositor's `PRESS_LIFE` (`desktop/compositor/src/activation.rs`); the browser's window has to show within what is left of them. No id, no window of the app, a locked screen: "canceled". An app whose question found no press, or was closed before its answer, is "canceled" at once for the next 500 ms, with no question to the compositor.
- **The token** the answer carries is the compositor's, made for that press. The front end hands it to the browser it starts, which GLib does only for an entry with `StartupNotify=true`: a browser without that line opens behind the app and asks for attention. The app's own token, if it sent one, is not looked at.
- **Which app the link goes to** is told to the compositor before the answer (`goes_to`, with the token; `links.rs`, `brings_forward`), for a web link and for an app's own kind. The token does not reach every window: an X11 app's bridge reads none. The app is the one that Flatpak wrote into the entry (`X-Flatpak`, `dialogs/entry.rs`). The entry read is the one that the front end starts (GLib's order of folders). It is believed as it stands in the image and the system installation. In the person's installation it is believed only where it is a link into the installed copy of the app it names and `flatpak info --file-access` says that this app cannot write there. Otherwise nothing is told. A program outside any sandbox is the person (D183, D413): what such a program writes is not guarded against. So the compositor brings that app's window forward by the press's own rules (`desktop/compositor/docs/activation.md`, "The app a link goes to"). A compositor that does not answer in 1 s changes nothing else.
- **The browser** is the default by the rules of default apps (`kit_core::apps`): the person's choice, the image's, or the only app that opens `https` links. Where that gives none, or one the front end does not offer (a choice that is gone or cannot be read, two browsers and none chosen), it is the first by id of the offered apps that open `https` links and have `WebBrowser` in their entry's `Categories`. With no browser nothing can open, so the press that was asked about is no loss.
- **The address is looked at for one thing**: its kind, what stands before the first colon, has to be the one that `content_type` names. Nothing else of it is taken, logged or kept.
- **Bounds:** one open request for an app and 8 for web links in all; the offered apps as many as one message holds; two looks for the browser at a time, 3 s for each, and the look at the entry for `goes_to` waits for its turn among them (with both hanging, the link's window does not come forward and the answer is up to 1 s later); 2 s for the compositor. A `Close` ends a request, and so does the front end's going. Each request has a number of its own beside its path (`links/requests.rs`): an answer belongs to the request it was asked for, and no task goes on after its request has ended.

**A link of an app's own kind**, such as `example://`, which leads from a browser back into an app (D473), has its own page: [docs/app-links.md](docs/app-links.md). The person is asked by the desktop's program, which takes the question from a socket of ours (`links/card.rs`).

## An app's own settings

`com.rougeos.AppSettings` on the session bus, `/com/rougeos/AppSettings`, `Open(s row, a{sv} options)`
(D578; `src/app_settings.rs`). It is ours and no portal's: a link is passed on as the app wrote it, so
who asks could not be told.

- **Only an app with settings:** one that `SettingsPages()` of rouge-apps lists once, with a description.
  A row is passed on only where the description has it.
- **Who asks:** a sandboxed app by its Flatpak's scope. A program in no sandbox is the person:
  `options.app` is believed, and else the app of its unit. The name only chooses which page opens.
- **A sandboxed app** is answered only after the person's press in it.
- Settings is given `rouge-settings:apps?app=ID` (and `&row=ROW`); a link to that page from a sandbox is
  refused.
- **Errors**, `com.rougeos.AppSettings.`: `Refused`; `NoPress`, the compositor's "no"; `Unavailable`,
  nothing opened; `NoAnswer`, Settings may open.
- **The name** is not given up to another that asks, and no file of the bus's starts it. Held by another
  first, it is waited for.

Check: `test/app_settings.py`.

## Files on external disks

The disk service (`rouge-disks`) closes a volume that nobody uses, so that the drive can be pulled out (T2305). An app in a sandbox that has read a file and saves it a minute later has nothing open, and the document portal keeps its own hold only while the kernel remembers the file. So this program holds (T2325), in `disks.rs` and `disks/`.

**The hold** is one handle on the root of a volume (`O_PATH`: nothing is asked of the drive), however many files and apps. The kernel does not unmount what a handle is on (tried: `kit/tests/ci/disks-hold.sh`). It is there while an app runs that was given a file of the volume, or a folder on it, whether or not the app still shows it.

**Only external disks may stand in the disk service's file, never a share** (T2381). To take the hold is quick on a disk, and is done on the thread that serves everybody. On a folder whose server does not answer it waits, and every other app's request with it (seen, with a file system that never answers).

**When it is taken:**

- At once, for what our own file dialog gives.
- At each change of the volume in the disks' file, for each running app: the document portal is asked what that app was given (`List`). A volume that was just opened and one that is about to be closed for a rest (`soon`) are such changes. Nothing has to be remembered, so a new start of this program loses nothing.

**`soon` is the net under the first and not the way, but some grants only the net catches**, so it must stay: a file that was dragged to an app, one that an app was asked to open ("open with", a file forwarded at its start), and, until our dialogs are offered, everything that another desktop's dialog gives. The portal has about a second then.

**Nothing rests without this program's word** (`MayRest` on the disk service's socket). It is said for a `soon`, with the number of the file that says it, after the document portal has answered anew and while nothing is held on the volume; and once more when the last hold on a volume ends, so that the service tries again soon. So a volume with only a grant the net catches stays open when this program is not running, is stuck or late, or cannot tell which apps run or what they were given.

An app of ours that shows a document and holds no handle on it says so to Kit (`disks.keepFor`, `kit/packages/system/README.md`).

An app of another maker that opens a file through the desktop has that file itself, so its volume is held by that app already.

**Which apps run** (`disks/running.rs`): those with processes in a scope `app-flatpak-ID-N.scope` under the person's `app.slice`, window or not, and those that Flatpak lists in `$XDG_RUNTIME_DIR/.flatpak` with a process that has not ended. The end of either is told by the kernel; nothing is polled.

### A file on its way to an app

Between a press on "Open with" and the app's having the file, nothing may use the drive. So Kit, before it hands a file over, asks for a hold on the socket `$XDG_RUNTIME_DIR/rouge-portal/hold`, and our file dialog holds before it answers.

- **Who may ask:** the person's own programs outside a sandbox (`rouge-peer`). An app in a sandbox cannot reach the socket.
- **How many at once:** four of one process, 16 in all. One more is not answered, and its files go as they would without a hold.
- **The words:** one line `{"app":"ID","uris":[…]}`, answered `{"paths":[…]}` with `held`, `closed` (on a volume that is not open any more) or `other` for each; without `app`, nothing is held and only what is closed is told. Then `{"handed":["UNIT",…]}`: the files went out, to an app that these units start; or `{"left":true}`: nothing did. A connection that ends without a word counts as `handed`, with no unit.
- **How long:** while the caller is connected, ten minutes at most. Then while a unit that was asked to start the app has processes, and 60 s more. An app that is seen running has a hold of its own, by the rule above, beside this one. An app outside Flatpak is never seen: its hold ends with those limits. Only a unit named for the app counts.
- **`held` is proof:** a handle on a volume that is mounted there.
- **A chosen volume that closed before the dialog answered** is opened again (`Open`), each held before the next is opened, and the files are found by their place in it; the answer has their new addresses. Where that fails, or what was chosen leads out of the volume, the dialog ends without a choice. All of it has 45 s.
- **A file of the disks that is missing or not understood** says nothing: what is held stays.
- **What cannot be watched** is looked at again after 60 s. Otherwise no time of ours runs.

**For the desktop's notice of a file dialog that failed** there is `failed-dialog.json` in the same folder ([docs/file-dialogs.md](docs/file-dialogs.md), section 13).

**For the desktop**, which finds this program as the user of the drive: `$XDG_RUNTIME_DIR/rouge-portal/holds.json`, only the person's to read and out of a sandbox's reach, replaced whole: `{"version":1,"written":N,"holds":[{"volume":"...","apps":["..."]}]}`. `written` is the number of the disks' file that was read last. The program clears the list itself as it starts, before it takes its name (of a link it removes the link); if it cannot, it ends with an error.

**At an eject** (`closing`) the hold is let go first. When the eject is refused or given up, the volume is held again. Then, as before (T2034):

- The document portal keeps hold of a file that an app has looked at, after the app has let go. It lets go when the app's grant for that file is given again.
- For each file of a volume that is `closing`, each app's grant is given again with an empty list of rights. The portal adds what it is given to what is there, so no app gains or loses a right, and one that was taken back meanwhile stays so.
- The document portal is not started for any of this. All files of a disk have five seconds together for the renewing, and the question of who was given what has one. What fails is said in the log, with no name of a file or an app.
- An app that has a file open keeps the disk busy all the same, and is meant to.
- The file is watched before the program answers anybody. On a computer without `rouge-disks` nothing is followed, and there is no thread for it.

## Threats

Who can reach it: every program of the person, directly; every sandboxed app, through the front end only (the image's permission ceiling keeps the `org.freedesktop.impl.portal` names from sandboxes).

- **What it can do that its caller cannot:** nothing for the settings. It runs as the person, answers everyone the same and holds nothing private: how the desktop looks. It checks no caller of the settings because no answer depends on one. The other interfaces answer the front end alone.
- **What a caller controls:** the list of namespaces of `ReadAll`, which the front end passes on uncut, and the two names of `Read`. The list is refused past 64 names or 255 bytes a name, and nothing of it is kept.
- **A flood:** a message is measured by its first bytes. Past 511 KB, its header counted (8 MB for the answer to a question of the program's own, such as every document that the document portal has), it is read past and not kept, and its sender gets an error. (The bus library alone would hold up to 128 MB for one, and did: 259 MB at most in a flood of the largest.)
  - Now it holds 11 MB at most in a flood of messages just under that length, and less with longer ones. The longest answer of the file dialogs, 1,000 files with 11 MB of addresses, takes it to 32 MB for a moment. Other callers were answered within 1 ms in the median, and after some 0.2 s at the longest (hosted machines, both architectures).
  - Should it ever pass the unit's limit, the kernel ends it. The calls under way get an error, and the next call starts it again, however often that happens.
  - A program of the person's that never stops can keep the others waiting. It could as well end this program itself.
- **What the person's programs control:** the file, and everything else the person owns. The table above is what bad content can do. A sandboxed app cannot reach the file. A link in the folder's own path is followed, and another file system may be mounted there: only the person's own programs can do either, and an answer still comes from memory.
- **The file of the external disks** is written by a system service, and only that service and root can. Whatever it said, the worst is that grants are given again as they are.
- **When it cannot tell:** the defaults, or what it last understood.
- **A panic:** the lints forbid what panics (`unwrap`, `expect`, indexing, unchecked arithmetic), and `unsafe` is forbidden. One that happened all the same in a call would end that call: its caller gets an error or no answer, the others are served. In the signals or the file's thread it would end the program, which is started again.

## In the image

`units/` holds what the base system installs: the user units, the bus's service files, and `rouge.portal`, what this program implements. (Those of `rouge-portal-notices` are not installed yet.) It names an interface only once it is there: on the image that line alone offers it to apps, for the base system's `rouge-portals.conf` (`os/files/services/portal/`) takes each portal from the first service that lists it. The `rouge-portals.conf` here is for trials without the image.

The unit may read the person's folder and write nowhere, and has no network and no devices. The whole of `test/check.py` passes with the program confined by these lines.

## Checks

```sh
cargo test --locked --profile checked
python3 -I test/check.py --program target/checked/rouge-portal
python3 -I test/dialogs.py --program target/checked/rouge-portal
python3 -I test/awake.py --program target/checked/rouge-portal
python3 -I test/links.py --program target/checked/rouge-portal
python3 test/unit.py --program target/checked/rouge-portal --notices target/checked/rouge-portal-notices
python3 test/style.py --program target/checked/rouge-gtk-style
python3 -I test/lists.py --program target/checked/rouge-gtk-style
python3 test/toolkits.py --program target/checked/rouge-portal
```

- `test/check.py` runs the program on a private bus, started by it as in the session, and calls it directly and through the real front end. It checks that each unit of `desktop/` and `kit/` with a private network or private IPC has one command. It covers each line of the table above, wrong and very large calls, a flood of them, rest, a restart, and the end of the bus. The workflow `desktop` runs it (job `portal`). It takes about 40 s.
- `test/dialogs.py` checks the file dialogs, with a stand-in for Files that hangs, ends and answers wrongly as it is told, and `test/disk.py`, a disk that stops answering. Its steps run side by side; two and a quarter minutes in all, for one of them leaves a dialog open that long. The same job runs it.
  - With `--files "COMMAND"` it runs two steps more, `framework` and `framework_before`: this program with the framework's own half of the dialogs, which COMMAND starts without a display (`node ../../kit/packages/apps/test/files.mjs`, with the native module in `KIT_ADDON`). The second has an app that knows neither folders nor the choice between reading only and saving. It is run by hand until that half is on `main`.
- `test/awake.py` checks the requests to keep the screen on, with a stand-in for the compositor that goes, hangs and comes late. It sits between the program and its bus and holds a message back where the order of two things matters. Its last step has the real front end, and an app in a sandbox made with bubblewrap. The same job runs it.
- `test/links.py` checks the opening of web links, with stand-ins for the compositor and `rouge-apps`, a stand-in browser and, in one step, the real front end and an app in a sandbox. The same job runs it; about 10 s. With `--compositor TARGET`, a built compositor with its test hooks and probe, it runs the whole way once more with the real compositor; that is run by hand.
- `test/notices.py` checks `rouge-portal-notices`, between stand-ins for the front end, for `rouge-answers` and for the desktop's program. Its last step has the real front end. The program lets in only programs of a login session, which the workflow's machines do not have, so it is built once more for this check, with the feature `any-caller`. The build without it is shown to refuse them: `cp target/checked/rouge-portal-notices as-shipped`, then build with `--features any-caller`, then `python3 -I test/notices.py --program target/checked/rouge-portal-notices --as-shipped as-shipped`. The same job runs it; one step takes a minute, for a limit is a count a minute.
- `test/unit.py` starts both from `units/` with the person's own service manager and bus. It stops `rouge-portal` where it stands, then ends it twelve times in a row, and sees it come back each time. It sees `rouge-portal-notices` started by the bus and by its socket, a program of the person's let in, and that one that dies at every start is tried once for each call. It is run by hand: the workflow's machines have no such manager.
- `test/style.py` does the same for `rouge-gtk-style` ([docs/gtk-style.md](docs/gtk-style.md)). It is run by hand too.
- `test/lists.py` asks a real GTK 3 how high its drop-down lists are with the file that `rouge-gtk-style` writes, and whether one at a fixed height shows its words. The same job runs it.
- `test/letters.py` sees that GTK 4 draws our font whole with the values served: no row of a letter's pixels outside the box GTK reckons for its text. With GTK's own choice (hinting "slight") it fails at 13 px at a scale of 2 and at 17.33 px at 1.5: the words in GTK 4's buttons had lost their top row there (T761). It is run by hand, at each new GTK 4: the workflow's machines have an older one.
- `test/toolkits.py` starts a GTK 4, a libadwaita, a GTK 3 and a Qt 6 app behind the front end, reading their settings as in a sandbox, and changes the file under them. It is run by hand, where those toolkits are.

## Crates

`zbus` (MIT), `tokio` (MIT), `serde` and `serde_json` (MIT or Apache 2.0), `rustix` (MIT, or Apache 2.0 with or without the LLVM exception). All five, and everything they bring, were already in `desktop/system`'s lock file at the same versions. `rouge-peer` (MIT, `os/peer`) and `rouge-bus` (MIT, `os/bus`) are ours, by their paths; they need nothing that was not there already. `kit-core` (MIT) is ours too (`kit/crates/core`), for the rules of default apps; it brings `base64`, `zeroize` and `unicode-segmentation` (MIT or Apache 2.0), in the versions of `kit`'s lock file. The interface is written from its public description; no code of another backend is in it.
