# Which app opens a kind of file, and how the person changes it

**State: partly built** (T558, T625; D506). Opening a file in its app and saving the person's choice
are built: [packages/apps/README.md](../../packages/apps/README.md). The chooser and the portal's
part are not.

The second part of T558. Accepted by the kit, apps and OS
coordinators as the design to build from (2026-12-22, third draft), what is marked untried staying
so until it is tried on the image. It stands on T558's first part,
in which an app declares the kinds it opens (`kit.opens`) and an open launch for any other kind is
refused before the app runs ([opens.md](opens.md)). It is written from the apps coordinator's
needs for Files and Settings and the OS coordinator's for the base system and sandboxed apps
(2026-12-22), each marked where it is theirs. How far Settings goes was the owner's choice (T572,
[D506](../../../decisions/D506-choosing-default-apps.md)).

## What is read, and where

The standard model, with nothing of our own beside it:

- **What an app opens** is its desktop entry's `MimeType=`. For our apps it is written from
  `kit.opens` by `kit-react service-files` (T558, step 5). An app of another toolkit, and an
  installed Flatpak, counts the same by its installed desktop entry (apps coordinator). Entries
  are told apart by their installed id, so one app installed twice is listed once.
- **Which apps open a kind** is the desktop entries' MIME cache, `mimeinfo.cache`, which the image
  does not have yet (T564, the OS coordinator's).
- **The person's choice** is `$XDG_CONFIG_HOME/mimeapps.list`. On the image that folder is inside
  the person's encrypted home and follows the account (OS coordinator, read on the image). GIO,
  `xdg-open` and the portal all read it. No `rouge-mimeapps.list` is written: the desktop's name
  would make it win over the plain file, and one file is enough (OS coordinator).
- **The image's own defaults:** `/usr/share/applications/mimeapps.list`, with a
  `[Default Applications]` section only, shipped by an element of the base system. None today.
  It holds two sorts of line:
  - the kinds no app opens by a click, each naming our refusing entry: derived by a rule, see
    "What no app opens by a click" below;
  - a kind that an app of ours keeps when other apps declare it too. Its content is the apps
    coordinator's proposal. The lint check of T564 then checks that each default it names exists
    in the image and declares that kind (OS coordinator).

The effective default for a kind is, in order:
1. the person's choice;
2. the image's, where it names an app. Where it names the refusing entry there is no default, the
   next line is skipped, and the chooser asks;
3. the only app that declares the kind;
4. otherwise none, and the chooser asks.

An app's install never changes the person's choice, and neither does a fallback (apps
coordinator). The third is an inferred choice, though, and installing or removing an app changes
it while the saved choice stays the same. So two cases are written out, each with its check
(apps coordinator):
- **A second capable app is installed after the first.** The kind then has no effective default
  unless the person or the image chose one, and the next open asks with the chooser. It does not
  stay silently on the first app. This is our rule, not GIO's answer: asked for a kind's default
  with no saved choice, GIO still names one app (OS coordinator, reading). So the entry point
  computes it (a saved choice in the person's file or the image's list, else how many installed
  apps declare the kind), and never reads it from GIO's default.
- **An explicitly chosen app is removed while another is installed.** The saved choice stays in
  the person's file: its line stays after the app is removed (OS coordinator, seen on the
  image). That GIO then skips it is the OS coordinator's reading, not tried yet: the image had no
  cache, so no app was listed for any kind. A saved choice whose app is unavailable comes before
  the image's list and the only candidate: the next open shows the chooser before any other app
  is used, even when only one is left. Choosing there once keeps the saved choice; "always"
  replaces it. A reinstall brings the choice back. The lookup's skipping, the reinstall and the
  other installed app are not yet tried on the image; the reinstall is a check of the desktop's
  suite (apps coordinator).

An `[Added Associations]` line is never taken as proof that an app can open a kind. `gio mime`
writes one beside each default it sets, and it stays after the default moves on (OS
coordinator). Only the app's installed entry says what it opens.

## One way to open a file

Files navigates folders itself. For a file, a double click and Open go through one entry point of
the framework, which the desktop uses too: "open this file", optionally "with this app". What an app
calls, the results by name and where the code lives are in [open-file.md](open-file.md). It:

1. Reads the file's kind by the rules the refusal uses (`kit_core::opens`, `path_kind`), so that
   the kind the caller resolves is the kind the app is checked against.
2. Finds the effective default, or asks with the chooser.
3. Starts or reaches the app:
   - by `Open` on the session bus for an app whose entry is `DBusActivatable`, or says
     `X-Rouge-OnBus=true` (all of ours; T1315), unless it is a Flatpak's;
   - otherwise by the entry's `Exec`, its field codes expanded by us into an argument list,
     never through a shell;
   - a Flatpak by its exported entry, with its file forwarding, so that the file is handed
     through the document portal and not by a path the sandbox cannot see.
4. Answers one of these outcomes, each named, so that Files can say what happened without
   reading desktop entries itself (apps coordinator):
   - delivered: the call was taken by the running app, or the app was started with it. This is
     all the caller knows. The app may still decline it later (opens.md), so the caller never
     shows an opened file, and never tries a second app;
   - the file itself cannot be read, or is gone, kept apart from the next one;
   - no app for this kind;
   - the app does not open this kind (it changed what it declares, or "with this app" named one
     that never did). A saved choice that went stale this way asks with the chooser, as one whose app
     is gone does;
   - the app is gone or disabled, for "with this app";
   - access refused;
   - the start failed;
   - the chooser was cancelled.

   The view and the selection in Files stay as they were when a request fails or is cancelled.

   The file is handed by its exact bytes: the bus carries a `file:` URI that escapes every
   byte. A name that a route cannot carry (the command line's limit in opens.md) fails, with a
   line saying so, and no other file is opened in its place. The checks of the handoff carry the
   activation context (the token that brings the app forward) and names that are not plain text
   (apps coordinator).

An app declaring a kind gives it no access to a file. The file is handed only by the person's
act, through this entry point or the portal (apps and OS coordinators).

## The chooser: Open With

- It lists the apps that declare the kind, by name, the default marked.
- A choice there is used once and changes nothing.
- "Always open [kind] with…" is separate and explicit. It sets the person's default for that
  kind (apps coordinator).
- **Opening and "always" are two requests** (kit coordinator, 2026-12-23). The file is opened first, since that is
  what the person asked for. The choice is saved beside it and never holds the opening back. Each has its own
  answer, and neither is tried again by itself. A save that ran out of time is said to be not known, and the next
  look at the list shows what is true.
- **No reset in the first build.** `gio mime` sets a default and has no call that removes one
  (OS coordinator, read on the image). So the first build offers "choose another app", and
  shows no "reset" label anywhere. A real way back to the system's choice is tracked apart
  (T575). It needs either a small tool of ours that links the platform
  library, whose licence makes it the owner's call, or a tool of the image's, which is the OS
  side's. When it comes, reset removes only that kind's choice, reads the effective choice back,
  leaves every other kind as it was, and keeps the old choice when the write fails. Its checks
  include a kind with both added and removed associations, beside one that is left alone (apps
  coordinator).
- Choosing another app is reachable from Files too, not only from Settings (D506).
- A file whose kind no app declares: the line names the file and why it could not open. The
  chooser is offered if any app is a candidate; otherwise there is only a way to dismiss it, and
  a way to find compatible apps once a store exists. Nothing is guessed and nothing is run
  (apps coordinator).
- The chooser's window is the desktop's. For a sandboxed app it is also the portal's chooser:
  the image has the portal's frontend and no backend today (OS coordinator, read on the image),
  so the backend is ours to build, and the frontend's configuration naming it is a task of area
  `os`.
- **When the chooser asks differs between the two paths.** For our entry point, the rule above
  decides. For a sandboxed caller the portal's frontend decides, by its own rule (a default, how
  often it was used, how many candidates). We choose which backend draws the chooser, but not
  when the frontend asks: that would take a patch to the frontend, which is not carried (OS
  coordinator).

## Settings

The owner chose (T572, D506): "Settings has common choices and a searchable list. Files can also
change defaults." The common choices are Web Browser, Mail and PDF Documents in T372's prototype.
Behind them is a list by kind (common names and extensions), each with its current app; a reset to
the system's choice comes with the way back above, not in the first build. An app can invite the
person to one of these choices: [settings-links.md](settings-links.md) (T646). Links (web, mail) are
told apart from local files: they are `x-scheme-handler/…` kinds in the same file, shown in their
own group. A handler for a scheme is valid only when an installed entry declares that scheme; the
schemes are checked on their own, apart from the MIME database of local files (apps
coordinator). Settings, Files and the desktop read the same effective choice, and each reads it
again after a change made elsewhere.

Settings reads it with no file at hand, by `openableKinds` and `appsForKind` of `@rouge-kit/apps` (T999, asked for by
the apps coordinator):

- **One resolver.** The apps, the default and its reason come from the code that answers for a file, so Settings
  cannot say one thing and Files do another.
- **The list** holds the kinds that an installed app opens and those the person chose an app for, the web and mail
  always. A kind that nothing opens is not in it: a row with nothing to choose helps nobody (kit coordinator). A link
  can still lead to one.
- **The web is one choice.** `x-scheme-handler/https` stands for http too, and what saves the choice writes both.
- **A kind's readable name** is the MIME database's own (`<comment>` in `/usr/share/mime/<type>/<subtype>.xml`), in
  the session's language, and its endings are those that give a file that kind here.
- **A kind that is asked for is untrusted text.** It is looked for among the kinds a file here can have, and the
  answer has the system's name for it, never the text. A scheme of ours is none of them.

## What must never be reachable this way

- **Opening never runs the file.** A kind cannot tell an editor from a runner: a text editor
  rightly opens a shell script to edit it, and a store rightly opens a Flatpak reference to show
  the app, the person confirming. So (OS coordinator, narrowing its first proposal):
  - T564's lint refuses, for the image's entries only, `application/x-executable`,
    `application/x-sharedlib` and `application/x-desktop`: nothing in an image should handle
    those. It reads the image's entries only; a Flatpak the person installs is not in it, and
    what it does with a script stays inside its sandbox.
  - `kit.opens` refuses the same three for our apps.
  - Scripts and store references may be declared. "Opening never runs a file, and never
    installs anything without the person" is then a rule for the app that receives it, reviewed
    for each app of ours that declares such a kind.
- **A sandboxed app** opens a local file only by a descriptor it already holds (the portal's
  `OpenFile`), never by a path (OS coordinator, from upstream's behaviour).
- **No app can make itself the default, through our entry point.** No portal call sets one, and
  the person's `mimeapps.list` is not visible in a sandbox: keep it so. Only two writers of ours
  write it: Settings, and the chooser's "always" (OS coordinator). The wider claim, that no app
  can make itself the default for anything that reads GIO, was tried on the image and does not
  hold: see "Read on the image, 2026-12-23". So the entry point counts only the kinds an entry
  declares, never asks GIO which apps are registered for a kind or which is the default, and a
  check holds it: an entry that reaches a kind only through `sub-class-of` or an alias is not
  offered and does not open.
- **The portal's own confirmation** stays: the first few times an app opens a kind in another app,
  it asks even when a default exists (OS coordinator).
- **An address of a scheme of ours** (a settings page, an agent's action, a store page) is
  untrusted text to the app that receives it. It acts only with the person.

## What no app opens by a click

GIO's readers (`gio open`, the portal's frontend) must not hand a program to whichever app registers
itself for it. An explicit line in the image's list wins every time over such an app (read on the
image, below). This section gives the base system the entry those lines name, and the rule that
derives the lines. In this section "by reading" means read in the source of the image's versions,
not tried on it.

### The refusing entry

`/usr/share/applications/rouge-not-opened.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=Not Opened
Comment=Stands for the kinds of file that no app opens by a click
Exec=/usr/libexec/rouge/not-opened %F
NoDisplay=true
Terminal=false
StartupNotify=false
```

- **Its file name has no dot, on purpose.** The folder of a person's installed apps comes before
  the image's, so an entry there with the same name would take its place. Flatpak installs only
  entries named after the app's id, and an id has at least two dots: no app can ship this name. A
  name such as `com.rougeos.NotOpened.desktop` could be taken by an app of that id.
- **`NoDisplay=true`, never `Hidden=true`.** The first keeps it out of the menus of apps and still
  lets it be a default; the second means "deleted", and GIO would pass over it. It does not keep an app
  out of Open With, where entries made only to open files belong: ours leaves this one out by its name.
- **No `MimeType=`.** The image's stand-in had none and was used every time. With one, the entry
  would be offered as an app for those kinds, and T564's lint rightly refuses three of them.
- **No `DBusActivatable=`.** That needs a bus name, so a name with dots.
- **It is never a choice.** Our chooser and Settings do not list it, and the writer of the person's
  choice refuses it, because it declares no kind.

**What running it does.** `/usr/libexec/rouge/not-opened` never opens, reads or looks at what it is
given, never starts another app, and ends with status 0.
- Its first form is a shell script of one line, which writes "a file was not opened: no app opens
  this kind by a click" to its error output. The line does not name the file. Nothing is seen.
- Once the desktop has the chooser's window (step 3), the program asks the desktop to show our
  explanation: the first file's name, how many others, and one button that dismisses it. It offers
  no app, since the caller may be a program and not the person. The text must not say "this is a
  program": a text file can end here too (below).
- The program must be in every image that has the list. GIO passes over an entry whose program is
  missing, and would then fall back to the app that registered itself.

**Our own entry point never starts it.** For a kind the list gives to it, the entry point asks with
the chooser when an installed entry declares the kind, and otherwise answers "no app for this
kind". So one installed app that declares programs is never used without a question.

### The rule that derives the list

From the image's own MIME database as composed (`types`, `subclasses` and `aliases` under
`/usr/share/mime`), never from a list written by hand:

1. **Programs.** Start from `application/x-executable`, `application/x-sharedlib` and
   `application/x-desktop`, the three that `kit.opens` and the lint refuse. Add every kind that is a
   subclass of one already in, again until nothing is added, but never a text kind: one under
   `text/`, or with `text/plain` among its own parents. Nothing is reached through a text kind.
2. **What is not a file to read.** Every `inode/` kind but `inode/directory` and its subclasses: a
   device, a pipe, a socket.
3. **A file nobody can name**, `application/octet-stream`. Our entry point tells a file by its name
   only, so a program with no extension is this kind to it.

Aliases are resolved first, and the list holds canonical names only.

Run over shared-mime-info 2.5.1, the image's version by freedesktop-sdk's pin (its 351 aliases match
the count read on the image), the rule gives 20 kinds:
- `application/`: `x-executable`, `x-sharedlib`, `x-desktop`, `x-theme`, `vnd.appimage`,
  `x-iso9660-appimage`, `x-msdownload`, `vnd.microsoft.portable-executable`, `x-dosexec`,
  `x-lx-executable`, `x-ms-ne-executable`, `x-chip8-program`, `x-pico8-rom`, `x-tic80-item`,
  `octet-stream`;
- `inode/`: `blockdevice`, `chardevice`, `fifo`, `socket`, `symlink`.

**What the lint checks**, over each finished image, deriving the set again:
- the kinds the list gives to the refusing entry are exactly the set: one missing is a hole, one
  more is a kind refused with no rule for it;
- the entry has the lines above, and its program exists and can be run;
- no other list in the image comes before this one (`/etc/xdg/mimeapps.list`, or any
  `*-mimeapps.list`);
- `gio mime` names the refusing entry for each kind of the set.

### Why text kinds are not on it, and what that costs

An explicit line also beats an app that honestly declares the kind (read on the image). The
portal's frontend skips the chooser when there is a single candidate, and then starts the default
(by reading). So with `text/x-python` on the list and one code editor installed, a script clicked in
a sandboxed app would be refused although an app opens it. The same holds for every ordinary kind,
which is why the list cannot simply name the whole database.

The database puts 37 text kinds below programs: scripts, but also JSON, notebooks and glTF models,
through JavaScript. Leaving them off has an effect of its own. For a kind that no app declares, GIO
climbs to its parents in the order the database keeps them, and meets `application/x-executable` before
`text/plain` (by GIO's source and the database). So with an editor that declares only `text/plain`, a
script or a JSON file clicked in a sandboxed app is refused: 36 of the 37 are, all but `text/x-vala`
(read in a container of the image, T576).

**The remedy: a MIME package of ours in the image** that names `text/plain` as a parent of those 37
kinds, in `/usr/share/mime/packages/`.
- The database tool keeps a kind's parents in the order it reads them, and reads the packages by
  file name: ours must sort before `freedesktop.org.xml`.
- The rule that derives the list derives these kinds too: each kind left off it that has a listed kind
  above it. The lint checks that GIO meets `text/plain` before any listed kind for each of them.
- It takes nothing from the protection. Programs stay refused, a script opens as text in an editor,
  and with no editor it is refused.
- **The trial with the real tools holds** (T576, 2026-12-23, one run in a container of the image). With a
  text editor, all 37 go to it and a program is still refused; with none, all 37 are refused. The list is
  the same, and no name's kind changed. With a file name that sorts after `freedesktop.org.xml`, only 24
  of the 37 reach the editor, so the lint must hold the order.
- The base system builds it with T576's list, as `00-rouge-text-first.xml`. The 37 kinds are in the image,
  one a line, in `/usr/share/rouge/default-apps/text-kinds.list`: that file is the one to read, never a
  copy of it here. Its set is the one derived here (compared, 2026-12-23). Our entry point reads it, so
  that a double click in Files and the platform's own tools offer the same editor.

A shorter list was weighed and set aside. Without `application/x-executable` on it, an installed app
can take programs, and 7 of the 37 still reach no editor.

### What stays uncovered

A kind the list does not name can still be taken, in GIO's readers only, by an installed app that
made it a subclass or an alias of its own kind (the alias read by T576, for pdf), as long as no app
declares it and the person has not chosen. The app then gets that one file, inside its sandbox. It
covers:
- the 37 text kinds;
- every ordinary kind: documents, pictures, archives, packages, keys;
- **links** (`x-scheme-handler/…`), by reading. This is the one that matters most: with no browser
  installed, such an app would get web addresses, which can hold sign-in codes.

A list cannot close these. The place that can is the install: Flatpak already strips `magic` from
an app's MIME package and lowers its globs, and could drop there each `sub-class-of` and `alias`
line about a kind the image already knows. That is a patch to carry, or a step of ours after an
install. It is later work, wanted first of all for the links: such an app receives whole addresses.

**A known limit, accepted** (the kit and OS coordinators, 2026-12-23). One installed package that
declares its own kind as an alias of a program and of pdf makes pdf stop opening from sandboxed apps,
even with a pdf app installed (read by T576). The cause, by reading: both names now stand for the app's
kind, so the list's line for the program holds for pdf too.
- The app gets no file by it, and our own entry point is not affected.
- The person's saved choice wins over it, and removing the app undoes it.
- A shorter list does not help, since one listed kind is enough.
- Settings' page of default apps shows such a kind as having no working app, so that the person can
  repair it there (T645).

### A line proposed beside them: folders

`inode/directory=com.rougeos.Files.desktop`, in the images that carry Files. Many apps declare
folders. Once one is installed, GIO would name it before Files, since the person's folder of entries
is read first (by reading), and our entry point would ask, there being two. The apps coordinator's
word is needed.

### To be read on the image

All four are read (T576): the first two are above; an app that gives `https` a parent or an alias of its
own is handed web addresses when no browser is installed; and with the line for folders, Files stays
their default.

- With the list in place and one entry that declares `text/plain`: what GIO answers for
  `application/json`, `text/x-python3` and `application/x-perl`.
- An app whose package has an `alias` line, in place of `sub-class-of`, for a program and for a kind
  that another app declares. By reading, the list holds, since its own names go through the same
  aliases; the other app's kind may not.
- The same package giving `x-scheme-handler/https` a parent of its own.
- An installed app that declares `inode/directory`, with and without the line above.

## How the person's choice is written

The OS coordinator's rule is that the file is written through the platform's own writer, never by
editing it. The proposal's choice (the kit coordinator, 2026-12-22): the writing process starts
the platform's own command-line tool for it, by its path, with validated arguments, and never
through a shell, as the system values for sound are written.
- The kind is checked against the registered kinds (the MIME database).
- The app's id is checked against the installed entries that declare that kind.
- Only Settings and the chooser's "always" do it.
- **Built** as `saveDefaultApp` of `@rouge-kit/apps` (T625, 2026-12-23; `kit/crates/core/src/apps/save.rs`). The
  chooser's window is not.
- **Nothing is written over a list that cannot be read** (the kit coordinator, 2026-12-23). The platform's
  tool does write over it: when it cannot load the person's list, or one line of it is of no known form,
  it starts from an empty one, and every other choice is lost (read in GLib 2.88). So the writer looks
  first, by the tool's own strict rule and not by our reader's, which passes over a bad line. If the list
  would not load, it writes nothing and says why.
  - The same for a list that loads and has none of the tool's groups: it starts from an empty one then too.
  - A check gives the tool itself 1,832 lists, each one byte or one line away from a good one, and holds that none
    that we call whole loses a choice.
- **A list that is a link** is written where it leads. The tool follows links by itself and looks for a path that is not
  whole in the folder it runs in, so it is run in the list's. A chain of links that it would follow to another file
  is not written.
- **The choice is read back**, and only then said to be saved. The tool is ended if it takes more than 10 s; it
  replaces the list in one step, so the list is then the old one or the new one.
- **One save at a time for the person, over all processes** (T1051; the rule is the kit coordinator's, 2026-12-23). The
  tool reads the whole list and writes it again, so of two at once one would be lost. A lock on
  `$XDG_RUNTIME_DIR/rouge-default-apps.lock` is held around the reading, the tool and the reading back.
  - It is held by what does the work: the thread that reads and writes, and the tool itself, which inherits it. A
    caller that stops waiting does not let it go. Neither does a process that ends while its tool runs: the lock
    goes when the tool has ended too.
  - A save waits for it at most 10 s. Then it is said to be not known, and it writes nothing later: the person may
    have chosen again meanwhile.
  - With no run-time folder, or no lock to be had in it, nothing is written.
  - **Not covered: another maker's program that writes the list,** `gio mime` typed by hand among them. It takes no
    lock of ours. So the reading back also looks whether the choices for other kinds are what they were just before.
    If not, the answer says it, and nothing is put back.

The image has GIO's: `/usr/bin/gio`; the freedesktop `xdg-mime` is not on it (OS coordinator,
tried on the image in a throwaway account, 2026-12-22). What was seen:
- `gio mime KIND APP.desktop` sets the default, exits 0, and writes two lines: the kind under
  `[Default Applications]` and the same under `[Added Associations]`.
- For an app that is not installed, it exits 1 and writes nothing.
- It has no call that resets a kind.

Our checks run the same command in an account of their own, never the person's.

Two others were weighed and set aside:
- Linking GIO into one of our processes. It is under the LGPL, and a dependency that is not MIT
  is the owner's call each time, which is not asked for when there is a way without it.
- Our own writer, following the specification. That makes two writers of one file, by two
  readings of a spec.

## What it asks of others

- **Base system (area `os`):**
  - the MIME cache (T564);
  - the portal frontend's configuration naming our chooser, once the design is accepted;
  - the refusing entry, its program and the image's defaults list, with the lint that derives the
    list again ("What no app opens by a click"), and the four readings asked for there;
  - whether to drop, at install, the lines by which an app's MIME package takes kinds that are not
    its own;
  - the lint refusing the three kinds above, for the image's entries;
  - trying, on the image, what `OpenURI` does with no backend, and the rule that a Flatpak
    exports only files named after its id: done, see "Read on the image, 2026-12-23";
  - what GIO answers for a kind with a second capable app installed, once T564 gives the image
    its cache;
  - later, a tool of the image's for the way back, if that is the route chosen.
- **Apps:**
  - Files calls the one entry point and shows its outcomes;
  - Settings' Default Apps (T645).
- **Kit:**
  - the entry point and its outcomes;
  - the chooser, and the portal's chooser backend;
  - the writer of the person's choice: the platform's tool, started with checked arguments;
  - `kit.opens` refusing the three kinds that only run.

## Read on the image, 2026-12-23

The three readings this design marked untried were made by the OS coordinator, in a person's
session on the aarch64 test image (glib 2.88.3, Flatpak 1.18.6, xdg-desktop-portal 1.22.1). Read
from behaviour, not from the libraries' source. Two contradict what this design assumed.

- **An installed Flatpak can make itself GIO's default for programs and desktop entries without
  declaring either kind.** Flatpak exports the app's own MIME package (the file named after its
  id); it strips magic and lowers glob weights, and keeps `sub-class-of`. A test app whose
  package named `application/x-executable`, `application/x-desktop` and `text/x-python` as
  subclasses of its own kind, and whose entry declared only its own kind, became GIO's default
  and only registered app for all three. Removed, all three went back to having no default.
  - What it reaches: whatever reads GIO's default or its registered list (`gio open`, `xdg-open`,
    another toolkit's own "open with").
  - What it does not reach: our entry point, by the rule above.
  - The image's lint cannot see it: it reads the image's entries only. Its claim is "the image
    ships no handler for these kinds", nothing wider.
  - The remedy: an explicit default for the kinds that must not open, in the image's own defaults
    list, naming an entry of ours that opens nothing ("What no app opens by a click"). Read on the
    image the same day: such a line wins every time, from `/usr/share/applications` and from
    `/etc/xdg` alike, over this app and over one that declares the kind itself, whatever the order
    of installation. The person's saved choice wins over the line. `[Removed Associations]` works
    only from `/etc/xdg`, and only by naming the app.
  - What the list cannot cover is said there, with the change to what Flatpak exports that would.
- **When the chosen app is removed, GIO falls back to another capable app without a word.** The
  saved line stays in `mimeapps.list`, and the app is the default again if it returns. So "the
  chooser comes first when the default is gone" holds only for openings through our entry point.
- **Two capable apps and no saved choice:** GIO always names one, the first entry of the cache's
  line, in file-name order (stable in three readings of three). Before the entries' cache exists
  in the account's folder, GIO names none. A saved choice writes both `[Default Applications]`
  and `[Added Associations]`.
- **Kinds:** a program is `application/x-executable`, a library `application/x-sharedlib`. An
  entry that declares `application/x-executable` becomes the default for shell and Python
  scripts, its subclasses; one that declares `text/plain` becomes the default for
  `application/x-desktop`; `application/octet-stream` catches none of the three.
- **A sandboxed app's `OpenURI` and `OpenFile`, with no backend:** every call fails with "No such
  interface org.freedesktop.portal.OpenURI". Nothing opens and no signal comes. So today a
  sandboxed app can open nothing in another app, a link included: the portal's chooser backend
  is not a refinement of this design but the piece that makes links work in any Flatpak, and it
  moves up in the plan accordingly. It is a new thing any sandboxed app can reach: it goes to the
  OS coordinator and to both outside readers before it is built.
- **What Flatpak exports:** a defaults list or a cache in an app's export folder is dropped at
  install; a desktop entry or a MIME package not prefixed with the app's id makes the install
  fail; a second entry prefixed with the id is exported; the app's own MIME package is exported,
  rewritten as above. So an app cannot ship a defaults list or an entry under another name, as
  this design assumed; its own MIME package is the one hole.

## Steps, when it is built

1. `kit.opens` refuses the three kinds that only run (small, on T558's branch or after it).
2. The entry point with the effective default from the files above, the bus and `Exec` routes,
   and the outcomes. Its checks:
   - a default set, an only candidate, none, a stale default;
   - a second capable app installed after the first;
   - a chosen app removed while another is installed, then installed again;
   - a name that is not plain text, and one a route cannot carry.
3. The chooser (Open With), with its "always" writing the person's choice through `gio mime`,
   and "choose another app" from Files and Settings. The way back is tracked apart.
4. Files on it; Settings' page.
5. The portal's chooser backend, with the base system's configuration.

## Our own apps ask nothing more when the person opens a file

When the person opens a file from Files, our own apps, which are not sandboxed, get no "first
few times" confirmation (the kit coordinator, 2026-12-22). Behaviour follows the classic macOS
guidelines by the owner's earlier decision (D63), and there a double click opens the file with
its default and asks nothing. The portal keeps its own rule for sandboxed callers.

## Questions that are the owner's

- How far Settings goes is answered (T572, D506).
- The invitation's are listed in [settings-links.md](settings-links.md).
