# Desktop entries and the kinds of file they open

Task T564. How an app's declared kinds of file (`MimeType=` in its desktop entry) are found by GIO, and through it by the file portal, in every image.

## What is where

- **The tool**, `update-desktop-database`, is freedesktop-sdk's `components/desktop-file-utils.bst` (0.29 at 26.08.6), unchanged and from its public cache, a dependency of `rouge/system.bst`. It brings `desktop-file-validate`, `desktop-file-install` and `desktop-file-edit` with it (about 350 KB in all); nothing else, as glib is in the image already.
- **The image's cache**, `/usr/share/applications/mimeinfo.cache` (and `intent.cache` beside it), is built when the image is composed. freedesktop-sdk's element carries an integration command that runs the tool over `/usr/share/applications`. BuildStream runs it in `oci/filesystem.bst`'s compose, the same way shared-mime-info's command builds `/usr/share/mime/mime.cache`. A desktop entry that any element of ours installs under `/usr/share/applications` is in the cache with no step of its own.
- **The same bytes every build.** The tool sorts the kinds, and each kind's entries, before it writes, so the file does not depend on the order in which a folder is read. Two composes of the same entries gave the same file (T564's log). Like the rest of `/usr`, the file is sealed and read-only on a running machine: nothing there rewrites it.
- **A person's installed apps.** Flatpak's trigger (`/usr/share/flatpak/triggers/desktop-database.trigger`) runs the tool over the installation's `exports/share/applications` after each install, update and removal. For a person that is `~/config/flatpak/exports/share/applications`, which the session puts on `XDG_DATA_DIRS`. Before T564 the trigger found no tool and did nothing.

Today the image's own entries (`cups.desktop`, `org.freedesktop.Xwayland.desktop`) declare no kind, so the image's cache holds only its header. The entries that an app's declared kinds become (the desktop's T558) fill it.

## Checking it

- The lint job (`base.yml`, "Desktop entries' MIME cache of each image") runs `os/tools/desktop-entries-check` in every image, on both architectures. It checks that the tool runs, and that the image's cache is exactly what the tool gives over the image's entries. It checks that GIO lists each entry for each kind it declares, and that a person's own entry, in a fresh data folder, is found once they have built that folder's cache with the tool, and not before.
- The same check refuses an entry of the image that declares, as a kind it opens, `application/x-executable` (a program), `application/x-sharedlib` (a shared library) or `application/x-desktop` (a desktop entry), by that name or by an alias of it in the image's `/usr/share/mime/aliases` (`application/x-gnome-app-info` is one). Opening a file never runs it (T576; the reason is in [kit/docs/proposals/default-apps.md](../../kit/docs/proposals/default-apps.md), "What must never be reachable this way"). It fails with the entry's file, the kind and that sentence. The kinds' subclasses are not refused: a script is a subclass of `application/x-executable`, and an editor rightly opens one. It reads the image's entries only: an app a person installs is not in it. `desktop-entries-check self-test` gives its verdict on made-up entries (each kind, by name and by alias, refused; a harmless kind, a script and an entry with no `MimeType=` accepted). It needs no image, and the lint runs it first.
- `os/tests/accounts.py` F10 (part `FP`): after the test app is installed for a user, the cache of their exports names its entry for the kind it declares (`application/x-rouge-test`), and `gio mime` in their session lists it.

By hand, in a running image: `gio mime <kind>` lists the registered applications for a kind. An entry whose `Exec=` program is not on `PATH` is passed over by GIO, cache or not.
