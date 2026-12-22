# Making an app on the framework

For the apps' coordinator and anyone writing an app of ours (T244). Linux, from `kit/`, with the
set-up of [../README.md](../README.md) in place:

```sh
npx kit-react create apps/notes --id io.rouge.Notes --name "Notes"   # a new app, from the template
cd apps/notes && npm run build                                        # its bundle, dist/app.mjs
npm start                                                             # its window, as it ships
npm run dev                                                           # the same, with hot reload
python3 test/check.py                                                 # its check, in a headless session
```

`npm start` and `npm run dev` need a display. The check needs a session
(`eval "$(../../tests/lib/session.sh start 1)"` first, from the app's folder), and so do the
headless runs of agents. The rest of this page says what was made, where things go, how the app
runs on macOS and on our own OS, how the workflow checks it, and what is decided and what is
not.

## What `create` makes

`kit-react create FOLDER --id ID --name NAME` copies the template app, `apps/template`, and
changes only its names (`packages/cli/node/create.mjs`). For `--name "Hello Notes"`:

| File | What it is |
| --- | --- |
| `package.json` | The app's declaration, its `kit` section: `id` and `name` from the command, `hasWindow`, `minSize`. The scripts `build`, `start` and `dev`, with the window's size and its hidden title bar. |
| `src/main.tsx` | Starts the app: a database, then `render(<HelloNotes isAppWindow testID="helloNotes" />)`. |
| `src/helloNotes.tsx` | The window, `HelloNotes`, in the three sections of [component-style.md](component-style.md): a field and Add, the notes, Remove. Its words are written localized, in place (`<Tr>`, `` t`…` ``; [component-style.md](component-style.md#text)). |
| `src/useNotes.ts` | Its controller ([app-structure.md](app-structure.md)): the live query, adding and removing. The only file that names the database. |
| `src/helloNotes.canvas.tsx` | Three canvas entries in the app's own subgroup, `Apps/Hello Notes`: over a fixture, with no notes, and with two hundred notes from a fake of the controller (`<Fakes>`). |
| `src/app.css` | The Tailwind entry, with the design tokens. |
| `tsconfig.json` | Extends `kit/tsconfig.json`: `npx tsc -p apps/notes` type-checks the app alone. |
| `test/check.py` | Its behaviour check: started as `npm start` starts it, it opens with its id and name, starts empty, adds by Return and by Add, removes the selected note. |

The name becomes the window's title and the canvas subgroup as written, the component's name in
PascalCase and its files' names in lower camel case. `create` refuses a folder that exists, a
folder outside `kit/` (below), an id that is not a Flatpak application id
(`declaration.mjs`), and a name that is not words of letters and digits or that the template's
code already uses (`Button`, `List`).

Ids of our apps are `io.rouge.<Name>`; the build warns about an id outside that namespace
(`APP_ID_NAMESPACE` in `declaration.mjs`).

The template is a real app, checked like the others: kit's type check covers it, the canvas
shows its entries in **Apps/Template**, and the behaviour part `template`
(`packages/cli/test/template.sh`) runs its check, then makes an app with `create`, builds it
with its own `npm run build` and runs that app's copy of the check. A change to the template
that breaks what `create` makes fails the workflow's run.

## Where an app lives

**Decided** (D203): our apps live in this repository, in a top-level `apps/` folder, the apps'
coordinator's part.

**For now**, an app is made inside `kit/`, in `kit/apps/<name>`: that is where the framework's
packages are installed, and an app finds them by walking up from its own folder. `create`
refuses any other place. The top-level `apps/` folder works once the repository has one npm
workspace at its root (the proposal's section 1, option (i)). That move is a later stage of
T244, scheduled by the desktop's coordinator with the base system's. What it touches:

- A `package.json` at the repository's root listing `kit/packages/*`, `kit/apps/*` and `apps/*`
  as workspaces, and the one `package-lock.json` there; `kit/package-lock.json` goes.
- `kit/tests/tools/lock-check.mjs`, which reads kit's lock file.
- `.github/workflows/kit.yml`: its install step (run in `kit/`), the lock file in its list of
  what changes between architectures, and its paths, so that a push to `apps/` starts a run.
- The macOS scripts that stamp the lock file: `kit/apps/canvas/dev/build-mac` and
  `kit/apps/tasks/dev/open-mac`; the Linux VM's `kit/apps/canvas/dev/guest-build.sh`.
- The image: `os/elements/kit/tools/npm-packages.bst` (the packages at the versions of kit's lock
  file), and `os/elements/kit/play.bst` and `kit/launcher.bst` where they build apps by their
  `kit/apps/...` paths.
- `kit/tsconfig.json` (its list of folders), and `create.mjs` (its rule that an app is inside
  `kit/`, and the paths it rewrites).
- For the Tasks app's own move to `apps/tasks`: the `tasks` part's path in
  `kit/tests/ci/suite.sh`, its pictures in `kit/packages/components/test/snapshots.sh`, its
  fixture's path in `kit.yml` and `play.bst`, and its test scripts' paths to `kit/tests/lib`.

## Writing it

- Components follow [component-style.md](component-style.md); the app's logic is in controller
  hooks, as [app-structure.md](app-structure.md) says; new code is read against
  [review-checklist.md](review-checklist.md). The template already does all of this, so a new
  app starts in line.
- Nothing an app writes names the renderer or a windowing protocol (spec 13, section 2).
- What the framework lacks is asked of it as a task in the `kit` area, not worked around in the
  app.

## Running it

**On Linux** (the workflow's container, the remote machine, a build machine): `npm start` and
`npm run dev`, with a display; headless in a session from `tests/lib/session.sh`, with the
inspect interface (`docs/canvas-control.md`, `tests/lib/kitapp.py`).

**On macOS**, two ways today, both from the canvas's toolchain (`kit/apps/canvas/dev/mac-env.sh`
keeps it under the main checkout's `build/kit-mac/`):

- **The canvas** (`kit/apps/canvas/dev/open-mac`) shows every entry under `kit/`, the app's under
  `Apps/<name>`, with hot reload. This is where screens are designed and reviewed.
- **The app's own window**: there is no generic opener yet. The Tasks app's
  `apps/tasks/dev/open-mac` is the pattern (the canvas's `build-mac`, then the app's bundle, then
  `kit-react start` with the Mac environment and the app's inspect socket); an app copies it into its own
  `dev/` until a generic `open-mac <folder>` exists (missing, below). Not tried with an app made
  by `create`.

**On our own OS, under our compositor** (the dev image): the image carries the framework
(`/usr/bin/kit-react`, `/usr/lib/rouge/kit`, D203: TSX with Node in the image for now).

- **As part of the image**: the play set (`os/elements/kit/play.bst`, T299) builds and installs
  apps of ours under `/usr/lib/rouge/apps/<name>` (`package.json` and `dist/app.mjs`), and
  `os/files/kit-play/apps.list` makes them openable from the development strip. Adding an app
  there is a change under `os/`, which the base system's coordinator lands.
- **By hand, while developing**: copy the app's `package.json` and `dist/app.mjs` to the
  machine, then, as root, `systemd-run -M dev@ --user --collect --slice=app.slice
  /usr/bin/kit-react start --app <folder> --size 480x560 --title-bar hidden`. The bundle must
  be built from the commit the image's framework was built from
  (`/usr/lib/rouge/kit/source-commit`): the bundle and the native module speak one protocol,
  which has no version yet. Not tried with an app made by `create`.

## Checked in the workflow

An app under `kit/apps` is checked by kit's workflow ([ci.md](ci.md)) once it is wired in:

- **Type check**: its `src` folder in `kit/tsconfig.json`'s list.
- **Behaviour**: its check as a part of `packages/components/test/behaviour.sh`: a file of its
  own in `packages/components/test/parts/` that builds it and runs `test/check.py`, as the part
  `template` does, and declares its shard, the shortest ([ci.md](ci.md), "The behaviour
  shards"). A part in no shard fails the run.
- **Unit tests**, when it has some: a `test` script and the folder in `kit/package.json`'s
  workspaces, which changes the lock file (install on Linux, commit the lock file).
- **Pictures**: `packages/components/test/snapshots.sh` takes pictures of named folders only
  (the prototypes, Tasks, the code examples); an app's entries are added there when it wants
  pictures in every run.

A behaviour check written in JavaScript (`@rouge-kit/testing`, the proposal's section 3) does not
exist: checks are Python over `kit/tests/lib`, as the template's.

## What is decided, and what is not

**Decided:**

- D203: our apps in this repository, in `apps/`; installed apps share one framework Flatpak
  that we deliver and sign; the desktop's pieces, Settings and Files ship in the OS image, in TSX
  with Node in the image for now, Rust later.
- D204: an app may give a reason for each permission it asks for, and the first-launch dialog
  shows it.

**Open:**

- **The app store's delivery** (Q212): with the installer, updating on its own, and how a
  person is kept from being stuck without it. Waits on the base system (T288).
- **The framework Flatpak** (T245, the base system's): its form (a whole runtime of ours, or an
  extension over the stock platform), name, remote and signing.

**Missing**, nothing of it built:

- Packaging: an app as a Flatpak on the framework Flatpak (`kit-app package` in the proposal),
  with its desktop file, metainfo and icons; and the image's elements for the apps that ship in
  it. Until then apps run unsandboxed from the image's framework on the dev image (D203).
- The rest of the declaration: an icon, a version, the windows and the permissions with their
  reasons (D204). Today it holds `id`, `name`, `hasWindow`, `hasSurfaces` and `minSize`.
- An app's data folder: the template keeps its notes in memory and starts empty each time.
- A generic opener for an app's window on macOS, and a way to put an app on a running dev image
  without building the image (`--vm`, `--sandboxed` in the proposal).
- The framework's interface version (the proposal's section 5).
- The one command for apps, `kit-app` (`dev`, `build`, `check`, `test`, `canvas`, `package`),
  and `@rouge-kit/testing`. Today: `kit-react` (`create`, `build`, `start`, `dev`) and the
  scripts above.

The proposal with its measurements and options is
[proposals/app-skeleton.md](proposals/app-skeleton.md).
