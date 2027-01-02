# Who gets the keyboard: activation tokens (T511)

**Both parts are built** (below, "In two parts"), but for a dialog over another app's window, which comes with the
file dialogs (T625). What is decided is D225, point 4 (the owner): a window that opens without the person having
asked for it opens without the keyboard and asks for attention. It never takes the keyboard from where the person is
typing. Everything else here is proposed.

An app that is already running comes forward with a token, and a new window takes the keyboard with one, or by the
exceptions below. The protocol for both is `xdg-activation-v1`.

**(R)** marks what was read in the source or a public document. **(M)** marks what was measured. The rest is
design.

## The rule

**A token stands for the person's last press. It is good while that press is still the last one.**

A press is a key or a mouse button going down. A touch counts the same way once the compositor has touch.

- A modifier alone is not a press. Neither is a movement, a scroll or a release.
- A system key the compositor keeps (volume, brightness) is not one either, unless it gives the keyboard to
  another window.
- A press on a window's frame or on the bare desktop is one. It goes to no client, so it gives no token and ends
  those made before it. Where the shell has a background piece, the press on the desktop is that piece's: only the
  shell can make one (layer-shell), and a desktop with icons will start apps with it.
- A key the seat absorbs, because it is held already on another keyboard, is not one: no client is sent it.

This one rule gives "recent", "used once" and "void after input elsewhere". The compositor numbers the
presses and keeps the last one: its number, its client, its time, and whether it was used.

### When a token is good

All of these are judged when the token is used:

1. **The request named the press.** Its serial is one of a key or button event the compositor sent to that
   same client, from the last press on.
   - The press's own release counts, because a button acts when it is let go. So do the modifiers after it.
     Sixteen serials are kept of a press: its own and its release's always, and the last fourteen of the others.
   - A release whose press is forgotten (the way out, Ctrl+Cmd) does not.
   - The serial of a focus event (`enter`) does not.
2. **That press is still the last one.**
3. **It was not used.** One press brings one window forward, however many tokens were made from it.
4. **The press is at most 10 s old** (longer for an app it started from the desktop: "A start from the desktop").
5. **The screen is not locked,** and was not locked since. (There is no lock yet.)

A client that does not answer (the stuck mark) gets no good token, as it gets no popup grab today.

### What every other request gets

The same answer, a token of the same form, which opens nothing. The client is told nothing about it, and the
protocol says so too **(R)**.

Such a token is remembered all the same, for 60 s and for as long as the client that asked is connected. A window
activated with it is marked as asking for attention, and nothing else happens, but for a window whose own app has the
keyboard (below). One made for a press is remembered
for its 60 s even when its client is gone: a launcher may have closed before what it started uses it. A press
that is over, or has already brought a window forward, counts as none here.

### Secrecy

- The text is 32 random letters and digits from a generator made for secrets (about 190 bits) **(R)**.
- It is never written to a log, at any level. The library's type prints its text in a debug line **(R)**, so
  we never format it. The log says "a token", its press's number and the reason for a refusal.
- It is handed on in an environment or a bus message, never in a command line, which every user can read.
- Whoever holds the text can use it. What it is worth is one window coming forward, within 10 s, if the
  person has pressed nothing since.

## What a good token does

- **For a window that is open:** it is raised and gets the keyboard. A minimized one comes
  back (T2390), unless the press is from before it was minimized. If a dialog holds it (T664), the dialog comes forward.
- **For a window not yet shown:** the consent stays with the window. When the window first appears, rules 2
  to 5 are judged again. If they hold it takes the keyboard, and otherwise it opens as an unasked one.
- **While a menu or a move holds the input:** it waits for that to end, and is then judged again.
- **While a layer surface holds the keyboard** (the launcher): the window is raised, and gets the keyboard
  when the layer lets it go, as today.
- **When its window goes before that,** the consent goes too. Another window on the same surface does not get it.
- **While a button is held:** it waits for the release, also when no menu or move has the pointer. A press on a
  window behind raises that window at the release (D213), and the window it asked for then comes over it. So a
  link pressed in a window behind never ends with the browser covered.

## What a window without one does

It opens at its usual place, **directly under the window that has the keyboard**, and asks for attention (but not
before the person's first press or key in the compositor's session, T1523: until then there is nothing they are
busy with, and a session brings back its apps by itself; a client that asks with a token that opens nothing is
marked all the same). If the
person is in a dialog, it opens under the window that the dialog belongs to. A dialog that nobody asked for opens
directly over its own parent.

**It does not get the keyboard when another window goes,** as long as there is one that the person did ask for or has
been in: the keyboard goes to the topmost of those. Otherwise a window that opened while the person was in a dialog
would take it as the dialog closes.

The window that has the keyboard is also the one that gets it back when a menu or the launcher lets it go. A panel
with a field, or a launcher that no window waits for, keeps the keyboard too, and the new window opens under the
topmost one.

**A program started for the press needs no token for its first window.** If the app with the last press started it
("Started by another app"), its window opens in front although it never asked. While it is not known yet who started
it, the window is under the others and has no mark; the answer brings it forward or marks it.

It is not put on top without the keyboard, for two reasons:

- It would cover what the person is typing.
- A click meant for what was there would reach the new window. The first click goes to the app (D213).

An open window that asks to come forward without a good token stays where it is and is marked, unless another window
of its own app has the keyboard ("Who takes the keyboard without a token", below).

**A window is marked only when nothing is left that could still say the person asked for it.** Several things may:
its own program started for the press, and each token used for it, whose maker may not be judged yet. Any one that
says yes brings it forward, and the mark waits for the last to say no.

### Asking for attention, with no dock yet

- The compositor keeps one mark for each window. It ends when the window gets the keyboard or closes.
- The shell's feed has a key for it in its state line: `{"attention":[{"app_id":"…"}],"focus":…}`. Each app is
  named once, 32 at most, and with no such key none asks. A piece that does not know the key ignores it **(R)**.
  The development strip names the apps that ask, in plain text; the dock's mark is T780.
- The control socket says it for the checks.
- The journal says it (`asks for attention`, with why), and says of a window that is shown while no window
  has the keyboard what holds it (`shown without the keyboard`: a popup, a grab, a surface of the shell's, an
  app that opens). A window is named by its number alone (T3213).
- There is no sound and no banner. A mark says no more than "this window asks", and an app can only mark its
  own windows.

**A gap to know about:** under a maximized window, an unasked window cannot be seen at all. In an image with no strip
and no dock, nothing on the screen says that it is there. The look of the mark is a visual change, so it is the
owner's design round, with the dock (T780).

### Who takes the keyboard without a token

| The window | Takes the keyboard |
| --- | --- |
| Any, when nothing has the keyboard (the first window, after a press on the desktop) | yes |
| A new window or dialog of the app that has the keyboard, on the same connection or another ("One app", below) | yes |
| An open window of the app that has the keyboard, which asks to come forward with a token that opens nothing (T820) | yes: raised, with the keyboard, or its dialog when one holds it. It uses no press. Not while an app opens, a menu or a held button has the input, or for a dialog of another app's window: marked then, and nothing is kept for later |
| The first window of a program that the person's last press started, with no token | yes |
| The first window of an app in a sandbox that the shell's token named, with no token ("An app that shows no token") | yes, and it uses the press |
| The first window of an app in a sandbox whose first start's question the person just answered with a yes, with no token ("A yes to the question of a start") | yes, and it uses the press |
| A new window of the app that press went to, the press still good and not typing (a control in a window behind, or in the bar) | yes, and it uses the press |
| A new window of a client whose window went with the keyboard, nothing pressed since, within 10 s of the last that went (a splash screen, then the app's window) | yes: one, however many went. One that opens while a menu or a held button has the input opens as any does then, on top without the keyboard, and another may still follow |
| A dialog of a client that does not have the keyboard | no. It opens above its parent, with the mark |
| A dialog whose parent is another app's window (the file dialog, T625, T664), and the parent has the keyboard | yes, unless the person is typing there. Then it opens above its parent, with the mark |
| The same, and another dialog of the parent has the keyboard | no. It opens above its parent and under that dialog, with the mark |
| The same, and the keyboard is elsewhere, also in a window of the dialog's own app | no. It opens above its parent, with the mark |
| Any other window, and such a dialog has the keyboard | no, unless it is a dialog of that dialog. No press from before the dialog took the keyboard counts, for a token neither. One that the person makes later does, also once the dialog has been given the keyboard back (after a menu, or the launcher) |
| A popup | as today: only by its grab, with a press of its own |
| Any, while a layer surface holds the keyboard | no, as today |
| Any, while the screen is locked | never |

**One app** here is one connection, or two of one process in one sandbox engine and app id, or of one process
outside any sandbox: the kernel's and the sandbox's word (`clients::is_one`), never the app id a window says of
itself. An app with no id and a process whose number cannot be told are each connection by itself. VS Code shows
its GTK dialogs from a second connection, with another app id and no parent; they opened behind its window (T2968).
Another process of the same app is not it: a second copy, or one that starts again, goes by the other rows.

**Typing** is two or more plain keys in the parent within the last second. A modifier does not count, and a
shortcut sets the count to zero. The compositor keeps the count, the time and whether only spaces came after a Tab,
never which other key it was. This was agreed with the file dialogs' design (`kit/docs/proposals/file-dialogs.md`, section 7).

Return sets the count to zero too, because it asks for something, as a shortcut does. Otherwise a command typed
in a palette and sent with Return would open its dialog without the keyboard. The cost, accepted: in running
text, a dialog that appears after a Return and before two more letters takes the keyboard.

Escape does the same, at the same cost (T1070): it asks for something to go away, and is no text. Otherwise a dialog
closed with Escape and asked for again at once would open without the keyboard.

The same count says whether a program was started for the last press. So one that a terminal starts by itself after
letters and a quick Escape, in an editor there, opens in front for as long as that press counts, as it does after
Return. The next key ends that.

A Space right after a Tab does the same (T664): the person went to a control and pressed it. Otherwise "Open…" pressed
quickly this way would open its dialog without the keyboard. The cost is as small: a Tab and then a Space in running
text.

The client's own windows do not get the typing test while it has the keyboard. Someone who presses Ctrl+N and
types on at once would end up in the old window. Once the client has lost the keyboard, a press that was typing
counts for nothing: the person's own click has brought another window forward, and theirs must not take it back.

### An app that shows no token

Some toolkits never read the token they are started with: GLFW does not, in 3.3, 3.4 or its main branch **(R)**, and
`winit` leaves it to each program. SDL 2 and 3 use it. An installed app is started by the service manager, so it is
not "started by another app" either. A GLFW window (Fedora 44's library, both processor types) started with the
token opened behind, with the mark; from the sandbox of the named app it opened in front, with the keyboard **(M)**.

So its window counts as one that showed the token when all of these hold:

- A piece of the shell asked for the token, for a press of its own, and named the app (`set_app_id`).
- The app had no window as the token was made.
- The window is the first shown of a client that came through a sandbox's socket, and that sandbox gives the same
  app id. What the client says of itself, its window's app id included, counts for nothing.
- The press would still bring a window forward, as for a token that is shown: still the last one, not used, at most
  10 s old (60 s after a start from the desktop), the screen not locked since.

One token brings one window forward, by being shown or by the name, whichever comes first.

The names are compared whole. The launcher names a desktop entry, and a Flatpak may export more entries than the one
named after it (`<app id>.<more>`): an app started from one of those gets nothing by its name. A prefix would hand one
app the launch of another.

## A service that asks about a press (T625)

The portal service opens a web link for a sandboxed app only right after the person's press in it. It asks by a
small protocol of ours, `rouge_press_v1` (`press_asked.rs`), with the app's id, and is answered with a token or not.
It is offered to the portal service's unit alone (`rouge-portal.service` in `session.slice`).

The press is judged as for a token, but by the app and not by a serial: the last press went to a client of that app
in Flatpak's sandbox (engine `org.flatpak`, the sandbox's own id; no unit's name counts here), is no plain key (as under "Typing" below: a letter or a space in a text opens nothing, one alone neither), is at most 10 s old, has not brought a window forward, was not asked about before, and the app has a window. A locked
screen has forgotten it. The token stands for that press, so it brings the browser's window forward, on whichever
desktop that window is.

### The app a link goes to (T2879)

The token the portal gets is meant for the app that shows the link, and often never reaches its window:

- **An X11 app's.** Its bridge (xwayland-satellite 0.8.3) takes a token only from the environment of the process, in `/proc`,
  which the unit's own PID numbers hide from it. It does not read the window's start-up id (`_NET_STARTUP_ID`). And a
  running app that asks to be the active window makes the bridge ask with an old press of its own. So the window opened
  behind, or stayed there.
- **A running app that gets the address from a second process** may drop the token (Chromium's `--app` does).

So the portal says which app it hands the link to (`goes_to`), with the token, before it answers. **The person's press
then leads to that app:**

- One with a window is brought forward at once: the one with the keyboard or topmost, else a minimized one.
- Of one with none, the next window it shows takes the keyboard. The press counts for it as long as for a start from
  the desktop (60 s), since a browser's first start is slow; also where the portal answers more than 10 s after the press.

**From then on the press is the link's alone.** The app that the link was pressed in brings nothing more forward with
it. The compositor keeps one note of the last link: the press, the app, and whether it waits for a window or has
guessed one. What was noted of an older start of the app, and what is not yet known of who started its program, do not
get in its way.

A window that takes the keyboard by itself counts as that next window. A window that comes back from the last
session is taken only where the person pressed, and no desktop is turned for another: one that is not taken asks for
attention, and the app may name the one it means.

**The app's own word wins over our guess, once.** The window brought forward, or the first one an app shows at its start,
is our choice, and the app may know better: it opens a new window for the link, or puts the page in another one, and
shows the token for that window. That window then comes: also a minimized one, or one on another desktop. Where our
choice changed what a screen shows, that screen may be turned back for it, and no other screen. It counts for the same
app and the same press only. The note ends when the app has named a window, the guessed one too; at another press; at
its time's end (10 s, or 60 s for an app that had no window); and at a lock.

A press on anything else ends it. The app is the one whose Flatpak sandbox says that id, never what a window claims or
a unit's name. The portal takes the id from what Flatpak wrote into the app's entry (`X-Flatpak`), and says nothing of
an app that is not a Flatpak's, or whose started entry is not one that the image or Flatpak's installation holds (in the
person's installation: a link into the app's installed copy, which the app cannot write): such a one comes forward only by its token, as before. Only the portal service can say where a link goes,
and it names the app that was chosen for the link, not one that the asking app picks. The portal service is known by its
unit, as the kernel says of its connection; a program outside any sandbox is the person (D183, D413), and one that
takes that unit's place is not guarded against. A browser that runs comes forward
also if it then does nothing with the address, and a request that is canceled after the compositor was told still
brings it: the person asked for the link.

What stays as it is: a new window that shows no token opens on the desktop of our guess; a second screen that our
guess turned keeps that desktop; a press that is near its 10 s when the portal answers may be over before the app's
window is there; and a token whose maker is not yet judged after 10 s is judged as one with no answer.

As with any app the person started, a window that the app opens in the 60 s after it closed the one that came takes
that one's place (T2803).

## A dialog that names no window (T2844)

A file dialog is a window of Files', and goes by the window it belongs to. An app that asks through the portal may
name none. The portal service then asks which window that is, by `rouge_parent_v1` (`parent_asked.rs`), and is
answered with a handle of it, as an app gives one out (`proposals/foreign-dialogs.md`), or with "none". It is offered
to the portal service's unit alone, by the same rule as `rouge_press_v1`.

The app's windows are those of Flatpak's sandbox with its id: no unit's name and nothing a window says counts. An
empty id is nobody's.

**A program outside a sandbox** has no id that counts, so the service also says which process asked (T3005). It
reads the asking connection's bus name from the request's path, which the front end writes, and asks the bus for
that connection's process. That process's own windows count too, if their client is in no sandbox: the kernel's
word on both sides, and nothing that the program says of itself.

A number can be used again by another process, so each end counts a process only while it still runs, by the
kernel's descriptor of it. The compositor takes a window by the number only while the process of its connection
runs. The service takes the caller's number only with the bus's descriptor of the process (`ProcessFD`), and takes
the answer only if that process still runs when it comes. Where either end has no descriptor, the process is not
known, and the dialog opens as one with no window to name.

Its parents and children are other processes: a
command typed in a terminal is not the terminal. A program can so have a dialog come in front only when a window of
its own has the keyboard, which it could do already by opening a window itself. A sandboxed app's requests reach
the bus through a proxy that has no window.

Of those windows it is:

1. the one with the keyboard, or that the dialog with the keyboard belongs to;
2. else the topmost on a desktop in sight;
3. else the topmost on a desktop out of sight.

A window that is not shown, minimized or hidden is none. The handle stands as long as the service holds the answer's object, at most 64
at a time, and ends with its window.

What follows is the table above, as for any dialog with a parent:

- **The app has the keyboard:** the dialog opens in front and takes it, unless the person types there.
- **It has not:** the dialog opens over its own window, behind what is in front, and is marked. A press on that
  window, or the app's icon in the dock, brings the dialog. A modal one holds its window, also while the app is
  behind.
- **The window was not the one meant** (an app with several, where the person went to another before the request
  came): the dialog is over that one. Closing or moving it frees it.
- **No window to name** (minimized, hidden, no window, or windows that a relay or another process shows): the
  dialog opens as one that nobody asked for. Going to the app later brings its window alone, not the dialog.

## The values

All three are to be tuned, and are in one place in the code.

| Value | Proposed | Why |
| --- | --- | --- |
| How long a press counts | 10 s | See below |
| How long a start from the desktop counts, for that app | 60 s | A first start on the test computer took 34 s, of which 27 s were its question (T2803). The next press ends it, so only a wait in which the person touches nothing is longer |
| Typing | 2 plain keys in 1 s; Return, Escape, and a Space right after a Tab, with each further Space, are none | Agreed with T625; the Space, T664; Escape, T1070 |
| Tokens kept for each app | 16; those that open nothing are dropped first, and of them those made for no press, then the oldest | An app cannot fill the memory, or push out another's. Counted for a process with all its connections, or an app in a sandbox with all its processes and sandboxes, as its share of connections is (`clients.rs`) |
| Tokens kept in all | 1,024, never more; then one that opens nothing is not kept, and a good one takes the place of one that opens nothing, or of the oldest good one | The same, for many processes at once. All the good ones are of the last press, but not of one app: each program started for it counts for itself |

**10 s is more than the "few seconds" T511 asks for** (accepted by the kit coordinator). The next press ends
a token anyway, so the age only matters for someone who waits and touches nothing. For them a slow start
should still end with the keyboard in the new window. A first start takes about 0.8 s on the image in a
virtual machine (D225), and Firefox takes 3 s to show a window on the build machine **(M,**
`toolkits.md`**)**. A slow disk takes longer.

## Who asks for the token when something is launched

Whoever got the press.

| Who | How |
| --- | --- |
| The strip, later the dock | A layer surface with no keyboard. The press on it is recorded as its own **(R)**. It asks at the press and puts the token in the launch |
| The launcher | It asks at Return, before it closes. Its serials are forgotten when the keyboard leaves it **(R)** |
| The menu bar | It asks at the press on the item, and sends the token with the command. Until then an app's own new window is covered by the second row of the table above |
| A notification's button | The notification server got the press. It sends the token in the interface's `ActivationToken` signal, before `ActionInvoked` **(R)** |
| An app that opens a file or a link | The app. The portal's `OpenURI` takes it as `activation_token`, since version 4 **(R)** |
| One of our apps opening a second window | The app. Today each window is a process of its own, so a client of its own |
| A shortcut the compositor keeps | The compositor makes the token and sends it in the feed's key line. No such key launches anything today |
| The session, restoring apps (T426) | Nobody: no press, no token, no keyboard |

### What our own side does

- **The renderer has one call added by a patch of ours** (`kit/patches/rune`), which asks for a token with the last
  press, key or release that the app was sent, whichever of its surfaces had it: a window, a layer surface, a menu
  out of either. A piece of the shell asks with it too (T2200): the renderer's own call for a layer surface **(R)**
  names the last press on that surface alone, so an app started from a bar's menu stayed behind. The rest it had: a
  call that activates a window with a token handed to it. At its first window it reads `XDG_ACTIVATION_TOKEN` and
  removes it from the environment, as the protocol asks, so that what it starts does not inherit it.
- **The framework hands on the token a launch brings** (`show` in `launches.rs`), with the window it brings
  forward or opens within 10 s. The token of the start itself is one of these: it is taken out of the process's
  environment before any of the app's code runs, so nothing the app starts is handed it.
- **What we start is given the token under two names** (T1296), `XDG_ACTIVATION_TOKEN` and the older
  `DESKTOP_STARTUP_ID`; in a call on the bus, `activation-token` and `desktop-startup-id`. GTK 3 reads only the older
  ones. GLib gives both too **(R)**. They stand in one place, `kit_core::launch`. Our own apps take both out of their
  environment at their start, and read only the new one: the older may have been left to them by a program that does
  not know it.
- **One call in the framework,** `launchEnvironment()`, gives the environment a started program needs for this,
  from a layer surface (the strip, the launcher) or an ordinary window. An app's author does not handle the
  token itself.
- **The strip** asks at the press and starts the app through the image's `rouge-dev-app`, which must pass
  both variables on by their names alone. That file is under `os/`, so it is the OS coordinator's change.

## Other toolkits

**Measured** under our compositor with `test/toolkits/activation.py` (Fedora 44's packages, aarch64, and the same on
x86_64; T1296). Each was started for a key pressed in another app's window, then the same command again, with that
other window in front and the keyboard in it. The token was given under both of its names.

| Toolkit | Started with a token | A second start, handed to the open app |
| --- | --- | --- |
| GTK 4.22.5 | uses it | uses it |
| GTK 3.24.52 | uses it, by the older name only | uses it, by the older name only |
| Qt 6.11.3 (Widgets) | uses it | (has none of its own) |
| Firefox 162, a new window | uses it | uses it |
| Firefox 162, a new tab | uses it | uses it |
| Chromium 159, a new window | uses it | uses it |
| Chromium 159, a new tab | uses it | uses it |
| Chromium 159, `--app` | uses it | **does not:** the open process asks for its own, and uses that |

- Each that uses the token does so before its window's first buffer. The window opens in front at once, never
  behind for a moment.
- Without a token, each but GTK 3 asks for its own and uses that. For a press that went elsewhere it opens nothing:
  a new tab in Firefox or Chromium left the browser behind, with the mark.
- **Under the new name alone, GTK 3 does not see the token** (T1296): its window opens behind, with the mark, as with
  none. The same holds for a second start and for a call on the bus.
- With both names each uses the token once, as with one. Used again on another window it brought nothing forward.
  Firefox's first window then asks for four more tokens of its own. They open nothing, as the press is used, and the
  window has the keyboard already.
- A program that does not know the older name leaves it, used, to what it starts. That does no harm: with one left to
  them, GTK 3 and GTK 4 apps typed in a terminal opened in front, as without. (foot leaves neither name to its shell.)
- Flatpak 1.18.6 passes both variables into a sandbox. Mousepad 0.7.1, on GTK 3, opened in front with both, and
  behind with the new one alone.
- From the start to the window: 46 to 547 ms.
- Electron was not run. It is on Wayland by default since [38.2](https://electronjs.org/blog/tech-talk-wayland)
  and uses the token it was started with
  ([change](https://ayakael.net/mirrors/electron/commit/c9c8f5b3a3038d3ed8bbe8e4533396df64ee1231)).

**A rule by the app id that a window claims is not built** (the kit coordinator, 2026-12-23; "An app that shows no
token" goes by the sandbox's word instead). It would have let the window of an app that
does not hand its token in count as asked for, by the app id the window claims; of Chromium's cases only `--app`
needs it, a second window of a web app that is already open, and a program with no sandbox could have used it to
pose as another app once:

| Chromium's second start | The token it was given | The new or open window |
| --- | --- | --- |
| `--new-window` | used | in front, with the keyboard |
| a new tab | used | in front, with the keyboard |
| `--app` | not used | behind, with the mark, once the second landing's rule holds |
| a new tab, started without a token | (none) | behind, with the mark |

**An app started from a terminal** has no token: a shell makes none. The next section is for it.

**X11 apps** each have an X server and a bridge of their own (os/docs/x11-apps.md), and each bridge is a client of
ours in its app's sandbox. So the rules hold between them as between any apps. The bridge passes on no start-up id
(above, "The app a link goes to"): a start of an X11 app from the shell goes by the app's name ("An app that shows no
token"), and a request of a running one to be the active window gives the mark.

## Started by another app

The owner, 2026-12-23: "I think we can count opening in a terminal (and more generally: launched by another app) as
a signal that triggers the 10s. That was it doesn't appear behind the terminal."

**A program that an app started after the person's last press, while that press was the app's, asks as that app
would.** Its request needs no serial. The token it gets stands for that press, and is judged by the same five
rules: the last press, used once, 10 s, and the rest.

So a command typed in a terminal opens in front of it. If the person types on, or presses anything else, before
the window is there, it opens as one nobody asked for.

### How it is judged

Once, when the program connects to the compositor. All of these must hold:

1. **The last press went to a client,** is not used, and is at most 10 s old.
2. **The person is not typing** in it (below).
3. **The program started after that press,** and before it connected. The kernel tells the start in steps of 10 ms,
   and one in the press's own step counts.
4. **The app that got the press started it:** the app's process is among the program's parents, or among the
   parents of its session's leader. The leader is the terminal's shell, which is still there when what started the
   program in between has ended.

A process's number is used again after it ends, so a number alone proves nothing. A parent that is younger than its
child is another process, and so is one that started after the app connected. The chain ends at process 1, or after
32 steps, and does not count then.

A program that was already running when the press came does not count, whoever its parent is. A program that waits in
a terminal and opens a window later, on its own, gets the mark.

**Who connects is what the kernel says** of the connection, and nothing the program claims. A program in a sandbox is
judged the same way, by its process as seen from outside.

**The main loop does not read processes, and never waits for it.** A thread of its own does, as `/proc/<pid>/stat` can
wait from Linux 7.2 on **(R)**: until a program that replaces itself has given back its old memory. The answer is nearly
always there before the program's first request. A token used before it is there is judged when it comes, or when the
press no longer stands: until then nothing moves and nothing is marked. Two programs that ask for the same window are
each judged. At most 64 programs wait to be judged, and one more does not count.

The moment of a press is written down with it, in the same 10 ms steps as a program's start. Worked out later, it would
be late by as long as the loop was held up, and a program started for the press would look older than it.

### Typing, and why Return ends it

A terminal is where people type, so the count of plain keys (two within a second, as for a dialog) decides here too.
Return sets it to zero, because it is how a command is given: without that, no command typed at a normal speed
would open in front. A shortcut does the same, and a press of a button.

So "typing" means keys after the Return. One key after it ends the press anyway, by rule 2 of a token. The count is
for the app that starts a program at each key it is sent, a completion or a preview: that window never takes the
keyboard in the middle of a word.

**What it cannot tell:** which press in the same app started a program. If someone gives a command that opens its window
later (`sleep 3; app`) and presses one more key or button in the terminal before the program starts, the program stands
for that later press. Two keys within a second are typing, and it then does not count.

### What a person sees of it

**A program typed in a terminal opens in front of it,** whether or not it asks for a token. If the person types on
before it opens, it opens under the terminal and is marked.

**An app that is already open comes forward from a command typed in a terminal.** The command hands its launch to the
running app, with the token it asked for (`command_token.rs` in the framework).

### What counts, and what does not

**(M)**, each typed in a real terminal (foot 1.27, tmux 3.8) under the compositor, with a test client that asks for
a token as soon as it has connected. The times from Return to the token were 2 to 320 ms.

| How the program is started | Counts |
| --- | --- |
| Typed; with `&`; from a script, or one that ends first; `(cmd &)` | yes |
| By `gio open` or `gtk-launch` | yes |
| In a sandbox of its own (`bwrap`), or typed in a terminal that is in one | yes |
| By `setsid -f`: a session of its own, and nobody's child | no |
| With `& exit`: the terminal's shell is gone too | no |
| By the user's service manager (`systemd-run --user`) | no |
| In tmux: a new one, or one that runs already | no: its server is nobody's child |
| By `podman run`, or typed in the shell of a container that runs (`podman exec`) | no |

`xdg-open` was not tried.

Those that do not count open as a window nobody asked for: under the terminal, with the mark. No other rule can tell
them from one that started itself.

**A proposal for these, not built:** a token in the environment. The terminal, or a dev environment of ours, asks for one
at Return and hands it to what it starts, as the launcher does. It needs a terminal that knows when a command is
given (its shell can tell it), and for a container the way in to pass `XDG_ACTIVATION_TOKEN` on.

## For the table of globals (T609)

`xdg_activation_v1`: offered to every client, sandboxed ones included (the owner, 2026-12-23: "Yes, every app may
ask, under that rule"; the list is `src/globals.rs`). Safe only with the rules above. Without
a press of its own a client gets a token that opens nothing, and is not told so. The most it can cause is a
mark on its own window. It learns nothing about other clients.

The global comes with the first part. Its commit is told to the OS coordinator, for the image test's list (T611).

## In two parts

Before this work every start gave the keyboard. If windows without a token had lost it before our own starts carry
one, every app started from the strip would have opened behind the current window. So it was built in this order:

1. **Tokens are given and honored.** An open app comes forward, and a press in the strip works. A new window
   without a token still took the keyboard. An open window that asks with a token that opens nothing gets its mark.
2. **The rule for windows without a token,** with the feed's `attention` key and the development strip's plain mark.
   The strip and the image's opener pass tokens, and GTK, Qt, Firefox and Chromium were measured.

**A piece of the shell that starts programs must pass a token on:** the launcher and the menu bar too, when they come
to start any (`launchEnvironment` in the framework). Without one, what they start opens under the window in front.

## What the library gives, and what is ours

Smithay's `xdg_activation`, at our pin **(R)**:

- **It gives** the two protocol objects and their errors, the random text, a store of tokens (client, serial,
  surface, app id, time, and data of ours), and a call when a token is made and when a known one is used.
- **It does not** judge anything, end a token after its use, let it age, or limit how many there are. A token
  it does not know is ignored without a call. That is why refused tokens stay in the store, marked as opening
  nothing: it is the only way to hear that a window asks for attention.
- **Ours:** all of the rule, in one pure function (the last press, the request and the time in, a verdict with
  its reason out), what follows from it, the limits, the mark and the log.

`recent_input`, which judges popup grabs, stays as it is: presses only, and only its own rule.

## Type-ahead (T455)

Someone who presses Return in the launcher types on at once, and the app's window is not there yet. So from a
token of the shell's, for a press on one of its own surfaces, no window has the keyboard until the one that
the token brings forward, for 5 s at most (`src/opening.rs`). The window behind is drawn as not active.

What is typed meanwhile is dropped. It has gone nowhere, so it does not end the token. Escape, or any press that
counts, gives the keyboard back. A window that nobody asked for takes it only if nobody had it. Holding those
keys for the new window is the second landing ([type-ahead.md](proposals/type-ahead.md)).

A press may also open nothing: a row of an app's own menu at its icon in the bar (T2301). The shell asks for that
token with `can-open-nothing` in the place of an app's id, which no app can have. No wait begins, so what is typed
next goes to the window in front, and ends the token as any typing does. The token is as good as another. The word
counts from the shell alone; from anybody else no token begins a wait.

## The app that a token names (T662)

A token that opens something may name the app it is for, with the protocol's `set_app_id`. The shell's piece that shows
the apps is then told that this one is opening, until a window of its shows, for 10 s at most (`src/apps.rs`; README,
"How each app is"). An app that runs is asked whether it answers.

- **It gives the token nothing.** A window that shows the token is judged as above, whatever the token names. The
  name counts only for a window that shows none ("An app that shows no token").
- **Nobody in a sandbox names an app.** What it says there is left aside, and the token is as good as without it.
- **Nor does a program that was only just started** for the person's press, for as long as it is not known whether it
  was ("Started by another app"). Its token may still bring a window forward later; the app is then not told as opening.
- **Our own launches name it.** From an ordinary window the press is taken at the call and the token asked for once
  the app is found, so `startApp`, `openFile`, `openFileWith`, `openFiles` and `openSettings` all name it. A surface
  of the shell asks at the press, and names it where the caller says which app: not `openFile` or `openFiles`, which
  know the app only after the file was looked at.

## A yes to the question of a start

A start that nobody pressed for (a command, another program) has no token, and opens behind. But the question that
holds it up is answered with a press, and that press is for this app (T2572). So once the yes is saved:

- The start's token is good again, for a window of that app alone, if it has one that is remembered.
- The app is named for the press, as by the shell's token: the first window of a client from a sandbox with that app
  id takes it. So a start with no token comes forward too.

Both go by the rules of every press: it opens one window, while it is still the last one, and at most 10 s after it
(after a start from the desktop, "A start from the desktop").
A question that is closed, or a no, gives nothing, and nor does a start with no question. A yes about one thing that
a running app wants now opens nothing.

## An app closed to be started again (T2969)

"Start Again", in the dialog that linked an app to an environment, is one press for two things: the app's windows are
asked to close (`{"apps":"quit","by":"link"}`), and once they are gone the piece starts the app. So that order needs an
unused press and uses none of it, and the start is one from the desktop (below), with the press's own limits: the last
press still, and asked within 10 s of it. After a press or a key anywhere else it opens behind, with the mark.

## A start from the desktop (T2803)

A first start is slow: an app makes its caches, a question is read, a launcher updates itself and starts its new self
in a new sandbox. So when a piece of the shell's token names an app that has no window, that start counts for 60 s,
and after a yes to its question, 60 s from the yes:

- The app's first window takes the press, with a token or, from a sandbox, with none.
- Once one has come forward, and that one has gone, the app's next window takes the keyboard from whatever has it,
  also from a new sandbox of the app, and more than once. While one is up, another connection of the app's opens
  behind, as any second window.

**Loading windows** (T2878, measured with the Minecraft launcher, an X11 app, under its bridge): a loading window,
closed; a second one, closed a second later; then the app's own, under another app id. All three come from one
connection, the bridge's, so the compositor knows them as one start's. The row "A new window of a client whose window
went with the keyboard" lets only one window follow, so without the second point above the third opened behind the
window in front. A rule by one gone window alone is not enough for such an app.

The next press or typing ends it at once, and so does the lock. Nothing else is changed: a token that an app asks
for, a link or a file that an app opens, a start of an app that has a window, and a second window are as before, 10 s.
The app is the one that its sandbox or its unit names (`awake::id_of`), never what a program says of itself.

The dock and the feed still say "opening" for 10 s only.

## The checks

Unit tests on the pure function, one for each line below. The same under the headless compositor, with two
clients and input through the control socket. Each is seen to fail first.

**A token that works**

1. From a press, for another client's open window: raised, with the keyboard.
2. From the press's release.
3. From a key.
4. From a layer surface with no keyboard (the strip's case).
5. For a window not yet shown: it opens with the keyboard.
6. Used while a menu is open: applied when the menu ends.
7. Used while a layer surface holds the keyboard: the window gets it afterwards.
8. From a press on a window behind: nothing until the release, then the asked window over the pressed one.
9. A modifier, a scroll or a movement in between does not end it.

**By the app's name** (the step `named_app`, T1396): its first window in front; not one more, nor another app's,
nor an id with no sandbox or said by a window alone; not after a press or a key, a lock, a token shown first, a
window the app had already, one its client showed before, or a token that an app asked for; of two launches, only
the second.

**A token that must be refused** (each: the keyboard and the order of the windows unchanged, a mark set)

10. No serial.
11. A made-up serial.
12. Another client's serial.
13. The serial of an `enter`.
14. A release after the way out.
15. A second use, and a second token from the same press.
16. A later key in any client, the asking one included.
17. A later press on another client, on a frame, on the desktop.
18. A press older than 10 s (the check sets a shorter time).
19. From a client that does not answer.
20. A text the compositor never gave: nothing happens, and there is no mark.

**A window with no token**

The check's own windows open as ones the person asked for: its client gets a token for a press from the control
socket (`test_token`, headless only) and uses it. The cases below open theirs without.

21. Opens under the focused window, after no press and after one that says nothing of it. The key typed then reaches
    the old one, the window is marked, and the feed names its app until it is gone.
22. Each row of the table of exceptions that is built; and under the window that waits for a menu or for the launcher.
    A program's first window with no token: started since Return; by a shell that has ended; by another app; before
    the press; followed by another key; and before it is known who started it, both ways. An app pressed in a window
    behind that opens two: the first in front, after the button's release, and the second marked; both marked after a
    key. Under a dialog's window, not only under the dialog; and no keyboard for it as the dialog goes, nor that window,
    until no other is left. A window that follows one that went with the keyboard, and not after a key, nor when it
    went without the keyboard, nor another app's, nor one more after it; one that opens while a button is held does
    not use that up.
23. Typing: one key, two keys, a shortcut, Return, Return and then one letter, a modifier, and the second gone by. A
    Space after a Tab, and after a letter (T664, the step `dialogs`). A
    window of the app that was typed in, once a click has brought another forward: behind, with the mark.
24. The mark ends with the keyboard, and with the window. The feed says both. There is none while an answer is still to
    come, whatever else was refused for the window, and one good reason is enough beside one not known yet.

**Limits and secrecy**

25. The refused request's answer has the same form as the good one's.
26. 1,000 tokens from one client: 16 are kept, and another client's token still works. A client's good token
    outlives seventeen that open nothing. Those of a client that is gone are forgotten. With 1,024 remembered,
    from 64 processes, a good one still works and there are never more.
27. The log at its most detailed holds none of the tokens the check was given.

**A program started by another app** (`programs.sock` in the check stands for the terminal's shell)

28. Started since Return, with no serial and with 0: its token works. The same when the shell that started it has
    ended, after a word and Return, and since a shortcut right after a letter.
29. One press, two programs: the first one's window comes forward, the second's gets the mark. Both asking for one
    window before either is judged: it comes forward when only one of them was started for the press.
30. Refused: started before the press; by another app; in a session of its own; followed by another key; after the
    time; while the person types.
31. In the framework: `kit-react start` of an app that is open, typed in a terminal, brings it forward, and does not
    when the person typed on. Kit's part `launch-token`.

**The whole way**

32. A press in the strip on an app already open brings it forward. This is the case that
    started this work. With a bar and an app of the framework's own: kit's part `launch-token`. In the image it
    needs the `os/` change.
33. GTK, Qt, Firefox and Chromium, each started with a token and without, in `test/toolkits`.

**A start from the desktop** (the step `desktop_start`, with `ROUGE_COMPOSITOR_TEST_PRESS_MS` for the short time)

34. A window later than the short time, with its token and with none (as an X11 app's): in front. The same after a
    late yes to the question of the start. Behind: after a press elsewhere, after the lock, for another app, for an
    app's own token, for an app that had a window, and after a yes to a start that was not the desktop's.
35. An app that starts itself anew: each next window of a new sandbox of it takes the place of the one that went.
    Behind: one beside the window that is up, and one once the person has pressed.
36. Loading windows, all from one connection (the step `loading_windows`): two that go one after the other, then the
    app's own, each in front; also its own before the loading one goes. Behind: after a press elsewhere, between two
    or while one is up; another connection's beside one that is up; a window after the start's 60 s; an app that
    nobody started.
