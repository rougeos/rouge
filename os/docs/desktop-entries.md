# Desktop entries and the kinds of file they open

Task T564. How an app's declared kinds of file (`MimeType=` in its desktop entry) are found by GIO, and through it by the file portal, in every image.

## What is where

- **The tool**, `update-desktop-database`, is freedesktop-sdk's `components/desktop-file-utils.bst` (0.29 at 26.08.6), unchanged and from its public cache, a dependency of `rouge/system.bst`. It brings `desktop-file-validate`, `desktop-file-install` and `desktop-file-edit` with it (about 350 KB in all); nothing else, as glib is in the image already.
- **The image's cache**, `/usr/share/applications/mimeinfo.cache` (and `intent.cache` beside it), is built when the image is composed. freedesktop-sdk's element carries an integration command that runs the tool over `/usr/share/applications`. BuildStream runs it in `oci/filesystem.bst`'s compose, the same way shared-mime-info's command builds `/usr/share/mime/mime.cache`. A desktop entry that any element of ours installs under `/usr/share/applications` is in the cache with no step of its own.
- **The same bytes every build.** The tool sorts the kinds, and each kind's entries, before it writes, so the file does not depend on the order in which a folder is read. Two composes of the same entries gave the same file (T564's log). Like the rest of `/usr`, the file is sealed and read-only on a running machine: nothing there rewrites it.
- **The kinds of file that installed apps bring** (their MIME packages) are not compiled into any database: the image has no `update-mime-database`. The apps service reads each app's own packages and gives a checked list, which is consulted only for a name that the system's table does not know ([apps-service.md](apps-service.md#kinds-of-file-that-apps-bring)).
- **A person's installed apps.** Flatpak's trigger (`/usr/share/flatpak/triggers/desktop-database.trigger`) runs the tool over the installation's `exports/share/applications` after each install, update and removal. For a person that is `~/config/flatpak/exports/share/applications`, which the session puts on `XDG_DATA_DIRS`. Before T564 the trigger found no tool and did nothing.

**An entry without its program is not in the image.** A launcher shows every visible entry (neither `NoDisplay=true` nor `Hidden=true`) as an app. CUPS's own, `cups.desktop` ("Manage Printing"), opened its web page with `htmlview`, which is not in the image, so it started nothing. An integration command of `oci/stack.bst`, which every image is composed from, removes it (T694). Printing itself is untouched. The command runs after the cache is built; the entry declares no kind, so the cache is the same without it, and the check below compares them. The check also refuses any other visible entry whose `Exec` or `TryExec` program is not in the image.

Today the image's own entries (`org.freedesktop.Xwayland.desktop`, `rouge-not-opened.desktop`) declare no kind, so the image's cache holds only its header. The entries that an app's declared kinds become (the desktop's T558) fill it.

## The kinds no app opens by a click

Task T576; the design and its reasons are in [kit/docs/proposals/default-apps.md](../../kit/docs/proposals/default-apps.md), "What no app opens by a click". GIO's readers (`gio open`, the portal's frontend) would hand a program to any installed app that registers itself for it. The image's own list of defaults comes before such an app.

`rouge/not-opened.bst` brings, in every image:

- **The refusing entry**, `/usr/share/applications/rouge-not-opened.desktop`. Its name has no dot, so no Flatpak can ship an entry that takes its place. It declares no kind and is in no list of apps.
- **Its program**, `/usr/libexec/rouge/not-opened`: it writes one line on its error output, which does not name the file, and ends with status 0. It never looks at what it is given.
- **The image's list of defaults**, `/usr/share/applications/mimeapps.list`, with `[Default Applications]` alone. It gives the refusing entry the kinds below, and gives folders (`inode/directory`) to Files where Files' own entry declares them, and JPEG and PNG pictures and PDF documents to Preview where Preview's entry declares them ([app-delivery.md](app-delivery.md#preview)): that entry is in the image's own app installation, so only in the TEST/dev image.

The person's own choice (`$XDG_CONFIG_HOME/mimeapps.list`) comes before every line of it.

**The list is derived, never written by hand**, by `os/tools/not-opened-kinds`, from the image's MIME database:

1. programs: `application/x-executable`, `application/x-sharedlib`, `application/x-desktop`, and every kind below one of them that is not a text kind (under `text/`, or with `text/plain` among its own parents), nor below one;
2. every `inode/` kind but folders and what is below them;
3. `application/octet-stream`, a file nobody can name.

**Text kinds below programs open as text.** The database puts 37 text kinds below programs: scripts, and JSON through JavaScript. The list does not name them. But GIO climbs a kind's parents in the database's order, and for most of them meets `application/x-executable` before `text/plain`: with only an editor that declares `text/plain`, 36 of the 37 were refused (tried 2026-12-23).

So the image has a MIME package of ours, `/usr/share/mime/packages/00-rouge-text-first.xml`, that names `text/plain` as a parent of each. With it, all 37 go to such an editor; with no editor they are still refused, and programs are refused either way.

- **Its file name must sort before `freedesktop.org.xml`**, or `text/plain` is not the first parent: under a name that sorts after, 24 of the 37 reach the editor.
- **The set is in the image**, one kind a line, sorted: `/usr/share/rouge/default-apps/text-kinds.list`. It is what a list of default apps shown to a person should read.

The 37 kinds with shared-mime-info 2.5.1 (freedesktop-sdk 26.08.6); the image's list is the one that counts after a new pin:

- `application/`: `ecmascript`, `geo+json`, `har+json`, `jrd+json`, `json`, `json-patch+json`, `json5`, `ld+json`, `schema+json`, `spdx+json`, `typescript`, `vnd.cyclonedx+json`, `x-fishscript`, `x-gerber-job`, `x-ipynb+json`, `x-markaby`, `x-ns-proxy-autoconfig`, `x-nuscript`, `x-perl`, `x-ruby`;
- `model/gltf+json`;
- `text/`: `javascript`, `jscript.encode`, `vbscript.encode`, `x-awk`, `x-csh`, `x-gawk`, `x-lua`, `x-nawk`, `x-python`, `x-python2`, `x-python3`, `x-sagemath`, `x-scons`, `x-sed`, `x-shellscript`, `x-vala`.

**All of it is derived when the image is composed**, by one integration command of the element, and not in the element's own build: the package and its list first, then `update-mime-database` again, then the defaults. The MIME database is whole only there: shared-mime-info's integration command makes it from the packages of every element in the image. Whether the image carries Files is known only there too. BuildStream runs integration commands in the order of the dependencies, after every file is in place, so the element's dependency on `shared-mime-info` puts its command after that one. The tool is removed by the same command, and is not in the image.

**What it costs a person**, in other people's apps that ask GIO: an installed app whose MIME package makes both a program's kind and an ordinary one, such as PDF, other names of its own kind makes that ordinary kind refused too, even with an app installed that declares it. No program opens because of it, the person's own choice still wins, and removing the app undoes it.

A new kind of program or script that comes with a new freedesktop-sdk pin is therefore in the right list with no step of ours.

## Checking it

- The lint job (`base.yml`, "Desktop entries' MIME cache of each image") runs `os/tools/desktop-entries-check` in every image, on both architectures. It checks that the tool runs, and that the image's cache is exactly what the tool gives over the image's entries. It checks that GIO lists each entry for each kind it declares, and that a person's own entry, in a fresh data folder, is found once they have built that folder's cache with the tool, and not before.
- The same check refuses an entry of the image that declares, as a kind it opens, `application/x-executable` (a program), `application/x-sharedlib` (a shared library) or `application/x-desktop` (a desktop entry), by that name or by an alias of it in the image's `/usr/share/mime/aliases` (`application/x-gnome-app-info` is one). Opening a file never runs it (T576; the reason is in [kit/docs/proposals/default-apps.md](../../kit/docs/proposals/default-apps.md), "What must never be reachable this way"). It fails with the entry's file, the kind and that sentence. The kinds' subclasses are not refused: a script is a subclass of `application/x-executable`, and an editor rightly opens one. It reads the image's entries only: an app a person installs is not in it. `desktop-entries-check self-test` gives its verdict on made-up entries (each kind, by name and by alias, refused; a harmless kind, a script and an entry with no `MimeType=` accepted). It needs no image, and the lint runs it first.
- And a visible entry whose program, or `TryExec`, is not in the image or cannot be run (T694). `entries_without_program` in the lint's report counts them. A program behind `env` is looked at, not `env` itself.
- And a key of ours (`X-Rouge-...`) that is not one we have, has another value than it takes, or stands under an action (T844). `wrong_own_keys` counts them. There is one: `X-Rouge-OpensReadOnly=true` says that the app only shows files, so a file a person gives it is given for reading only ([D239](../../decisions/D239-a-file-given-to-an-app.md)). A misspelt one would do nothing, and the app would be given files to change.
- The lint job (`base.yml`, "Kinds no app opens by a click, in each image") runs `os/tools/not-opened-kinds check` in every image, on both architectures. It fails when:
  - the list is not exactly what the rule gives now over the image's database and entries: a kind missing, one more, an alias, or another default;
  - the refusing entry is not the design's, key by key, or its program is missing, cannot be run, or does more than its one line;
  - another list of defaults is anywhere under `/etc` or `/usr` (`mimeapps.list`, `*-mimeapps.list`, `defaults.list`);
  - `gio mime` does not name the list's entry for each of its kinds;
  - the text-first package or its list is not exactly the text kinds below programs, holds a kind of the refusing list, or does not come first in the database (the failure says how its name must sort);
  - with an editor that declares `text/plain` alone, a text kind does not go to it or a program does; or, with none, a text kind is not refused.
- `not-opened-kinds self-test` gives the check's verdicts on made-up databases and images. It needs no image, and the lint runs it first.
- `os/tests/accounts.py` F10 (part `FP`): after the test app is installed for a user, the cache of their exports names its entry for the kind it declares (`application/x-rouge-test`), and `gio mime` in their session lists it. The app declares programs too: `gio open` of a program in their session runs the refusing entry's program, not the app (T576).

By hand, in a running image: `gio mime <kind>` lists the registered applications for a kind. An entry whose `Exec=` program is not on `PATH` is passed over by GIO, cache or not.
