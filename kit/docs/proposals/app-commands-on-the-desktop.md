# App menus on the desktop: the bar and the launcher (T741, T2300)

**Status: a proposal, nothing built.** The direction is the owner's (2026-12-28): no protocol of our own.
Our apps export their menus by `com.canonical.dbusmenu`, as Qt apps do, and the desktop has one path for both.
No app may read or press another's menu. An app that declares its commands (D220) does nothing more.

Numbers here are proposals. "Read" is public documentation or our code; "measured" is a trial of 2026-12-27.

## The parts

| Part | Job |
| --- | --- |
| The framework, in the app | exports the window's published menus on the bus and names them to the compositor |
| The compositor | takes `org_kde_kwin_appmenu_manager`, says on the shell's feed whose window is in front, gives the keyboard back |
| `rouge-menus`, new | a small Rust program, a child of the shell on a pipe (as `kit-system` is). Owns `com.canonical.AppMenu.Registrar`, checks, reads and cleans menus, sends presses |
| The shell | the bar and the launcher draw what `rouge-menus` hands them |

`rouge-menus` is the only thing that talks to apps' menus. The compositor never waits on the bus, and the shell's
JavaScript never parses what an app sent. Each app has its own task and deadlines, so a silent app holds up
neither the bar nor another app.

## One menu, there and back

1. The app declares commands and menus as today. The core keeps the published menus, **one set a window** (today:
   one a program).
2. The framework exports each window's set as a `dbusmenu` object on **a bus connection of its own that takes no
   name**. It does so only on our desktop, and calls `set_address(unique name, path)` for the window's surface.
3. The compositor puts the address, the window and the client's identity on the feed when that window is in front.
4. The shell passes it to `rouge-menus`, which checks it (below) and reads the menu.

An item's number stays with its command for the life of the connection and is never given again. A press from an
old reading therefore runs the same command or nothing.

| When | The desktop asks | The app sends |
| --- | --- | --- |
| A window comes to the front | `GetLayout(0, 1, …)` | the top titles only |
| The person opens a menu | `AboutToShow(id)`, `GetLayout(id, 1, …)`, `Event(id, "opened")` | that menu's items |
| It changes while open | nothing | `ItemsPropertiesUpdated` (gray, tick, title), `LayoutUpdated` (added, removed), once a commit |
| It closes | `Event(id, "closed")` | nothing more for it |
| The launcher opens | `AboutToShow` on each top menu, `GetLayout(0, -1, …)` | the whole menu, once |

So an app with 300 items sends about a dozen titles when it comes forward, and nothing about the rest while nobody
looks. Changes of the top titles are always sent. A launcher answer counts from the next letter typed and never
moves a row already on screen (D175).

## A press

1. The person picks a row in the bar or the launcher. The shell asks the compositor to hand over to that window.
2. The compositor agrees only if the last press went to the shell's piece, that press has run nothing yet, and the
   window is the one that was in front and is answering (D202).
3. In this order: the panel closes; the press counts as the person's press in that app (T511, and T781, so that
   Paste is told what was copied); the window gets the keyboard; the compositor pings the app and waits for the pong;
   it tells the shell "now".
4. `rouge-menus` sends `Event(id, "clicked")`, once, never again.
5. The app runs the command by the rules of its key. Gone or disabled by then: nothing. Cut, Copy and Paste reach the
   text field (T1094).

The pong matters because the keyboard comes over Wayland and the press over the bus: without it the command could
arrive first. Agents get nothing by any of this (T747).

## Who may ask an app

**Our apps answer the desktop alone.** Every call on the menu object, its properties and introspection included, is
refused unless the sender is the present owner of `com.canonical.AppMenu.Registrar`, which the app follows. Signals
are **addressed to that owner**, never broadcast: a broadcast `ItemsPropertiesUpdated` carries titles to any
listener. A sandboxed app cannot own that name. A program outside a sandbox can, so the desktop takes it at the
start of the session and allows no replacement.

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
no session bus (specs/04).

**Qt and others do not check who calls.** Their menu sits on their main connection, so their only guard is the
filter: another sandboxed app given a talk permission for that app's name could read and press it (question 1).

The desktop's own connection owns the registrar name **and nothing else**: every app may talk to that name, and
talking to a name reaches all that its connection has.

## Whose menu it is

A window's address is a claim. `rouge-menus` shows a menu only if the bus name belongs to the client that named it:

1. Resolve the name to its unique name once, and use only that from then on.
2. Ask the bus for that connection's process.
3. **A sandboxed app:** the bus sees Flatpak's proxy, not the app. That process's `/.flatpak-info` must name the app id
   and instance that the window's security context has (the way portals identify a caller). The instance is compared
   too. If the file cannot be read, refused: that process is never then taken for a program outside a sandbox.
4. **A program in no sandbox:** that process must be the one on the Wayland connection, and have no `.flatpak-info`.

**When the check cannot be made or fails:** no menu. The bar shows the app's name, and one log line says which app and
why, with none of its text. A program whose menu is on the bus from a second process gets none.

The desktop only calls `com.canonical.dbusmenu` methods, by that interface's name, on that connection. So a path that
is no menu gets an error from the app's own object, and nobody else's.

## The registrar

`rouge-menus` owns the name before any app starts or is restored: Qt publishes nothing without it (measured).

- `GetMenus` and `GetMenuForWindow` are refused to everyone but the desktop itself.
- `RegisterWindow` and `UnregisterWindow` act only on the caller's own entries, a few dozen at most. No signal is sent.
- A registration is for an X11 window number. **It shows no menu until a later piece** ties that number to a window.
  Wayland windows use the KDE interface.

## Limits

| | Limit | Past it |
| --- | --- | --- |
| Items in a window's menus | 2,000 | the rest is not read |
| Depth | 5 | left out |
| A title | 255 characters | cut |
| One reply | 1 MB | dropped |
| Icons | not drawn at first; later PNG, 16 KB, 64 px | left out |
| An answer | 1 s | see below |
| Signals from one app | 20 a second | gathered into one reading |

An app that does not answer: the bar shows its name, and the launcher shows everything else at once. An open menu
with nothing after 1 s says "Not answering". Titles are stripped of control and direction characters as window titles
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
`rouge-menus`, the shell's drawing. The global is offered to every client, sandboxed ones included: it sends them
nothing.

**macOS does not change:** the system's own menus.

## Other makers' apps

Measured (Text Editor on GTK 4, FeatherPad on Qt 6, an Electron app):

- **With the registrar name owned**, the Qt app exports its whole menu by `dbusmenu`. Without it, nothing.
- The GTK 4 app exports a few action names and no menu. It does not speak `dbusmenu`.
- The Electron app exports nothing. It may wait for the KDE interface (not tried).

**Not known, and the largest risk:** whether Qt tells a Wayland window's address to our compositor. In Qt that may be
done by KDE's platform plugin, which loads on KDE only. Trial before anything relies on it.

`xdg-dbus-annotation`, the proposed standard for the same link, is not accepted yet. It would replace one file on each
side.

## Build order

1. **Trial:** a compositor with the KDE global, and a Qt and an Electron app, in a sandbox and outside. Do they call
   `set_address`, and does the process check pass?
2. **Kit core:** one published menu set a window, and stable item numbers.
3. **Compositor:** the global, the address on the feed, the hand-over.
4. **`rouge-menus`:** registrar, checks, reading, limits. Both outside readers before it merges.
5. **Framework export**, with the sender check and addressed signals. Both outside readers.
6. **Launcher:** the front app's commands (the round-2 design).
7. **Bar:** menus that open and follow changes (D80).
8. Menus in Files and Preview (apps).
9. Later: X11 windows, GTK menus, `xdg-dbus-annotation`, icons.

Checks, each seen to fail first: another sandboxed app is refused (with and without a talk permission); a call from a
program that is not the desktop is refused; a window naming another app's menu shows none; no title on a broadcast;
one press runs one command, after the keyboard is back; a silent app delays nothing; past each limit.

## Open

1. **Question for the owner.** For other makers' apps, a talk permission for an app's name also opens its menu.
   May the desktop refuse such grants between apps, or is it accepted? Proposed: accept it, say it where a grant is
   made. Our own apps are not affected.
2. **Question for the owner.** GTK apps speak another interface. Add a reader for it later, or leave them without
   menus? Proposed: later, under T2300.
3. D151 names the proposed standard for our apps. This direction replaces that: the record and spec need the change.
4. To be tried: Qt's and Electron's window link; on an image (T2367), the filter, and the bus (`dbus-daemon`) giving
   the peer's `ProcessFD`, so that a process number used again is never taken for the old one.
5. An app must compute gray and ticked as of its own window while the launcher has the keyboard. To be checked.
