# Which app opens a kind of file, and how the person changes it

A proposal (T558, its second part): design only, nothing built. Accepted by the kit, apps and OS
coordinators as the design to build from (2026-12-22, third draft), what is marked untried staying
so until it is tried on the image. Nothing of it is built before T558's first part is on `main`
and T572 is answered. It stands on T558's first part,
in which an app declares the kinds it opens (`kit.opens`) and an open launch for any other kind is
refused before the app runs ([opens.md](opens.md)). It is written from the apps coordinator's
needs for Files and Settings and the OS coordinator's for the base system and sandboxed apps
(2026-12-22), each marked where it is theirs. Which Settings pages there are is the owner's
choice (T572, Q504).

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
- **The image's own defaults:** none today, and none are needed while no two apps of the image
  declare the same kind. When that day comes, `/usr/share/applications/mimeapps.list`, with a
  `[Default Applications]` section only, is shipped by an element of the base system. Its
  content is the apps coordinator's proposal. The lint check of T564 then checks that each
  default it names exists in the image and declares that kind (OS coordinator).

The effective default for a kind is, in order:
1. the person's choice;
2. the image's;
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
the framework, which the desktop uses too: "open this file", optionally "with this app". It:

1. Reads the file's kind by the rules the refusal uses (`kit_core::opens`, `path_kind`), so that
   the kind the caller resolves is the kind the app is checked against.
2. Finds the effective default, or asks with the chooser.
3. Starts or reaches the app:
   - by `Open` on the session bus for an app whose entry is `DBusActivatable` (all of ours);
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
   - the app does not open this kind (a stale default, after an app changed what it declares);
   - the app is gone or disabled;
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
- **No reset in the first build.** `gio mime` sets a default and has no call that removes one
  (OS coordinator, read on the image). So the first build offers "choose another app", and
  shows no "reset" label anywhere. A real way back to the system's choice is tracked apart
  (T575). It needs either a small tool of ours that links the platform
  library, whose licence makes it the owner's call, or a tool of the image's, which is the OS
  side's. When it comes, reset removes only that kind's choice, reads the effective choice back,
  leaves every other kind as it was, and keeps the old choice when the write fails. Its checks
  include a kind with both added and removed associations, beside one that is left alone (apps
  coordinator).
- Choosing another app is reachable from Files too, not only from Settings, in case the owner
  chooses the narrower Settings scope (apps coordinator).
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

T372's catalog, today's prototype, has Default Apps with Web Browser, Mail and PDF Documents;
which of them stay in Settings waits on Q504 (one of T572's options leaves PDF to Files only).
The common entries stay easy to find.
The apps coordinator proposes, behind them, a searchable list by kind (common names and
extensions), each with its current app; a reset to the system's choice comes with the way back
above, not in the first build. Links (web, mail) are
told apart from local files: they are `x-scheme-handler/…` kinds in the same file, shown in their
own group. A handler for a scheme is valid only when an installed entry declares that scheme; the
schemes are checked on their own, apart from the MIME database of local files (apps
coordinator). Settings, Files and the desktop read the same effective choice, and each reads it
again after a change made elsewhere. How far this page goes is the owner's (T572, Q504).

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

## How the person's choice is written

The OS coordinator's rule is that the file is written through the platform's own writer, never by
editing it. The proposal's choice (the kit coordinator, 2026-12-22): the writing process starts
the platform's own command-line tool for it, by its path, with validated arguments, and never
through a shell, as the system values for sound are written.
- The kind is checked against the registered kinds (the MIME database).
- The app's id is checked against the installed entries that declare that kind.
- Only Settings and the chooser's "always" do it.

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
  - the image's defaults list and its two lint lines, when two apps declare one kind;
  - the lint refusing the three kinds above, for the image's entries;
  - trying, on the image, what `OpenURI` does with no backend, and the rule that a Flatpak
    exports only files named after its id: done, see "Read on the image, 2026-12-23";
  - what GIO answers for a kind with a second capable app installed, once T564 gives the image
    its cache;
  - later, a tool of the image's for the way back, if that is the route chosen.
- **Apps:**
  - Files calls the one entry point and shows its outcomes;
  - Settings' Default Apps, its scope the owner's (T572).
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
  - Remedies, none chosen: an explicit default for each of those kinds in the image's own
    defaults list, naming a small entry of ours that opens nothing and says why (being read on
    the image: whether an explicit default for the exact kind wins over a handler reached through
    a parent kind); or a change of ours to what Flatpak exports, which is a patch to carry and
    wants a reason.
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

- **How far Settings goes** (T572, Q504, asked by the apps coordinator). It is the only one.
