# Making an app on the framework

For the apps' coordinator and anyone writing an app of ours (T244). Linux, from the repository's
root, with the set-up of [../README.md](../README.md) in place (`tools/yarn install` at the root; `yarn` here is [`tools/yarn`](../README.md#yarn)):

```sh
tools/yarn kit-react create apps/notes --id com.rougeos.Notes --name "Notes"   # a new app, from the template
tools/yarn install                                                  # adds it to the root's lock
cd apps/notes && yarn build                                         # its bundle, dist/app.mjs
yarn start                                                          # its window, as it ships
yarn dev                                                            # the same, with hot reload
python3 test/check.py                                                 # its check, in a headless session
```

`tools/yarn install` adds the app's entry to `yarn.lock`: commit it with the app. `yarn
start` and `yarn dev` need a display. The check needs a session
(`eval "$(../../kit/tests/lib/session.sh start 1)"` first, from the app's folder), and so do the
headless runs of agents. The rest of this page says what was made, where things go, how the app
runs on macOS and on our own OS, how the workflow checks it, and what is decided and what is
not.

## What `create` makes

`kit-react create FOLDER --id ID --name NAME` copies the template app, `apps/template`, and
changes only its names (`packages/cli/node/create.mjs`). For `--name "Hello Notes"`:

| File | What it is |
| --- | --- |
| `package.json` | The app's declaration, its `kit` section: `id` and `name` from the command, `hasWindow`, `minSize`, the window's first size (`size`) and its hidden title bar (`titleBar`). The scripts `build`, `start` and `dev`. |
| `icon.svg` | The app's icon: a plain placeholder, to be replaced by its own drawing. |
| `src/main.tsx` | Starts the app: a database, then `render(<AppWindow />)`. |
| `src/appWindow.tsx`, `src/useWindowSize.ts` | The window on the screen, and the controller that keeps the size the person gave it ([app-structure.md](app-structure.md), "A window that opens at the size it kept"). |
| `src/helloNotes.tsx` | The window, `HelloNotes`, in the three sections of [component-style.md](component-style.md): a field and Add, the notes, Remove. Its words are written localized, in place (`<Tr>`, `` t`…` ``; [component-style.md](component-style.md#text)). |
| `src/useNotes.ts` | Its controller ([app-structure.md](app-structure.md)): the live query, adding and removing. The only file that names the notes' table. |
| `src/helloNotes.canvas.tsx` | Three canvas entries in the app's own subgroup, `Apps/Hello Notes`: over a fixture, with no notes, and with two hundred notes from a fake of the controller (`<Fakes>`). |
| `src/app.css` | The Tailwind entry, with the design tokens. |
| `tsconfig.json` | Extends `kit/tsconfig.json`: `yarn tsc -p apps/notes` type-checks the app alone (kit's own type check covers every `apps/*/src` too). |
| `test/check.py` | Its behaviour check: started as `yarn start` starts it, it opens with its id and name, starts empty, adds by Return and by Add, removes the selected note. |

The name becomes the window's title and the canvas subgroup as written, the component's name in
PascalCase and its files' names in lower camel case. `create` refuses a folder that exists, a
folder that is neither in `apps/` nor inside `kit/` (below), an id that is not a Flatpak application id
(`declaration.mjs`), and a name that is not words of letters and digits or that the template's
code already uses (`Button`, `List`).

Ids of our apps are `com.rougeos.<Name>`; `kit-react build` warns about an id outside that namespace
(`APP_ID_NAMESPACE` in `declaration.mjs`). A start and a package say nothing about it.

The template is a real app, checked like the others: kit's type check covers it, the canvas
shows its entries in **Apps/Template**, and the behaviour part `template`
(`packages/cli/test/template.sh`) runs its check, then makes an app with `create`, builds it
as its `build` script says and runs that app's copy of the check. A change to the template
that breaks what `create` makes fails the workflow's run.

## Where an app lives

**Decided** (D203): our apps live in this repository, in a top-level `apps/` folder, the apps'
coordinator's part, one folder per app.

The repository has one Yarn workspace, at its root (T244, stage 2): its `package.json` lists kit's
packages and apps one by one, and every folder of `apps/` through the pattern `apps/*`; its one
`yarn.lock` pins them all, and the packages are installed in the root's `node_modules`,
where an app finds them by walking up from its own folder. So:

- `create` makes an app as `apps/<name>` (a folder directly in `apps/`), or inside `kit/` for the
  framework's own checks, and refuses any other place: elsewhere the packages are not found.
- After `create`, `tools/yarn install` at the root adds the app to the lock (`lock-check`, in `yarn test`,
  fails until it is). Nothing else at the root changes.
- Exact versions only (D567): another package of ours is `"workspace:*"`, one from outside its
  version (`yarn add` writes it so). `peerDependencies` that a package asks for are named beside it.
- Two apps made on two branches each add their own lines to the lock; when both merge, take
  either side of the conflict and run `tools/yarn install` again.
- The image builds from the same workspace (`os/elements/kit/`, the base system's; its resolver
  `os/files/kit-launcher/node-modules.mjs` links the workspace's packages).

## Writing it

- Components follow [component-style.md](component-style.md); the app's logic is in controller
  hooks, as [app-structure.md](app-structure.md) says; new code is read against
  [review-checklist.md](review-checklist.md). The template already does all of this, so a new
  app starts in line.
- Nothing an app writes names the renderer or a windowing protocol (spec 13, section 2).
- What the framework lacks is asked of it as a task in the `kit` area, not worked around in the
  app.

**Where it keeps its files.** `appFolders()` of `@rouge-kit/system` gives the app its own `data`,
`cache` and `temporary` folders ([its README](../packages/system/README.md#the-apps-own-folders)). An app
never puts such a path together from its id, and goes on with memory alone where there is no cache.
`yarn dev` gives a development app folders of its own, apart from the installed app's (the same README).

**What it starts.** Two kinds of program, and they get different folders:

- **A tool for the app's own work** (`git`, a converter, a helper of its own) is part of that work: started
  with Node's `child_process`, it inherits the app's folders.
- **Another app** is never started that way: it would write its files into this app's folders. It is
  opened through the framework or the service manager, which give it the session's own.

## Running it

**On Linux** (the workflow's container, the remote machine, a build machine): `yarn start` and
`yarn dev`, with a display; headless in a session from `tests/lib/session.sh`, with the
inspect interface (`docs/canvas-control.md`, `tests/lib/kitapp.py`).

**On macOS**, two ways today, both from the canvas's toolchain (`kit/apps/canvas/dev/mac-env.sh`
keeps it under the main checkout's `build/kit-mac/`):

- **The canvas** (`kit/apps/canvas/dev/open-mac`) shows every entry under `kit/` and `apps/`, the
  app's under `Apps/<name>`, with hot reload; a design round's focused canvas
  (`kit/apps/canvas/dev/focus-mac`) finds an app's entries there too. This is where screens are designed and reviewed.
- **The app's own window**: there is no generic opener yet. The Tasks app's
  `tools/tasks/dev/open-mac` is the pattern (the canvas's `build-mac`, then the app's bundle, then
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
  /usr/bin/kit-react start --app <folder>`: the window's size and title bar come from the app's `package.json`. The bundle must
  be built from the commit the image's framework was built from
  (`/usr/lib/rouge/kit/source-commit`): the bundle and the native module speak one protocol,
  which has no version yet. Not tried with an app made by `create`.

## Languages

An app's text is written as messages (`<Tr>` and `t`; [component-style.md](component-style.md),
"Text"). Its translations are `locales/<language>.json` beside its `package.json`, one file a
language and none for English, and `kit-react intl`, run in the app's folder, looks after them:

```sh
node ../../kit/packages/cli/node/cli.mjs intl add de          # a new file, every text to do
node ../../kit/packages/cli/node/cli.mjs intl todo de --json  # what is left, with places and notes
node ../../kit/packages/cli/node/cli.mjs intl extract         # after the code changed
node ../../kit/packages/cli/node/cli.mjs intl check           # broken: exit 1
```

`extract` prints a line a file, `check` a line a problem and one a language:

```
de.json: 3 new, 1 changed (kept, stale), 0 removed, 19 kept
de  value  J2eKUI7C  src/x.tsx:4  {$name} is in the English and not in the translation
de: 23 messages, 1 broken, 0 missing, 0 stale, 22 draft
```

**Filling a file.** An entry holds the English (`source`), where it is, a `state` and the
`translation`, which `extract` leaves empty with a slot for each plural form the language has:

```json
"TQ-bAXky": {
  "source": { "match": ["count"], "one": "{$count} item", "other": "{$count} items" },
  "where": ["src/files.tsx:90"],
  "state": "draft",
  "translation": { "match": ["count"], "one": "{$count} Objekt", "other": "{$count} Objekte" }
}
```

- A slot is one line with the same `{$value}` and `{#tag}…{/tag}` as its English. A translation
  that needs another shape is a whole MessageFormat 2 message, a string that starts with `.input`.
- Set `state` to `draft` for what an agent or a machine wrote, `translated` once a person has read it.
- Where a draft is a guess, say why in `"unsure"` beside the translation: the person who reads the file
  looks there first. `extract` keeps it until the English changes.
- Korean: a particle after a name (을/를, 이/가) cannot follow the value. Write the sentence so that
  it needs none.
- A changed English text keeps the old translation as `stale`, with the old English in `previous`.
  It is followed within one file, when the two texts are alike; a text moved to another file keeps its
  entry, and one moved and changed at once starts anew. Read it and set the state again.

**Shipping it.** `"languages": ["en", "de", "ko"]` in `kit` says what the app ships in:

- A person sees their own language (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`) only when it is
  one of these. An app that declares none is in English.
- `KIT_LANG=ko` starts the app in any language there is a file for, declared or not, to try a draft.
- `kit-react build` fails on a broken file, and on a text that is missing or stale in a declared
  language. It writes `dist/app.locales/<language>.json`, the app's and the framework's
  translations in one file, which goes where the bundle goes.
- `kit-react dev` shows English.

## Packaging it

An installed app is a Flatpak on the framework's shared extension (D402, D406). `kit-react package`
writes the folder that Flatpak is made from. Run it in the app's folder, on Linux or macOS:

```sh
yarn kit-react package --framework framework.json --arch x86_64 --out ../../build/package/notes
```

- **It builds the bundle itself**, writes the folder and checks it. The folder must not exist yet.
- **`--framework`** names the file the base system writes beside the framework's extension: the
  extension's name, branch and paths. An app never names them.
- **`--arch`** is always given: `x86_64` or `aarch64`. Only the file `metadata` depends on it.
- **Nothing is installed, signed or sent**, and no key is read. The base system makes the package
  from the folder (T245).
- The same input gives the same bytes.

Everything comes from the app's `package.json`. Beside what the app has already (`id`, `name`,
`opens`), its `kit` section needs three fields:

| Field | What it is |
| --- | --- |
| `summary` | One line that says what the app does: `"Browse folders in Home"`. |
| `description` | A few sentences about the app, on one line: the text of its page in a store. |
| `icon` | The app's icon, one square SVG drawing in its folder: `"icon.svg"`. For one of our own apps it is a copy of its drawing in [design/app-icons/](../design/app-icons.md), where it is changed. |

An app with a compiled program of its own (`kit.helper`) gives two more options: [app-helper.md](app-helper.md).

What the folder holds is in the proposal's
[section 4](proposals/app-skeleton.md#what-the-packaging-step-hands-over-agreed-and-built-2026-12-23-t656).

### Why the app wants the microphone or the camera

An app that records or films says so, and why, in its `kit` section (D204, D450):

```json
"permissions": {
  "microphone": { "reason": "To record voice messages" },
  "camera": { "reason": "To scan a page into a note" }
}
```

The package's `metadata` then has a group of ours, which other systems pass over:

```ini
[X-Sandbox-Permissions]
microphone=To record voice messages
microphone[de]=Für Sprachnachrichten
camera=To scan a page into a note
camera[de]=Um eine Seite als Notiz zu erfassen
```

- **The names** are `microphone`, `camera`, `files`, `notifications` and `location`. The first two also say that
  the app records or films. The other three are a reason only.
- **A reason** is one line of at most 120 characters. The one in `package.json` is the English, and is what the
  line without a language holds: write it in English.
- **It is translated as the app's other texts are** ("Languages", above): `intl extract` puts it in each
  `locales/<language>.json` under the id `kit.permissions.<name>.reason`, `intl check` counts it, and the build
  fails while a shipped language lacks it or it is stale. A translation is held to the same rules as the English.
- **A language the package can name** is one of `de`, `es`, `fr`, `it`, `ko`, `pt-BR`, `zh-Hans` and `zh-Hant`. An
  app with a permission that ships in another is refused until the language has its row (`KEY_LANGUAGES`,
  `packages/cli/node/package.mjs`).
- **It grants nothing, and protects nobody.** The words only decide what the person is asked. The package asks
  Flatpak for its window and the graphics card as before (D184), for the network only with `usesNetwork` and for sound
  only with `playsSound` (below), so a
  packaged app with `microphone` alone has no sound and cannot record, and one with `camera` reaches no camera. Which of Flatpak's permissions an app of ours
  gets is the owner's ruling, one at a time; an app that needs one asks in a task of area `kit`. The same holds for
  `files`, `notifications` and `location`: their reason is written although the package asks Flatpak for none of them.
- **An app in the image** may declare them; nothing is written from it.

### An app that uses the network

An app that loads a page, calls a server or reaches another device says so in its `kit` section:

```json
"usesNetwork": true
```

- **Declare it when the app itself makes a connection:** a web view of a page from the network, `fetch`, a socket, a
  server it listens with. What the system does for an app, over its own services, does not need it.
- **The package then asks its sandbox for the network** (`shared=network`), and nobody is asked (D190). It is not one
  of `permissions`. It lets the app use the network, not change the system's network settings.
- **Without it the packaged app has no network:** it sees only a loopback interface of its own, so every name lookup
  and connection to anything else fails, and a web view cannot load a page from the network.
- **You will not see that in `kit-react dev` or `start`:** they run the app outside any sandbox, with the person's
  network. Only a package shows it.
- **An app in the image** may declare it; `service-files` writes nothing from it.
- A value that is not `true` or `false` is refused by name.

### An app that plays sound

An app that plays sound says so in its `kit` section (a video is shown with `useVideo` and `<Video>`,
[video.md](video.md)):

```json
"playsSound": true
```

- **The package then asks its sandbox for the sound server's socket** (`sockets=pulseaudio`), and playing needs
  no question (D190). Without it the packaged app is silent.
- **The same socket carries recording.** The rule that keeps the microphone shut until the person says yes is
  so far in the TEST and dev images only ([os/files/microphone](../../os/files/microphone/README.md)).
- **An app in the image** may declare it; nothing is written from it.

### An app that installs apps

Software asks the service that installs apps. An app of ours that does so says it in its `kit` section:

```json
"usesAppsService": true
```

- **The package then asks its sandbox for one thing more:** that service's socket, to read
  (`filesystems=xdg-run/rouge-apps/apps:ro`). Nothing else, and no other folder: the field takes no path.
- **The field asks, and the image decides.** It gives nothing by itself: the image says which app the service
  answers. An app that declares it and has no grant starts as it would without it.
- **Only our own apps** (an id under `com.rougeos`) with a window may declare it. A trial build (below) drops it.
- **An app in the image** may declare it; `service-files` writes nothing from it.

### Terminal and the environments' sessions

Terminal opens and attaches to sessions in the development environments
([the calls](../packages/system/README.md#a-session-and-the-first-download),
[the stream](../packages/system/README.md#a-call-that-becomes-a-stream)). It says so in its `kit`
section:

```json
"usesEnvironmentSessions": true
```

- **The package then asks its sandbox for one socket,** to read
  (`filesystems=xdg-run/rouge-environments/sessions.sock:ro`): the file, not its folder.
- **It does not see the service's other file,** which tells of changes: read the list again when the
  window becomes active ([development environments](../packages/system/README.md#what-there-is)).
- **The field asks, and the image decides,** as above: the service answers the image's own Terminal alone.
- **Only `com.rougeos.Terminal`** may declare it, with a window. A trial build drops it.

**A trial build needs another id.** On Rouge, an app under `com.rougeos` starts only from the image itself
(T527). So a package of one of our apps that you install in an account, to try it, is made with `--id` and an
id outside our namespace:

```sh
yarn kit-react package --framework framework.json --arch x86_64 --out ../../build/package/notes-trial --id org.example.NotesTrial
```

- **What follows the id:** the Flatpak's name, the name on the session bus, the window's id, the desktop entry,
  the icon, and the app's folders. So the trial shares no data with the real app, and both can be open.
- **Its name gets "(Trial)" after it**, in the entry and in the window's own name, so that the two are told apart
  in a list of apps.
- **What does not follow:** any id or folder that the app's own code spells out. An app that takes its folders
  from `appFolders()` spells none out.
- **When it is not needed:** `kit-react dev` and `kit-react start` run the app without a Flatpak, and the
  rule is about Flatpaks. The package we ship is made without `--id`.
- An id under `com.rougeos` is refused, `com.rougeos.Notes.Devel` too. The app's `package.json` is not changed.

**What is refused**, each with one line that says why:

- no id, name, summary, description, icon or license, or an icon that is not there, not an SVG
  or not square;
- an id of ours that has not exactly three parts, `com.rougeos.<Name>`. Flatpak lets an installed app
  take a bus name that begins with its own id, so a longer id could lose its name to another app. A
  name such as `com.rougeos.Notes.Devel` still starts with `kit-react start`; it cannot be packaged.
  Another author's longer id can (`io.github.someone.App`);
- a field of `kit` that is not one, such as a misspelled word;
- a permission that has not one of the five names, has no reason, or a reason that is empty, over 120
  characters, holds a line break, another control character or one that overrides the direction of text, and a
  shipped language that the package cannot name (above);
- a piece of the desktop (`hasWindow` false): it ships in the image;
- `usesAppsService` for an app without a window, or with an id outside `com.rougeos`;
- `usesEnvironmentSessions` for an app without a window, or any but `com.rougeos.Terminal`;
- a broken translation in `locales/`, or one missing or out of date in a language the app declares
  ("Languages", above).

**Not there yet for an installed app:**

- A click on its icon while it is open reaches the open app, as an activate (T661). On the image this is
  still to be tried, and the window coming to the front waits for T511.
- It always starts with its window, even one that declares `runsWithoutWindow`.
- It carries no version that a store can show: that comes with publishing.

## Checked in the workflow

A push that changes `apps/`, the root's `package.json` or its lock starts kit's workflow
([ci.md](ci.md)). What it checks of an app:

- **Type check**: every `apps/*/src`, in kit's type check (`kit/tsconfig.json`).
- **Clean install**: the conformance check `clean-install` installs the workspace from the lock
  (`yarn install --immutable`) in a copy, creates an app under `apps/` there, installs it (`yarn install`, which must
  add exactly its own entry to the lock), and loads every canvas entry of `kit/` and `apps/`.
- **Behaviour**: its check as a part of `kit/packages/components/test/behaviour.sh`: a file of
  its own in `kit/packages/components/test/parts/` that builds it and runs `test/check.py`, as the
  part `template` does for an app it creates in `apps/`, and declares its shard, the shortest
  ([ci.md](ci.md), "The behaviour shards"). A part in no shard fails the run.
- **Unit tests**, when it has some: a `test` script in its `package.json`; `tools/yarn test` at the root
  runs every workspace's.
- **Pictures**: `kit/packages/components/test/snapshots.sh` takes pictures of named folders only
  (the prototypes, Tasks, the code examples); an app's entries are added there when it wants
  pictures in every run.

A behaviour check written in JavaScript (`@rouge-kit/testing`, the proposal's section 3) does not
exist: checks are Python over `kit/tests/lib`, as the template's.

## What is decided, and what is not

**Decided:**

- D203: our apps in this repository, in `apps/`; installed apps share one framework Flatpak
  that we deliver and sign; the desktop's pieces, Settings and Files ship in the OS image, in TSX
  with Node in the image for now, Rust later.
- D402, D406: the framework is one extension over the stock Freedesktop Platform, and our apps are
  served in Flatpak's native format from our own source.
- D204: an app may give a reason for each permission it asks for, and the first-launch dialog
  shows it.

**Open:**

- **The app store's delivery** (Q212): with the installer, updating on its own, and how a
  person is kept from being stuck without it. Waits on the base system (T288).
- **The framework's extension** (T245, the base system's): its final name, and who holds the keys.
  Its form and source are decided (D402, D406).

**Missing**, nothing of it built:

- Installing a packaged app: the base system's part (T245). Until then apps run unsandboxed from
  the image's framework on the dev image (D203).
- A word for any of Flatpak's permissions beyond the window and the graphics card (D184). A reason can be given
  ("Why the app wants the microphone or the camera", above), but grants nothing.
- An app's data folder: the template keeps its notes in memory and starts empty each time.
- A generic opener for an app's window on macOS, and a way to put an app on a running dev image
  without building the image (`--vm`, `--sandboxed` in the proposal).
- The framework's interface version (the proposal's section 5).
- The proposal's `check`, `test` and `canvas` commands, and `@rouge-kit/testing`. Today:
  `kit-react` (`create`, `build`, `start`, `dev`, `package`) and the scripts above.

The proposal with its measurements and options is
[proposals/app-skeleton.md](proposals/app-skeleton.md).
