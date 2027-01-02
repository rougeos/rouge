# The Flatpak permission ceiling

Task T277; decisions D184 ("start from block everything") and D190 (the
owner's first rulings on what an app may have). Our Flatpak
carries a third patch, `os/patches/flatpak/0003-permission-ceiling.patch`,
that caps what any app may be granted to a list in the image. This page
is the list's format, where the cap applies, and what it does not do.

## Why a ceiling, and not overrides

Flatpak builds an app's permissions in layers: the runtime's, the app's
own metadata, the system's global and per-app overrides, the user's
global and per-app overrides, then the `flatpak run` command line. Each
later layer may widen what an earlier one gave, and some kinds have no
form that removes every value an app could list (D-Bus names above all:
an app that lists `org.freedesktop.*=talk` keeps it under any override).
Measured on our image during the audit of T277: an app reached a host
process through a name the global override could not remove; a per-user
override and plain `flatpak run` flags gave an app the session bus and
every device; `FLATPAK_SYSTEM_DIR` moved the system's overrides away; an
update added a name before any override could be regenerated; a
sub-sandbox asked of the Flatpak portal from a `--sandbox` start came
back with the app's full permissions; an app could own a portal's name;
`--devel` and `--runtime=` widened a start.

The ceiling is a last step that only narrows. After every layer above,
in `flatpak_run_app` and in `flatpak_context_load_for_deploy` (what
`flatpak info --show-permissions` prints), the merged permissions are
intersected with the ceiling, the app's grant file, and what the person
who starts it has allowed ([below](#the-ceiling-and-the-first-dialog)). Every start that
goes through `flatpak run` is capped, the Flatpak portal's sub-sandboxes
included (the portal starts them with `flatpak run`).

## The files

The image's ceiling is `/usr/share/rouge/flatpak/ceiling`, in the image
and read-only. An app's grant file is
`/var/lib/rouge/flatpak/grants/<app id>`: what the system has granted to
that one app beyond the ceiling. Both paths are compiled into Flatpak; no
environment variable or option moves them.

The grant file is for the whole computer, and no dialog writes it. The image
brings one, put into the folder anew at each start of the computer, so that the image's file wins over what was there: Software's, for
the socket of `rouge-apps` (`os/files/flatpak/software-grant`, T516), and the
Terminal's (`com.rougeos.Terminal`, `os/files/flatpak/terminal-grant`, T2722),
for the [sessions' socket](../services/environments/README.md#sessions). Like any
grant file it counts only where the image has a ceiling: without one nothing is
granted, this included, and a product image has none yet. A grant only raises
the limit: the override for every app resets the folders an app asks for, so
the image also gives Software the socket in an override of its own
(`/usr/share/rouge/flatpak/overrides/com.rougeos.Store`), which also takes
away the person's folder: Software gets the socket and no file of theirs. The
TEST image brings a second one, from `test/flatpak-ceiling.bst`, as the decoder is
in that image only: the video player's (`com.rougeos.Videos`,
`os/files/test-flatpak/media-grant`, T2628), the decoder's socket to read, with an
override of its own that gives that and takes nothing away. What a
person allowed is asked of `rouge-answers` at each start, never read from a
file. Without an answer within 5 seconds nothing is added.

Both are read strictly, and a file that fails any rule makes the ceiling
grant **nothing** to the app being started (it still starts, with
Flatpak's baseline sandbox and no permission), and the start prints
`Nothing is granted to <app>: <path>: <reason>`:

- opened with `openat2` and `RESOLVE_NO_SYMLINKS`: no symlink anywhere in
  the path (the grant file also with `RESOLVE_BENEATH` under its folder),
  without blocking (a FIFO in the file's place is refused at once, not
  waited on);
- a regular file owned by root, with no group or other write bit; the
  grants folder likewise owned by root and not writable by others;
- at most 1 MiB;
- the first line is the header, exactly `rouge-flatpak-ceiling 1` for the
  ceiling and `rouge-flatpak-grant 1` for a grant file;
- the file ends with a newline and holds no NUL byte;
- every other line is empty, a comment starting with `#`, or exactly
  `KIND VALUE`: printable ASCII, one space, no space at either end (an
  `own-for` line's value is two words with one space between them);
- the kind is one of the list below and the value is valid for it.

A missing ceiling grants nothing. A missing grant file, or a missing
grants folder, is normal and adds nothing. The grants folder and the one
above it are made root's, 0755, at every boot (`rouge-flatpak.conf` in
tmpfiles), and the lint checks that the folders above the ceiling are
root's and not writable by others.

What a start does when the files cannot be read: an ordinary start goes
on with nothing granted; a start that needs `run devel` (`--devel`) or
`run runtime` (another runtime) fails, since an unreadable ceiling holds
neither. A product image with no ceiling file prints the line at every
start of every app.

The line is printed on standard error, as the code writes it:

```
Nothing is granted to <app id>: <path>: <reason>
```

where the path is the ceiling's
(`/usr/share/rouge/flatpak/ceiling`) or the grants folder followed by
the grant file's name, and the reason is one of: the system's error
(`No such file or directory`, `Too many levels of symbolic links`, ...),
`is not a regular file`, `is not a directory`, `is not owned by root`,
`is writable by others than root`, `larger than 1048576 bytes`,
`does not end with a newline`, `holds a NUL byte`,
`line 1 is not "<header>"`, or `line N: ` and what is wrong with that
line (`not "KIND VALUE"`, `unknown kind "..."`, `a character other than
printable ASCII`, `OPEN-ANY is not allowed here`, or why the value is
refused). `flatpak info --show-permissions` prints the same line.

## Dev mode and linked apps (patch 0021)

On an account with dev mode on, two things are given past the files above,
and only there (T2356, [spec 43](../../specs/43-dev-environments.md)):

- an app whose package asks for `org.freedesktop.Flatpak=talk` may talk to
  it. The person's `rouge-environments` answers that name and runs nothing for
  an app that is not linked;
- an app that the person linked is given the folders of its environments,
  read and write: folders at or under `~/files`, listed in `rouge-link` in the
  app's data directory, for the install of the app that the file names. Each
  is opened through no link, beneath `~/files`, and mounted by that
  descriptor; one inside another listed one is left out. A folder is also left
  out, and the log says so, where the person's overrides or the command line say
  something of it, say no to a folder above it, or say no or read only for one
  below it, by whatever name (read as said, before the ceiling). A read-only said of a folder above a
  linked one does not narrow it: as everywhere in Flatpak, what is said of the
  narrower folder wins.

Dev mode is read from the account service's list
(`/run/rouge/accounts-list/<uid>.json`, root's). The link file is the
person's own: any program of theirs outside a sandbox can write it, and the
same program can answer "yes" to the question about `~/files`, which holds
every folder that the file can give. No app is shown the file.

## Kinds

| Kind | Value | Caps |
| --- | --- | --- |
| `shared` | `network`, `ipc` | `--share` |
| `socket` | a Flatpak socket name (`wayland`, `pulseaudio`, `session-bus`, ...) | `--socket` |
| `device` | a Flatpak device name (`dri`, `all`, `input`, `usb`, `kvm`, `shm`) | `--device` |
| `feature` | `devel`, `multiarch`, `bluetooth`, `canbus`, `per-app-dev-shm` | `--allow` |
| `filesystem` | a Flatpak filesystem entry with its mode (`~/files`, `~/Downloads:ro`) | `--filesystem` |
| `see`, `talk`, `own` | a D-Bus name | the session bus's names |
| `system-see`, `system-talk`, `system-own` | a D-Bus name | the system bus's names |
| `own-for` | an app's id and a D-Bus name (or `name.*`), in the image's ceiling only | the one app that may own that name on the session bus |
| `a11y-own` | a D-Bus name | names owned on the accessibility bus |
| `policy` | `SUBSYSTEM.KEY=VALUE` | `--add-policy` |
| `usb` | a USB query as Flatpak prints it (`vnd:1234+dev:5678`) | `--usb` (enumerable devices) |
| `portal` | an interface name of the desktop portal (`org.freedesktop.portal.FileChooser`) | which of `org.freedesktop.portal.Desktop`'s interfaces the app may call |
| `portal-service` | a portal's own bus name (`org.freedesktop.portal.Documents`, `org.freedesktop.portal.Flatpak`) | which other portal services the app may call |
| `run` | `devel`, `runtime` | `flatpak run --devel`; a runtime other than the app's own |
| `ask` | `files`, `notifications`, `reauthentication`, in the image's ceiling only, no `OPEN-ANY` | caps nothing: the person is asked about it at an app's first start |

How each is applied:

- Named permissions (`shared`, `socket`, `device`, `feature`): a name not
  in the ceiling is turned off, conditions and all.
- `filesystem`: an entry not in the ceiling is removed; an entry in it is
  capped to its mode (`:ro` stays read-only). Negated entries pass, since
  they only take away. The match is exact: a ceiling's `~/files` does not
  cover an app's `~/files/Music`, which is removed, and an app's `:create`
  on a `:rw` line becomes `:rw`. The user-dirs names (`xdg-desktop`,
  `xdg-documents`, `xdg-download`, `xdg-music`, `xdg-pictures`,
  `xdg-public-share`, `xdg-templates`, `xdg-videos`) are refused in a
  ceiling or a grant file: they resolve through `~/.config/user-dirs.dirs`,
  which any program of the person can point at `/` or the home. A
  folder is written as a literal `~/` path. `xdg-config`, `xdg-data` and
  `xdg-cache` are allowed but follow the environment
  (`XDG_CONFIG_HOME`, ...) of whoever runs `flatpak`.
- `filesystem`, under `xdg-run`: only the names of a short list, each with
  what is under it (T2403). The list is compiled into Flatpak, and today
  has three names:

  | Name | What is there |
  | --- | --- |
  | `rouge-apps` | the sockets of the [apps service](apps-service.md), which looks at who calls and refuses an app that is not to use it |
  | `rouge-media` | the socket of the [video and AAC decoder](../services/media/README.md), which looks at who calls and gives each app a share of its own |
  | `rouge-environments` | the socket of the [terminal sessions](../services/environments/README.md#sessions), which answers one app, the Terminal; beside it lie the folders that the environments write |

  Everything else there is given to no app: the sockets of other programs,
  the sound system's among them; `xdg-run/app`, where each app has a folder
  that only its own copies share, and a copy knows another by it (T661);
  and Flatpak's own `.flatpak` and `.dbus-proxy`. A line that names such a
  part is refused in a ceiling and in a grant file ("is, or leads to, a part
  of xdg-run that no app is given"), and so are the paths that lead there:
  `xdg-run` alone, `/run`, `/run/user` and `/var/run` with all below them.
  `OPEN-ANY` does not give them either.

  `xdg-run/rouge-x11`, where each start of an X11 app has its X server's
  socket and its connection to the compositor, is one of those parts: no
  line, grant or `OPEN-ANY` gives it, and an app has its own socket only, at
  `/tmp/.X11-unix/X0` ([x11-apps.md](x11-apps.md)).

  A name is added when a service of ours is to be reached by an app through
  its socket and checks for itself who calls. It is added in two places,
  `ceiling_run_names` in patch 0003 and `RUN_NAMES` in
  `os/tools/flatpak-ceiling-lint`, whose self-test compares them.

  A grant file that an image brings for an app of ours names one socket or
  folder inside such a folder, and with `:ro`: with the folder itself, or a
  right to write in it, the app could put a socket of its own in the
  service's place. The lint holds our own files to that
  (`flatpak-ceiling-lint grants os/files`); Flatpak does not.

  A service's folder outside it (`/run/<folder>`) can be listed as before.
  `host` and `host-root` still hold everything, under `/run/host/root`: a
  grant with one of them gives that app the whole machine's files, and these
  folders with them.
- `device`: an app that asks for `all` is given `dri` instead when the
  ceiling has `dri` and not `all` (D190: "all devices" becomes the
  graphics card). An explicit no to `dri` (`--nodevice=dri`, the
  person's override) stays no, and `dri`'s own conditions are kept, with
  `all`'s added to them.
- `dri` also gives the video decoder's files, where the computer has one
  that the image's device rules list in `/dev/rouge/video-decoder`
  (patch 0013, D442). The ceiling has no word of its own for it.
- `usb`: the match is exact, as for filesystems: a narrower query than a
  listed one is refused.
- D-Bus names: a name is capped to the highest level the ceiling lists
  for it (`own` above `talk` above `see`), and dropped when it lists
  none. A wildcard in the ceiling (`org.example.*`) covers every name
  under it, and an app's own wildcard entry only if it falls under one
  of the ceiling's. A policy (`[Policy ...]`) the ceiling does not give is
  removed, not left empty.
- The app's own names: Flatpak lets every app own its id and the names
  under it, and `org.mpris.MediaPlayer2.<id>` and the names under that,
  with no line anywhere. The patch keeps that, except when the id is, or
  is above or under, a name some other program answers on this OS: the
  portals (`org.freedesktop.portal.`, `org.freedesktop.impl.portal.`),
  `org.freedesktop.Flatpak`, `org.freedesktop.DBus`,
  `org.freedesktop.systemd1`, `org.freedesktop.login1`, `org.a11y.`, `org.freedesktop.a11y`,
  three of the sound system's (`org.pulseaudio.Server`,
  `org.pipewire.Telephony`, `org.freedesktop.ReserveDevice1.`), two that
  the desktop will answer (`org.freedesktop.secrets`, the password store,
  and `org.freedesktop.Notifications`), every name the ceiling lists as
  `see`, `talk`, `portal` or `portal-service`, and (patch 0007) every
  name with a service file in the image's `/usr/share/dbus-1/services`.
  Such an app owns neither its id nor `org.mpris.MediaPlayer2.<id>`
  unless an `own` line of the ceiling or of its grant file covers it. None
  of the 4,224 apps of Flathub's metadata read for the audit has such an id.
  - An app whose grant file cannot be read owns neither of the two until
    the file is repaired, and with a ceiling that is missing or cannot be
    read no app does: which names they protect is not known then.
  - The image's lint checks that each file in
    `/usr/share/dbus-1/services` has the name it declares. Test G3
    (`os/tests/bus-names-guest.py`) lists the names that programs of the
    image own in a real session and fails on one that an app could have
    by its id: add that name to `ceiling_reserved_names` in patch 0003.
- Which D-Bus service files an app exports (patch 0007) follows the names
  that it may own here, by the ceiling, its grant file, the rule above and
  the two below. This is settled when a build of the app is put in place: a
  grant given or withdrawn later counts from the app's next build, or
  from `flatpak install --reinstall` (tried; `flatpak update` with
  nothing new, `flatpak repair` and a start change nothing).
- Media players ([D408](../../decisions/D408-player-names-an-app-declares.md)):
  the line `own org.mpris.MediaPlayer2.*` lets an app own the player
  names its package declares outside its id, as 126 apps on Flathub do:
  one name (`org.mpris.MediaPlayer2.spotify`) or a family
  (`org.mpris.MediaPlayer2.firefox.*`). An app that asks for every
  player's name at once (`org.mpris.MediaPlayer2.*`; two apps do) gets
  none by it, whatever the ceiling or a grant file says: owning a name
  is also the right to call whoever holds it, so it would read and
  control every player. For the same reason an app that declares
  another player's name may call that player while it holds the name.
  Whoever shows a player shows the app behind it, from the name's
  process, never the name alone.
- A second name ([D414](../../decisions/D414-a-second-name-for-an-app.md)):
  a name outside the app's id and the names under it, which its package
  asks to own, is given in two cases. It **begins with the app's id**,
  capitals aside, and no lowercase letter follows the id in it
  (`org.libreoffice.LibreOfficeIpc0`, or a family such as
  `net.mullvad.mullvadbrowser.*`), unless it also begins so with the longer
  id of another installed app: then it is that app's. Or an **`own-for`
  line** of the image
  ties it to that app (`own-for org.bleachbit.BleachBit
  org.gnome.Bleachbit`); a line's family (`name.*`) covers the names
  under it. In both cases it is not given when it is, or is above or
  under, one of the names in "The app's own names" above, nor when it is
  the id of another installed app, lies under one, or is a family that
  covers one (the apps installed for this person, for the system and in
  the image; when they cannot be listed, no second name is given), nor
  when it is a name kept for the image's own apps (patch 0007) and the app
  is none of them.
  Nobody is given `org.freedesktop.secrets`, a sound card
  (`org.freedesktop.ReserveDevice1` and below), a family that covers
  one of those, all of KDE's names at once (`org.kde.*`) or every media
  player's (`org.mpris.MediaPlayer2.*`, or a family that covers it),
  whatever an `own` line, `OPEN-ANY` or a grant file says; an app whose
  id is one of them does not own it by its id either, and an `own-for`
  line that names one makes the file unreadable. The lines are the
  product's list too: a product image may carry them.
  What counts is what is asked in the end, the package and the person's
  changes together. Two apps may each have a line for one name: the one
  that starts first has it. An app that asks for `name.*` gets the bare
  `name` with it (the bus proxy's rule); a line `name.*` does not give
  an app that asks for the bare `name` alone.
- Portals: Flatpak's proxy normally lets every app call and receive
  signals from every `org.freedesktop.portal.*` name. With the patch, a
  `portal-service` line gives that one service (calls, and signals from
  objects under `/org/freedesktop/portal/`); `portal` lines give the
  desktop portal one interface at a time, calls and signals on its
  object `/org/freedesktop/portal/desktop` only, plus what every portal
  call needs once any is listed: `Properties.Get` and `GetAll` on that
  object, `Request.Close` on `/org/freedesktop/portal/desktop/request/*`,
  `Session.Close` on `.../session/*`, and the `Request.Response` and
  `Session.Closed` signals on the same objects. No portal rule at all
  when no ceiling was applied. Owning a portal's name needs an `own`
  line for it.
- `Properties.Get` and `GetAll` read every property of every portal
  interface on the desktop object, not only versions: which portals
  exist, whether a camera is present, the screen-cast source types and
  the like. The proxy cannot filter a call's arguments, so this is
  accepted as a read-only leak.
- `run devel` allows `flatpak run --devel`; `run runtime` allows
  `--runtime=` naming a runtime other than the app's own. Without them
  the start fails with "The permission ceiling does not allow ...".

`OPEN-ANY` as a value leaves a whole kind as broad as Flatpak makes it.
It is accepted only in the image's ceiling, never in a grant file, and
only for the TEST image (below). `portal OPEN-ANY` opens every interface
of the desktop portal and nothing else; `portal-service` takes no
`OPEN-ANY` (the proxy cannot say "every portal service but the
desktop's"), and the line makes the file unreadable.

Two kinds of block, marked by comment lines that Flatpak skips, are for
the lint: lines between `#open` and `#end` were asked again and are not
ruled; lines between `#yes` and `#end` are what the person is to be asked
about, given to every app all the same. Both are allowed on the TEST image
and refused on a product image. They are marks for the lint, nothing more: to
Flatpak they are comments, and every line in a block is in force like any
other. The TEST image has neither: no `#open` block since
[D451](../../decisions/D451-the-list-of-what-a-sandboxed-app-may-reach.md),
and no `#yes` block since it asks.

**A product image must ask.** Its ceiling has the lines `ask files`,
`ask notifications` and `ask reauthentication`, or the lint refuses it: without them our Flatpak asks
nobody, and an app that needs files starts without them. On any image the
lint refuses `ask files` beside a line that gives `~/files`, a part of it,
the home or `host`: that would be given before the answer.

The lint also refuses, on a product image, `socket session-bus` and
`socket system-bus` (the raw bus socket passes every name and portal
rule), and on any image `socket fallback-x11` without `socket x11`: an
app that does not ask for Wayland gets X11 through it, even in a
Wayland session, so it is X11. (Our Flatpak gives none under such a list
either: a list without `socket x11` takes `fallback-x11` away too.) On any
image it refuses
`socket inherit-wayland-socket`, and `socket OPEN-ANY` with it: this
socket is never given.

## What each image carries

- **TEST image**: `os/files/test-flatpak/ceiling`, installed by
  `os/elements/test/flatpak-ceiling.bst` (listed in
  `os/files/product-absent`). It follows D190: given are the network,
  Wayland, sound (the PulseAudio socket), the graphics card, a private
  `/dev/shm`, X11 from an X server of the app's own for each start (D196;
  [x11-apps.md](x11-apps.md)), the Documents and Flatpak portals, the file
  chooser and the network monitor, the Secret portal (D196: a secret of the app's own,
  `os/services/secrets/`), and two style files to read (below). Asked about:
  the person's files and notifications (`ask files`, `ask notifications`; the
  notification portal is every app's). By D451, the owner's full list: three
  session bus names (the app menu registrar, StatusNotifierWatcher,
  FileManager1) and the desktop portal's other interfaces (Settings and Trash
  among them), all but the game mode's. Not given: the older name for keeping
  the screen on, `org.freedesktop.ScreenSaver` (an app asks the portal's
  `Inhibit` instead; integrity G18), and `org.freedesktop.portal.GameMode`
  (ours starts by itself). Everything else is refused: the whole
  session and system buses, host commands (`org.freedesktop.Flatpak`),
  other programs' names and portal names, the raw PipeWire socket, the
  ssh and GnuPG agents, the shared keyring, `ipc`, 32-bit code,
  KVM, Bluetooth, raw USB, smart cards, `--devel` and other runtimes.
  The sound permission gives the sandbox the sound server's socket and no
  device files (patch 0010; ALSA programs go through the server by the
  runtime's default), and through it an app plays; the server
  loads no module for a program (`os/files/sound/`; T1740, G24). It records
  from the microphone only after the person's yes to that app: a rule beside
  the sound server ([os/files/microphone](../files/microphone/README.md);
  T2299, G39), in the TEST/dev image so far. The app gets a socket of its own
  for it, `pulse/apps`, where the image has one (patch 0010 too).
- **The two style files** (D235, T761, T1188), on the owner's word:
  `filesystem xdg-config/gtk-4.0/gtk.css:ro` and
  `filesystem xdg-config/gtk-3.0/gtk.css:ro`, in the ceiling and in the
  image's global override, so that every app has them (our own apps that
  get no folder, `no-folders.list`, have neither). The desktop writes them
  to raise GTK's text to the system's size. Never their folders:
  `gtk-3.0/bookmarks` holds the places saved in the file dialog. An app
  reads them at `$XDG_CONFIG_HOME/gtk-4.0/gtk.css`, in its own folder,
  where patch `0008` makes the folder around the file: without it Flatpak
  leaves the mount out of a new app and says nothing. In the person's
  settings, a link is not followed: the entry gives this file and no other.
  **A gtk.css that is a link, or in a linked folder, does not reach sandboxed
  apps**; the start says so. A link or a file that
  an app put where that folder or file goes is not followed: the entry is
  left out of its folder, and the start prints a line that says so. A file
  that does not exist is no error; one that is replaced reaches apps
  started after that. The stylesheet must hold its rules itself: a file it
  imports is not given. `flatpak run` finds the files through its own
  `XDG_CONFIG_HOME`, which the session gives to every process of the
  person's service manager (`50-rouge-session`); started without it, an app
  gets neither.
- **The standard folders** (D407, patch `0012`): an app that is given
  `~/files`, after the overrides and the ceiling, is also given the
  person's `user-dirs.dirs`, read only, at its own `XDG_CONFIG_HOME`, so
  that its Downloads, Documents and the others are the person's. Flatpak
  does this for apps with the whole home only. An app without `~/files`
  and without a folder given one by one is told nothing: what it saves to
  its own idea of Downloads is not in the person's folders. F26.
- **With single folders** (patches `0023` and `0026`) the app is given, at
  the same place, a `user-dirs.dirs` of ours in place of the person's. It
  says `$HOME/files/Videos` for Videos, and the same way for Documents,
  Downloads, Pictures, Music, Desktop and Projects. Templates and Public
  are off. A folder that the app was given is there. For one that it was
  not given, saving fails, as `~/files` around the given ones cannot be
  written. The text is the same for every such app, and nothing is read
  from the person's file. F26.
- **Product image**: no ceiling file yet, so no app is granted anything,
  and every start prints the "Nothing is granted" line. Its list is
  written (below) and goes in when what it needs is there.

## When the question fails: the way back

If the question does not come, or cannot be answered, an app that was never
asked about does not start. This one line, run by an administrator as root,
takes the question out on the running computer:

```
sed -e 's|^ask files$|filesystem ~/files|' -e '/^ask /d' /usr/share/rouge/flatpak/ceiling > /run/rouge-ceiling && mount --bind /run/rouge-ceiling /usr/share/rouge/flatpak/ceiling
```

- It counts from the next start of an app, with no new sign-in. Every app gets
  the person's folder and may notify, as on the TEST image before the question.
- It lasts until the computer starts again. Undone sooner by
  `umount /usr/share/rouge/flatpak/ceiling`.
- No answer is lost: once the image's own list is back, an app that was asked
  about is not asked again.
- The desktop reads the list once, when it starts. One that started while the
  question was out draws none until the person signs in again.

Integrity G38 runs this line.

## The product's list

`os/files/flatpak-ceiling/ceiling` holds it, written from the owner's
rulings, which its comments name. No element installs it. `os/tools/check-sources`
runs the lint over it as a product's (no `#open` or `#yes` line, both `ask`
lines), and holds it to the TEST list (`flatpak-ceiling-lint compare`): the
same lines, but for what the TEST list marks and the two `ask` lines. So a
line that a ruling adds to one is added to the other.

It goes into a product image only when all of this is true:

- **The X server is in the image.** `socket x11` is given only with
  `services/x11/x11.bst`; without it an app starts without X11.
- **Somebody can ask.** The image has `rouge-answers` and
  `rouge-permissions`, and the first dialog is switched on (T1733, T1734).
  With the `ask` lines and nobody to ask, an app that was never asked about
  does not start.
- **The microphone is shut until a yes** (T2299). `socket pulseaudio` gives
  the sound server's socket, through which an app records as well as plays,
  and D190 gives recording only on a yes. The rule that does this is the
  sound server's; no line here does.

What is not there yet costs a feature and opens nothing: no program of ours
answers the three bus names (T2300, T2301, T2302), several portals have no
backend (the front end does not offer them until a program answers), and the
trash portal refuses the person's folder (T783).

Left out, as no ruling gives them or what they wait for is not built: an
input device after a yes (D190, Q175),
smart cards (D196), printing, Bluetooth, raw USB, virtual machines, 32-bit
code.

## What the lint checks

`os/tools/flatpak-ceiling-lint` reads an image's ceiling with the same
rules (`self-test` runs its cases). In the lint job of `base.yml` it
reports each `OPEN-ANY`, `#open` and `#yes` line of the TEST image and
passes; on a product image any of them fails the run, and so does a missing
`ask` line. An absent file passes. Test F9 of `os/tests/accounts.py` puts a
strict ceiling in place in the TEST image and checks that each widening
measured in the audit is capped; on a Flatpak without the patch, each of
them escapes and F9 fails.

Test F16 checks what the file rules are for (T255): an app that asks for
every folder, in its manifest, by the person's override and on the command
line, cannot write a unit, a drop-in of the compositor's unit, an autostart
entry, a D-Bus service file or a PipeWire configuration where the session
reads them, nor a desktop entry in the person's own `applications` folder or
their list of default apps, which say who gets a link (D473). The same writes by the person succeed, and the service manager
and the bus are asked whether they know the files, so a place that they
stopped reading fails the test (PipeWire is not asked). The image's override
closes the manifest's way; the ceiling closes the two others.

## A screen or a camera through the portal

An app never opens PipeWire itself. For a picture of the screen, or for the
cameras, the portal's front end makes the connection, sets what it may see and
hands it to the app (T2057). **What the front end set for such a connection
stands, and nothing widens it later.**

- A connection for a picture sees that picture and what is needed to read it.
- A connection for the cameras sees the cameras while the person allows them to
  this app, in the portal's permission store, and what is needed to read one.
- The front end's own connections, and every other program's, are as
  WirePlumber has them.

The rule is WirePlumber's to keep, in every image: a setting and its script,
`os/files/sound/50-rouge-portal.conf` and `rouge-portal-connections.lua`, both
installed by `rouge/sound.bst`, whose build fails when one is there without the
other. The setting requires the script. So WirePlumber does not start without
it. G32 checks it in a signed-in person's session, for now with connections
stood in for: the image's front end offers apps neither a screen nor a camera
yet.

## Talking with another app, and its menu

**What `talk` for a name gives.** Every method call, on every object and
interface of the connection that holds the name, and the signals it
broadcasts. A menu on that connection can be read and pressed. There is no
`talk` for a menu alone, or for everything but the menu. `see` gives no call.
(Read in `flatpak-proxy.c` of xdg-dbus-proxy 0.1.9.)

**What the image's list does** (the TEST image's, and the same lines in the
product's):

- **Allows** `talk` for three names a session program answers:
  `com.canonical.AppMenu.Registrar`, `org.kde.StatusNotifierWatcher` and
  `org.freedesktop.FileManager1`. Every app may call whatever answers one, so
  no menu belongs on that connection.
- **Allows** `see` for one name, `com.rougeos.Menus`, the desktop's reader of
  menus (T2981): an app that declares it learns that the reader is there, and
  cannot call it. The reader asks the app for its menus.
- **Allows** `talk` for one name of our own, `com.rougeos.AppSettings` (T3107),
  which opens an app's own page in Settings. The desktop's service takes the app
  from the connection and never from its words, so an app opens its own page and
  no other.
- **Refuses** `talk` for every other name. It is dropped from what an app asks
  for, by its package, an override or the command line. So is the whole bus
  (`socket session-bus`).
- **Asks** nothing: no question to the person gives a name.
- A grant file could add a `talk` line. The image's one grant has none.

Names an app may `own` are ruled under [Kinds](#kinds).

**Our own apps** keep their menu on a second connection that takes no name,
ever. No `talk` line can point at it.

**The check** is integrity G36 (`os/tests/menu-reach-guest.py`), with
stand-ins for the apps and the desktop. Another sandboxed app reaches that
connection neither by a name nor by a number and hears no change of its menu,
the desktop does, and no sandboxed app takes the registrar's name.

**Left open** (T2367):

- Apps of other makers may keep a menu on a connection with a name, and a
  `talk` line for it would open the menu. Accepted for them
  ([Settled, 1](../../kit/docs/proposals/app-commands-on-the-desktop.md#settled)).
- That `talk` reaches the holder's menu was read, not tried on an image.
- A program outside every sandbox has the whole bus, menus included.

## The ceiling and the first dialog

The ceiling is the most that any app gets without a question. It is in the
image and the same for every app.

An app's first start opens one dialog (D143, D443; task T1733). It lists
what the app declares of the ceiling's `ask` lines. The person's answers are
kept by `rouge-answers` ([os/services/answers](../services/answers/README.md)),
for each person and app. Our Flatpak (patch `0014`) asks it at each start and
adds what the person allowed. `rouge-permissions`
([os/services/permissions](../services/permissions/README.md)) puts the
question, and the start waits for it.

**The question lies above everything,** full-screen windows too. It has the
keyboard at once only when the person's own press started the app. One that
comes by itself, or comes back after the desktop's program ended, gets the
keyboard when it is pressed. So a Return that the person was typing elsewhere
does not open an app by accident.

**The words of the first dialog, and what an app declares for them:**

| Word | The app's package has | A yes gives |
| --- | --- | --- |
| `files` | `host`, `host-root`, `home`, `/home` or `~/files`, to write | `filesystem ~/files`, to read and write |
| `folder:rw:NAME`, `folder:ro:NAME` | a folder of the person's ([below](#folders-one-by-one)) | that folder alone |
| `notifications` | `talk` or `own` for `org.freedesktop.Notifications` | nothing here: whoever shows notices reads the answer at each one |
| `reauthentication` | `talk` or `own` for `org.freedesktop.PolicyKit1` on the system bus | the right to ask polkit, and no more ([below](#whether-it-is-you)) |

Only the package counts, never an override or the command line. A yes to
something that the app does not declare gives nothing.

Another word, `microphone`, is kept with them and is no part of a start yet:
Flatpak does not send it. The person is asked about it alone, once the app
wants to record.

### Folders one by one

An app that names Downloads is asked about Downloads, and given Downloads
(T2882, patch `0023`).

- **What has a word:** `xdg-documents`, `xdg-download`, `xdg-pictures`,
  `xdg-music`, `xdg-videos`, `xdg-desktop` and folders below them, and the
  person's own, `~/files/NAME`. A standard folder written as a path is the
  same word. All of the person's folders to read is `folder:ro:user`.
  To write them all there is one word only, `files`.
- **Not asked and not given:** disks and other places outside the person's
  folders, `xdg-templates`, `xdg-public-share`, hidden folders, a name of more
  than 64 characters, with control or direction characters, or ending in
  `:ro`, `:rw` or `:create`.
- **One list of a build's folders** is asked and given: a folder inside
  another of the same or a higher level is left out; the order is Documents,
  Downloads, Projects, Pictures, Music, Videos, Desktop, then by name; the
  first eight count.
- **A yes to `files`** gives all of `~/files`, to read and write, to a build
  whose first start asks about folders: all of them, or a list. A build that
  names only disks or other places with no word gets nothing from it; the yes
  stays kept, and counts again for a later build that names a folder. A
  folder's yes gives what both it and the build name, at the lower level.
  A no to `files` takes away no folder.
- **The folder is opened** beneath `~/files` through no link, held, and mounted
  by that. One that is not there, or is a link, is not given and not made.
  Which folder a name means is the patch's table, never `user-dirs.dirs`.
- **The person's overrides** still take away: `--nofilesystem` for the folder,
  one above or one below it leaves it out; `:ro` there makes it read only.
  They count by their words; so it is for linked folders too (patch `0021`).
  One of a directory above the home counts by any name of that directory.
  They count for an app that is not installed yet too.
- **Around them** `~/files` is empty and cannot be written, but for what else
  the app has there.
- **`--persist` under `files`** is not mounted for an app that has a folder.
- **A linked folder** inside a folder that is given to be written is not
  mounted again, and neither is a folder inside a linked one.
- **Only where `~/files` was on offer** (the image's override for every app),
  and never in a sub-sandbox.

`os/tests/flatpak-folders.py` checks this against a built Flatpak.

### Whether it is you

An app, such as a password manager, can ask the computer whether the person
at the screen is who they say (D475, task T2530, patch `0018`). Its package
declares that it talks to polkit:

    [System Bus Policy]
    org.freedesktop.PolicyKit1=talk

- **The switch** starts on for every app, also one that nobody confirmed. An
  update that declares it for the first time asks again, with that line.
- **After a yes** the app's system bus proxy lets it call, on
  `/org/freedesktop/PolicyKit1/Authority` alone: `CheckAuthorization`,
  `CancelCheckAuthorization`, `EnumerateActions`, and the two calls that read
  properties. Registering an agent, listing or ending kept authorizations and
  everything else of polkit's is refused by the proxy.
- **The proxy cannot look at a call's arguments.** The app may name any
  action and any subject that polkit takes from an ordinary caller. An action
  that polkit allows without a password answers yes. For every other one the
  answer depends on who puts the password question, which is not built: it is
  to answer only the names of [the list](apps.md#asking-whether-it-is-you).
- **After a no** the app gets no name of polkit's. An app that declares
  nothing else on the system bus then has no system bus at all. A grant file
  or an override cannot give more than the ceiling: the lint refuses a
  ceiling that gives polkit beside this `ask` line.
- **An override** that takes the name away (`--system-no-talk-name`) also
  takes away what a yes gives.
- **A running app keeps what it started with.** The proxy's rules are made at
  the start and cannot be changed. A no or a yes in Settings counts from the
  app's next start, as for `files`.
- **The TEST image's ceiling has the line**, with the desktop whose first
  dialog knows the word: a dialog that does not leaves it out of its answer,
  and that is kept as a no.

**Without an `ask` line** Flatpak asks neither service, and an app starts as
if the patch were not there. A grant file with an `ask` line is refused, like
one with any other fault.

**An answer belongs to one install of an app.** Flatpak makes the app's
folder (`app/ID`) at the install, keeps it through updates, and takes it away
with the app. Its number and birth are kept with the answer. After a removal
and a new install the app is another one, and is asked about anew, also when
nobody told `rouge-answers` of the removal.

**When an app does not start,** `flatpak run` says why on standard error and
ends with a status of its own:

| Status | Why |
| --- | --- |
| 193 | the person closed the question of a first start |
| 194 | nobody can be asked now, or this start must not ask |
| 195 | the app was removed, updated or installed anew while its question stood |

An app that did start ends with its own status, whatever that is.

**A start that must not ask** has `ROUGE_START_WITHOUT_QUESTIONS=1` in the
environment of `flatpak run`: at sign-in, for a window that is brought back,
for an agent. It gets what the person said before, and an app they were never
asked about does not start. Only the value 1 counts. Whatever the value, the
variable reaches neither the app nor anything that the app starts. An app
that another program calls on the message bus is asked about, also while a
session comes back: somebody asked for it.

**A copy that a running app starts of itself,** by the `Spawn` call of
Flatpak's portal, is never asked about: it always starts, with what the app has.

- The portal says so with an option of `flatpak run` of its own,
  `--running-copy=INSTALL`. Besides it only `settings-page` passes it ([apps-service.md](apps-service.md), "Settings of our own apps"), with no install of that name, so that its sandbox is asked about nothing and given nothing that the person allowed.
- `INSTALL` is the install that the running app is from. Flatpak writes it at
  the app's start into the file that says who the app is (`/.flatpak-info`,
  `rouge-app-install`), which the portal reads and the app cannot write. A copy
  of a copy has it too.
- What was said about an install is for its own copies alone. When the app was
  removed meanwhile, also when it was installed anew, the copy starts without
  anything that is asked about.
- With the portal's flag for the newest build (`LATEST_VERSION`) it is no copy
  of what runs, but a start like any other: the person is asked what they were
  not yet. The portal passes `--newest-copy=INSTALL`, and when the app is of
  another install by then, the start ends with 195.
- An app cannot say it. The portal builds the command line itself: the app is
  the caller, as its sandbox names it, never an argument. What the caller
  writes (the command, its arguments, the environment, the options) comes as
  the value of an option that the portal names, after the app's name, or by a
  file, never as an option of its own. `RP6` tries it.
- A copy gets the answers that are kept for its install and nothing for what
  was never answered. No answer is saved.
- A program outside every sandbox can type the options, as it can start
  anything else as the person. An app that they were never asked about starts
  then without a question, and without anything that is asked about.

So the options and the variable can only give an app less, never more.

**When something fails, an app gets less, never more:**

- `rouge-answers` gone, slow or its file damaged: the app starts without what
  is asked about, and a line on standard error says so.
- `rouge-permissions` gone or silent for 10 seconds: an app that was never
  asked about ends with 194, another one starts with what it had.
- Root and the system's services have no answers: their apps start with the
  ceiling and the grant file alone.

`flatpak info --show-permissions` counts what the person who runs it has
allowed, and asks nobody.

The time that this adds to a start is held to a limit by test `RP7` of
`os/tests/accounts.py`.

## What an app would get, before it is installed

    flatpak remote-info --show-permissions SOURCE ID

prints what `flatpak info --show-permissions ID` prints once the app is
installed: its metadata, the overrides (the image's, then the person's),
the ceiling and the app's grant file, through the same function (patch
`0006`, task T782). The person's answers are not in it: before the install
there are none, and what they will be asked about is listed as refused. It reads the commit's metadata from the source, as
`remote-info` always does, and local files. Nothing of the app is
downloaded and nothing is written but Flatpak's own cache.

- **What is refused.** `--show-refused`, on both commands, prints in the
  same form what the app asks for and does not get, whether an override or
  the ceiling takes it; no output means that nothing is refused. An entry
  given in part is listed as it was asked: an app that asks for `all`
  devices and gets `dri` has `devices=all;` there, and a folder asked for
  writing and given read-only is listed. Environment variables and
  persistent folders are no permissions and are not listed.
- **The app's own names** are in neither list. An app owns its id, its
  player's name and the names under them without an entry, and many
  declare them all the same (Firefox its `org.mozilla.firefox.*`). Only
  an app whose id is another program's name (above) does not own them:
  there, what it declares of them is refused.
- **For an app with no grant**, the answer is what it gets before the
  person has answered anything. It is not the list of what they will be
  asked, nor of what they may give then.
- **When there is no answer** (an unknown app or source, a source that is
  down, a commit whose metadata was not read, as with `--cached`), the
  command fails with the reason and prints nothing on standard output. A
  ceiling that cannot be read gives nothing, as at a start, with the line
  above on standard error.
- **A caller names the installation**, with `--user` or `--system`. When
  two installations have a source of that name and neither is named, the
  command asks which: the question goes to standard output, and with
  nobody to answer it fails.
- **An installed app** is answered for the source's newest commit: what its
  update would get. Flatpak does not know the image's own apps.

A program calls `flatpak_get_permissions_with()` in Flatpak's library,
with the id from the app's ref, the metadata the library has already
read (`flatpak_remote_ref_get_metadata`, or
`flatpak_transaction_operation_get_metadata` at an install), and the words
the person said yes to for an app that is installed. It asks no service
itself. Test F13 of
`os/tests/accounts.py` compares the two answers for eleven apps, under four
sets of rules; four of them, with their real answers, are the examples in
`os/tests/flatpak-would-get/`.

## What the ceiling does not do

These are other pieces of D184's work, not done by the ceiling:

- whether a start waits for the person's answer, which is a patch of its
  own (`0014`, below);
- PipeWire's rules (what an app with the PipeWire socket may capture);
- a network for apps without the host's loopback;
- what the compositor offers an app, which is its own to say
  ([apps.md](apps.md#what-the-compositor-offers-an-app-in-a-sandbox));
- anything about the portals themselves: a listed portal answers as it
  does today, with or without asking the person.

And, inside Flatpak, what it leaves as Flatpak has it:

- `persistent` folders and environment variables (`--env`,
  `--unset-env`) are not capped;
- `--app-path`, `--usr-path`, `--runtime-commit`, `--commit` and
  `--parent-pid` are not capped;
- a condition (`if:`, `!has-...`) on an allowed name keeps its
  condition;
- `fallback-x11` is a separate name to Flatpak (the lint treats it as
  X11, above);
- values hold no space, so a path with a space cannot be listed;
  comments are not held to printable ASCII;
- the Documents portal's FUSE mount under `/run/flatpak/doc` and the
  forwarding of files (`--file-forwarding`, the `@@` arguments) are
  given whatever the `portal-service` lines say: the ceiling only decides
  whether the app may call the Documents portal on the bus. A forwarded
  file is given to read and write, and to read alone to an app whose package
  says it only shows files (patch 0025, D239);
- the accessibility bus's proxy keeps its built-in rules (the
  `org.a11y.atspi` calls every app makes); only `a11y-own` is capped;
- `run devel` allows `--devel`, and `--devel` relaxes the seccomp filter
  to allow ptrace whatever `feature devel` says;
- an app started with `--sandbox` or `--unshare=network` can ask the
  Flatpak portal to start itself again without them, up to the ceiling
  (the portal's `Spawn` starts it with `flatpak run`, which caps it to
  the ceiling and the app's grants, not to how it was first started);
- whether a start gets a scope is not the ceiling's: a patch of its own
  refuses a start that got none ([service.md](service.md), T686);
- starts that do not go through `flatpak run` and
  `flatpak_context_load_for_deploy` (`flatpak build`, for one) get no
  ceiling, and so no portal rules on their bus;
- the baseline sandbox every app gets with no permission at all. D190
  rules that what it shows about the machine is hidden; none of it is a
  permission, so none of it is the ceiling's to hide. Each needs work in
  how Flatpak builds the sandbox (a later patch) or elsewhere: the
  network card's address (`/sys/class/net` and netlink: a network
  namespace of the app's own, with the network work above), the
  machine's model and firmware (`/sys/class/dmi`, `/sys/firmware`: not
  binding them), the disks (`/sys/block`, `/proc/partitions`,
  `/sys/dev/block`: the same), the machine ID (`/etc/machine-id`, which
  Flatpak hands in on purpose: one made per app), and journal lines under
  any name (`/run/systemd/journal/socket`: not binding it, or a journal
  namespace per app).
