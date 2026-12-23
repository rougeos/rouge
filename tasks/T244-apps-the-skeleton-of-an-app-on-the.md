---
id: T244
title: Apps: the skeleton of an app on the framework, and how it is packaged for our OS (proposal first)
status: in-progress
owner: app skeleton agent (the prototype windows agent)
area: kit
created: 2026-12-19
updated: 2026-12-22T07:37Z
blocked: the coordinator: stage 1 is on main; stage 2 (one npm workspace at the repository's root) moves the lock file under every branch in flight and the image's element, so it waits until the renderer update and the play image's pins have landed, and for a time agreed with the base system's coordinator
---

## Goal

Brick 4 of the desktop part's plan, the piece with no task yet: the written path for an app that does not live in kit/apps.

The apps' coordinator, on its first day, needs to know how an app on the framework is created, laid out, built, run while developing (on macOS and on our OS), tested, and packaged for our OS.

Spec 13 says packaging is not designed ('a Node app as a Flatpak', spec 03: every app the user installs is a Flatpak, D21).

This task is the proposal, with the options and their costs measured where they can be, and the questions that are the owner's put to the owner;

then the skeleton itself (a template app and the command that makes one), once the proposal is agreed.

## Choice

Recorded from your answer:

our apps live in this repository;

installed apps share one framework Flatpak that we deliver and sign;

the desktop and Settings ship in the OS image;

permission reasons are shown when an app provides one.

Two things in your third point need your word before I plan on them.

(1) Files and the app store. You named the OS, Settings and the desktop for the image, and not these two. The proposal had both in the image.
(a) Both in the image, like Settings: Files is tied to the desktop (its preloading, later the file dialogs), and the store has to be there to install anything else.
(b) Files in the image, the store as an installed app.
(c) Both as installed apps.
Recommended: (a).

(2) Pure Rust for everything in the image, so the image carries no Node. It fits what you decided before (the desktop is written in Rust eventually and may be prototyped in TypeScript).

What it costs, measured today: the Rust interface for writing apps is not built yet. Only its style macro exists. The component library is 43 components, all in TSX.

So a Node-free image needs the Rust interface and the components those pieces use: the largest piece of work not yet started.

What it saves: Node and the JavaScript side in the image (about 200 MB on disk) and memory in every desktop process (the frame painter is about 100 MB resident on Node today; the Rust figure is not measured).

The question is the order.

(a) Keep designing in TSX on the canvas, where you judge things, and let the test image carry Node meanwhile. Start the Rust interface now as its own track, design proposal first.

Each built-in piece is rewritten in Rust once its design has settled, and Node leaves the image with the last one.

(b) Rust interface first: no new built-in piece is written in TSX, and the first desktop on the image comes later.

(c) Keep TSX for the built-in pieces and Node in the image; no pure Rust.

Recommended: (a).

1. As recommended: Files and the store in the image (1a); design in TSX now, Rust interface started as its own track (2a)
2. 1a, but Rust interface first (2b)
3. Something else (I'll write it)

Lean: 1

## Answer

- 2026-12-21T03:25Z wrote: 1. Files yes. Store I'm not sure. We will be bundling some flatpaks in the image anyway. I'm just unsure about tying store updates to OS updates. Could we make some flatpaks non removable maybe? (Just hidable in the UI, like on iOS), so that users can't get stuck. 2. I think we'll move the core components to Rust anyway, so that shouldn't be a problem. And Node will end up in the image as the flatpak shared layer, but if we can avoid having 2 copies of it it's probably for the better. But yes, let's keep things TSX for now, with Node in the image. We'll move things to Rust later when we've built confidence.

## Done when

- [x] A proposal read by the coordinator: where an app lives (in this repository or its own), its layout and declaration (id, name, icon, windows), the commands to create, run, check and build it;
  - how it runs while developing on macOS and inside our OS image;
  - and packaging for our OS: the options (the framework and Node as a Flatpak runtime or extension shared by our apps, bundled in each app, or provided by the host image to first-party apps), each with size, start time, update story and what it needs from the base system, measured where possible.
- [x] The owner's choices put to the owner through the inbox, with a recommendation.
- [ ] Built after the choices: a template app and a command that creates one, a doc for the apps' coordinator, and one existing app (the Tasks app) moved onto it as the proof;
  - checked by the coordinator and on main.

## Log

- 2026-12-19T05:39Z started
- 2026-12-19T05:43Z Read the specs (03, 13, 15-17), kit docs and the CLI; measured sizes from existing builds under build/ (Node 26.15 arm64, the arm64 native module, the Tasks bundle, the fonts);
  - read Flatpak's docs and source for extensions, BaseApps, host-os and reserved paths, and freedesktop-sdk's flatpak_image elements
- 2026-12-19T05:46Z Proposal pushed to kit/t244 (kit/docs/proposals/app-skeleton.md); measuring Node stripped and its start on the remote machine
- 2026-12-19T05:47Z Measured on the remote machine: Node 26.15 arm64 stripped 117.4 MB (26.8 MB xz, 41.8 MB gzip) against 153.2 MB; node -e 0 in 8 to 11 ms either way;
  - bubblewrap could not run in the container (no user namespaces), so the sandbox's start cost is left to the experiment.
  - Proposal complete on kit/t244 at 37f9205b: recommendation (d) system apps and the shell in the image, (a) a Flatpak runtime of ours for other first-party apps;
  - four questions for the owner in section 7, for the coordinator to put in the inbox
- 2026-12-19T05:48Z The proposal is written (kit/docs/proposals/app-skeleton.md on kit/t244, read by the coordinator): first-party apps in a top-level apps/ folder of this repository sharing one workspace with the framework;
  - the shell's pieces, Files, Settings and the app store as elements of the image, not Flatpaks;
  - every other first-party app a small Flatpak on a Flatpak runtime of ours holding Node, the native module and the fonts (about 195 MB on disk, 45 to 70 MB to download; an app's bundle a third of a megabyte).
  - Measured: the sizes; not measured: start time in the sandbox, and several facts about Flatpak marked as assumed, with an experiment that would check them.
  - Two of the owner's questions land on the base system (a runtime, a remote, signing; unsandboxed system apps), so its coordinator is asked first;
  - the question about reasons in the permission dialog is passed to it.
- 2026-12-19T05:48Z checked: A proposal read by the coordinator: where an app lives (in this repository or its own), its layout and declaration (id, name, icon, windows), the commands to create, run, check and build it;
  - how it runs while developing on macOS and inside our OS image;
  - and packaging for our OS: the options (the framework and Node as a Flatpak runtime or extension shared by our apps, bundled in each app, or provided by the host image to first-party apps), each with size, start time, update story and what it needs from the base system, measured where possible.
- 2026-12-19T05:49Z asked: Four choices about how our apps are built and delivered, so the apps coordinator has a path on its first day.
  - The proposal is kit/docs/proposals/app-skeleton.md (branch kit/t244); the OS coordinator has read the recommendation and agrees with it.
  - Pick the first option to take all four as recommended, or answer any of them in a note. 1. WHERE OUR APPS' CODE LIVES.
  - Recommended: in this repository, in a new top-level 'apps' folder next to the framework, so an app and the framework change together while the framework has no releases.
  - The alternative is a repository per app. 2. HOW INSTALLED APPS GET THE FRAMEWORK.
  - An app needs Node and our drawing engine: about 200 MB on disk, 45 to 70 MB to download. An app itself is a third of a megabyte.
  - Recommended: one shared copy that apps install with them, delivered and signed by us (ten apps cost about 200 MB, not 2 GB, and a framework fix reaches every app at once).
  - Not recommended: the framework inside every app, or apps using the OS's built-in copy (that weakens the sandbox and ties apps to OS updates).
  - Only the direction is asked here; its exact form comes later from the OS coordinator with numbers. 3. WHICH APPS ARE PART OF THE OS.
  - Recommended: the desktop's own pieces (menu bar, dock, notifications, launcher), Files, Settings and the app store are built into the OS image: always there, updated with the OS, not sandboxed.
  - Everything else of ours (Mail and Calendar, Messages, Photos, Notes, the video player, passwords, the browser) is an installed app from the store, sandboxed, updated on its own.
  - This also answers your earlier idea of delivering the desktop as a Flatpak so it updates apart from the base image: the recommendation is no. The desktop's pieces are tied to the compositor and the session they were tested with;
  - the trade is that the desktop updates only with the OS, whose updates are atomic, download only what changed, and can be rolled back.
  - The OS coordinator's conditions for unsandboxed Files and Settings: they hold no privilege of their own, and anything that reads content the user did not write (thumbnails, previews, archives) runs in a sandboxed helper, never inside the app.
  - 4. PERMISSION REASONS. Should the first-launch permission dialog show a short reason written by the app next to each permission ('Camera: to scan a document')?
  - Recommended: yes, shown as the app's own words, and the dialog still works without one.
  - (1: All four as recommended; 2: As recommended, except what I write in the note; 3: Let's talk first: questions in the note)
- 2026-12-19T05:49Z The base system's coordinator agrees with the recommendation and will build the shared framework piece (its task T245), with three points written into what the owner is asked:
  - only the direction of 'one shared copy' is asked, its form (a whole runtime of ours, or an extension over the stock platform), remote, signing and name come later from it with numbers;
  - the shell's pieces in the image answers 'no' to the owner's earlier idea of the desktop as a Flatpak, and says so;
  - unsandboxed Files and Settings are acceptable if they hold no privilege, parse no foreign content in-process (a sandboxed helper does) and take the unit protections that cost nothing.
  - The runtime's Node and the image's are one element. The four questions are in the owner's inbox.
- 2026-12-19T05:50Z Folded in the base system's points at 72205f64 on kit/t244: option (a) now one shared copy of the framework with its form open as two sub-options (a whole runtime from our pin, or an extension over the stock Freedesktop Platform; form, name, remote and signing the base system's, T245);
  - one Node element (T231) for the image and the shared piece; apps run from the image's copy in the dev image, unsandboxed, until it exists;
  - three conditions for system apps that are not sandboxed and why the shell ships with the image; one placeholder namespace.
  - Waiting for the owner's answers
- 2026-12-19T10:14Z For the store's and Settings' design (from the base system's trial of how the session is assembled, its T255, 2026-12-19): (1) a per-user Flatpak override is applied after the system's reset, so with one an app can be given the person's config folder or the runtime folder;
  - the store and Settings write only restrictions into per-user overrides, never a grant outside the person's visible folder; the base system's coordinator was asked to enforce this and not rely on it.
  - (2) Flatpak's exports folder is first on the session's list of data folders: anything that searches that list trusts what apps export; one look in the store's design.
- 2026-12-21T02:07Z reworded: Four choices about how our apps are built and delivered, so the apps coordinator has a path on its first day.
  - The proposal is kit/docs/proposals/app-skeleton.md (branch kit/t244); the OS coordinator has read the recommendation and agrees with it.
  - Pick the first option to take all four as recommended, or answer any of them in a note.
  - (1) WHERE OUR APPS' CODE LIVES.
  - Recommended: in this repository, in a new top-level 'apps' folder next to the framework, so an app and the framework change together while the framework has no releases.
  - The alternative is a repository per app.
  - (2) HOW INSTALLED APPS GET THE FRAMEWORK. An app needs Node and our drawing engine: about 200 MB on disk, 45 to 70 MB to download.
  - An app itself is a third of a megabyte.
  - Recommended: one shared copy that apps install with them, delivered and signed by us (ten apps cost about 200 MB, not 2 GB, and a framework fix reaches every app at once).
  - Not recommended: the framework inside every app, or apps using the OS's built-in copy (that weakens the sandbox and ties apps to OS updates).
  - Only the direction is asked here; its exact form comes later from the OS coordinator with numbers.
  - (3) WHICH APPS ARE PART OF THE OS.
  - Recommended: the desktop's own pieces (menu bar, dock, notifications, launcher), Files, Settings and the app store are built into the OS image: always there, updated with the OS, not sandboxed.
  - Everything else of ours (Mail and Calendar, Messages, Photos, Notes, the video player, passwords, the browser) is an installed app from the store, sandboxed, updated on its own.
  - This also answers your earlier idea of delivering the desktop as a Flatpak so it updates apart from the base image: the recommendation is no. The desktop's pieces are tied to the compositor and the session they were tested with;
  - the trade is that the desktop updates only with the OS, whose updates are atomic, download only what changed, and can be rolled back.
  - The OS coordinator's conditions for unsandboxed Files and Settings: they hold no privilege of their own, and anything that reads content the user did not write (thumbnails, previews, archives) runs in a sandboxed helper, never inside the app.
  - (4) PERMISSION REASONS. Should the first-launch permission dialog show a short reason written by the app next to each permission ('Camera: to scan a document')?
  - Recommended: yes, shown as the app's own words, and the dialog still works without one.
  - (1: All four as recommended; 2: As recommended, except what I write in the note; 3: Let's talk first: questions in the note)
- 2026-12-21T03:20Z answered: 1. Yes. 2. Yes, we can have a core framework flatpak that apps depend on and share. 3. I think it makes sense for OS + Settings + DE to be shipped with the desktop.
  - We can also make these in pure Rust so that we don't need a copy of Node outside of flatpak deps. 4. Yes, when provided.
- 2026-12-21T03:22Z asked: Recorded from your answer: our apps live in this repository; installed apps share one framework Flatpak that we deliver and sign;
  - the desktop and Settings ship in the OS image; permission reasons are shown when an app provides one.
  - Two things in your third point need your word before I plan on them.
  - (1) Files and the app store. You named the OS, Settings and the desktop for the image, and not these two.
  - The proposal had both in the image. (a) Both in the image, like Settings: Files is tied to the desktop (its preloading, later the file dialogs), and the store has to be there to install anything else. (b) Files in the image, the store as an installed app. (c) Both as installed apps.
  - Recommended: (a).
  - (2) Pure Rust for everything in the image, so the image carries no Node. It fits what you decided before (the desktop is written in Rust eventually and may be prototyped in TypeScript).
  - What it costs, measured today: the Rust interface for writing apps is not built yet. Only its style macro exists.
  - The component library is 43 components, all in TSX. So a Node-free image needs the Rust interface and the components those pieces use: the largest piece of work not yet started.
  - What it saves: Node and the JavaScript side in the image (about 200 MB on disk) and memory in every desktop process (the frame painter is about 100 MB resident on Node today; the Rust figure is not measured).
  - The question is the order. (a) Keep designing in TSX on the canvas, where you judge things, and let the test image carry Node meanwhile.
  - Start the Rust interface now as its own track, design proposal first.
  - Each built-in piece is rewritten in Rust once its design has settled, and Node leaves the image with the last one. (b) Rust interface first: no new built-in piece is written in TSX, and the first desktop on the image comes later. (c) Keep TSX for the built-in pieces and Node in the image;
  - no pure Rust. Recommended: (a).
  - (1: As recommended: Files and the store in the image (1a); design in TSX now, Rust interface started as its own track (2a); 2: 1a, but Rust interface first (2b); 3: Something else (I'll write it))
- 2026-12-21T03:22Z The owner, 2026-12-21: (1) apps in this repository: yes.
  - (2) 'Yes, we can have a core framework flatpak that apps depend on and share.'
  - (3) 'I think it makes sense for OS + Settings + DE to be shipped with the desktop. We can also make these in pure Rust so that we don't need a copy of Node outside of flatpak deps.'
  - (4) 'Yes, when provided.'
  - Asked back on two points of (3): whether Files and the store are in the image, and the order for pure Rust (the Rust interface is a README and a style macro today; the library is 43 TSX components).
- 2026-12-21T03:23Z Preparing the landing of the owner's answers on kit/t244 (merged main): marking the proposal, drafting the decision records (next free ids from D203) and the spec changes
- 2026-12-21T03:25Z Landing prepared on kit/t244 at 6da04b76 (main merged): D203 (our apps in this repository; one framework Flatpak for installed apps; the desktop and Settings in the image, pure Rust as the direction; refines D21, D73) and D204 (a reason per permission when given; refines D143, answers Q141 (e));
  - specs 03, 13, 17 and both indexes; Q212 (Files and the store) and Q213 (the order for pure Rust) added as open;
  - the proposal marked with the owner's words. For the coordinator to read
- 2026-12-21T03:25Z answered: 1. Files yes. Store I'm not sure. We will be bundling some flatpaks in the image anyway.
  - I'm just unsure about tying store updates to OS updates. Could we make some flatpaks non removable maybe?
  - (Just hidable in the UI, like on iOS), so that users can't get stuck. 2. I think we'll move the core components to Rust anyway, so that shouldn't be a problem.
  - And Node will end up in the image as the flatpak shared layer, but if we can avoid having 2 copies of it it's probably for the better. But yes, let's keep things TSX for now, with Node in the image.
  - We'll move things to Rust later when we've built confidence.
- 2026-12-21T03:26Z The owner's second answer, 2026-12-21: Files in the image: yes.
  - The store: not sure ('I'm just unsure about tying store updates to OS updates. Could we make some flatpaks non removable maybe? (Just hidable in the UI, like on iOS), so that users can't get stuck.');
  - the base system's coordinator is asked whether bundled, non-removable Flatpaks can be provided. Rust: 'let's keep things TSX for now, with Node in the image.
  - We'll move things to Rust later when we've built confidence.' No Rust interface track is started now.
  - The agent folds both into D203 and the specs on kit/t244 for the coordinator to read and land.
- 2026-12-21T03:27Z Second answer folded in on kit/t244 at 70abb3e7 (main merged again): D203 now has Files in the image and the order for Rust (TSX for now with Node in the image, Rust later; one copy of Node the aim; the core components to Rust as the owner's expectation);
  - Q213 answered by D203; Q212 narrowed to the store (a bundled, non-removable Flatpak?), waiting on the base system;
  - specs 03, 13, 17, both indexes, one line in the kit plan's later work, the proposal's notes
- 2026-12-21T03:28Z Recorded at 6ce0c982 on kit/t244 the base system's first answer for the store (Q212, D203's not-decided part, spec 03): bundled, offline and not removable very likely through a second installation in the read-only image (T288, a trial not yet run);
  - the update interplay, read-only Flatpak, graphics extension, size and permission default not yet known
- 2026-12-21T03:31Z At 6de09c4e on kit/t244: the owner's correction, as relayed by the base system's coordinator (some Flatpaks ship with the base installer and are installed after the OS, not in the image or OS updates), folded into D203, Q212, specs 03, 13, 17 and the proposal;
  - the base system's first answer withdrawn and replaced by its second (T288, an expectation): installed after the OS, then ordinary installed apps; non-removable needs its own answer;
  - where they install is open (D34). Q212 reworded for the store; two copies of Node stated until the image's pieces are Rust
- 2026-12-21T03:31Z D203 (how our apps are built and delivered) and D204 (a reason beside each permission) are on main, with specs 03, 13 and 17, both indexes, the proposal's status notes and one line in the plan;
  - read by the coordinator (the record's statement, the owner's words, the reasons labeled as the proposal's, what is not decided). Open: Q212, the store's delivery, with the base system's T288.
  - Still to do on this task: the skeleton itself (a template, the command, the test package, Tasks moved to apps/).
- 2026-12-21T23:30Z checked: A proposal read by the coordinator: where an app lives (in this repository or its own), its layout and declaration (id, name, icon, windows), the commands to create, run, check and build it;
- 2026-12-21T23:30Z assigned: app skeleton agent (the prototype windows agent)
- 2026-12-21T23:30Z The owner's choices are made (D203, D204; Q212 stays open and does not block the build). The build starts 2026-12-21: the template app, the command that creates one and the doc for the apps' coordinator first, on kit/t244-skeleton; the Tasks app's move onto it is a second stage, landed on its own between other work, because it moves a folder that branches in flight and the workflow's paths depend on.
- 2026-12-21T23:30Z started
- 2026-12-21T23:31Z Stage 1 started on kit/t244-skeleton from main (eeda391a). Proposed to the coordinator before building:
  - template at kit/apps/template (the note list of app-structure.md made whole);
  - command kit-react create <folder> --id --name;
  - a top-level apps/ needs the root workspace first (stage 2's change), so create works under kit's workspace until then;
  - check as a Python behaviour part; doc kit/docs/making-an-app.md.
  - Waiting for the ruling.
- 2026-12-21T23:32Z The agent's plan for stage 1, ruled by the coordinator: the template is a real app in kit's workspace (kit/apps/template), so the workflow builds and checks it and it cannot drift; the command is kit-react create FOLDER --id ID --name NAME; an app in the top-level apps folder cannot find the framework's packages until the repository has one workspace at its root, which moves kit's lock file, the workflow's install step and the prepared image's inputs, so that move is stage 2, scheduled with the OS coordinator; the template's check is a behaviour part; the doc is kit/docs/making-an-app.md.
- 2026-12-21T23:32Z The coordinator's ruling: build all five as proposed. No workspace move in stage 1; the doc lists what the move touches.
  - Also: the template's canvas entries in a group of their own; create's output checked by building and starting it; the doc opens with the five commands.
- 2026-12-21T23:43Z On the remote machine at 16dcf5ec: the template's check passes (5 of 5: opens with its id and name, empty, Return adds, Add adds newest first, Remove removes the selected).
  - An app made by kit-react create (Hello Notes, io.rouge.HelloNotes), built by its own npm run build and started by its start script, passes its own copy of the check (5 of 5).
  - The CLI's unit tests pass (14, 3 of them new for create); typecheck passes.
- 2026-12-21T23:49Z Stage 1 built on kit/t244-skeleton (head a523ca95):
  - kit/apps/template: the template app (Notes in one window, useNotes controller, three canvas entries under Apps/Template, test/check.py).
  - kit-react create FOLDER --id ID --name NAME (packages/cli/node/create.mjs, test/create.test.mjs).
  - The behaviour part template (packages/cli/test/template.sh, shard 3): the template's check, then an app made by create, built by its own npm run build, started and checked by its own copy of the check.
  - kit/docs/making-an-app.md: opens with the five commands; where apps live and what the move to the top-level apps/ touches (for stage 2); macOS, our OS, the workflow; decided, open, missing.
  - A canvas group Apps for our apps (the canvas README's table).
  - Remote machine: typecheck, the CLI's tests (14), the structure checks (13), the part (10 PASS), the doc's five commands (create, build, dev drew its first frame, check 5 PASS).
  - A negative check: with the controller's insert broken, the part fails (return-adds and add-adds FAIL).
  - Workflow started by hand on the branch.
- 2026-12-22T00:08Z Run 50928861472 on a523ca95 passed (arm64): behaviour-3 ran the part template, 10 PASS (the template's 5, and 5 for the app made by create). Typecheck and unit tests in unit-pictures.
  - Head a24cfd37 adds one doc wording ([skip ci], Markdown only).
  - Stage 1 ready for the coordinator's reading. Stage 2 (the move to a top-level apps/) not started: what it touches is listed in kit/docs/making-an-app.md, 'Where an app lives'.
- 2026-12-22T00:10Z Stage 1 is on main (1032c98b): the template app in kit/apps/template, kit-react create, the behaviour part template in shard 3, and kit/docs/making-an-app.md opening with the five commands.
  - Read by the coordinator: run 50928861472 green on a523ca95 (the head adds two lines of Markdown); the template's component, controller and canvas entries against the component rules; the three entries rendered off-screen on the Mac and looked at, light and dark.
  - Ruled: the canvas group Apps for our apps' entries stays.
  - Not verified, as the agent says: an app's own window on macOS (no general opener yet) and an app made by create on our image under our compositor.
  - Next: when localization's stage 1 lands (T170), the template takes its words through it, since every new app is a copy of it. Stage 2 (one npm workspace at the repository's root, apps in the top-level folder) is scheduled by the coordinator with the OS coordinator.
- 2026-12-22T01:50Z blocked: the coordinator: stage 1 is on main; stage 2 (one npm workspace at the repository's root) moves the lock file under every branch in flight and the image's element, so it waits until the renderer update and the play image's pins have landed, and for a time agreed with the base system's coordinator
- 2026-12-22T03:24Z The apps coordinator exists since 2026-12-22 and its first real app must live under apps/ at the repository's root (its T388; the owner confirmed to it: one folder per app under apps/, most apps delivered as signed Flatpaks from our own registry). So stage 2 (one npm workspace at the root) now unblocks someone building on top and moves up: prepared on a branch now, landed right after the play image's next pin is pushed, with its own pin move agreed with the OS coordinator.
  - What the apps coordinator asks stage 2 to cover: a generated sibling app under apps/ in the clean build and in the headless check; the template test's search for its ancestor folder; the Mac focus tool's kit-only root; the root's app and lock paths in both workflows' path filters; the image's resolver, which rejects workspace globs today.
  - Its recommended first app is Files, waiting on the owner's priority in its T118.
- 2026-12-22T03:24Z started
- 2026-12-22T03:29Z Stage 2 started on kit/t244-stage2 from main (045d1c43). Surveyed what names kit's lock or node_modules, the image's resolver, both workflows' paths, focus-mac and dev mode's Vite root.
  - Plan sent to the coordinator: one root package.json and lock, kit's folders listed plus apps/* as a pattern (proposed), every user of the old paths changed, create and check.py for apps/, dev mode rooted at the repository only when an entry is outside kit/, checks that create, install, build, start and read a sibling under apps/.
- 2026-12-22T03:29Z Stage 2's plan read and agreed by the coordinator (the agent's ten points): one private package.json and one lock at the repository's root, kit's folders listed one by one plus one pattern, apps/*; every tool that named the old paths changed; an app created under apps/; the template check creates, builds, starts and removes a sibling app; the workflow's path filters gain the root's files and apps/.
  - Ruled: the pattern (one merge conflict between two new apps instead of two); the image's resolver gets a few lines for it from the OS coordinator, on the image branch that pins this commit. Notice given to the OS coordinator, with the workflow change.
  - It lands after localization stage 2 and after the play image's next pin; the owner's canvas and Tasks app are reopened at landing.
- 2026-12-22T03:37Z Ruled by the coordinator: the pattern apps/* at the root (one lock conflict between two new apps instead of two; nothing to touch at the root), kit.yml edited on the branch for it to read, the GPU VM canvas path changed without being run (marked unverified).
  - First iteration pushed with [skip ci] (05f6cf67): root package.json and package-lock.json (kit's lock moved: the same 127 packages, versions, URLs and integrity; 18 links now under kit/), create for apps/<name>, check.py finds kit/ beside an app, dev mode loads an app outside kit/ through /@fs/, the canvas and focus-mac find the root's apps/, lock-check expands apps/* and refuses a leftover kit/node_modules, install scripts remove one, template part and clean-install create an app under apps/, kit.yml paths and plan cases.
  - Remote runs started: bundle hashes on main and on the branch, the lock regenerated by npm, typecheck, lock-check, the CLI's tests.
- 2026-12-22T03:38Z Checked on the remote machine at 05f6cf67, against main:
  - 9 bundles byte-identical, built the same way on main and on the branch: tasks, demo, dev-strip, shell-background, shell-painter, prototypes files and messages, template, web-demo.
  - The launcher bundle (the image's esbuild of cli.mjs) differs only because of the two CLI files this change edits. With main's copies of those two files on the new layout, it is byte-identical to main's (0a739a77).
  - npm regenerates the root lock byte-identical (npm install --package-lock-only: up to date, no diff).
  - typecheck passes. lock-check: 18 workspace packages. The CLI's tests: 15 pass, 1 of them new (an app in apps/).
  - npm run from kit/ takes the repository's root as its prefix. No apps/ folder is left behind.
  - Sent t257-image the list for the image's elements: the root argument in play, launcher and painter; the resolver expanding apps/*; the lock's new path in npm-packages.bst's comment, with unchanged refs.
- 2026-12-22T04:00Z Merged main (localization stage 2, a18bebed) at a257e880. The root lock was made again from main's kit lock: 127 external packages, versions, URLs and integrity identical; npm regenerates it byte-identical.
  - Remote machine, branch against main (6476e257):
  - the same 9 bundles are byte-identical; the launcher differs only by the two CLI files this change edits
  - canvas snapshot of apps/prototypes and apps/tasks: 133 entries; index digest identical (83a68085…), including each entry's light and dark picture hash
  - the entry files the canvas finds by default are identical (56)
  - typecheck passes; npm test exit 0 (lock-check 18; every workspace's tests pass)
  - part template: 10 PASS, with hello-notes created under apps/
  - clean-install: PASS clean-install.sibling (the install adds exactly the app's two lock lines, linked) and PASS clean-install (294 entries, 0 failed, the sibling's 3)
  - no apps/ left behind
  - Pushed dda95cdd without [skip ci]: kit workflow run started.
- 2026-12-22T04:20Z Run 50968171461 on dda95cdd passed, every job on both architectures plus macOS and the compositor. kit.yml changed, so the plan started x86_64, macOS and the painter.
  - conformance, arm64 and x86_64: PASS clean-install.sibling (the install adds exactly the app's two lines to the lock, and the app is linked); PASS clean-install (294 entries, 0 failed, the sibling's 3 among them).
  - behaviour-3: template 5 PASS, and hello-notes 5 PASS, created under the root's apps/ and built, started and read there.
  - unit: lock-check 18 workspace packages.
  - Still to do before landing: merge main once kit/t299-demo-ja lands, regenerate the root lock from main's kit lock, repeat the comparison of resolved versions, then the landing run.
- 2026-12-22T04:22Z Merged main at b9ea10f8 (af7d1bf5: the demo's Japanese field, localization warnings).
  - The root lock was made again from main's kit lock: 127 external packages identical, 18 links under kit/. npm rewrites it byte-identical.
  - changes.md: the conflict is resolved with both entries kept.
  - intl's new workspace test still reads kit's apps/ and packages/ and passes (1). The root's apps/ is left out on purpose, with a comment: those apps and their warnings are the apps' coordinator's.
  - Remote machine, branch against main af7d1bf5: the 9 app bundles are byte-identical; the launcher differs only by the two CLI files edited here. Typecheck passes.
  - Landing run pushed.
- 2026-12-22T04:40Z Landing run 50971205207 on b9ea10f8: every arm64 job, macOS and the compositor passed; x86_64 all passed but behaviour-3.
  - The x86_64 failure is animated-number.burst.never-blank (least ink 0.071). The same check failed on main's own run 50969466874 at f9c2630b, on arm64 (least ink 0.069). It is not from this change, and x86_64 reports without failing the run.
  - Stage 2 is ready for the coordinator's reading. Landing waits for the image run on the current pin.
- 2026-12-22T06:31Z The image merge the second stage waited for is on main (4afb77d8). The workspace's agent is told to go: merge main, rebuild the root lock, one run on the exact head.
- 2026-12-22T06:32Z Go from the coordinator. Merged main 848ce611 at 91952357, which brings the image's pins, the new behaviour parts and --one-per-file.
  - Conflicts resolved: changes.md (both entries kept); canvas cli.mjs's usage line; dev-worker.mjs (the start-failure catch kept around the /@fs import); tsconfig (live-query's test app and ../apps/*/src); clean-install (one-per-file, and the sibling must have its entry drawn).
  - New on main: start_failures.py named kit/node_modules/.bin/esbuild. It now uses the root's.
  - Root lock rebuilt: main's kit lock is unchanged since af7d1bf5; 127 packages identical, 18 links.
  - Pushed with [x86_64]; the run and a remote check of template and start-failures were started.
- 2026-12-22T06:59Z Merged main 7a99f5f9 at 82ceaeda: the shell feed's launcher side, T431. changes.md conflict resolved with both entries kept.
  - Main's kit lock is unchanged. The root package.json and lock are byte-identical to a fresh rebuild from it.
  - Nothing new on main names kit/node_modules or kit's lock.
  - Pushed with [x86_64]: the landing run.
- 2026-12-22T07:35Z Landing run 50995502529 on 82ceaeda passed: every job on arm64 and x86_64, plus macOS and the compositor, with no FAIL line in the logs read.
  - behaviour-3, both architectures: template 5 PASS, hello-notes 5 PASS (made under the root's apps/).
  - conformance, both architectures: clean-install.sibling PASS (exactly the app's two lock lines, linked); clean-install PASS (57 entry files one-per-file, 0 failed, the sibling's drawn).
  - unit, both architectures: lock-check 18.
  - Ready for the coordinator to land.
- 2026-12-22T07:37Z Stage 2 is on main as a23c79a5, from head 82ceaeda on run 50995502529, read by the coordinator: every job green on arm64, x86_64 and macOS; the clean-install check installs a sibling app and draws its entry; the template and a newly created app under apps/ each pass their five checks.
  - One npm workspace at the repository's root now holds the framework's packages and every app under apps/.
  - Every checkout and worktree needs one fresh install after it merges main; all agents and the three other coordinators are told.
  - On the owner's Mac the canvas and the Tasks app keep running on what they loaded; they are reinstalled and restarted by the coordinator when the owner is not in the middle of answering in the Tasks app.
- 2026-12-22T07:37Z checked: The owner's choices put to the owner through the inbox, with a recommendation.
- 2026-12-22T07:37Z Stage 2 is on main as a23c79a5, landed by the coordinator from head 82ceaeda on run 50995502529.
  - Checked item 2: the owner was asked through the inbox on 2026-12-19, with a recommendation, and answered (D203, D204).
  - Item 3 is not yet true: the Tasks app has not moved onto the template's shape under apps/ as the proof.
  - Also left, never run: the GPU VM canvas path (the one-time move of the guest's copy to ~/rouge/kit), and the image built from the root workspace, which comes at the pin after next.
