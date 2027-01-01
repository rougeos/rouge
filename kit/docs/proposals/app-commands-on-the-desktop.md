# App menus on the desktop: the bar and the launcher (T741, T2300)

**Status: a proposal. The compositor's part, `rouge-menus`, our apps' export, the launcher's commands and the bar's menus are written ("Build order").** The direction is the owner's (2026-12-28): no protocol of our own.
Our apps export their menus by `com.canonical.dbusmenu`, as Qt apps do, and the desktop has one path for both.
No app may read or press another's menu. An app that declares its commands (D220) does nothing more.

Numbers here are proposals. "Read" is public documentation or our code; "measured" is a trial of 2026-12-27 or,
with our own compositor, of 2026-12-28 ("Other makers' apps").

## The parts

| Part | Job |
| --- | --- |
| The framework, in the app | exports the window's published menus on the bus and names them to the compositor |
| The compositor | takes `org_kde_kwin_appmenu_manager` from every client, says on the shell's feed whose window is in front, gives the keyboard back |
| `rouge-menus`, new | a small Rust program, a child of the shell on a pipe (as `kit-system` is). Owns `com.rougeos.Menus` and `com.canonical.AppMenu.Registrar`, checks, reads and cleans menus, sends presses |
| The shell | the bar and the launcher draw what `rouge-menus` hands them |

`rouge-menus` is the only thing that talks to apps' menus. The compositor never waits on the bus, and the shell's
JavaScript never parses what an app sent. Each app has its own task and deadlines, so a silent app holds up
neither the bar nor another app.

## One menu, there and back

1. The app declares commands and menus as today. The core keeps the published menus, **one set a window** (as it does
   since T820).
2. The framework exports each window's set as a `dbusmenu` object on **a bus connection of its own that takes no
   name**. It does so only on our desktop, and calls `set_address(unique name, path)` for the window's surface.
3. The compositor puts the address, the window and the client's identity on the feed when that window is in front.
4. The shell passes it to `rouge-menus`, which checks it (below) and reads the menu.

An item's number stays with its command for the life of the connection and is never given again. A press from an
old reading therefore runs the same command or nothing.

| When | The desktop asks | The app sends |
| --- | --- | --- |
| A window comes to the front | `GetLayout(0, 1, …)` | the top titles only |
| The person opens a menu | `AboutToShow(id)`, `Event(id, "opened")`, `GetLayout(id, …)` | that menu's items, with the menus in it. In this order, since an app may fill it at either word and say no more of it. A menu in it that is still empty gets `AboutToShow` too, once an opening, and the menu is read again |
| It changes while open | `GetLayout(id, …)`, four times a second at the most | `LayoutUpdated`, whatever changed (gray, tick, title, added, removed), once a commit |
| It closes | `Event(id, "closed")` | nothing more for it |
| The launcher opens | `AboutToShow` on each top menu, `GetLayout(0, 5, …)`, then the same for menus still empty | the whole menu, once. Electron fills a menu only at `AboutToShow` (measured) |

So an app with 300 items sends about a dozen titles when it comes forward, and nothing about the rest while nobody
looks. Changes of the top titles are always sent. A launcher answer counts from the next letter typed and never
moves a row already on screen (D175). What changes while the whole menu is read for the launcher is there at its next opening.

**A window and its menu are bound under a number,** which is in every line between the shell and `rouge-menus`. Another address,
another owner of the bus name or another window in front is another binding. What the shell says of an older one is not
done: the number of an item means nothing in another menu, also if the window is the same.

## A press

1. The person picks a row in the bar or the launcher. The shell asks the compositor to hand over to that window.
2. The compositor agrees only if no other item waits, the last press went to the shell's piece, that press has run
   nothing yet, and the window is the one that was in front, is answering, and is not the piece's own (D202).
3. In this order: the panel closes; the window gets the keyboard; the compositor pings the app and waits for the pong;
   the press counts as the person's press in that app (T511, and T781, so that Paste is told what was copied); it tells
   the shell "now". It is refused at once if the keyboard leaves that window meanwhile, also if it comes back, if the
   window goes or the screen is locked, and a second after the press at the latest.
4. `rouge-menus` sends `Event(id, "clicked")`, once, never again. If it surely could not, it says so.
5. The app runs the command by the rules of its key. Gone or disabled by then: nothing. Cut, Copy and Paste reach the
   text field (T1094).

The pong matters because the keyboard comes over Wayland and the press over the bus: without it the command could
arrive first. Agents get nothing by any of this (T747).

## Who may ask an app

**Our apps answer the desktop alone.** Every call of the menu interface is refused, with nothing of it read, unless the
sender is the present owner of `com.rougeos.Menus`, which the app follows. The object has no properties.
What the bus library answers to anyone (`Introspect`, `Ping`) says how many windows have menus, and no word of them.

**A change is said by `LayoutUpdated` alone, to everyone** (T2981): a revision and an item's number, and no word of any
menu. `ItemsPropertiesUpdated`, which carries titles, is never sent. The desktop reads the menu again at any signal, so it
needs no more. It is said of the bar's titles and of the menus that the desktop has open; what changed in a menu after it was
read is said as it opens, and `AboutToShow` answers whether there is something. A press counts only in the window's content that
published the item. A sandboxed app cannot own that name. A program outside a sandbox can, so the desktop takes it at the
start of the session and allows no replacement.

**Why to everyone.** Until T2981 the signals were addressed to the desktop's name. Flatpak's bus filter drops a signal
that is sent to a name which the app may not *talk* to, and `talk` would let every app call the reader of menus, on the
one connection that must not be held up ("The desktop has two connections"). A signal to everyone passes the filter with
no right at all, and no other sandboxed app gets it, since none may talk to a connection with no name. Programs outside a
sandbox see that some menu changed, and they see the whole bus as it is.

**The one right an app in a sandbox needs** is to see that name, so that it knows who may ask:
`[Session Bus Policy] com.rougeos.Menus=see`, which the framework's package says (`node/package.mjs`) and the image's
rights and ceiling must allow. Without it the app answers nobody.

**What Flatpak's bus filter does** (OS, from the source we ship; the test on an image is T2367):

- A sandboxed app's call to another connection is refused unless it has a permission for a name that connection
  owns or has owned.
- A talk permission for a name reaches the connection that owns it, and keeps reaching it. **Our menu connection owns
  no name**, so a permission by app id does not reach it. It must never ask for one, even for a moment: the
  filter remembers.
- Any sandbox can send a signal, so the desktop takes menu signals only from the connection it expects.
- It filters what an app sends, not what comes in. So the sender check is ours, not the filter's.
- It does not apply to an app given the whole session bus. Every image we ship refuses that, the test image included.

**What it does not stop:** a program outside any sandbox can watch the bus, or hold the desktop's name when the
desktop does not. Such a program is the person (D183), and only the system's own run (D413). A dev environment has
no session bus (specs/04). It can also fill the bus itself, until nothing on it is answered; nothing here is made against that.

**Qt and others do not check who calls.** Their menu sits on their main connection, so their only guard is the
filter: another sandboxed app given a talk permission for that app's name could read and press it (accepted: "Settled", 1).

**The desktop has two connections.** One has `com.rougeos.Menus`: it reads and presses, and refuses every call. The other has the
registrar's name **and nothing else**: every app may talk to that name, and talking to a name reaches all that its connection has. They
are two because a socket is read in order: on one, an app that calls the registrar without end would hold up the answers of the menu in front.
Measured with one app in a sandbox that does so: the menu in front and other programs stay quick, and a program started meanwhile may get its menu late.
Our apps' menus need only the first, so the launcher can show them while Qt and Electron keep theirs in their windows.

## Whose menu it is

A window's address is a claim. `rouge-menus` shows a menu only if the bus name belongs to the client that named it:

1. Resolve the name to its unique name, and use only that. When another connection takes the name, all of this is done anew.
2. Ask the bus for that connection's process.
3. **A sandboxed app:** the bus sees Flatpak's proxy, not the app. That proxy runs in the control group of the one
   running instance (measured by OS), whose own facts, out of the app's reach, must say the same. Both the app id and the
   instance must be those that the window's security context has. It is the check that the artwork program has (D408).
   If anything of it cannot be read, refused.
4. **A program in no sandbox:** that process must be the one on the Wayland connection. An app in a sandbox is never
   taken for one: the bus gives its proxy's number, and the window has the app's.

**When the check cannot be made or fails:** no menu. The bar shows the app's name, and one log line says which app and
why, with none of its text. A program whose menu is on the bus from a second process gets none.

The desktop only calls `com.canonical.dbusmenu` methods, by that interface's name, on that connection. So a path that
is no menu gets an error from the app's own object, and nobody else's.

## The registrar

`rouge-menus` owns the name before any app starts or is restored: Qt publishes nothing without it (measured).

- `GetMenus` and `GetMenuForWindow` are refused to everyone but the desktop itself.
- `RegisterWindow` and `UnregisterWindow` act only on the caller's own entries. No signal is sent. One message is taken at a time, in
  the bus's order, and done to its end: whose it is, what it asks, its answer. The bus's word that a connection has gone comes in the same order.
- **What a program can take up is counted by the program:** by the app for one in a sandbox, else by the process,
  whatever its connections. So an app in a sandbox keeps nobody out; a program outside of one could start more
  processes, and is the person (D183). One that finds no room gets an error and can come again.
- Made for X11 window numbers, but **apps on Wayland register here too** (measured): Qt 5 and Electron do, and
  tell the compositor nothing. Their number is the program's own count of its windows (1, 2), no window's name.
- So such a menu is tied to a window by the process that called: the one on the Wayland connection, checked as
  above. **It is used only while the window in front is that process's only main window,** and one menu is registered. The compositor
  says so on the feed (`isOnly`). With a second window open, nothing says whose the menu is, and such an app shows its
  name only. With the second window closed, the menu is back.
- **No rule was found for several windows** (measured, Electron 45.8.2 and Qt 5.15.18). The number that comes with a menu is
  the wrong window's when windows are shown in another order than they were made. The order in which menus come is right for
  Electron and not for Qt 5, which says nothing of a window without a menu. Equal menus do not help either: in an Electron app
  with one menu for all its windows an item of either acts on the window in front, but in one that makes a menu for each
  window it acts on its own window, also behind, and nothing that is sent tells the two apart. What would lift it: a word
  from the app which window a menu is for, as Qt 6 gives it.
- A path may have no menu behind it (Electron without its menu library, measured): the bar shows the app's name.
- **Qt 6 and Electron look for the name as they start:** they give no menu to a registrar that comes later. After a
  new registrar, Qt 6's address still holds, Electron registers again and Qt 5 does not (measured). So `rouge-menus`
  hands its registrations to the shell, a line for each connection and within a second of a change, which gives them back
  to it if it is started again. A change in the last second before it ended is lost: that app's menu is missing, or
  a press finds nothing, until the app registers again.
- **Once the name is owned, Qt and Electron take the menu out of their windows** (seen). So it is owned only once
  the bar shows menus, and not for the launcher alone.

## Limits

| | Limit | Past it |
| --- | --- | --- |
| Items in one reading | 2,000: the top titles, one open menu, or the whole for the launcher | the rest is not read |
| Depth | 5 | a menu below it is a gray item |
| An item's number | one item in a reply; 0 is the top's | the later item is left out |
| A title | 255 characters | cut |
| The bar's titles | 64, and 32 KB as they are told | the rest is not shown |
| A bar's titles that change again and again | after 8 changes, each within 10 s of the one before, twice as long between two readings with each, up to 4 s | the last ones come late |
| One message of the bus, to `rouge-menus` | 2 MB, passed over as it comes in, with its files | whoever waits for it has no answer |
| One reply | 1 MB, as is a signal; each property is read by its type, and the others passed over unopened | dropped |
| The reader ends twice within a minute with one app in front | that app | its menus are not read until it is started anew |
| Icons | not drawn at first; later PNG, 16 KB, 64 px | left out |
| What the launcher reads of one app | a line of 1,048,576 characters: 2,000 items with common titles are a quarter of it | none of that app's commands |
| How often the launcher reads | once for each opening | other menus, or another window in front, are read at the next opening |
| Rows in the launcher | 11: 8 apps, 4 commands. An app whose name begins with what was typed is never left out for a command | the others are not shown |
| An answer | 1 s | see below |
| Signals from one app | 20 a second | not listened to for a second, then one reading |
| Reading the whole menu | 3 s, and 64 menus that are filled as they open | what was read by then |
| Filling the menus in one that opens | 1 s, and 64 menus | what was filled by then. The menu itself is there after 50 ms, with the others gray |
| Registered by one program | 32 on a connection, 8 connections; 256 connections in all | refused |

An app that does not answer: the bar shows its name, and the launcher shows everything else at once. An open menu
with nothing after 1 s, whatever was asked in it, says "Not answering". A reading that failed is tried again after 1, 2,
4 and 8 seconds, whatever the app says meanwhile, and then as the app says that it changed something, 8 seconds apart at least. Titles are stripped of control and direction characters as window titles
are (feed.rs), drawn isolated, and **never written to a log**, errors included.

## Code and licenses

| | License | |
| --- | --- | --- |
| KDE `appmenu.xml`, upstream today | **MIT** (read) | copy into `desktop/compositor/protocols/`, generate both sides with `wayland-scanner` |
| The same file inside the crate `wayland-protocols-plasma` 0.3.12 | **LGPL-2.1-or-later** (read in its header) | do not use the crate |
| Smithay at our pin | MIT | has no code for this interface: we write it, one file |
| `zbus`, `rune-dbus`, `wayland-scanner` | MIT | already used |
| Public `dbusmenu` and registrar XML | LGPL | write our own declarations from the interface; copy nothing |

To write ourselves: the compositor's global (two objects, two strings), the export in the framework's backend,
`rouge-menus`, the shell's drawing. The global sends a client nothing. Every client is offered it, apps in a sandbox
too (D489). What an app says by it is bounded (`desktop/compositor/src/app_menus.rs`): names and paths of the bus's form
and 255 bytes at most, 256 objects for each connection, and an address that keeps changing is told four times a second
at most.

**macOS does not change:** the system's own menus.

## Other makers' apps

Measured on 2026-12-28 with our compositor and KDE's interface in it (a trial, not on `main`), outside a sandbox, on
arm64, with the registrar's name owned and nothing of KDE's installed:

| App | To the compositor | To the registrar | Its menu |
| --- | --- | --- | --- |
| Qt 6.11 (FeatherPad 1.6) | the window's address | nothing | whole, at that address |
| Qt 5.15 (Designer) | nothing; with KDE's theme for Qt, the address | its number and path | whole, at that path |
| Electron 45, with `libdbusmenu-glib` | takes the interface, says nothing | a number and path for each window | filled as each menu opens |
| Electron 45, without that library | the same | the same | none; it stays in its window |
| GTK 4 (Text Editor; 2026-12-27) | not tried | not read | a few action names, no `dbusmenu` |

- The name of the desktop (`XDG_CURRENT_DESKTOP`) makes no difference.
- **Without the registrar's name** Qt 6 gives no address either, although the compositor offers the interface.
- Qt 6 first gives an address that it takes back, before its window shows. Only the last one counts.
- The bus connection was the window's own process with Qt 6 and Electron, and with Qt 5 under KDE's theme: check 4 of
  "Whose menu it is" passes there. It was not read for Qt 5 alone.
- A press by `Event(id, "clicked")` opened the About window of both Qt apps, and ran the item of the right window in
  Electron. Titles, shortcuts and gray came with all three, ticked
  with Qt 5 and Electron (the Qt 6 app showed no ticked item in what was read).
- An earlier trial found nothing from Electron. Its registrar answered no call, and Electron's menu library was missing.
- The Flatpak base that Electron apps are built on carries that library (read in its manifest, not tried).

**Not tried:** another maker's app in a sandbox, where the bus sees Flatpak's proxy (T2367); X11 windows. Our own app
behind that proxy is checked (`exported.boxed`).

`xdg-dbus-annotation`, the proposed standard for the same link, is not accepted yet. It would replace one file on each
side.

## Build order

1. **Trial:** done outside a sandbox (above). In a sandbox: on an image (T2367).
2. **Kit:** stable item numbers, and running an item by its number. Written.
3. **Compositor:** the global, the address on the feed, the hand-over. Written.
4. **`rouge-menus`:** registrar (Qt 5 and Electron come only by it), checks, reading, limits. Written, and read by
   both outside readers.
5. **Framework export**, with what changed between two publications, the sender check and addressed signals. Written, and read by
   both outside readers. A window has an address only once it has drawn a frame and has menus.
6. **Launcher:** the front app's commands (the round-2 design). Written, for our own apps: they need the name
   `com.rougeos.Menus` alone, so the registrar's is not taken yet. The menus are read once as the launcher opens. An answer
   that comes after the first letter counts from the next one, so that no row moves under a hand. Commands that can run
   no more, as another window is in front or the app has other menus, go at once: they are the last rows.
   The list of shortcuts, in the same panel at Command-?: written. It has the shortcuts of the app in front and those of
   the desktop that it can run.
7. **Bar:** menus that open and follow changes (D80, T2369). Written, for our own apps. What is chosen goes the launcher's
   way. The titles of the window before stay for a moment, up to 100 ms, while those of the next one are on their way, so
   that the bar is not empty for a frame; nothing opens in them. A menu that takes longer than that says "Loading…", and
   "Not Answering" after a second. A menu in a menu that an app fills only as it opens, or some time after the one around
   it (Electron), is filled as the one around it opens, so that its rows are there before the person gets to them (T2516).
   Before the registrar's name is taken it needs one thing more: a place for the titles that have no room.
8. Menus in Preview and our other apps (apps). Files has its own.
9. Later: apps that register several windows' menus, X11 windows, GTK menus, `xdg-dbus-annotation`, icons.

The registrar's name is taken only once the bar shows menus too, since it takes Qt's and Electron's out of their windows.

Checks, each seen to fail first: another sandboxed app is refused (with and without a talk permission); a call from a
program that is not the desktop is refused; a window naming another app's menu shows none; no title on a broadcast;
one press runs one command, after the keyboard is back; a silent app delays nothing; past each limit.

## Settled

By the coordinator of the framework, 2026-12-28:

1. **For other makers' apps, a talk permission for an app's name also opens its menu.** Accepted, and said where the
   permission is given. The desktop does not refuse such grants. Our own apps are not affected.
2. **Menus of GTK apps come later** (T2300). They speak another interface, and need a reader of their own.

## Open

1. D151 names the proposed standard for our apps. This direction replaces that: the record and spec need the change.
2. To be tried on an image (T2367): Qt's and Electron's menus from a sandbox, the filter, and the bus (`dbus-daemon`)
   giving the peer's `ProcessFD`, so that a process number used again is never taken for the old one.
3. Gray and ticked are as of the app's own window while the launcher has the keyboard: a field there keeps its edits
   (`commands.the-field` in `desktop/apps/shell-launcher/test/commands.py`).
4. Before the registrar's name is taken: Qt 5 and Electron apps with several windows would then have their menus nowhere,
   as they have taken them out of their windows and nothing says which is whose ("The registrar").
5. Installed apps show their menus (D489). Our own need the right to see `com.rougeos.Menus` and Qt 5 and Electron to
   talk to the registrar's name, in the image's ceiling (T2367).
