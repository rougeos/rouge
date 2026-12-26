# An app on the framework: where it lives, how it is made, run, checked and packaged (T244)

**State: partly built** (T244; decided in D203 and D204). Making, running, checking and packaging an
app are built: [making-an-app.md](../making-an-app.md). The shared framework Flatpak and its signed
source are T245's.

A proposal for the desktop's coordinator, written 2026-12-19 before any code, so that the apps'
coordinator has a written path on its first day. Spec 13 listed "packaging
an app (a Node app as a Flatpak, spec 03)" as not designed; this was that design's first draft,
with the rest of what an app needs around it.

**The owner's answers (2026-12-21), recorded in [D203](../../../decisions/D203-how-our-apps-are-built-and-delivered.md)
and [D204](../../../decisions/D204-an-app-may-give-a-reason-for-each-permission.md):** our apps live in
this repository, in a top-level `apps` folder; installed apps share one framework Flatpak that we
deliver and sign; the desktop's pieces, Settings and Files ship in the OS image, written in TSX for
now with Node in the image and moved to Rust later; the first-launch dialog shows an app's reason
for a permission when the app gives one. **Still open:** the app store (Q212: perhaps one of the Flatpaks
shipped with the installer and installed after the OS, updating on its own, and how a person is
kept from being stuck without it; it waits on the base system). Each question in section 7 carries its answer. The rest of this document
is the proposal as it was put, not rewritten.

How a line was checked: **measured** means read from a file or a run, with where; **read** means
read in our code, our specs, freedesktop-sdk's elements at our pin or Flatpak's documentation or
source (each named); **assumed** means believed and not checked, and says what would check it.
Section 4 ends with what is verified and what is assumed about Flatpak.

The standing rules hold in every example: nothing a developer writes names the renderer (spec 13,
section 2), components follow `kit/docs/component-style.md` (D94), and names a developer writes
are in American spelling.

## 0. What an app is today

Read in `kit/packages/cli`, `kit/packages/react/node/addon.mjs` and `kit/apps/tasks`.

An app is four things at run time:

1. **Node** (26.15.0, the official build; D59), run as `node .../cli.mjs start --bundle app.mjs`.
2. **The launcher**, `@rouge-kit/cli`'s `launch.mjs` (with `fonts.mjs` and
   `@rouge-kit/react/addon`): it finds the fonts, loads the native module, opens the window on the
   main thread and starts the app's bundle in a worker (D76).
3. **The native module**, `kit_node_host.node` (the core and the renderer, Rust, Node-API 8
   through napi-rs), found through `KIT_ADDON` or at `kit/target/addon/`.
4. **The app's bundle**, one minified ESM file made by `kit-react build` (esbuild, React's
   production build, Tailwind classes compiled to style constants). It holds the app's code and
   everything it imports: React, the reconciler, `@rouge-kit/components`, the icons it uses, the
   commands package, live queries.

And the fonts, `kit/fonts/files` (D97), which the launcher finds **by a path relative to its own
file** (`packages/cli/node/fonts.mjs`: `../../../fonts/files`) and passes to the native module in
`KIT_FONT_INTERFACE` and `KIT_FONT_CODE`. Where the look comes from: the components' classes are
compiled into the bundle; the theme's tokens that the core resolves (light and dark, the caret,
the scroll bar) are in the native module; icons are drawings compiled into the bundle.

**Measured sizes** (files already under the main checkout's gitignored `build/`, nothing built for
this; compressed on the Mac with `gzip -9` and `xz -6`):

| Piece | Where it came from | Size | gzip | xz |
| --- | --- | --- | --- | --- |
| `node` 26.15.0, Linux arm64, official (unstripped, ICU bundled) | T074's payload | 153.2 MB | 49.4 MB | 31.5 MB |
| `kit_node_host.node`, Linux arm64, release, stripped | T074's build, 2026-12-18 | 39.9 MB | 17.6 MB | 12.1 MB |
| The three font files | `kit/fonts/files` | 2.0 MB | 1.1 MB (tar) | about the same |
| The Tasks app's bundle, `app.mjs` | the Mac's build of 2026-12-18 (JavaScript: the same on every platform) | 0.33 MB | 0.10 MB | 0.09 MB |
| The launcher's own files | `packages/cli/node`, `react/node` | about 25 KB | | |

So **the framework is about 195 MB on disk and 45 to 68 MB to download per architecture; an app
of the size of Tasks is a third of a megabyte.** The macOS module is 34.6 MB (`build/kit-mac`).
Node built by us from source, stripped and using the image's ICU, OpenSSL, Brotli, c-ares and
SQLite (`kit/docs/on-our-image.md`, section 1) would be smaller: stripping alone gives 117 MB
(section 8, measured on the remote machine); the rest is not measured.

What is not an app's yet: an id (T242 proposes one), a name other than `KIT_TITLE`, an icon, a
version anyone reads, a declaration of windows, a data folder, a way to be packaged.

## 1. Where an app lives

### First-party apps: in this repository, in a top-level `apps/` folder

```
apps/                     the apps' coordinator's part (area `apps`)
  files/  settings/  mail/  ...
  README.md               the layout, the commands, where things go
kit/                      the framework (area `kit`)
  apps/                   the framework's own apps: the canvas, the demo, the prototypes, the
                          web demo; Tasks moves to apps/tasks (T244's last item)
desktop/                  the compositor and, later, the shell
```

**Why this repository (D73, "one repository, for now"):** the framework is changing every day
and nothing is published. An app next to it moves with it in the same commit: a change to a
component and to the three apps that use it is one change, checked by one run. In its own
repository an app would pin a framework that has no releases, and every framework change would be
a second change elsewhere, a version to bump and a run to wait for. The apps also share what
spec 17 asks to be designed once (libraries, adapters, sync: Q209), which is easier in one tree.

**Why not `kit/apps/`:** each coordinator owns the organization of its part (`AGENTS.md`), and
`kit/` is the framework's. The apps' coordinator gets a folder of its own, its own README and its
own CI path filter, so that a push to an app does not start the framework's whole run.

**One npm workspace and one lock file, or two.** The apps import `@rouge-kit/*` packages, which
are private, are not published, and export TypeScript source (`"exports": "./src/index.ts"`).

| | (i) One workspace at the repository's root | (ii) `apps/` with its own workspace and lock |
| --- | --- | --- |
| How | A root `package.json` lists `kit/packages/*`, `kit/apps/*`, `apps/*`; one `package-lock.json` at the root; `kit/`'s lock goes | `apps/package.json` depends on `"@rouge-kit/react": "file:../kit/packages/react"` and so on |
| React | One copy, so hooks work | Two copies (one under each `node_modules`) unless every bundler and the type checker are told to take kit's; a duplicate React fails at run time with an invalid hook call |
| Versions of shared tools (esbuild, Vite, TypeScript, Tailwind) | One set | Two sets that drift |
| What it costs | Moving kit's lock file: the lock check (`tests/tools/lock-check.mjs`), the CI's install step and the prepared image's inputs, the Mac scripts' lock stamp (`apps/canvas/dev/build-mac`) | The duplicate-React fault, forever; every framework dependency change done twice |

**Recommended: (i)**, done as one small change by the kit coordinator with the Tasks app's move.
A Rust app later does the same with Cargo: a root workspace, or `apps/<name>` as a member of
kit's (to decide when the first Rust app starts; the renderer's compile is the cost, and an app
crate in kit's workspace shares it).

**CI for apps:** a workflow `apps.yml` (or a job in `kit.yml`) on pushes that touch `apps/`,
reusing the prepared image and the native module that kit's build job already makes (the module
travels as an artifact today). An app's own checks only: type check, unit tests, its behavior
part. A change to `kit/` that breaks an app shows in kit's run if the apps' type check and unit
tests are part of kit's `unit` job (cheap: seconds), which is proposed.

### Third-party developers, later (not designed)

A developer outside the project works in a repository of their own, with the framework from a
package registry and our command line: `npm create rouge-app`, then the same commands as below.
That needs, first, what this proposal does not do: published `@rouge-kit/*` packages with
versions (compiled to JavaScript with type declarations, not TypeScript source), the native module
prebuilt per platform and architecture, a framework SDK as a Flatpak (section 4) so that an app
builds with `flatpak-builder` like any other, documentation, and a stable interface (section 5).
Publishing to the store goes through our registry (D144). When the framework is renamed (Q79) is
the natural moment.

## 2. An app's layout and declaration

### The files of a minimal app

```
apps/hello/
  package.json            the app's declaration: id, name, version, windows (below)
  icon.svg                the app's icon, one vector drawing (exported at every size at packaging)
  tsconfig.json           three lines: extends the repository's
  src/
    main.tsx              starts the app: render(<Hello />)
    hello.tsx             the app's root component
    app.css               the Tailwind entry: the design tokens
  test/
    hello.test.mjs        unit tests (node --test)
    behavior.mjs          behavior checks: real input, read back through the inspect interface
  locales/                written by the localization tooling, not by hand (D95; not built)
```

`package.json`:

```json
{
  "name": "@rouge-apps/hello",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "license": "MIT",
  "scripts": {
    "dev": "kit-app dev",
    "build": "kit-app build",
    "check": "kit-app check",
    "test": "kit-app test"
  },
  "dependencies": {
    "@rouge-kit/components": "*",
    "@rouge-kit/react": "*",
    "@rouge-kit/style": "*"
  },
  "devDependencies": { "@rouge-kit/cli": "*" },
  "kit": {
    "id": "org.rougeos.Hello",
    "name": "Hello",
    "summary": "Says hello",
    "icon": "icon.svg",
    "framework": "1",
    "windows": { "main": { "size": "800x560", "titleBar": "hidden" } },
    "permissions": { "network": false, "files": true }
  }
}
```

- **`kit.id`, `kit.name`, `hasWindow`** are T242's (`kit/docs/shell-surfaces.md`,
  "The app's id"): reverse-DNS, checked by the build against Flatpak's rules,
  given to the window as its Wayland app id, `.Devel` appended in dev mode. The namespace
  (`org.rougeos` here) is T242's open question 1. This proposal adds the rest to the same section.
- **The namespace in every example here, `org.rougeos`, is a placeholder:** which namespace our
  apps' ids take is the owner's open choice (T242, question 1).
- **`version`** is npm's own field, semver. It becomes the Flatpak release in the metainfo file
  and the app's "About" version.
- **`icon`**: one SVG. Packaging exports it as the scalable icon and at 16 to 512 px under the
  app's id; the dock, the app grid and the launcher read it by the id (T224 draws ours).
- **`framework`**: the framework's interface version the app is built for (section 5). It is
  checked at build time against the packages in use, and at start against what is installed.
- **`windows`**: the windows the app opens at start, each with its size and title bar
  (`--size` and `--title-bar` of `kit-react start` today). `"hasWindow": false` instead for a
  piece of the shell (T242). More windows opened later are code, not declaration (spec 13's gap
  "overlays and extra windows").
- **`permissions`**: what the app needs beyond the default sandbox, in our words, mapped to
  Flatpak's `finish-args` at packaging (section 4): `network`, `files` (the user folder, D26: on
  by default, the first-launch dialog's switch, D143), `camera`, `microphone`, `background`.
  Wayland and the GPU are always given and not listed. A reason per permission, which D143 leaves
  possible, fits here as `{ "camera": "To scan a document" }` if the owner wants it.
- **Commands** are not declared here: they are code (`@rouge-kit/commands`, `kit/docs/commands.md`),
  one declaration giving shortcuts, menus and buttons. Packaging may later read them to write the
  desktop file's actions (a "New Window" on the dock's menu); not proposed now.
- **Translations** are the localization proposal's (`kit/docs/proposals/localization.md`, not
  decided, Q86): English in the code, `locales/<lang>.json` beside the package written by
  extraction. Packaging copies them into the app; Flatpak's `.Locale` extension is not used for
  them (they are small).

### What is generated, never written by hand

At `kit-app build`: `dist/app.mjs` (the bundle) and `dist/app.json` (the declaration as the
launcher reads it, with the id checked). At `kit-react package`: `<id>.desktop`, `<id>.metainfo.xml`
(name, summary, version, license, the release), the icons, and the packaging recipe (section 4).
These go under `build/` or `dist/`, gitignored.

### The app's code

`src/main.tsx`, the whole file:

```tsx
// The Hello app, run for real.
import { render } from "@rouge-kit/react";
import { Hello } from "./hello.tsx";

render(<Hello />);
```

`src/hello.tsx`, in the three sections (D94):

```tsx
import { useState, type FC } from "react";
import { Button, Column, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

export interface HelloProps {
  readonly testID?: string;
}

//
// Style.
//

const Body = tiwi(Column)`
  flex-1
  items-center
  justify-center
  gap-3
`;

const Greeting = tiwi.text`
  text-lg
  text-primary
`;

//
// Component.
//

export const Hello: FC<HelloProps> = props => {
  const { testID = "hello" } = props;
  const [count, setCount] = useState(0);
  return (
    <WindowFrame title="Hello" isAppWindow testID={testID}>
      <Body>
        <Greeting testID={`${testID}.greeting`}>Hello, {count} times</Greeting>
        <Button testID={`${testID}.again`} onPress={() => setCount(count + 1)}>Again</Button>
      </Body>
    </WindowFrame>
  );
};
```

(The exact props of `WindowFrame` and `Button` are the library's; the template is generated from
the library at the time it is made, and checked by the type checker in CI, so it cannot drift.)

`src/app.css` is the Tasks app's today: the Tailwind theme, our utilities and the design tokens.
It should become one line, `@import "@rouge-kit/style/app.css";`, so that an app does not reach
into `kit/design/` by a relative path (it does today: `../../../design/theme.css`).

## 3. The commands

One command, `kit-app`, in `@rouge-kit/cli` beside `kit-react` (which stays, as the lower level
it calls). It reads the app's `package.json` so that no option is repeated in scripts.

| Command | What it does | Today |
| --- | --- | --- |
| `kit-app create <folder> --id <id> --name <Name>` | Copies the template (section 2), fills the id and name, adds the folder to the workspace | **missing** (the template is T244's last item) |
| `kit-app dev` | Dev mode: Vite with React Fast Refresh, React's development build (D82), the window as declared, the id with `.Devel`, an inspect socket | exists as `kit-react dev --entry --css`; the declaration is not read |
| `kit-app build` | The production bundle (React's production build, D82) and `dist/app.json`; checks the id and the framework version | exists as `kit-react build`; the checks are missing |
| `kit-app start` | Runs the built bundle as a release would | exists as `kit-react start` |
| `kit-app check` | Type check (`tsc --noEmit` with the repository's config) and the component-style check (`kit/docs/component-style.md` has rules that a lint can hold: the three sections, no class string in JSX, predicate booleans) | **missing**: the type check is `npm run typecheck` over the whole kit workspace; there is no style lint |
| `kit-app test` | Unit tests (`node --test test/*.test.mjs`), then the behavior checks in a headless session (Linux) | unit tests exist per package; behavior checks exist only as Python inside `kit/tests/lib` |
| `kit-app canvas` | The canvas over the app's folder, for its `*.canvas.tsx` entries | exists as `kit-canvas dev <folder>` |
| `kit-react package --framework <framework.json> --arch <x86_64 or aarch64> --out <folder>` | Writes the folder an app's Flatpak is made from, and checks it against the declaration (section 4, "What the packaging step hands over"). Signs nothing, installs nothing | built (T656) |

### Running while developing

- **On macOS:** `kit-app dev` opens a native window with hot reload, as the canvas and the Tasks
  app do today through per-app scripts (`kit/apps/tasks/dev/open-mac`, which reuses the canvas's
  `build-mac` for the toolchain, packages and native module under the gitignored
  `build/kit-mac/`). The per-app scripts become one: `kit-app dev --mac`, with the same pid file,
  log and inspect socket per app id. On macOS the app has no bundle and no id (T242); the window
  has our look and behavior (spec 13, section 8.1).
- **On Linux, in a build machine or the remote machine:** headless only (agents): `kit-app dev
  --headless` in a session from `tests/lib/session.sh`, and pictures through the inspect
  interface. The owner does not look at these.
- **In the Linux VM the owner uses (UTM):** as the canvas does today (`apps/canvas/dev/open`
  copies each saved file into the guest, 60 to 150 ms to the screen). Generalized to
  `kit-app dev --vm`.
- **On our own image in a VM:** today by hand (T074 copied a 369 MB payload and started the
  canvas with `systemd-run -M dev@ --user`, `kit/docs/on-our-image.md`, section 5). The base
  system's T210 is designing the quick loop for the desktop (a build put on a running machine
  without an image). An app needs the same loop, plus, once section 4 is built, a way to run the
  app inside its Flatpak sandbox from a development folder (`kit-app dev --sandboxed`: `flatpak
  run` with the app's folder bound as `/app`, or `flatpak-builder --run`), because a sandbox
  difference (no host fonts' configuration, the data folder, the portals) should be found before
  a release and not after.

### Checks for an app outside `kit/`

The behavior checks today are Python that imports `kit/tests/lib/kitapp.py` and
`kit/packages/components/test/behaviour.py` by path (`apps/tasks/test/behaviour.py`). An app in
`apps/` can do the same in this repository, but that ties every app to kit's test internals.
Proposed: a package **`@rouge-kit/testing`** (JavaScript, `node --test`) on top of
`@rouge-kit/inspect`: start the app headless, wait for the first frame, find by `testID`, press,
type, scroll, read text and the accessibility tree, take a picture, compare it with a baseline.
The session (sway headless) and real input (`vinput`) stay in `kit/tests/lib` and are started by
`kit-app test`. A behavior part of an app is placed in a shard as kit's are (`kit/docs/ci.md`).

### A release

`kit-react build` then `kit-react package`. In CI, not on a laptop: the bundle is built from the
pinned lock file, then packaged (section 4). React's production build in releases is decided
(D82).

## 4. Packaging for our OS

**Decided since:** option (a-ii), D402 and D406. What the packaging step writes is agreed in "What
the packaging step hands over", below; where the two differ, that part holds.

What every option shares: the app's bundle (a third of a megabyte for Tasks), its declaration,
icon and translations. What differs is where Node, the native module, the launcher and the fonts
(**the framework's run time**, about 195 MB, 45 to 68 MB compressed) come from, and therefore
what is shared, how it is updated and what it is checked against.

What every Flatpak option also shares: the app runs with `--socket=wayland --device=dri` (the
module opens the Wayland client, EGL and Vulkan libraries itself; it uses X11 only with no
Wayland display, so `fallback-x11` is not needed for our desktop); the GPU drivers come from the
Freedesktop runtime's GL extension (Mesa; Nvidia's is Q57); host fonts are at `/run/host/fonts`
(verified, Flatpak's desktop-integration page), our three fonts travel with the framework;
portals through the filtered session bus; the app's data folder is `~/apps/<id>/data` by our
Flatpak patch (D108), with `XDG_DATA_HOME` and the rest pointing into it; the per-app runtime
folder `$XDG_RUNTIME_DIR/app/<id>` is shared with the host (spec 03, section 4), so the inspect
socket goes there and agents and checks reach a sandboxed app as they reach one today.

### (a) One shared copy of the framework, delivered and signed by us; every app a small Flatpak on top

**Agreed with the base system's coordinator (2026-12-19):** one shared copy of the framework
(Node, the native module, the launcher, the fonts), delivered and signed by us; not bundled in
each app (b), not the image's copy (c). **Its form is open** and is the base system's to propose
with numbers (task T245), as are its name, the remote it comes from (the base system leans
towards an OCI remote on our registry) and how it is signed. The names below are placeholders.

**A constraint either way:** the shared piece's Node and the image's Node are the same element
(the base system's T231), built once.

Both forms are built with BuildStream: freedesktop-sdk builds its own Flatpak runtimes and their
extensions with the `flatpak_image` element kind (read: `elements/flatpak-images/platform.bst`,
and `platform-codecs-extra.bst`, an extension that names its runtime in `ExtensionOf`, in its
source at our pin), so the pipeline is the one the image already uses.

#### (a-i) A whole runtime of ours, built from our freedesktop-sdk pin

The Freedesktop Platform's contents plus the framework, as one runtime, in the manner of GNOME's
and KDE's platforms. A matching SDK (the same plus Node with npm) lets an app build its bundle in
`flatpak-builder` with no network.

```yaml
id: org.rougeos.Hello                  # placeholder namespace (T242)
runtime: <our runtime>                 # name: the base system's (T245)
runtime-version: '1'                   # the framework's interface MAJOR (section 5)
sdk: <our SDK>
command: kit-run
```

- **What Flatpak's documentation supports:** a runtime is named by the app (`runtime`,
  `runtime-version`) and is installed with it; several branches of one runtime sit side by side;
  `build-runtime`, `id-platform` and `metadata-platform` exist to build one. The documentation
  also warns that "runtimes require regular maintenance, and application developers should
  generally not consider creating their own" (dependencies page): that is exactly this option's
  cost.
- **For:** we control every byte and the timing of every change; the framework and the platform
  under it are tested together; built from our pin, its files are the image's own builds.
- **Against:** we carry security updates for the whole platform, and its graphics extensions
  (Mesa's GL extension, Nvidia's per driver version, Q57) on every hardware variant, as long as
  apps use it. Its runtime files are shared on disk with the stock Freedesktop Platform only if
  they are byte-identical (assumed; OSTree stores identical files once), so a user who also has
  Flathub apps may hold both platforms.

#### (a-ii) The framework as a shared Flatpak extension over the stock Freedesktop Platform

Apps run on `org.freedesktop.Platform` as published by freedesktop-sdk; the framework is one
extension (about 195 MB, 45 to 68 MB to download; 40 to 61 MB with Node stripped, section 8)
that every kit app mounts.

```yaml
id: org.rougeos.Hello                  # placeholder namespace (T242)
runtime: org.freedesktop.Platform
runtime-version: '26.08'
command: /app/lib/kit/bin/kit-run      # an extension cannot extend PATH (Flatpak's docs)
add-extensions:
  <our framework extension>:           # name: the base system's (T245)
    directory: lib/kit
    version: '1-26.08'                 # the framework's MAJOR and the platform it was built for
    no-autodownload: false
    autodelete: false
```

- **What Flatpak's documentation supports:** an application may declare its own extension point
  (`add-extensions` with `directory`, `version` or `versions`, `add-ld-path`, `autodelete`,
  `no-autodownload`); the extension's branch must match the runtime's version for ABI, and
  derived platforms show the form (`org.kde.Platform//5.15-24.08` on Freedesktop 24.08). Points an
  app declares do **not** download by default (`no-autodownload` defaults to true), so each app
  sets it off. There is no extension property for `PATH`, so the launcher is named by its full
  path. Using a point the runtime itself declares is the other route, but the Freedesktop Platform
  declares no point for us, so it is the app's point.
- **Assumed, to check:** that ten apps declaring the same extension at the same branch share one
  installed copy of it (the extension is one ref in the installation); that `flatpak install` of
  an app fetches it from our remote when the app sets `no-autodownload: false`; that removing one
  app does not remove an extension another still uses (`autodelete: false` and `flatpak uninstall
  --unused` afterwards); that the extension's `.so` and Node find the platform's libraries
  (they are built against the same freedesktop-sdk, so the same ABI, as long as the branch names
  the platform's version).
- **For:** we publish 45 to 70 MB, and the base platform, its security updates and its graphics
  extensions are freedesktop-sdk's work, shared with every Flathub app on the same version.
- **Against:** the platform's cadence is someone else's; each new Freedesktop version (yearly)
  needs a new branch of the extension built against it, and apps move to it by being rebuilt.

#### What both forms share

| | |
| --- | --- |
| Size, ten apps | The framework once, about 195 MB on disk (160 MB with Node stripped) and 45 to 68 MB to download, plus each app's 0.4 MB; plus the platform (the Freedesktop Platform 26.08 is about 724 MB installed on x86_64, spec 03; 824 to 855 MB with mpv in T091's F4), which in (a-ii) is shared with Flathub apps and in (a-i) only if byte-identical. Per user (D34) |
| Start | Node, the module and the bundle as today, inside a sandbox; what `flatpak run` and bubblewrap add is **not measured** (section 8: bubblewrap could not run in the remote container). One file for every app should mean the Node binary's and the module's code pages are shared in memory between apps (assumed for hard-linked deployments, to check) |
| Framework updates | On their own, independently of the image and of each app. A compatible change is a new commit on the same branch; an incompatible one is a new branch, installed beside the old until no app uses it |
| App needs a newer framework than installed | Across branches: the app names its branch. Within a branch, Flatpak has no "at least this commit" (assumed, not found in the metadata keys read): `flatpak update` brings both, and the launcher checks the interface version at start (section 5) and says "this app needs a newer framework" rather than failing obscurely |
| From the base system (T245) | The elements (Node from T231, the module, the fonts, the launcher) and a `flatpak_image` element; the remote, whose description is in the image (spec 03: remotes come from files in the image); signing; a CI pipeline per architecture |
| D21, D34, D108 | Fits all three: an ordinary Flatpak in the user's installation, the data folder by the patch, the shared piece per user like any runtime or extension |

Every app's manifest otherwise looks the same:

```yaml
finish-args:
  - --socket=wayland
  - --device=dri
modules:
  - name: hello
    buildsystem: simple
    build-commands:
      - install -D dist/app.mjs /app/lib/hello/app.mjs
      - install -D dist/app.json /app/lib/hello/app.json
      - install -D icon.svg /app/share/icons/hicolor/scalable/apps/org.rougeos.Hello.svg
      - install -D org.rougeos.Hello.desktop -t /app/share/applications
      - install -D org.rougeos.Hello.metainfo.xml -t /app/share/metainfo
    sources:
      - type: dir
        path: build/package/hello
```

`kit-run` (the launcher, in the shared piece) reads `/app/lib/<name>/app.json` and starts the
bundle.

### (a′) The same, as a BaseApp

A Flatpak BaseApp (Flatpak's "dependencies" page; the Electron BaseApp is the known one) is a set
of files copied into each app at build time (`base: <a base app>`, `base-version`). It runs on
the stock Freedesktop runtime, so an app needs nothing of ours installed beside it, which matters
for an app on Flathub (assumed: Flathub hosts BaseApps and not other runtimes; to check if third-party
apps go there). Each app carries its copy: identical files are stored once in the user's
installation when apps are on the same framework build, and not when they are not. The framework
then updates only when each app is rebuilt. It is (b) with a shared build step, and costs between
(a) and (b).

### (b) Everything bundled in each app, on the stock Freedesktop runtime

Each app is a Flatpak on `org.freedesktop.Platform//26.08` with Node, the module, the launcher and
the fonts in `/app`.

| | |
| --- | --- |
| Size, one app | About 195 MB on disk, 45 to 68 MB to download |
| Ten apps | Up to 1.95 GB on disk and 450 to 680 MB downloaded, per user, when the ten were built at different framework versions; as little as (a) when all ten are byte-identical builds (assumed dedup, as above), which first-party apps built together would be and third-party apps would not |
| Start | As (a); no shared code pages between apps on different builds |
| Framework updates | Only by rebuilding and releasing each app. A security fix in Node is ten releases |
| Newer framework needed | Cannot happen: each app carries its own |
| From the base system | A remote, signing, a pipeline; no runtime |
| Fit | Fits D21, D34, D108. The simplest to build, the most expensive to run |

### (c) The framework provided by the host image and exposed into the sandbox

The framework is already planned as an element of the image (T074, `on-our-image.md` section 3);
the idea is to let Flatpak apps use that copy.

What Flatpak allows (read in its source, `common/flatpak-exports.c`): `/usr`, `/app`, `/etc`,
`/lib` and the other system folders are **reserved**: `--filesystem=/usr/lib/kit` is refused
("Path is reserved by Flatpak"). The only way to the host's `/usr` is `--filesystem=host-os`,
which binds the **whole** of the host's `/usr` (and `/lib`, `/bin`, `ld.so.cache`) at
`/run/host/usr`. Placing the framework outside `/usr` (say `/opt`) would put it outside what the
image verifies, against the integrity pillar ("everything the machine runs from its disk ... is
verified").

| | |
| --- | --- |
| Size | None per app beyond its bundle; the framework once in the image, for every user |
| Start | Fastest of the Flatpak options in disk terms; the binaries were built against the image's libraries, so they must be run with the host's loader (`/run/host/usr/lib/ld-linux-...`) against host libraries from inside the sandbox, beside the runtime's: fragile (assumed; it works only while the host and the runtime agree on glibc, which they do today because both come from freedesktop-sdk 26.08, and stops when one moves) |
| Framework updates | Only with the image. An app that needs a newer framework cannot run until the OS updates; an OS update can break an installed app. Apps no longer update independently of the image |
| Sandbox | Every kit app sees the whole host system read-only: versions of everything installed, a larger surface for an escape. Against the spirit of D24 (an app reaches its folder and the user's files) |
| Fit | Fits D21 in form, works against its point; outside D34's model (code shared by all users through the image) |

**Not recommended** for installed apps. It is listed because (d) is its honest form.

### (d) First-party system apps in the image itself, not Flatpaks

The shell's pieces (the background, the menu bar, the dock, notifications, the launcher: T242's
windowless apps), and the system apps (Files, Settings, the app store) are elements of the image:
the framework element at `/usr/lib/kit` (T074's plan), each app's bundle beside it, a desktop file
in `/usr/share/applications`, started by the session (the shell) or by the launcher (the apps) as
ordinary host processes in their own systemd scope.

| | |
| --- | --- |
| Size | The framework once in the image (195 MB before compression; chunked image layers make an update download only what changed: assumed, the OS side's), each app a third of a megabyte or so. Shared by every user, unlike (a) |
| Start | No sandbox to set up; the framework's files are in the verified image and its page cache is shared by every kit process of the session (the shell's five pieces included) |
| Framework updates | With the image. Built together, so never mismatched |
| What separates them from installed apps | Not in the store and not removable; updated only with the OS; no first-launch dialog (D143); exempt from "nothing runs unseen" (D85, the owner's refinement: "our own system apps, especially the Files app"); may hold what an installed app may not (Files: all of the user folder, file watchers with no window, D91; the shell: connections the compositor hands over, T241). Their code is verified by the image; their data folder is still `~/apps/<id>/` so that a user reset and the layout of D25 hold |
| Needs | Nothing beyond what T074 and T210 plan, plus an element per app |
| Fit | D21 covers what the user installs; these are not installed. The spec should say so explicitly |

The cost: a system app's fix waits for an image release, and a system app is not sandboxed, so a
fault in Files is a fault on the host as the user. That is accepted only under three conditions,
agreed with the base system's coordinator (2026-12-19), for every system app that is not
sandboxed (Files, Settings, the store):

1. **No privilege of its own.** It runs as the user. Anything privileged (installing an app,
   changing a system setting, the shared configuration store) goes through a service that checks
   its caller; living under `/usr` on the verified image is what lets such a service recognize a
   system app, which an app in the user's folder could never claim.
2. **Nothing that parses content the user did not write runs inside it.** Thumbnails, previews
   (Quick Look, D168), archive listings and metadata readers run in a sandboxed helper process
   (bubblewrap is in the image; the same helper serves the file index later), so a crafted file
   attacks a process with no reach, not Files.
3. **The unit protections that cost nothing are on by default:** no new privileges, a private
   `/tmp`, no access to other users' areas.

**Why the shell's pieces ship with the image, not on their own:** they are bound to the compositor
and to the session contract they were tested with (spec 34; the connections the compositor hands
over, T241), and an OS update is atomic and can be rolled back as a whole, which an update of the
desktop alone could not be.

### Summary

| | (a) shared piece | (a′) BaseApp | (b) bundled | (c) host-provided | (d) in the image |
| --- | --- | --- | --- | --- | --- |
| Ten apps, disk per user | ~0.2 GB | 0.2 to 2 GB | 0.2 to 2 GB | ~0 (image) | ~0 (image) |
| Ten apps, download | 46 to 72 MB | 46 to 680 MB | 46 to 680 MB | ~4 MB | image update |
| Framework updated | on its own | per app release | per app release | with the image | with the image |
| App independent of the OS | yes | yes | yes | **no** | no (by design) |
| Sandbox | full | full | full | weakened (host `/usr`) | none (system app) |
| New for the base system | the shared piece (T245), remote, signing | remote, signing | remote, signing | an exception to the sandbox | elements only |

### Recommendation

**(d) for the shell's pieces and the system apps; (a) for every other first-party app**, in the
form the base system proposes (T245). The base system's coordinator agreed with this on
2026-12-19.

- The shell cannot be a Flatpak anyway: its processes take connections the compositor hands them
  (T241) and draw layer surfaces. Files keeps a cache with no window open (D91) and shows all of
  the user folder. They are part of the OS, and built with it.
- The other first-party apps (Mail and Calendar, Messages, Photos, Notes, the video player,
  passwords; the browser when it comes) are ordinary installed apps (D21), updated on their own.
  One shared copy makes them small (a third of a megabyte each instead of 200 MB), lets a fix to Node
  or the renderer reach all of them at once, and keeps one copy of the framework's code in memory
  across apps.
- (a′) is kept for third-party apps on Flathub later, if Flathub does not carry our shared piece.
- Which apps are "system" is the owner's (question 3).

**The experiment that proves it** (a few days, after the owner's answers; in a VM of our image,
`os/tools/mac-vm`, and on x86_64 in CI; its shape is the base system's, T245): build the shared
piece in the form chosen, at a test branch, and the Tasks app as a Flatpak on it, put both in a local signed repository as T091's F2 does,
install as the `dev` user, and run Tasks under the session's compositor. Measure: download and
disk of the shared piece and the app (`du` of `config/flatpak` before and after, and whether the
Platform's files are shared), start to first frame against the same app run unsandboxed (five
runs each), memory of two kit apps open together (is the module's code shared), that the GPU
painter and our fonts are used, that the data lands in `~/apps/<id>/data`, and that the inspect
socket answers from the host. Then a second app on the same shared piece, and an update of the
shared piece with the app untouched.

### What the packaging step hands over (agreed and built 2026-12-23, T656)

Agreed between the framework's side and the base system's, after D402 (the stock Freedesktop
Platform, the framework as one extension) and D406 (the native format, keys in the image only).
It replaces the manifests shown in (a), which were written before those decisions.

**The command is `kit-react package`** (`packages/cli/node/package.mjs`; how to use it:
[making-an-app.md](../making-an-app.md#packaging-it)). There is one tool, and no `kit-app` until
there is a reason for a second name (the coordinator, 2026-12-23).

**One folder, in the layout `flatpak build-export` reads.** The command writes it from the
app's declaration, with no Flatpak tool, no network and no key. An element of the base system
turns it into a commit and adds nothing. Signing and publishing come after, and are the base
system's (T245).

There is no manifest for `flatpak-builder`: it would describe the same files a second time, and
nothing of ours runs that tool. `metadata` is the manifest.

| Path in the folder | What it is | Where it comes from |
| --- | --- | --- |
| `metadata` | The id, the platform, the command (`start`), the permissions, the framework's extension | `kit.id`, `framework.json`, the architecture asked for |
| `branch` | The app's branch, `stable` today | `framework.json` |
| `files/lib/app/package.json`, `files/lib/app/dist/app.mjs` | The declaration and the bundle, unchanged | the app's folder; the step builds the bundle itself, so it is never an old one |
| `files/lib/app/locales/<language>.json` | The translations, when the app has some | the app's `locales/` |
| `files/lib/kit/` | Empty: where the extension is mounted | `framework.json` |
| `files/bin/start` | Runs the framework's start program on `/app/lib/app` | `framework.json` |
| `files/share/licenses/<id>/` | The licenses of what the bundle holds (React, the style library, the icons) | the packages the build put in the bundle |
| `export/share/applications/<id>.desktop` | The desktop entry | `kit.name`, `kit.summary`, `kit.opens` |
| `export/share/metainfo/<id>.metainfo.xml` | The app's description, as a store reads it | `kit.id`, `kit.name`, `kit.summary`, `kit.description`, `license` |
| `export/share/icons/hicolor/scalable/apps/<id>.svg` | The icon | the drawing `kit.icon` names |

- **New in the declaration:** `kit.icon`, `kit.summary` and `kit.description`. The template gets
  all three.
- **The same input gives the same bytes:** no date, lists sorted, modes 644 and 755, and nothing
  that follows from the folder the sources are in (the style compiler named its styles by a
  module's whole path until this step compared two machines). The
  architecture is always named, never taken from the machine, and it changes only `metadata`. So
  the metainfo file has no release entry, which needs a date: that comes with publishing.

**`framework.json`, written by the base system's element beside the extension.** The step reads
the framework's names from it, so they are written in one place, which is not ours:

```json
{
  "extension": "com.rougeos.Platform.Kit",
  "branch": "<first 12 digits of the commit>-26.08",
  "platform": "26.08",
  "directory": "lib/kit",
  "libraries": "lib",
  "start": "bin/kit-run",
  "app_branch": "stable"
}
```

- `directory` is below `/app`; `libraries` and `start` are below `directory`. The start program is
  called as `/app/lib/kit/bin/kit-run <app's folder> [kit-react start options]`.
- **Settled:** those three paths.
- **Provisional:** the extension's name, until the base system's coordinator has read its design
  and the namespace is final (D227).
- **For now only:** the branch rule. It ties every app to one build of the framework, so a fix to
  the framework needs every app rebuilt, which is not the shared copy the owner chose (D203). The
  base system's coordinator asks that the interface's number (section 5, T427) replace it before
  anything real is published.

**Permissions: the window (`sockets=wayland`) and the graphics card (`devices=dri`), nothing
else.** That is what the framework itself needs to draw. An app that declares any other permission
is refused by the step, until the owner has ruled on the words a declaration may use (D184). The
network is one of them: D190 gives it to an app without a question, but the declaration has no word
for it. The template and Files do not need it, so the owner is asked with the first app that does.

**What the check refuses**, before the folder is handed over:

- in the declaration: a missing or invalid id, a word that is not known, a missing name,
  summary or description, an icon that is not there or not square;
- an id that differs between `package.json`, `metadata`, the desktop entry and the metainfo file;
- a path outside the layout, any link (the step writes none), anything that is not a plain file
  or a folder, and any mode but the two above, so a setuid, setgid or sticky bit too;
- a text that is not what the declaration gives, one more permission in `metadata` included;
- a file of `locales/` that is not named after a language, is not JSON or holds no messages.
  **It does not say whether a translation is complete:** nothing extracts an app's messages yet
  (localization's stage 4), and no app has a translation today;
- a bundle that does not say which framework interface it needs, or `metadata` that says another
  ([interface-number.md](../interface-number.md), "Before the download"; T427);
- code in the bundle that comes with no license file.

**What an installed app does not get yet.** Read in Flatpak 1.18.6's source and in our own code,
not run:

- **A start through the session bus.** Flatpak keeps only `Name` and `Exec` of an app's bus
  service file and drops `SystemdService`, so our unit (T486) cannot be used. The desktop entry
  therefore runs the app, and does not say `DBusActivatable`.
- **A start with no window**, for the same reason: an app that runs without a window (Files)
  starts with its window. Files ships in the image, not as a Flatpak (D203); its package is a
  test of the step.
- **A second start while the app is open.** Each start is a sandbox of its own. The second finds
  the app's name taken, cannot read the process that holds it, and is refused, so a click on an
  open app's icon does nothing. **This one was run**, in the test image on 2026-12-23: the second
  start ends with 1 and one line ("held on the session bus by a process that could not be read"),
  no second window opens, and the open one does not come to the front. It is the framework's to fix
  before the first real app (T661).

**Seen with the image's own Flatpak (1.18.6, aarch64), by the base system's agent on 2026-12-23:**
`flatpak build-export` takes the folder the command writes for an app made by `create`. Its icon
check reads an SVG with no PNG beside it, and refuses one that is not square, so the step refuses
that too. The same package, signed with a test key and installed, starts from its desktop entry's
command and opens its window in the test image's session. Two things there were not the final ones:
the framework in the extension was older than the app's bundle, and the platform was a stand-in
made of the machine's own libraries, not the stock one.

**Missing for a store: the source's catalogue.** `flatpak build-update-repo` reads an app's name,
description and icon from `files/share/app-info` (a compressed catalogue entry, and PNG icons at 64
and 128), not from the metainfo file. Without it the app installs, and a store that reads the
source's catalogue shows nothing for it. The step does not write it: it needs a date, a version
and PNG icons. The base system composes it when an app is published (T669), from this folder's
metainfo file and SVG icon; so the step refuses an app without a name, a summary, a description
or a square icon. `appstreamcli validate` (1.1.3) finds no error in the metainfo file and still
ends with a failure, for one warning: it names no home page (`url-homepage-missing`). T669 allows that one
warning, by name, until there is a public site.

### What is verified and what is assumed about Flatpak

Verified in Flatpak's documentation (docs.flatpak.org, read 2026-12-19): extension points and
their keys (`directory`, `version`, `versions`, `subdirectories`, `add-ld-path`, `merge-dirs`,
`autodelete`, `no-autodownload`, which is the default for an application's points,
`download-if`, `enable-if`); that an extension's branch must match its runtime's version for ABI;
`base` and `base-version` and BaseApps, with the Electron BaseApp as Flathub's example;
`build-runtime`, `id-platform`, `metadata-platform`, `sdk-extensions`; the Node SDK extension used
at build time (`org.freedesktop.Sdk.Extension.node*` and `flatpak-node-generator` for npm
dependencies offline, the Electron page); `--device=dri` for GL, `--socket=wayland`,
`fallback-x11`; host fonts at `/run/host/fonts`, user fonts at `/run/host/user-fonts`, host icons at
`/run/host/share/icons`, host fontconfig files not shared; the metadata's `required-flatpak`.
Verified in Flatpak's source (`common/flatpak-exports.c`, `common/flatpak-context.c`, main branch):
the reserved paths and that `host-os` binds the host's `/usr` at `/run/host/usr`. Verified in
freedesktop-sdk at our pin: its runtimes and extensions are `flatpak_image` elements.

Assumed, to check: that identical files of two runtimes or two apps are stored once in a user
installation (OSTree is content-addressed; spec 03 says deployments are hard-linked checkouts);
that the kernel then shares their code pages between processes; that a runtime the app names is
installed with the app from a configured remote of ours (the usual behavior; `--no-deps` exists to
turn it off); that Flatpak has no "minimum commit" of a runtime within a branch; that Flathub
hosts BaseApps but not third parties' runtimes; how much `flatpak run` adds to a start; what
compression Flatpak's downloads use (hence the gzip-to-xz range above).

## 5. Versions and compatibility

**What "the framework" is, at run time**, is the line between what the app's bundle carries and
what is installed:

- **In the bundle, fixed when the app is built:** React, the reconciler, the component library,
  the icons, the style runtime, commands, live queries. An app's components look and behave as
  they did when it was built, until it is rebuilt. Nothing in the shared piece changes them.
- **Installed (the shared piece of option (a), or the image for system apps):** Node, the native
  module (the core and the renderer), the launcher, the fonts. An update of it changes what the core draws and
  decides itself: scrolling, text editing, the caret, the scroll bar, the core's theme tokens,
  the renderer.

So the interface between them is:

1. **The protocol** between the reconciler and the core (`kit/docs/protocol.md`): operations,
   props, events, requests. It has **no version today**; additions are tolerated by hand (the
   `pong` and `now` calls are "absent from older modules").
2. **The native module's calls** (`run`, `runOnThread`, `runHere`, `connect`, `apply`, `request`,
   `quit`, `pong`, `now`) and the Node-API level (8, through napi-rs `=3.17.0`), which ties the
   module to a range of Node versions, not to one.
3. **The launcher's contract**: the environment (`KIT_*`, `docs/environment.md`) and the worker's
   start data.
4. **Node's major version**, for what the bundle uses of Node itself (`node:sqlite`,
   `worker_threads`, the ESM loader).

**Proposed:**

- One number, **the framework's interface version**, `MAJOR.MINOR`, kept in the core
  (`kit_core::INTERFACE`) and in `@rouge-kit/react`. MINOR grows when the protocol or the calls
  gain something an app may use; MAJOR when anything is removed or changes meaning, or when Node's
  major changes.
- The bundle carries the version it was built against (the build writes it into `app.json` and
  into the bundle); `connect` sends it; the module refuses a bundle whose MAJOR differs or whose
  MINOR is newer than its own, with one message that names both, and the launcher shows it as the
  app's error.
- `kit.framework` in `package.json` is the MAJOR the app targets; the build fails if the packages
  in the workspace are of another MAJOR. The shared piece's branch carries the MAJOR (`1`, or
  `1-26.08` for an extension), so the app's manifest follows from its declaration.
- A check in kit's CI that the protocol's types did not change without the number moving (a
  snapshot of the protocol's schema, compared on every run).
- Until the first app is released outside this repository, the number stays `0.x` and changes
  freely: apps and framework are built together here.

## 6. What the apps' coordinator gets on day one

**Apps do not wait for packaging.** The shared framework piece (section 4, option (a); the base
system's T245) is queued behind bricks in flight. Until it exists, apps run from the image's copy
of the framework (T074's element, at `/usr/lib/kit`) in the dev image, unsandboxed, as ordinary
processes of the `dev` user's session (`systemd-run -M dev@ --user`, as T074 ran the canvas), and
on macOS and in the build machines as today. Packaging is added under them later; nothing in an
app's code changes when it is (the data folder and the inspect socket are found through the
environment either way).

When this proposal's first build stage is done (T244's last item):

- [ ] `apps/` in the repository, its README, one npm workspace with kit (section 1), CI on pushes
      to `apps/`.
- [ ] `kit-app create`, and a template app that builds, runs and passes its checks as created.
- [ ] `kit-app dev` on macOS (native window, hot reload) and headless on Linux; `kit-app build`,
      `start`, `check`, `test`, `canvas`.
- [ ] The `kit` section of `package.json` read by the build: id (T242), name, icon, version,
      windows, permissions, framework.
- [ ] `@rouge-kit/testing` for behavior checks written in JavaScript, with the inspect socket.
- [ ] The Tasks app moved to `apps/tasks` on all of the above, as the proof.
- [ ] A short guide for the apps' coordinator: these commands, where things go, the component
      style, how to ask the framework for a missing piece (a task in the `kit` area).

**Still missing after that**, each to become a task once the owner has answered:

- Packaging: the shared piece, the remote and signing (the base system's, T245), `kit-app
  package`, the experiment of section 4.
- The system apps as image elements (with the base system's coordinator; T210 and T074's element).
- An app on our own image from a development folder, in a VM (`kit-app dev --vm`, `--sandboxed`).
- Portal clients (file chooser first; the framework has none). The app's own folders are built:
  `appFolders()` in `@rouge-kit/system` (T757).
- The interface version (section 5).
- Localization's tooling (Q86, T165), the extra windows (spec 13's gaps), and everything a real
  app will find the framework lacks.
- Rust apps (D64; the Rust interface is not started).
- For third parties: published packages, prebuilt modules, an SDK, documentation.

## 7. Questions for the owner

Each is written to go to the inbox as it is.

**1. Where do our own apps' code live?**
Our apps (Files, Settings, Mail and the others) will be built by a new coordinator. Their code
can live in this repository, in a new top-level `apps` folder next to the framework, or each in
a repository of its own.
- **This repository, in a top-level `apps` folder** (recommended): an app and the framework change
  together in one step while the framework is moving fast and has no releases; one set of checks.
- Each app in its own repository: cleaner separation, but every framework change would need a
  release and an update in every app's repository, and nothing is published yet.

> **Decided (D203), the owner, 2026-12-21:** "1. Yes." This repository, in a top-level `apps`
> folder. (How the npm workspace is shared, section 1, is the coordinator's to settle.)

**2. How should our installed apps get the framework?**
Each app made with our framework needs Node and our drawing engine, about 200 MB (45 to 70 MB to
download). An app itself is tiny (the Tasks app is a third of a megabyte).
- **One shared framework package that apps install with them** (recommended): ten apps cost about
  200 MB in total instead of 2 GB; a fix to the framework reaches every app at once without
  rebuilding them; it needs a Flatpak repository of ours, which the store needs anyway.
- The framework inside every app: simplest to build, but up to ten times the disk and download,
  and a framework fix means releasing every app again.
- Apps use the copy of the framework built into the OS: smallest, but an app could then break with
  an OS update or wait for one, and every app would see the whole system read-only, which weakens
  the sandbox. Not recommended.

> **Decided (D203), the owner, 2026-12-21:** "2. Yes, we can have a core framework flatpak that
> apps depend on and share." The form (a whole runtime of ours or an extension over the stock
> platform), its name, remote and signing are still the base system's to propose with numbers
> (T245).

**3. Which of our apps are part of the OS rather than installed apps?**
Apps built into the OS are always there, update with the OS, cannot be removed, start without a
sandbox and may run in the background unseen (as you said for Files). Installed apps come from the
store, update on their own and run in the sandbox.
- **Built in: the desktop's own pieces (menu bar, dock, notifications, launcher), Files, Settings
  and the app store. Installed: everything else** (Mail and Calendar, Messages, Photos, Notes, the
  video player, passwords, the browser) (recommended).
- Built in: the desktop's pieces only; Files and Settings as installed apps too.
- Built in: all of our apps.

> **Decided in part (D203), the owner, 2026-12-21:** "3. I think it makes sense for OS + Settings
> + DE to be shipped with the desktop. We can also make these in pure Rust so that we don't need a
> copy of Node outside of flatpak deps." Read as: the desktop's own pieces and Settings ship in the
> OS image ("with the desktop" taken to mean with the OS, which carries the desktop), and what
> ships in the image is to be written in pure Rust, so that Node exists only as a dependency of
> the framework Flatpak. Asked back on T244, the owner answered the same day: "1. Files yes. Store
> I'm not sure. We will be bundling some flatpaks in the image anyway. I'm just unsure about tying
> store updates to OS updates. Could we make some flatpaks non removable maybe? (Just hidable in
> the UI, like on iOS), so that users can't get stuck. 2. I think we'll move the core components
> to Rust anyway, so that shouldn't be a problem. And Node will end up in the image as the flatpak
> shared layer, but if we can avoid having 2 copies of it it's probably for the better. But yes,
> let's keep things TSX for now, with Node in the image. We'll move things to Rust later when
> we've built confidence." So Files ships in the image too, and the image's pieces are TSX for now
> with Node in the image (D203). The owner later corrected the base system's reading of the
> "bundling" sentence: "For flatpaks: I don't think we should ship them as part of OS updates. What I meant is more that some could ship with the base installer. (So that they can be installed as a post-install step)" (the owner, 2026-12-21, as relayed by the base system's coordinator). **Open:** the app store (Q212).

**4. Should an app say why it wants each permission?**
Your first-launch dialog (one dialog listing what the app asks for) could show a short reason
from the app next to each permission, for example "Camera: to scan a document". The app's
developer would write it in the app's settings file.
- **Yes, a reason for each permission, shown in the dialog** (recommended): it costs one line per
  permission for developers, and it helps people decide.
- No, the permission names only.

> **Decided (D204), the owner, 2026-12-21:** "4. Yes, when provided." The dialog shows the app's
> reason beside a permission when the app gives one, and works without one.

The namespace of our apps' ids (`org.rougeos.Files` or another) is T242's question 1 and is not
repeated here.

## 8. Measured on the remote build machine

2026-12-19, in the workflow's Fedora 44 container on the remote machine (aarch64, Node 26.15.0,
the official build that `tests/ci/setup-fedora.sh` installs); two runs of a few seconds, nothing
built:

| Measure | Result |
| --- | --- |
| `node`, official | 153.2 MB |
| `node`, stripped (`strip`) | 117.4 MB; 41.8 MB with `gzip -9`, 26.8 MB with `xz -6` |
| `node -e 0`, official, six runs | 26 ms the first, then 8 to 11 ms |
| `node -e 0`, stripped, three runs | 9 to 11 ms (the same) |
| bubblewrap around `node -e 0` | **not measurable there**: the container may not create user namespaces ("No permissions to create a new namespace"); the sandbox's cost is left to the experiment of section 4, in a VM of our image |

So stripping alone takes the framework from about 195 MB to about 160 MB on disk, and from 45 to
68 MB to 40 to 61 MB to download, with no change to Node's start. A Node of ours that uses the
image's (or the platform's) ICU would take off more (ICU's data is about 30 MB of the binary,
`on-our-image.md`); not measured. The figures in sections 4 and 7 use the official binary, so they
are the upper end.
