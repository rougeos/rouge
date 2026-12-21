# The Flatpak permission ceiling

Task T277; decision D184 ("start from block everything"). Our Flatpak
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
intersected with the ceiling and the app's grant file. Every start that
goes through `flatpak run` is capped, the Flatpak portal's sub-sandboxes
included (the portal starts them with `flatpak run`).

## The files

The image's ceiling is `/usr/share/rouge/flatpak/ceiling`, in the image
and read-only. An app's grant file is
`/var/lib/rouge/flatpak/grants/<app id>`: what the system has granted to
that one app beyond the ceiling. Both paths are compiled into Flatpak; no
environment variable or option moves them.

Both are read strictly, and a file that fails any rule makes the ceiling
grant **nothing** to the app being started (it still starts, with
Flatpak's baseline sandbox and no permission), and the start prints
`Nothing is granted to <app>: <path>: <reason>`:

- opened with `openat2` and `RESOLVE_NO_SYMLINKS`: no symlink anywhere in
  the path (the grant file also with `RESOLVE_BENEATH` under its folder);
- a regular file owned by root, with no group or other write bit; the
  grants folder likewise owned by root and not writable by others;
- at most 1 MiB;
- the first line is the header, exactly `rouge-flatpak-ceiling 1` for the
  ceiling and `rouge-flatpak-grant 1` for a grant file;
- the file ends with a newline and holds no NUL byte;
- every other line is empty, a comment starting with `#`, or exactly
  `KIND VALUE`: printable ASCII, one space, no space at either end;
- the kind is one of the list below and the value is valid for it.

A missing ceiling grants nothing. A missing grant file, or a missing
grants folder, is normal and adds nothing.

## Kinds

| Kind | Value | Caps |
| --- | --- | --- |
| `shared` | `network`, `ipc` | `--share` |
| `socket` | a Flatpak socket name (`wayland`, `pulseaudio`, `session-bus`, ...) | `--socket` |
| `device` | a Flatpak device name (`dri`, `all`, `input`, `usb`, `kvm`, `shm`) | `--device` |
| `feature` | `devel`, `multiarch`, `bluetooth`, `canbus`, `per-app-dev-shm` | `--allow` |
| `filesystem` | a Flatpak filesystem entry with its mode (`~/user`, `xdg-download:ro`) | `--filesystem` |
| `see`, `talk`, `own` | a D-Bus name | the session bus's names |
| `system-see`, `system-talk`, `system-own` | a D-Bus name | the system bus's names |
| `a11y-own` | a D-Bus name | names owned on the accessibility bus |
| `policy` | `SUBSYSTEM.KEY=VALUE` | `--add-policy` |
| `usb` | a USB query as Flatpak prints it (`vnd:1234+dev:5678`) | `--usb` (enumerable devices) |
| `portal` | a name under `org.freedesktop.portal.` | which portals the bus proxy lets the app call |
| `run` | `devel`, `runtime` | `flatpak run --devel`; a runtime other than the app's own |

How each is applied:

- Named permissions (`shared`, `socket`, `device`, `feature`): a name not
  in the ceiling is turned off, conditions and all.
- `filesystem`: an entry not in the ceiling is removed; an entry in it is
  capped to its mode (`:ro` stays read-only). Negated entries pass, since
  they only take away.
- D-Bus names: a name is capped to the highest level the ceiling lists
  for it (`own` above `talk` above `see`), and dropped when it lists
  none. Names compare as written: a wildcard such as `org.example.*` in
  the ceiling covers the app's own `org.example.*` entry, not
  `org.example.Thing`.
- `portal`: Flatpak's proxy normally lets every app call and receive
  signals from every `org.freedesktop.portal.*` name; with the patch it
  gets one rule per listed portal instead, and none when no ceiling was
  applied. Owning a portal's name needs an `own` line for it.
- `run devel` allows `flatpak run --devel`; `run runtime` allows
  `--runtime=` naming a runtime other than the app's own. Without them
  the start fails with "The permission ceiling does not allow ...".

`OPEN-ANY` as a value leaves a whole kind as broad as Flatpak makes it.
It is accepted only in the image's ceiling, never in a grant file, and
only for the TEST image (below).

## What each image carries

- **TEST image**: `os/files/test-flatpak/ceiling-<arch>`, installed by
  `os/elements/test/flatpak-ceiling.bst` (listed in
  `os/files/product-absent`). Until the owner rules on the audit's groups
  (D184), it keeps Flatpak's behaviour as closely as a list can: most
  kinds are `OPEN-ANY`, and the features are listed one by one.
- **Product image**: no ceiling file, so no app is granted anything.
  This changes when D184's rulings give a product list.

`os/tools/flatpak-ceiling-lint` reads an image's ceiling with the same
rules (`self-test` runs its cases). In the lint job of `base.yml` it
reports each `OPEN-ANY` line of the TEST image as "open, awaiting D184's
rulings" and passes; on a product image any `OPEN-ANY` line fails the
run, and an absent file passes. Test F9 of `os/tests/accounts.py` puts a
strict ceiling in place in the TEST image and checks that each widening
measured in the audit is capped; on a Flatpak without the patch, each of
them escapes and F9 fails.

## What the ceiling does not do

These are other pieces of D184's work, not done by the ceiling:

- the service behind the first-launch dialog (D143) that would write
  grant files;
- PipeWire's rules (what an app with the PipeWire socket may capture);
- a network for apps without the host's loopback;
- the compositor's security context for Wayland clients;
- anything about the portals themselves: a listed portal answers as it
  does today, with or without asking the person.

And, inside Flatpak, what it leaves as Flatpak has it:

- `persistent` folders and environment variables (`--env`,
  `--unset-env`) are not capped;
- `--app-path`, `--usr-path`, `--runtime-commit`, `--commit` and
  `--parent-pid` are not capped;
- a condition (`if:`, `!has-...`) on an allowed name keeps its
  condition;
- `fallback-x11` is a separate name: allowing it gives X11 when there is
  no Wayland socket;
- the names every app may own on its own (its own id and its
  sub-names, through the proxy) are Flatpak's and not listed;
- starts that do not go through `flatpak run` and
  `flatpak_context_load_for_deploy` (`flatpak build`, for one) get no
  ceiling, and so no portal rules on their bus;
- the baseline sandbox every app gets with no permission at all.
