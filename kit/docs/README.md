# kit's documents

Every document about the framework, by kind. A **reference** describes the code as it is and is
kept current with it; a **how-to** says how to do something; a **record** is a dated account of a
measurement or an experiment and is not kept current; a **proposal** is a design with something
still to decide or to build.

The line under a proposal's title says its state: open, decided, partly built, built, deferred, or
a study. Whoever changes the state changes the line. A proposal that is built, deferred or a study
keeps its place in `proposals/`, so that links to it hold, and its line here is among the records.

Decisions are not kept here: they are in the repository's `decisions/` and the specs
(`specs/13-app-framework.md` for the framework).

A new document goes under the heading of its kind (records in `records/`, proposals in
`proposals/`) and gets a line here in the same change.

## Reference

| Document | What it covers | The code it describes |
| --- | --- | --- |
| [protocol.md](protocol.md) | The protocol between an interface and the core: operations, batches, props, events, requests, motion | `crates/core/src/protocol.rs`, `props.rs`, `motion.rs`; `packages/react/src/reconciler.ts` |
| [backend.md](backend.md) | Where the line between the core and the renderer runs, what a backend provides, the inspect interface, how Rune is used | `crates/core/src/backend.rs`, `inspect.rs`, `review.rs`; `crates/backend-rune`; `crates/node-host` |
| [threads.md](threads.md) | Where the app's JavaScript runs (a worker by default, D76), one pass per commit, the busy state | `crates/node-host/src/here.rs`, `packages/cli/node/launch.mjs`, `crates/backend-rune/src/busy.rs` |
| [lists.md](lists.md) | The two lists (D70, D81): how each supplies rows, the template list's protocol, and which to choose | `packages/react/src/virtualList.tsx`, `templateList.tsx`, `template.ts`; `crates/core/src/template.rs`; `crates/backend-rune/src/rows.rs` |
| [overlays.md](overlays.md) | The primitives under menus, popovers, tooltips and dialogs | `crates/core/src/overlay.rs`, `crates/backend-rune/src/overlay.rs` |
| [shell-surfaces.md](shell-surfaces.md) | The desktop's own pieces as shell surfaces of an app with no window (`ShellSurface`: level, edge, reserved space, keyboard, pointer), exit 69 where none can be had, and the app's id declared in `package.json` (T242) | `crates/core/src/shell.rs`, `crates/backend-rune/src/shell.rs`, `packages/react/src/shellSurface.tsx`, `packages/cli/node/declaration.mjs` |
| [images.md](images.md) | `Image`: a picture from a file or bytes, fitted to its box (contain, cover, fill, none) and aligned, its size from layout alone, decoded off the frame's path at the size it is drawn at, its formats, its states in inspect (T252) | `crates/core/src/image.rs`, `crates/backend-rune/src/image.rs`, `packages/react/src/image.tsx`, `apps/canvas/entries/images.canvas.tsx` |
| [pictures.md](pictures.md) | Off-screen pictures: `renderPicture(tree, {width, height, scale, appearance})`, a tree rendered into premultiplied pixels with no window on the renderer's CPU painter, one at a time, its failures, inspect `pictures`, its checks and bench (T258) | `crates/core/src/picture.rs`, `crates/backend-rune/src/picture.rs`, `packages/react/src/picture.ts`, `packages/components/test/pictures.py` |
| [painter.md](painter.md) | The desktop's painter: `painter.serve(set, request => tree)`, the pieces of every window's frame and the cursor painted for the compositor, the rules kept on our side, its check against our compositor (T258) | `crates/core/src/painter.rs`, `crates/backend-rune/src/painter.rs`, `packages/react/src/painter.ts`, `packages/components/test/painter.py` |
| [commands.md](commands.md) | Commands (T094): declarations, the shortcut table, scopes and handlers, keys and text fields, controls and menus, the platforms, the menu bar, inspect; what is left out and the owner's choices | `packages/commands`; the command controls in `packages/components`; `crates/core/src/props.rs` (`claims_key`) |
| [component-style.md](component-style.md) | How every component is written: the three sections, Tiwi for every style, props, files and parts (D94); what is open for the owner | every `*.tsx` under `kit/` |
| [app-structure.md](app-structure.md) | Where an app's logic lives: controller hooks beside the components that call them, fakes of them on the canvas (`controller()`, `<Fakes>`), the Tasks app as the worked example (T287) | `packages/react/src/fakes.tsx`; `tools/tasks/src/use*.ts` |
| [app-helper.md](app-helper.md) | The one compiled program an app may carry (`kit.helper`): declaring, finding, starting and packaging it | `packages/cli/node/declaration.mjs`, `package.mjs`, `packages/system/src/appHelper.ts` |
| [review-checklist.md](review-checklist.md) | The rules for a new component, app or canvas entry, one line each, answered yes or no, each pointing to where it is explained; what the structure check covers; conventions no document states yet | every `*.tsx` and app under `kit/` |
| [motion.md](motion.md) | The standard motion (D229): six purposes, each a spring with no bounce, as classes (`motion-*`) and tokens (`--motion-*`); reduced motion; what the framework cannot do yet | `design/theme.css`, `packages/style/utilities.css`, `apps/canvas/entries/motion-set.ts` |
| [drags.md](drags.md) | Elements the user drags (`Draggable`): the constraints they declare, how the interface thread draws them ahead of the app and how the app keeps the last word, the checks; and what is dragged out of a window to another app (`offer`, `takes`) | `crates/backend-rune/src/carried.rs`, `crates/core/src/drag.rs`, `crates/backend-rune/src/draggable.rs`, `drags.rs`, `packages/react/src/drag.ts`, `packages/components/src/draggable.tsx` |
| [scenes.md](scenes.md) | Scenes: moving pictures drawn on the GPU by our own code, as an element (`SceneView`) | `packages/react/src/sceneView.tsx`, `crates/backend-rune/src/scene.rs`, `scene/` |
| [scrolling.md](scrolling.md) | Our scrolling against AppKit: the physics, the scroll bar, the checks | `crates/backend-rune/src/platform.rs`, `scroll_bar.rs`, `scroll_record.rs` |
| [zoom.md](zoom.md) | A view that zooms and pans what is in it (`ZoomView`): using it, what moves how, why each drawn frame is within the edges, its check | `crates/core/src/zoom_view.rs`, `crates/backend-rune/src/zoom_view.rs` |
| [caret.md](caret.md) | The text caret as measured on macOS, and ours | `crates/core/src/theme.rs` (caret tokens), `design/theme.css` |
| [video.md](video.md) | `useVideo` and `<Video>`: what an app is told, how the picture is fitted, what plays (T2632) | `packages/components/src/useVideo.ts`, `video.tsx`, `crates/node-host/src/video.rs`, `crates/video` |
| [terminal.md](terminal.md) | A terminal inside an app: the control, its contract, what is built | `crates/core/src/terminal`, `crates/backend-rune/src/terminal.rs` |
| [web-view.md](web-view.md) | The web view prototype: surfaces, the engine interface, the stand-in engine | `crates/core/src/surface.rs`, `crates/web`, `crates/web-cef`, `crates/node-host/src/web.rs` |
| [canvas-control.md](canvas-control.md) | The canvas's control API, the protocol under the agents' guide | `packages/canvas/node/control`, `packages/inspect` |
| [environment.md](environment.md) | Every environment variable, by group | the whole tree |
| [installer-by-ear.md](installer-by-ear.md) | What the screen reader says on each page of the installer, and how it is walked (T2710) | `desktop/apps/installer`, `desktop/apps/installer/test/orca-walk.py` |
| [on-our-image.md](on-our-image.md) | What the apps and a compositor of ours need from our OS image, checked against it; the plan for kit as image elements (a proposal) | `os/elements` (the image), `crates/node-host` |

Package and crate references live beside their code: `packages/style/README.md` (styling and the
class compiler), `packages/components/README.md` (the component library),
`packages/icons/README.md` (the icon set), `packages/apps/README.md` (opening a file in another app),
`packages/fs/README.md` (a rename and a move that never replace, an open that takes only a regular file),
`packages/pictures/README.md` (pictures an app did not make),
`crates/kit-macros/README.md` (`tiwi!`),
`packages/style/vendor/README.md` (Tiwi, vendored), `patches/rune/README.md` (each patch we carry
on the renderer, and how the fork is rebased).

## How-to

| Document | For |
| --- | --- |
| [changes.md](changes.md) | What changed in the framework that someone writing an app must know: a file an entry in [changes/](changes/), the history to 2026-12-28 on the page; how an app's need reaches the framework |
| [making-an-app.md](making-an-app.md) | Making an app: `kit-react create` from the template app, building, starting and checking it, running it on macOS and on our OS, where apps live, what is decided and what is missing (T244) |
| [design-rounds.md](design-rounds.md) | Working on a visual change with the owner: the preview, the thread, and the checks only after the look is right (T295) |
| [ci.md](ci.md) | Pushing a branch and reading the workflow's checks (D79); what each job runs; the behaviour shards |
| [remote.md](remote.md) | Builds and targeted checks on the remote build machine |
| [../apps/canvas/README.md](../apps/canvas/README.md) | Running the canvas: in the Linux VM, natively on the Mac, headless; writing entries |
| [linux-vm.md](linux-vm.md) | Opening the canvas in the Linux guest in UTM, and what it can and cannot tell about how Linux feels |
| [../apps/canvas/AGENTS.md](../apps/canvas/AGENTS.md) | Agents: looking at, measuring and adjusting any part of a canvas entry |
| [../README.md](../README.md) | Setting up, building, running the demo, running the checks; where things go |

## Records

Dated accounts, kept for their numbers and their reasoning; not updated when the code moves on.

| Document | Of |
| --- | --- |
| [records/app-memory.md](records/app-memory.md) | Where an app's memory goes, for two apps and a piece of the desktop: by kind, by who holds it, the cuts with what each saves and costs (T421), and why no app is collected at rest (T1086) |
| [records/accessibility-cost.md](records/accessibility-cost.md) | What keeping the accessibility tree costs a first visit (T088, T089) |
| [records/shards.md](records/shards.md) | The behaviour shards: each part's measured time, and how the number of shards grew |
| [records/component-structure-audit.md](records/component-structure-audit.md) | Every component against the one structure, and the plan that converted them (T161) |
| [icons-at-1x.md](icons-at-1x.md) | Icons at scale 1: fitted to whole pixels, how it is built and what it was chosen from (T034, T041; D68) |
| [macos-scrolling-values.md](macos-scrolling-values.md) | macOS scrolling's constants and formulas, as the target for ours |
| [perf-review/2026-12-22.md](perf-review/2026-12-22.md) | The first weekly review of the framework's and the compositor's bottlenecks, the build system and the product, with its ranked cuts (T389) |
| [organization-review/2026-12-23.md](organization-review/2026-12-23.md) | The weekly review of how kit and the desktop are organized, ranked, with what to do about each (T1022) |
| [renderer-upstream/2026-12-27.md](renderer-upstream/2026-12-27.md) | What the renderer's upstream did since 2026-12-24, which of its open reports concern our pin, and why the move stays in January (T1950) |
| [renderer-upstream/2026-12-24.md](renderer-upstream/2026-12-24.md) | What the renderer's upstream did since 2026-12-21, a trial of our patches on its head, and when to move (T385) |
| [renderer-upstream/2026-12-21.md](renderer-upstream/2026-12-21.md) | Where the renderer's upstream went in a week, against what we build on it (T042) |
| [proposals/databases-going-back.md](proposals/databases-going-back.md) | What an app of the version before does with a database a newer one wrote: today's files, the rule for the version number, what "only adds" means, two-image changes, the check (T2919) |
| [proposals/pill-ends.md](proposals/pill-ends.md) | The longer end of a pill, as designed with the owner (T347) |
| [proposals/wallpaper-tint.md](proposals/wallpaper-tint.md) | The round on windows tinted by the wallpaper (T612); how the tint works is in [protocol.md](protocol.md) |
| [proposals/wide-gamut.md](proposals/wide-gamut.md) | A study of P3 color (T531): what each of our colors gains, a form for the tokens, what the renderer, the compositor and other toolkits' apps do with color, memory, the order of the work and the owner's question |
| [proposals/localization-study.md](proposals/localization-study.md) | The first study for Q86: message syntax, formatting in the core, right-to-left layout, the canvas, costs. Its sections 2 and 15 describe the code as it was when it was written (2026-12-15); its sections 4 and 10 are superseded by the proposal above. |
| [proposals/inline-text.md](proposals/inline-text.md) | Runs inside a text element: styled words, links and inline icons in one paragraph; what the renderer offers, the styles a run may carry, the core's paragraph and its arrangements for localization (T169, 2026-12-18) |
| [proposals/developer-experience-notes.md](proposals/developer-experience-notes.md) | Where writing an app is awkward today, in TSX and in Rust, found while writing the canvas's code examples; and the choices spec 13 leaves open for the Rust interface (T148, 2026-12-18) |
| [proposals/window-animations.md](proposals/window-animations.md) | Which opening and closing animation windows get (T146): the reference (the phone's app launch), other desktops' numbers, the readings tried on the canvas page, the 3D style properties and what they cost. |
| [proposals/framework-on-the-image.md](proposals/framework-on-the-image.md) | The framework on our image as elements (T257): the native module and what its compile costs the image build, how TSX becomes JavaScript with no network and pinned inputs, the layout under `/usr`, the background as the first installed piece, stages |
| [proposals/controls-inventory.md](proposals/controls-inventory.md) | Which controls to build next: SwiftUI's standard controls and its fancier pieces (the animated number, symbol effects, gauges) against the library and the renderer, in six groups for the owner to choose from (T177, 2026-12-18) |
| [proposals/drag-constraints.md](proposals/drag-constraints.md) | How an app declares where a dragged element may go, after Floating UI: an ordered list of small constraints the interface thread evaluates, the place it gives sent back to the app, fourteen cases written with it, for the owner's choice (D206, T135, 2026-12-21); chosen in D233, and built as [drags.md](drags.md) says |
| [proposals/app-lifetime.md](proposals/app-lifetime.md) | An app that outlives its last window, and a launch that reaches the running app: what an app declares, where its state lives (measured: a kept process against a helper, a reopen against a cold start), several windows, the freedesktop application interface on the session bus and who can call it, activation tokens, starting, stopping and failures, what it asks of the compositor and the base system, the smallest build and the owner's questions (T486, 2026-12-22) |
| [proposals/second-start.md](proposals/second-start.md) | How a second start of an installed app reaches the copy that is open, and why another app's cannot: what the bus says through Flatpak's proxy, the app's own folder as the proof, file paths, updates, and the image's programs with a private `/tmp` (the design, its measurements and what the image still has to show, T661, 2026-12-23) |
| [proposals/opens.md](proposals/opens.md) | What an app opens (T558): `kit.opens` as MIME types, a path's kind by `stat` and the MIME database's globs, the one place it opens them in (`kit.opensWithin`, T630), an open launch the app does not declare refused before any of its code runs (a start by the bus that waits for its first call), `MimeType=` in the desktop entry; what stays open (a refusal after the check, defaults by kind) |
| [proposals/first-content.md](proposals/first-content.md) | A window's first presentation waits for its first content (T590): `<Window isLoading>`, a bound of 150 ms from the first commit, where the gate is (opening the window at release measured and failed on the GPU painter; the first present held by a renderer patch), every window held until its first commit with a bound of 1 s, a close and a second launch during the hold, the checks; React's own notion of content as a possible second step (2026-12-23) |
| [proposals/installed-apps.md](proposals/installed-apps.md) | The installed apps, and starting one by its id (T773): one list for everyone, the two facts it gains, `startApp` and its answers, what a sandboxed app can reach |
| [proposals/open-file.md](proposals/open-file.md) | Opening a file from an app (T625, step 1): what an app calls (`openFile`, `openFileWith`, `appsForFile`, and for several files `openFiles`, T850), a path as text or exact bytes, each result by name, where the code lives |
| [proposals/hybrid-components.md](proposals/hybrid-components.md) | Hybrid apps: components written in Rust inside an app and used typed from TSX; what a developer writes, three places the component could run, four ways to produce its TypeScript types, loading and shipping its native part, the path to an all-Rust app, a prototype of the type generation; for the owner's choice (T395, 2026-12-22) |
| [proposals/held-input.md](proposals/held-input.md) | Input in order: a press or a key that comes while the app is still answering the one before is held until the app has answered; what is held, what never waits, the bound, the cost and the checks (T444, 2026-12-22; the choices are the kit coordinator's) |
| [proposals/window-content-size.md](proposals/window-content-size.md) | A window whose first size comes from its document: the prop an app writes (`initialContentSize`), what bounds it, a point against a screen pixel, a restored window, a second document, a slow one, and the checks; built, but for reading the display's scale (T668, 2026-12-23) |
| [proposals/several-surfaces.md](proposals/several-surfaces.md) | Several desktop surfaces, and later several windows, in one program (T808, T820): what it costs in memory, measured against one program each; one tree with several roots, the events that name their root, what the backend keeps for each, what a window needs besides, the checks and the order (a design, 2026-12-23) |
| [proposals/app-names.md](proposals/app-names.md) | An app's name in the menu bar from what it installed (T613); built, and described in `desktop/system/README.md` |
| [proposals/app-icons.md](proposals/app-icons.md) | An installed app's icon, beside its name (T869) |
| [proposals/system-values.md](proposals/system-values.md) | The study behind `@rouge-kit/system` (T556, D228) |
| [proposals/system-menus.md](proposals/system-menus.md) | The Mac's own menus on a Mac (T624) |
| [proposals/menu-exit.md](proposals/menu-exit.md) | Menus and popovers that leave with the standard exit: what a closed menu still does while it fades, a menu that takes another's place, what to look at, the checks (T760, 2026-12-23) |
| [proposals/overlay-surfaces.md](proposals/overlay-surfaces.md) | Menus and popups in a surface of their own, past the window's edge (T535); built behind a switch ([overlays.md](overlays.md)) |
| [proposals/offscreen-pictures.md](proposals/offscreen-pictures.md) | The design behind [pictures.md](pictures.md) and [painter.md](painter.md) (T258) |
| [proposals/image.md](proposals/image.md), [shell-surfaces.md](proposals/shell-surfaces.md) | Two proposals replaced by the references of the same names ([images.md](images.md), [shell-surfaces.md](shell-surfaces.md)); their text is in the files' history (T252, T242) |
| [proposals/autocorrect.md](proposals/autocorrect.md), [autocorrect-data.md](proposals/autocorrect-data.md) | Autocorrect in text fields and its word lists (T314, T343, D216) |

`threads.md`, `scrolling.md` and `caret.md` also hold measurements of their time beside the
reference; the parts dated in their text are records.

## Proposals

| Document | Open question |
| --- | --- |
| [proposals/shares.md](proposals/shares.md) | Files on a share (T2381): calls that never hold up an app when the server is gone. A small process for each connection, how a call and a save end, when further calls are refused, an app in a sandbox, the cost, what the base's state file must say (a plan, nothing is built, 2026-12-28) |
| [proposals/first-account.md](proposals/first-account.md) | The first account of a new computer, for the setup program (T1817; built, not tried on the image yet): one operation from the password to the signed-in person, its states and their moves, every way it can end, where the password and the recovery key are held, the stand-in for Apps, the checks, and what OS and Apps agreed to |
| [proposals/command-key.md](proposals/command-key.md) | Command as the key for shortcuts on our desktop (T1796): which key it is on a PC's keyboard, what our apps do (being built), what apps of other makers get, what was tried |
| [proposals/localization.md](proposals/localization.md) | The localization interface a developer writes (`<Tr>`, `tr`, `tr!`), the tooling and the catalog files, with a survey of the leading libraries; for the owner's review (Q86, T165, 2026-12-18) |
| [proposals/app-skeleton.md](proposals/app-skeleton.md) | An app outside `kit/`: where it lives, its declaration, the commands to create, run, check and build it, and packaging for our OS (a Flatpak runtime of ours, bundling, the host's copy, system apps in the image), with measured sizes and questions for the owner (T244, 2026-12-19) |
| [proposals/back-swipe.md](proposals/back-swipe.md) | Two fingers sideways on a touchpad as Back and Forward, how it tells itself from a scroll, when it counts, and three looks for the owner's choice (T548, 2026-12-23) |
| [proposals/interface-thread-code.md](proposals/interface-thread-code.md) | Whether code the app writes can run on the interface thread (JavaScript worklets, Rust functions): our threads, what others do, five ways with their costs, and a spike measuring calls on the main thread's own JavaScript engine; for the owner's choice (D206, T135, 2026-12-21) |
| [proposals/default-apps.md](proposals/default-apps.md) | Which app opens a kind of file, and how the person changes it (T558, part 2): the standard files (desktop entries' `MimeType=`, the MIME cache, the person's `mimeapps.list`), one way to open a file with named outcomes, the chooser, Settings, what must never be reachable, what it asks of the base system and the apps |
| [proposals/work-under-way.md](proposals/work-under-way.md) | Work under way (T858, the interface only): a window that cannot be closed for a time, a question before the app quits, the app's line in the login service's list and the desktop's question before a sign-out; what Files and the base system are asked to agree on |
| [proposals/app-states.md](proposals/app-states.md) | An app that is opening, does not answer, or quit by a fault (T662, a design, its first step built): the states, who knows each, how the compositor's question reaches the app's code, Force Quit, and what the menu bar shows until there is a dock |
| [proposals/settings-links.md](proposals/settings-links.md) | An app invites the person to a page of Settings (T646): a link scheme or an action, the page names, sandboxed callers, what bounds repeated invitations. |
| [proposals/show-in-files.md](proposals/show-in-files.md) | Show in Files with an answer (T1041): a request that Files answers, its four answers, who proves which item it is, what the storage reading must give, the tests |
| [proposals/file-dialogs.md](proposals/file-dialogs.md) | Open, Save and Open With for every app (T625, step 2): who answers the portal for the dialogs that Files draws, and what the asking app gets when Files crashes or hangs |
| [proposals/emoji-picker.md](proposals/emoji-picker.md) | The system's emoji picker (T616): how four systems do it, the layout, search (measured at the full set), categories, skin tones, recents, keys, placement, accessibility; the system shape (text-input in the compositor, a private protocol for the picker) with its threat questions; the candidate data sets; the owner's questions (2026-12-23, the panel's design settled) |
| [proposals/quick-look.md](proposals/quick-look.md) | Quick Look: the interface an app calls (`<QuickLook>`), why it holds wherever the panel is drawn, the keyboard, what the framework lacks for it, and the bars proposed; for the kit coordinator to rule on (T102, 2026-12-23) |
| [proposals/now-playing-artwork.md](proposals/now-playing-artwork.md) | The picture of what is playing: who finds, fetches and decodes what a player names, which addresses are followed, the bounds, and what is seen (T677, 2026-12-23) |
| [proposals/pictures.md](proposals/pictures.md) | Pictures and PDF pages an app did not make: the one call to the base's confined helper, what is believed of its answer, the panel's and the Flatpak's steps after it (T681) | `packages/pictures` |
| [proposals/several-windows.md](proposals/several-windows.md) | Several windows in one app (T820): what an app writes, what a view keeps when it moves to a window of its own, closing, launches and commands with several, what each window costs, how it is built and in what order (accepted, being built) |
| [proposals/restoring-apps.md](proposals/restoring-apps.md) | The apps and their windows come back after a restart (T426, T423; a design, nothing built): who remembers what, the order they come back in, the picture of each window until it is there, a window's `id` on its way to the compositor, a display that is gone, what stops a restore that fails |
| [proposals/copying-a-folder.md](proposals/copying-a-folder.md) | Copying a folder with all it holds (T1164): what Files does with what there is, the one operation that was missing (built), what can come between two calls, how a copy never goes into itself, each case, the bounds, what a stopped copy leaves |
| [proposals/dev-environment-clipboard.md](proposals/dev-environment-clipboard.md) | Copy and paste in a dev environment (T1031, T1008, D435; decided but for one point, nothing built): what goes through Terminal, the tools that scripts call, and why a program never reads what was copied |
| [proposals/typing-chinese-and-korean.md](proposals/typing-chinese-and-korean.md) | Typing Chinese and Korean on a new computer (T1922; a proposal, nothing built): the engines that could ship with their licenses, the framework around them, the way to the apps, what an engine may see, how a person switches; three choices for the owner |
| [proposals/hidden-from-captures.md](proposals/hidden-from-captures.md) | A window that stays out of recordings, screenshots and the pictures kept for a restart (T1139; decided for the kept pictures, the rest a proposal, nothing built): who sets the mark, what a capture shows instead, which apps' windows are pictured, and how an app says no |
| [proposals/desktop-program.md](proposals/desktop-program.md) | The desktop's one program (T809, D236): how a part is written and started, and the order they are built in; the menu bar runs in it |
| [proposals/desktop-database.md](proposals/desktop-database.md) | The desktop's one database (T1864, D258): its tables and who writes each, the files behind them, which live values go in; the notifications are in it |
| [proposals/bluetooth.md](proposals/bluetooth.md) | Bluetooth in the menu bar, with pairing (T2224): what a person does, the base's service between the desktop and BlueZ, the dialogs, names, sound, and the pieces in order |
| [proposals/notifications-and-controls.md](proposals/notifications-and-controls.md) | Notifications and the Control Center on the real desktop (T1599; a design, nothing built): the tiles and their services, who receives what apps send and with which limits, what is kept, the crop, the steps; how long notices are kept is the owner's |
| [proposals/bar-center-piece.md](proposals/bar-center-piece.md) | The bar's middle as a real part of the shell (T555): where its values come from |
| [proposals/app-commands-on-the-desktop.md](proposals/app-commands-on-the-desktop.md) | App menus in the desktop's bar and launcher by DBusMenu, for our apps and others' (T741, T2300): the way of a menu and of a press, who may ask, limits, build order; nothing built |
| [proposals/live-scene-values.md](proposals/live-scene-values.md) | A scene's numbers changed while it runs, for a design round (T295); not built |
| [proposals/hyphens.md](proposals/hyphens.md) | A hyphen where a word longer than its line is cut (T958): the soft hyphen, which is drawn; and patterns by language, their data, licenses and sizes |
| [proposals/kept-props.md](proposals/kept-props.md) | What the core keeps of what it was sent, weighed: a list's records, equal class lists, the other props (T1100); not built |
| [proposals/emoji-size.md](proposals/emoji-size.md) | Emoji as large as the Mac's at every text size (T131): the Mac's rule, the font at 84% and the renderer's rule that land together, what differs from text, and what it costs |
| [proposals/password-field.md](proposals/password-field.md) | A password field whose text the app never has (T1825, D248; settled, nothing built): what an app writes, where the text is from the key to the service, the fixed list of calls that take one, and what the field does not protect from |
| [proposals/web-view-component.md](proposals/web-view-component.md) | A web page inside an app, as a developer writes it (T1658; a design, nothing built beyond the first proof): the page as an object, its state, the questions a page asks, sign-ins, and what the browser needs beyond it |
| [proposals/web-view-engine.md](proposals/web-view-engine.md) | The engine under it (T1659; a study): how Chromium is embedded, its sandbox inside an app's, what a machine that builds it must be and costs, security updates. The trial of the sandbox is in `desktop/web-runtime-eval/sandbox-probe` (T1676) |
| [proposals/web-view-frames.md](proposals/web-view-frames.md) | A page's picture from the engine to our screen on Linux (T1660; a study): the way of a frame, its pace, films, memory; its code follows in a later build |
| [proposals/kept-props.md](proposals/kept-props.md) | What the core keeps of what it was sent, weighed: a list's records, equal class lists, the other props (T1100); the first two are built |
| [screen-corners.md](screen-corners.md) | A look to try: the whole desktop rounded at its corners (T133) |
| [proposals/launcher.md](proposals/launcher.md) | The launcher's first step (T972): who shows the installed apps, the key, the surface, what it shows, kept warm, its checks. Ruled on and being built. |
| [proposals/paged-scrolling.md](proposals/paged-scrolling.md) | A scroll area that moves by pages (T1605): the props, what a stroke, the wheel and the keys do, what it takes to build. The shape is agreed, nothing is built. |
| [proposals/live-visualizer.md](proposals/live-visualizer.md) | A few bars from the sound the computer plays (T1614): how the sound is read, when, how far the bars lag, what an app can learn through it. Step 1 accepted; step 2 is `sound.levels` in `desktop/system`. |
| [proposals/app-frame-cost.md](proposals/app-frame-cost.md) | What an app's own frame costs and what to cut (T1568): measured and ranked. The first cut is made, the others are proposals. |

## The design language

In [`../design/`](../design/README.md): the character of the look and the owner's decisions
(`README.md`), the tokens (`theme.css`, read by both style resolvers and the core, and
`tokens.md`), each component's anatomy and behavior (`components.md`), the inventory, the gaps
measured on 2026-12-15 (`gaps.md`, a record), the icon research and the sources of our filled
twins (`icons/`), and the cursor research (`cursors.md`, `cursors/`).
