# An app's commands on the desktop (T741)

**Status: a proposal, nothing built.** The owner, 2026-12-23 (T607): "One key shows shortcuts is nice to add
to the framework. Having an app's menu items show in the quick launch is a nice add (let's try it!)."

This page is the interface under both: what an app says of its commands, and how the desktop runs one. How
they look comes after it, in two design rounds.

**(R)** was read in the code or in public documentation, **(M)** was measured. The rest is design.

## In short

- **When the person presses the key, the compositor asks the window that has the keyboard, once.** The app
  answers with its commands as one list. Nothing is sent, kept or drawn at any other time.
- **The question and the answer go over the app's own connection to the compositor**, not over the bus. So only
  the desktop can ask, and an app can tell.
- **To run one, the launcher names a row of the answer it shows.** The compositor closes the panel, gives the
  window the keyboard back and tells the app, in that order, once.
- **The app decides whether it can.** It runs the command by the rules a key has.
- **Three things have to come first** ("What is missing today"). The largest: our apps have no menus yet.
- **One question touches a decision of the owner's** (D151): question 1 at the end.

## What is missing today

- **None of our apps declares a menu** (R). Files has five commands, Preview six and the Tasks app one. So the
  trial in the launcher would find almost nothing. Only the Files prototype has menus: 26 items.
  The design rounds can use those. Judging it "in use" needs menus in Files at least, which is the
  apps side's work.
- **Cut, Copy, Paste, Undo and Select All in a text field** work by their keys only. Picked from a menu, they
  do not reach the field: `commands.md`, "Left out", names the request to the core that this needs (R). Until it
  is there, the list would show Copy as not available while Command-C works.
- **The core keeps one published list a program** (R). A second window of the same program replaces the first one's.
  It has to be one a window.

## What an app says

One list, a row for each command, in the order of the menus:

```json
{ "rows": [
  { "title": "New Folder", "place": ["File"], "shortcut": "Shift+Mod+N" },
  { "title": "As List", "place": ["View"], "shortcut": "Mod+2", "isChecked": true },
  { "title": "Paste", "place": ["Edit"], "shortcut": "Mod+V", "isDisabled": true },
  { "title": "Star", "place": [], "shortcut": "Shift+Mod+S" } ] }
```

- **Which commands:** each item of its menus, then each command that no menu has, if it has a shortcut and
  something in the window handles it. An app's table holds the platform's commands too (Hide, Quick Look), used or not.
  One with neither a menu nor a shortcut is not said: the desktop should not be the first way to it.
- **Titles are in the app's language**, as its menus are.
- **No id and no name of the app.** A row is known by its number in this answer. Whose it is, the compositor
  says ("Who is who").
- **The app writes nothing for this.** The registry publishes its commands to the core today, at each commit that changes
  them (R). The answer is made from the core's copy, so it does not wait for a busy JavaScript thread.
  What is there for finding faults (errors, handlers, scopes) is left out.

**What can wait:**

| | Why |
| --- | --- |
| Separators, and changes while the list is shown | only the global menu bar (D80) needs them. It can use the same list, with a mark for a separator and a second question that means "and tell me of changes" |
| Icons, other words for a command | no command has them today |
| Commands of an app with no window in front | never asked, by the task |
| Asking an app what it would do with a text ("send … to …") | another feature |

## When it is asked

1. **The key goes down.** The compositor opens the panel and sends `ask(7)` to the window that had the keyboard:
   that one, and no other of the same app.
2. **The app answers** with `answer(7, file, size)`: a sealed piece of memory. A Wayland message holds 4 KB, and the
   Files prototype's list is 1.8 KB for 26 rows (M).
3. **The compositor passes it on** to the shell's piece that has the launcher, over the feed that it has today. It
   checks the size, not the content.

Nobody has the keyboard, or a client that does not know the protocol has it: nobody is asked.

**The rule of D175** holds without anything new. An answer counts from the next letter typed. It never adds, moves or
replaces a row that is on the screen.

**In the list of shortcuts** the app's own rows come first, so the panel is shown with the answer, or 50 ms after
the key without it. The section then says that the app did not answer, and stays so until the next opening.

## The way: the app's connection to the compositor

| | A. A protocol of ours (**proposed**) | B. The bus |
| --- | --- | --- |
| Who can ask | only the display server the app is connected to | any program of the person's; an app cannot tell the desktop from a terminal (D183) |
| Which window | the compositor knows: it holds the keyboard | a second protocol has to link the window to a bus name, and the link is only a claim |
| Order | the keyboard comes back, then the command, on one connection | two connections: the command can come first |
| Cost to the framework | one file in the backend, as for the window's shape. The renderer gives us its connection already (R) | a bus connection in each app |
| Other makers' apps | none speaks it | some publish something (below) |

For A: `rouge_commands_v1`, one object a window, with `ask`, `answer` and `run`.

**The first build offers it only to programs outside a sandbox** (`NotApps` in `globals.rs`): our own apps, and the
person's programs. An app that has it learns that the person opened the launcher while in its window, and what an
app that is not ours gets by default is the owner's to rule (D184). Other makers' apps on our framework are part of question 1.

## Running a command

1. The person presses Return on a row, or clicks it. The launcher writes `run`, the answer's number and the row's
   number on its feed.
2. The compositor takes it only if **all** of these hold:
   - it comes from the piece that has the launcher, while its panel is open;
   - the answer is the one asked for at this opening;
   - the last press of the person's went to that panel, and has run nothing yet;
   - the window is still there, and its app is not marked as not answering (D202).
3. Then, in one turn: the panel closes, the window has the keyboard, and the app gets `run(7, 1)`.
4. The app runs what that row stood for, from outside, as for a key: the deepest scope in play, and a dialog keeps
   it from what is behind. Disabled or gone since: nothing.

- **It is sent once and never again.** No answer is asked for.
- **It counts as the person's press for that app** (T511), used once: a window that the command opens comes in front.
- **The panel stays until the compositor has taken it.** So a refusal has a place to be said, and nothing has to come back.

### What the person sees

| | |
| --- | --- |
| The app has closed while the panel was open | Its rows stay. Return on one: a line under the field, "Files is no longer open." |
| The app is marked as not answering | the same line: "Files is not answering." Nothing was sent |
| The app hangs right after | Nothing in the launcher. The window shows it, as for any press (D202). The command runs when the app comes back, as a key would |
| The command was disabled in between | nothing, as with its key |

## The proposed standard, and other makers' apps (the owner's two points, 2026-12-27)

The owner: "To be clear: we would be using the same protocol for this and for the top menus? Two things: - Give
me context on the shape of the proposed standard. - Give me a plan for what we could do to support this in 3rd
party apps in the beginning. What about maybe a new section of the flatpak appstream that describes the menus
(with localization), and the corresponding shortcuts. In that \"compatibility mode\" the OS would send the shortcut
keys to the app so that it would be seen by the app in the same way as the user doing it on the keyboard. We
could use agents to fill the appstream in our own registry where many 3rd party apps will be hosted."

### One protocol for the launcher, the list and the top menus

Yes. The launcher and the list of shortcuts ask for the app's commands once. The top bar asks the same question,
with two additions: separators, and "tell me when they change". The app writes its menus once and nothing for
any of the three.

What follows: if question 1 is a yes, D151 changes for our own apps. They would not publish through the proposed
standard. It would be something the desktop reads from other makers' apps, when they have it.

### The shape of the proposed standard

**Read on 2026-12-27 from search results and other projects' pages. The protocol's own file and its merge request
refuse automated readers, so I have not read its text.** The names of its requests are not given here.

The proposal is now [`xdg-dbus-annotation-v1`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/merge_requests/493),
which follows merge request 52. It does less than its use for menus suggests:

1. The app puts its menus on the session bus, in a form that already exists: GTK's `org.gtk.Menus` with
   `org.gtk.Actions`, or `com.canonical.dbusmenu`, which Qt uses.
2. The protocol only says "this window's menus are at this object": for each window, an interface name and an
   object path, one of each name a window. It can point at other things too, such as the accessibility tree.
3. The desktop reads the menus over the bus, is told of changes there, and runs an item by calling the app there.

**Where it stands:** its file was written by a KDE developer (commit of 2026-08-24, seen in a mirror's listing).
A comment of 2026-08-31 says it [needs two more approvals](https://github.com/pop-os/cosmic-epoch/issues/894),
and a MATE change merged on 2026-11-30 still says
["once it lands"](https://github.com/mate-desktop/mate-desktop/pull/727). So it was not in as of the end of
November. Whether wayland-protocols 1.50 or later has it since, I could not confirm. GTK 4 has a
[merge request](https://github.com/lah7/gtk3-classic/issues/136), not known as merged; GTK 3 will not get it.
I found no desktop or app that ships it.

| | The proposed standard | Ours |
| --- | --- | --- |
| What the app sends | menus and actions on the bus; the protocol carries only where they are | the list of rows, on its own connection to the compositor |
| When | published all the time, changes signaled | at the key; for the top bar, also on changes |
| Who may read and run | any program of the person's that is on the bus (a sandboxed one only if let through) | the desktop only |
| What comes back | a call on the bus to run an item | `run`, after the person's press |
| Which apps | none found with this protocol. GTK and Qt menus exist already, linked to their window by GNOME's or KDE's own protocol | ours, once they have menus |
| For | one way for every desktop, if it is agreed and toolkits take it | built when we want, small, and no program can press buttons in another |
| Against | not agreed; open to every program on the bus | no other maker speaks it; we keep it up |

### Other makers' apps at the start: a description in our registry

The owner's idea, worked out. A file for each app says its menus, their words in each language and their
shortcuts. The launcher and the list show them. To run one, the desktop gives the window the keyboard back and
then presses the shortcut in it, as the person would.

**Where the file lives.** AppStream has no field for menus or shortcuts. Its `<custom>` part holds only pairs of
words, catalogs often drop it, and it does not say how to translate them
([AppStream](https://www.freedesktop.org/software/appstream/docs/chap-Metadata.html)). So it is a file of ours
beside the app's description, keyed by the app's id, and held by our registry. It does not go inside the app's
package, so it can also cover an app that comes from Flathub (D124).

```json
{ "app": "org.example.Editor", "versions": ">=4.2 <5",
  "rows": [ { "place": [ {"en": "File", "fr": "Fichier"} ],
              "title": {"en": "New Window", "fr": "Nouvelle fenêtre"},
              "shortcut": "Shift+Mod+N" } ] }
```

**What it cannot do:**

| Case | What happens | What the person sees |
| --- | --- | --- |
| A menu item with no shortcut | it cannot be run | it is not listed |
| An item that is gray or ticked | the desktop cannot know | no row is dimmed or checked. Picking one that is gray does what its key does: usually nothing |
| The app speaks another language than the desktop, or has no translation | the words come from our file | rows that do not read like the app's menus. English where the file has no other |
| Shortcuts that differ by language | some apps translate them too | the wrong command may run, unless the file gives the key for that language |
| The app's version is outside the file's | the file is not used | nothing listed for that app, until the file is brought up to date |
| The person changed the shortcut in the app | the desktop cannot know | the list shows the old key, and picking the row does whatever that key does now |
| The window closed, or a dialog is in front | keys go only to the window with the keyboard | if closed, "… is no longer open"; with a dialog, the dialog gets the key |
| A text field takes the key itself | as when the person presses it | the field acts, not the menu item |
| The keyboard's layout has no such key | it cannot be pressed | the row is left out |

**Rules that keep it safe**, because agents write these files and a wrong line presses a wrong key:

- Only shortcuts with Command or Control: never a bare letter, which would be typed into a document.
- While a text field of the app has the keyboard, nothing is pressed for a shortcut with no modifier.
- Nothing that deletes, sends, pays or quits.
- Each file is checked against the running app before it is published, and checked again for a new version.
- The row always shows its key, so the person sees what will be pressed.
- The file is signed as the rest of the registry is, and the desktop reads it as data from outside.

**What apps already tell, which is better where it is there:**

| Source | Gives | Lacks |
| --- | --- | --- |
| GTK and Qt menus on the bus | the app's own words, gray and ticked, changes, and a way to run an item without keys | only apps that set a menu bar; a menu may fill only when opened; GTK needs our compositor to take its window link |
| The accessibility tree | names, keys and states of what is on screen, and a way to press it | often off until a screen reader asks; menus may not exist until opened; it shows the whole window, which is far more than a launcher should read |

**My pick, in this order:** our protocol for apps built on our framework; the menus an app puts on the bus;
our file, with key presses, as the last step, for chosen apps that publish nothing; otherwise nothing.
Ours and theirs are both needed: other makers' apps will not do something for us, so for them the desktop reads
what they already publish. The accessibility tree is
left for agents and their own rules (T747).

### What three apps publish today (M, 2026-12-27)

On a hosted runner, Fedora 44 on arm64, under sway: GNOME Text Editor 50.1 (GTK 4.22), FeatherPad 1.6.2 (Qt
6.11) and Electron 45.8.2 with its own default menu. Each was started with nothing set, then again with the
name `com.canonical.AppMenu.Registrar` taken on the bus, which is what a desktop that wants menus does. Their
menus were read from the bus and nothing was run.

| App | Nothing set | With the registrar's name taken |
| --- | --- | --- |
| GNOME Text Editor (GTK 4) | eight action names (`new-window`, `quit`, ...): no titles, no shortcuts, no menu | the same |
| FeatherPad (Qt 6) | nothing | its whole menu (`com.canonical.dbusmenu`): titles, shortcuts, enabled, submenus, icons |
| Electron | nothing | nothing |

- **Qt needs nothing from the app or the person**, only the desktop's name on the bus. It did the same with
  `XDG_CURRENT_DESKTOP` as KDE or GNOME. A Qt app that publishes its menu this way is expected to stop drawing
  it in its window (Qt's behavior as documented, not looked at here), so the name is taken only once our top
  bar shows menus.
- **Which window the menu belongs to** was not tried: sway has neither KDE's protocol nor GTK's for that.
  Electron may need KDE's before it publishes anything; not known.
- **So the file is needed** for GTK 4 and Electron apps like these, and not for Qt apps. One app a toolkit is a
  small sample: GNOME apps mostly have no menu bar at all, and a GTK app that sets one does publish it.

Before building the file, try the apps it would be written for.

**What it asks of others** (the coordinator asks them):

- **OS (the registry):** to hold one such file an app, signed, delivered to the machine with the app's
  description and updates, for Flathub's apps too.
- **Apps:** the way agents write and check the files, and whether the store says which apps have one.
- **The desktop:** pressing a shortcut in the window with the keyboard, after the panel has closed and the
  person's own keys are up.

## How it shows

For the design rounds, with what I would draw first:

- **In the launcher:** the app's icon and name, the place in the menus ("Files › View"), and the shortcut at the end.
  Apps come first, then at most four commands, then files. So no app fills the list or stands before an app.
- **The list of shortcuts** is the same panel opened by another key: the app's commands under its menus' titles,
  then the desktop's own. The field searches both, and Return runs the one selected.
- **The desktop's own shortcuts** come from the compositor, which acts on them, so the list cannot be wrong.
- **A checked command** shows its check before its shortcut in the launcher, which has the room a menu has not. The shortcut
  is always there, in both places: they teach it. Picking the command does what the menu does.
- **A disabled command** is dimmed in the list of shortcuts, and Return does nothing on it. In the launcher it is left out (question 3).

## Bounds

| | Bound | Past it |
| --- | --- | --- |
| Rows | 2,000 | the rest is not read |
| The answer | 256 KB (2,000 rows are 141 KB, M) | not taken, one line in the log |
| A title or a part of a place | 255 characters | cut |
| Submenus | 5 deep | the row is left out |
| Answers | one a question | a protocol error |
| Kept by the desktop | one answer, until the panel closes | |

The launcher's cost, with Node on an Apple Silicon Mac (M; a slow laptop was not measured):

| | 26 rows | 500 | 2,000 |
| --- | --- | --- | --- |
| Reading the answer | 0.01 ms | 0.1 ms | 0.4 ms |
| Making the titles ready to search | under 0.01 ms | 0.04 ms | 0.15 ms |
| Each letter typed | under 0.01 ms | 0.02 ms | 0.07 ms |

An app that is not asked costs nothing. The way from `ask` to the answer is not measured: there is no code.

## Security

**What is new:** the desktop can make an app act. So:

- **Who may ask, or run:** the compositor, at the person's key, for one piece of the shell, which it started itself
  and whose file says that it has the launcher. There is no name on the bus, no socket and no global through which an app or a
  program of the person's could ask.
- **How the app knows:** what comes over its display connection comes from its display server. Whoever stands there
  already types into the app, so this gives them nothing.
- **A press is needed.** A fault in the shell runs nothing by itself, and one press runs one command at most.
- **What an app that has the protocol learns:** that the person opened the launcher or the list while in its window. Never what they
  typed, nor whether a row of it was shown.

**What a hostile app can do with its answer:**

| It tries | It gets |
| --- | --- |
| Another app's name, or titles like "Settings" | its own icon and name on the row, and a place under the apps |
| Characters that turn or hide text | taken out as for a window's title (feed.rs), and each text is drawn isolated |
| A file that blocks or changes while it is read | only sealed memory is taken, read and not mapped |
| Lines of its own on the shell's feed | the answer is written as one string, escaped |
| A flood | one answer a question. Asked only at the person's key |
| A row that does something else than it says | it can: the row does what the app likes. So can a button in its window |

**Who is who:** the name and the icon come from the id that the sandbox gave (T613). A program with no
sandbox is the person's, and its id is its own claim (D183).

**What is private:** titles can hold names of files, people and accounts. The answer goes to the launcher only: not to the
disk, a log or another app. With the screen locked the key opens nothing, so nobody is asked.

**Agents** get nothing by this (Q149 f). Letting one list or run commands needs its own rule for who may (T747).

Both outside readers read the design before it is built, and the code before it merges.

## Apps of other makers

Only what they publish today, from public documentation (R):

| | Publishes | The window is linked by | Our compositor has it |
| --- | --- | --- | --- |
| Qt apps (measured: no KDE integration needed, below) | `com.canonical.dbusmenu`: titles, enabled, checked, shortcuts | `org_kde_kwin_appmenu_manager`, a bus name and a path ([protocol](https://wayland.app/protocols/kde-appmenu)) | no |
| GTK apps that set a menu bar | `org.gtk.Menus` and `org.gtk.Actions` ([description](https://wiki.gnome.org/Projects/GLib/GApplication/DBusAPI)). Shortcuts are not a standard part | `gtk_shell1`, the same way ([protocol](https://wayland.app/protocols/gtk-shell)) | no |
| Firefox, Chrome | Firefox from 138 and Chrome from 137, by a user's [report](https://discuss.kde.org/t/global-menu-not-working-with-some-applications/34158/8); in Firefox off unless set | not said there | no |
| Electron | nothing in our trial, below | | |
| Everything else | nothing | | |

- **There is no agreed standard.** What D151 most likely means, and where it stands, is in "The shape of the
  proposed standard" above.
- **What it would take:** one of these two links in the compositor, and a reader on the bus that turns either menu
  into the same rows. The compositor hands over rows, whoever made them, so the launcher does not change.
- **What must be checked there:** the bus name a window gives is a claim. It has to belong to the same app as
  the window, or a window could have the desktop press buttons in another app.
- **What is lost:** a menu may fill itself only when it is opened (`AboutToShow`), so a search does not see all of it.

Not in the first build. An app that publishes nothing is the fallback of T083 (Q161).

## Questions for the owner

1. **D151 says that our own apps publish their menus through the proposed desktop protocol. May they use one of
   ours instead?**
   - Why: with the proposed one, any program of the person's can run an app's commands, and it is not agreed after several years.
   - My pick: yes. Ours between our apps and our desktop, and the desktop reads what other makers publish, as a step of its own.
   - And may another maker's app, built with our framework, have it too? It would learn each time the person opens the
     launcher while in its window, and nothing of what they type. My pick: yes, once the first build has been used.
2. **Which key shows the shortcuts?**
   - (a) Command-?, which on a Mac opens Help's search, and that finds menu items too. An app would no longer get that key.
   - (b) Holding Command, as on an iPad. It is easy to find, but it also opens for someone who only hesitates.
   - (c) Command-K, near Omarchy's. Many apps use it for links or for a search of their own.
   - My pick: (a).
3. **A command that cannot run now, in the launcher:** left out, or dimmed at the end? My pick: left out, since each row
   there does something. The list of shortcuts shows it dimmed. To be judged in the design round.

## The order

1. **The design rounds**, in the canvas, over the Files prototype's menus: the list, and the launcher with commands. They need
   nothing of the rest.
2. **The three missing things:** the request that lets Copy and Paste reach a field and the list of each window
   (kit), and menus in Files and Preview (apps, through their coordinator).
3. **This page to both outside readers.**
4. **The compositor and the backend:** the protocol, the question at the key, the run. On the launcher's branch (T972), which is not on
   `main` yet.
5. **The launcher's rows and the list,** as the rounds settled them. Then the owner says whether menu items stay in the launcher.
   - **The two keys on our desktop.** The compositor holds the launcher's key, so the panel cannot hear it. While
     the panel shows the list of shortcuts, the compositor turns it into the launcher instead of closing it, and
     the other way round for the list's key.

**The checks,** each seen to fail first:

- The window with the keyboard is asked, and neither another window of the same app nor any app without it.
- No question without the key.
- A row runs once. The window has the keyboard before it runs.
- Refused: a run with no press, a second run for the same press, a number of an older answer, a row that is not there.
- An app that closes, hangs, answers late, answers twice, or answers with a file that is not sealed.
- An answer that comes after the first rows moves none of them.
- The time from the key to the answer and to the rows, printed by every run.

## Not known

- The time from the question to the answer, on any machine.
- How many commands large apps have. The bound of 2,000 is my guess.
- Whether a shell written for another compositor would want this. Nobody has asked.
