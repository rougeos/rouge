---
id: T299
title: A first dev image to play with windows: our compositor, our frames, a few of our apps
status: queued
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T14:56Z
---

## Goal

The owner, 2026-12-21: "How are we doing on the compositor? When do you expect that I'll be able to start playing with windows on actual hardware?"

A first dev image the owner can boot and play with: the session starts our compositor, the desktop's background shows, and a few of our apps open as real windows with our window frames (moved, resized, maximized, closed, fullscreen and out of it), started by the session or by one key, with nothing copied in by hand.

What it needs, each its own task:

- the framework's JavaScript side, the launcher and the background piece in the image (T257, stages 3 and 4);
- the real painter as a piece of the shell on the image, so frames have our look, and our apps declaring their shape (T258, T120);
- the fullscreen way out with the three review findings closed (T263), then the compositor's pin in the image moved once;
- a play set: which apps the dev image's session starts (the canvas, the Tasks app over a sample folder, the Files prototype, one app of another toolkit for the server-side frame), and one key that opens another window, since there is no launcher or dock yet;
- a display scale setting for a dense screen (T292), without which everything is half size on a 2x panel.

Then: looked at by the coordinator booted in a VM, before the owner is told; and on hardware by the way the base system's coordinator (an x86_64 machine) and the Apple Silicon coordinator give.

## Done when

- [ ] The dev image boots in a VM into our compositor with the background and the play set's windows, nothing copied by hand; pictures and the log read by the coordinator
- [ ] Windows can be moved, resized, maximized, closed and taken in and out of fullscreen, with our frames
- [ ] The owner is told how to put it on a machine, with what works and what does not
- [ ] The owner has used it

## Log

- 2026-12-21T05:23Z Facts from the two other coordinators, 2026-12-21, as theirs:
  - Base system: an installer (rouge-install, in the dev image, started from a USB stick) is on main since today, seen in VMs and CI, not yet on hardware; the public download (D189) is being built, roughly a day, then one install on the lab machine before it is called ready. Limits: Secure Boot off, a 16 GB stick, no sign-in screen. The session starts the example compositor by default today; the flip to ours is due and the base system's coordinator does it on its side today. The lab machine can be used through the KVM, with the KVM's delay; it follows main's green runs.
  - Apple Silicon: its kernel is live on an M1 MacBook Air with the display, GPU, keyboard and trackpad; missing for our dev image there: its kernel repository published, the Apple variant in an arm64 dev build, and Mesa's driver for that GPU in the image; about one to two days after those, started over a cable with no installer. The panel is 2x: half size at scale 1.
  - So display scale in the compositor (T292) is started now, stage one: a scale per output from the panel's density.
- 2026-12-21T05:33Z The play set, ruled by the coordinator on the image agent's groundwork:
  - the Tasks app over its sample folder and the demo app, one window each at session start; zenity (GTK 3, GTK_CSD=0) for the server-side frame; not the canvas (it runs only in dev mode, which is not on the image); the Files and Messages prototypes as windows of their own follow, as a kit change;
  - no key: the compositor's shortcuts are not designed. Instead a dev-only piece of the shell, a plain strip of labelled buttons that each start another window, named as a development aid and looking like nothing we designed;
  - stage 4 (the background piece) first, right after the image run's verdict.
- 2026-12-21T05:46Z Proposal: the play set on the dev/TEST image (the image agent's; the coordinator's rulings applied). Nothing built yet.
  - What: Tasks over a sample folder and demo, each one window at session start, over the background; zenity (GTK 3, GTK_CSD=0) for the server-side frame; a strip at the bottom edge with one plain button per app, each opening another window. web-demo is left out: no web engine in the image. The canvas is left out (dev mode only).
  - Tasks reads TASKS_DIR = /usr/share/rouge/dev/tasks-sample, a copy of kit/apps/tasks/fixture, read-only; no task tool on the image, so the answer form fails plainly.
  - The strip: a new app, kit/apps/dev-strip (a kit change on a kit/ branch, landed by the coordinator, then pinned): a ShellSurface named dev-strip, level aboveWindows, edge bottom, isSpaceReserved (maximized windows stop above it), keyboard never; a plain Row of the library's Buttons labelled "Tasks", "Demo", "GTK dialog". T242 already gives all of that; nothing is missing there.
  - How a window starts: one dev-only script, /usr/libexec/rouge-dev/rouge-dev-app NAME, which asks the user manager for a transient unit in app.slice (systemd-run --user --slice=app.slice --collect --quiet). It is a transient service, not the scope spec 32 names: a scope would make the app a child of the caller and give it the caller's descriptors and environment. Coming from the strip, that would be the shell's connection. With a service, the user manager forks the app with its own environment (which holds WAYLAND_DISPLAY), so nothing of the strip's reaches it. To be settled with the base system's coordinator: whether a service in app.slice is acceptable for a dev aid, or a scope is required.
  - May a piece start processes? The compositor does not forbid it. It passes a fixed environment (DBUS_SESSION_BUS_ADDRESS and XDG_RUNTIME_DIR among it, so systemd-run reaches the user manager). Its README makes the piece responsible for not handing its connection to a child. So the strip starts only systemd-run, with WAYLAND_SOCKET taken out of its environment. The VM check reads the app's /proc/PID/fd and environment for any trace of the shell's connection.
  - At session start: a dev-only user unit, rouge-dev-apps.service (PartOf, After and WantedBy graphical-session.target, per spec 34 section 3; prefix rouge-), oneshot, runs rouge-dev-app tasks and rouge-dev-app demo. To be asked of the base system's coordinator: whether this unit belongs in the TEST session's files or in our element.
  - Elements: kit/play.bst builds tasks, demo and dev-strip from the same pinned commit as the launcher (the same commit check), and installs /usr/lib/rouge/apps/{tasks,demo,dev-strip}/, the sample folder, the script, the unit, and dev-strip.shell (order 90). os/files/product-absent names kit/play.bst, so the lint fails a product image that carries it.
  - Checked in a VM (a G test, with pictures): after rouge-session start with our compositor, the background, the strip and the two windows are on screen. A press on each button adds a window; zenity's has our server frame. Through the compositor's control socket (--control, dev only), each window is moved, resized, maximized, closed, and taken into and out of fullscreen, with a picture at each step. The strip holds no keyboard, and a maximized window stops above it.
  - Where it meets other work: the TEST session's default flips to our compositor (T301, the base system's): until then the check uses --compositor rouge. The compositor's pin moves to 54089050 (fullscreen), also the base system's: the fullscreen checks need it. The real painter (after kit/t258-shape): until it is in, our apps draw their own frames and zenity gets the stand-in server frame. Display scale (T292): the check runs at scale 1.
  - The Files and Messages prototypes as windows of their own: each needs a main.tsx that renders the prototype's screen with its fakes (they behave over fake data already), a package.json with kit.id, name and hasWindow true, and build and start scripts like Tasks'. Then they are added to kit/play.bst and the strip.
- 2026-12-21T05:47Z The base system's coordinator's answers (2026-12-21T05:47Z, its own):
  - Apps as transient services in app.slice: yes. Spec 32 section 3 allows app-<appid>-<random>.scope or app-<appid>@<random>.service for our own apps. Required: the name app-<appid>@<random>.service (the app id is read from the cgroup), in app.slice, --collect, and nothing that widens what app.slice gives (no Delegate, no slice of its own, no CPU or memory settings).
  - rouge-dev-apps.service: in kit/play.bst, under /usr/lib/systemd/user with its graphical-session.target.wants link; PartOf and After graphical-session.target; oneshot with a start timeout of a few seconds. Its failure must not end or hold the session (nothing Requires it; G3 and G6 pass with it failing). Every file listed in os/files/product-absent; TEST stack only. The files under os/ are told to it before the push.
- 2026-12-21T05:48Z The base system's coordinator, 2026-12-21, on the image side:
  - the framework's branch (base/kit-build-tools) merges as it stands, about 06:15Z, after the one job is re-run;
  - the background piece (stage 4) comes as a second small branch after the session starts our compositor and the pin is moved (its T301);
  - apps started as transient services in app.slice are accepted, and not only as a dev aid: named app-<appid>@<random>.service, collected, nothing widened;
  - the dev unit that opens the first windows lives in our element, in the TEST stack only, listed as absent from product images, and its failure must not hold the session.
- 2026-12-21T05:49Z Started building (the coordinator's rulings, the base system's answers). The strip: kit/apps/dev-strip on branch kit/t299-dev-strip (72287713, pushed; kit's CI runs): a ShellSurface dev-strip, aboveWindows, bottom edge, isSpaceReserved, keyboard never; one library Button per line of /usr/lib/rouge/dev/apps.list; a press runs /usr/libexec/rouge-dev/rouge-dev-app NAME with a short environment (no Wayland variables), detached. Its type check and bundle are running on the remote machine.
- 2026-12-21T05:50Z kit/t299-dev-strip at 72287713, on the remote machine: npm ci, the type check (tsconfig now includes apps/dev-strip/src) and lock-check pass; the strip bundles (239 KiB, no warnings); its piece is 'command = /usr/bin/kit-react start --app /usr/lib/rouge/apps/dev-strip --bundle .../dist/app.mjs', order 90; with no display it exits 69 with its one line. Not yet seen drawing: that is the VM check, with our compositor. The opener (rouge-dev-app), rouge-dev-apps.service and apps.list are drafted for kit/play.bst, which waits for the launcher's merge and stage 4.
- 2026-12-21T05:51Z The coordinator's ruling on app ids applied: kit/apps/demo declares io.rouge.Demo (name Demo, a window) on kit/t299-dev-strip (7dc6a091, pushed; started from kit's root, as the checks do, it reads kit's package.json as before). The opener (drafted for kit/play.bst) now reads each app's id from its installed package.json, and the list holds per app its name, its label and any KEY=VALUE settings (Tasks: TASKS_DIR), so each fact is written once; gtk (zenity, GTK_CSD=0) is the one app named in the opener. Tasks' id comes from the typing agent's kit/t296-tasks-components.
- 2026-12-21T05:51Z From T304, for the image (branch kit/t304-prototype-windows, not yet on main):
  - two folders, each one window: kit/apps/prototypes/files and kit/apps/prototypes/messages, each with a package.json declaration (kit.id io.rouge.prototypes.Files and io.rouge.prototypes.Messages; names 'Files (prototype)' and 'Messages (prototype)'; hasWindow true) and a main.tsx;
  - build, in each folder: kit-react build --entry main.tsx --css ../app.css --out dist/app.mjs (one app.css for both, in kit/apps/prototypes);
  - install: the folder's package.json and dist/app.mjs (the bundle carries the fixture data; no other file is read, nothing is written);
  - start: kit-react start --app <folder> --bundle dist/app.mjs --size 980x600 --min-size 840x420 --title-bar hidden for Files, and --size 980x640 --min-size 640x420 --title-bar hidden for Messages;
  - --min-size is new in the launcher and the native module (KIT_MIN_SIZE); a native module older than this branch ignores it.
- 2026-12-21T05:54Z Correction to T304's entry above (the coordinator's ruling): a window's minimum is declared once, in the app's package.json (kit.minSize), and the launcher reads it; there is no --min-size flag. So the start lines are:
  - Files: kit-react start --app <folder> --bundle dist/app.mjs --size 980x600 --title-bar hidden (minimum 840x420, from its declaration);
  - Messages: kit-react start --app <folder> --bundle dist/app.mjs --size 980x640 --title-bar hidden (minimum 640x420, from its declaration).
  - Everything else in that entry stands (folders, ids, names, build line, what to install). A native module older than branch kit/t304-prototype-windows ignores the minimum.
- 2026-12-21T06:03Z The play set rehearsed in the VM (this run's image; the bundles from kit/t299-dev-strip built on the remote machine; the image's files laid over /usr with overlays, as kit/play.bst will install them; synthetic input through QEMU's tablet, in the VM only):
  - rouge-session start dev --compositor rouge: background, the strip at the bottom, and Tasks (the sample folder, 16 tasks) and Demo opened by rouge-dev-apps.service, which ends inactive (success).
  - The strip's buttons: GTK dialog opens zenity with the compositor's server frame; Demo opens another Demo window. Each is app-<id>@<random>.service in app.slice (app-org.gnome.Zenity@..., app-io.rouge.Demo@..., app-io.rouge.Tasks@...), a child of the user manager, with WAYLAND_DISPLAY and no WAYLAND_SOCKET.
  - Tasks: moved by its title bar (172,32 to 72,143), resized by its right edge (1000 to 827 wide), maximized by its button to 1280x768, stopping above the strip; a Demo window closed by its button.
  - Found and fixed: the demo opened demo.db in its read-only folder and showed a blank window with no log line; the list now gives it DEMO_DB=$XDG_RUNTIME_DIR/rouge-dev-demo.db (the opener expands that one variable), and it draws.
  - Not done: fullscreen (the image's compositor is before the pin that brings it, 54089050, and no app of the set asks for it yet); the GTK window's frame is the compositor's stand-in until the painter is a piece.
  - Pictures: vm-play1.png to vm-play7.png, kept locally with the image agent; to be made by the G test once kit/play.bst exists.
- 2026-12-21T06:04Z First pictures, read by the coordinator (the main checkout's build/t257/vm-play1.png to vm-play7.png): on this run's aarch64 image in a VM, with the play set's files laid over /usr as the element will install them, the session under our compositor shows the background, the development strip, the Tasks app over its sample folder and the demo app as real windows. Moved, resized, maximized (stopping above the strip) and closed all worked; fullscreen not tried (the image's compositor predates that pin).
  - Each app runs as app-<id>@<random>.service in app.slice, a child of the user manager, with nothing passed from the strip.
  - Seen in the pictures: our own apps carry the compositor's stand-in bar above their own toolbar, until our apps state their shape (T258) and the real painter is on the image; the strip's buttons are hard to read (told to the agent).
  - Faults found: the demo's database in its read-only folder gave a blank window with no log (fixed for the set; the silent blank window is T305); a new window taller than the usable area goes under the strip (given to the compositor agent).
- 2026-12-21T06:04Z Correction: the task for the silent blank window is T306, not T305 as the entry above says.
- 2026-12-21T06:06Z The strip made legible (the coordinator's first point): the window chrome's colour, a 1 px separator above it, ordinary buttons, the caption in secondary text (kit/t299-dev-strip 2806f12c). Seen in the VM (vm-play8.png): readable; the Demo opened at session start now draws (DEMO_DB). Not to ship in the first image without (the coordinator's second point): our apps carry the compositor's stand-in bar and their own title bar both, until our apps state their shape (kit/t258-shape) and the real painter is a piece on the image; not worked around here.
- 2026-12-21T06:11Z What the real painter as a piece needs from the image (from the framework agent): the module's element at a main commit after the shape branch lands; the compositor's element at 54089050 or later; an element for the painter like the background's (kit/apps/shell-painter installed under /usr/lib/rouge/apps/painter, its .shell declaration generated at build time, order 5, TEST-only); at run time the design fonts, Vulkan with a driver and the shell folders read. About 100 MB resident. Given to the image agent as its step after stage 4.
- 2026-12-21T06:11Z Next after stage 4, as its own small step (the coordinator's word, the framework agent's needs): kit/painter element like the background's: builds kit/apps/shell-painter (io.rouge.Painter, hasWindow false, hasSurfaces false), installs it under /usr/lib/rouge/apps/painter/, writes /usr/share/rouge/shell.d/painter.shell (order 5, 0644) with kit-react shell-piece, from the same pinned commit as the launcher and the module, in product-absent. Waits for: node-host and launcher moved to a main commit after kit/t258-shape (painter client and shape code), and the compositor at 54089050 or later (the base system's T301). To check then: a Vulkan driver in the VM (lavapipe) and the painter's ~100 MB; the check is the GTK dialog framed by our painter, and our apps with no compositor bar.
- 2026-12-21T06:29Z Files and Messages prototypes (T304, main at 7908d920) rehearsed in the VM, opened from the strip
  - The list gained them, and a field that begins with -- is now passed to kit-react start: --size 980x600 (Files) and 980x640 (Messages), with --title-bar hidden. The opener reads their ids from their package.json: io.rouge.prototypes.Files and io.rouge.prototypes.Messages, units app-<id>@<hex>.service.
  - Both draw their fixture data at their first size, with one bar: the compositor's stand-in.
  - Their declared minimum is not held in the image: Files went down to 420 wide. KIT_MIN_SIZE arrived with 7908d920, after the module and launcher pin (cfbc1682). The play set needs the pin moved to 7908d920 or later.
  - Pictures were taken with each window set by hand to 840x420 and 640x420 of content. Both lay out without clipping.
  - Messages at 980x640 is placed with its bottom (the message field) past the strip, off screen: the placement fault already sent to the compositor's agent.
- 2026-12-21T06:29Z Files and Messages (T304) seen under our compositor in the image agent's VM, opened from the development strip, pictures read by the coordinator (build/t257/vm-files-first.png, vm-messages-first.png in the main checkout): both draw their fixture at their first size, with one bar (the compositor's stand-in; title-bar hidden works).
  - The declared minimum is not held on that image: its module and launcher predate 7908d920. The play set's element pins one main commit at or after it and after the shape branch.
  - Messages' first place puts its field under the strip: the placement fault already with the compositor agent.
- 2026-12-21T06:31Z Kit CI on kit/t299-dev-strip at 2806f12c failed one check, shell.app-id, on both architectures
  - The cause: the test harness starts every app in the demo's folder, so once the demo declared io.rouge.Demo, that id replaced the shell test window's KIT_APP_ID.
  - The fix, fbeb0119: the shell check's window starts in its own folder, which declares nothing. Pushed; a waiter is on the new run.
- 2026-12-21T06:44Z kit/play.bst drafted on the local branch base/kit-play (e68b5c7a, from main, not pushed)
  - What it does: builds tasks, demo, dev-strip and the two prototypes at the module's commit (checked like the launcher's). It installs them under /usr/lib/rouge/apps, with the list, the opener, the sample task folder, dev-strip.shell (order 90), and rouge-dev-apps.service with its graphical-session wants link. It also installs Lucide's licence.
  - It is listed in product-absent, the TEST stack and the cache list.
  - Waits on: the strip landing on main, stage 4 on main, and the one main commit the coordinator names (after e2a5325d and the animated number's pin) for the module, the launcher and the play set together.
- 2026-12-21T06:54Z Kit CI on kit/t299-dev-strip at fbeb0119 (run 50743666121) passed: every arm64 job, shell.app-id included. Head sent to the coordinator for landing.
- 2026-12-21T07:01Z The development strip is on main as 844436bf (run 50743666121, 12 of 12, its code read by the coordinator). The play set's element is drafted on a local branch and waits for the background piece (after the session's default flips to our compositor, the base system's T301) and for one main commit to pin, after the renderer pin's move.
- 2026-12-21T07:01Z The development strip is on main as 844436bf (landed by the coordinator).
  - kit/play.bst now waits on the animated number's pin (the commit the coordinator names) and on stage 4 (T301 on main).
- 2026-12-21T07:01Z For the painter's element: the TEST image (aarch64) has the Vulkan loader and lavapipe (lvp_icd.aarch64.json), so the painter has a Vulkan device in the VM.
- 2026-12-21T07:15Z kit/painter.bst drafted on the local branch base/kit-play (83477498, not pushed), following the painter agent's notes.
  - It builds kit/apps/shell-painter, checks its declaration, and writes painter.shell (order 5) with its exact command line.
  - It is listed in product-absent, the TEST stack and the cache list.
  - It waits on: stage 4, the compositor at 54089050 or later (T301), and the coordinator's main commit.
- 2026-12-21T08:03Z The base system's session change is on main (bd70f9ac, T301): a session on the TEST/dev image starts our compositor by default, at the pin with maximize and fullscreen. Stage 4 (the background piece) is pushed now; the play set and the painter follow on one commit after the animated number's renderer pin. Added to the VM checks: fullscreen and its way out in a session (never exercised on the image), and a stale control socket after a stop.
- 2026-12-21T08:09Z Moved the module, the launcher, the play set and the painter to main 3242d26a, the commit the coordinator named (renderer pin 3c837460). This is on the local branch base/kit-play.
  - BuildStream's git source cannot track a bare commit, so the crates were tracked at main db2544fe, whose Cargo inputs are identical to 3242d26a's. The git ref was then set back to 3242d26a; the fetch checks the digest.
  - The new crate digest is d73d42cc.
  - A local aarch64 build of kit/play.bst and kit/painter.bst is running under the heavy lock.
- 2026-12-21T08:39Z For the pins of the play image: the window behaviors (b260992b) and the painter's spinner (86c74d7d) landed after the commit the play set is pinned at. The first play image goes out at its present pins; the compositor's and the framework's pins move together to a later main once it has been looked at.
- 2026-12-21T08:49Z The local build of the play set and the painter ran out at the heavy lock's 40 minutes, still building Node (rouge/nodejs.bst, not in the local cache).
  - Measured: fetches done by 08:15, Node's build had the rest. So the first build at 3242d26a will be the branch's CI run, once stage 4 is on main.
- 2026-12-21T09:09Z base/kit-play pushed: the play set, the painter and the pin at 3242d26a, with the new check G7 and a by-file product check. Base run 50766574972 at 33dabb29.
  - The first push (run 50766224388) was refused before any job: the product check had taken the lint step's run block over GitHub's 21,000-character limit for one expression. It is now a step of its own.
- 2026-12-21T09:45Z From the base system's coordinator, 2026-12-21T09:45Z: the dev image is public and installable, and it followed its own guide (os/docs/install.md) on the lab PC today.
  - Our compositor started there with 'rouge-session start dev' on the Nvidia card: OpenGL ES, 2560x1440 at scale 1, ready in 492 ms. That image is main before the background piece and before the play set.
  - 'latest' moves with each green run of main, and an installed machine follows with an upgrade and a restart. So once the play set is merged and main's run is green, an installed machine gets it.
  - Limits it names: Secure Boot off, a 16 GB stick, no sign-in screen, arm64 not tried on real hardware.
  - Its ask: whoever next needs a machine or VM on the dev image follows the guide from the download, not a branch artifact, and reports every place where it was wrong or unclear. The coordinator's look at the play image is done that way.
- 2026-12-21T09:57Z Followed the install guide (os/docs/install.md) in an aarch64 VM, from the release's download: it works end to end.
  - The download took 66 s and its checksum matched. rouge-install finished in 116 s. After the first start, rouge-session start dev shows ours with the background.
  - Four unclear places were sent to the OS coordinator: no VM command in section 8; whether --ssh-key may be omitted; the Release's notes and digest changing while its date stays; and install.md not saying how to start the desktop.
- 2026-12-21T09:59Z From the base system's coordinator, 2026-12-21T09:59Z: the installed lab PC took main's next image (d3345665, with the background piece) by an upgrade in 4 s and a restart. There 'rouge-session start dev' shows our background on the RTX 5080: the compositor started the framework's background piece by itself (the React layer and the native module), ready in 457 ms, the gradient across the whole 2560x1440 screen with the pointer. It read the picture through the KVM. So the framework's first frame on real hardware and an Nvidia card is seen, by the base system's coordinator, not by this session (the lab machine is not ours to touch).
- 2026-12-21T10:28Z First run of base/kit-play (50766574972, 76.7 min): both image jobs green, accounts, updates and the other integrity groups green. Two failures, both mine, now fixed in cfa11d38 (run 50780190681):
  - lint: os/tools/service-check wants every rouge-* unit's name reserved in os/files/services/users; rouge-dev-apps added.
  - G7: its pattern missed the compositor's 'painter: switched to set `rouge-1`' (backticks). Every other G7 check passed: Tasks and the demo opened by themselves, the strip and the painter ours' children, Files, Messages and GTK's dialog from the opener, a failing opener leaving the session up.
  - The pictures G7-play.png and G7-opened.png show our apps with only their own toolbar and no compositor bar, and zenity framed by the painter.
  - One painter refusal in the journal (a shadow's corner 58 with reach 104, badNumbers) went to the painter agent.
- 2026-12-21T10:32Z The coordinator's reading of G7-opened.png (run 50766574972), answered:
  - Tasks and the demo carry the compositor's frame (the painter's bar, title centered, controls gray). Cause: the play list started them with the title bar shown, the default; Files and Messages had --title-bar hidden. Tasks is made for a window without its title bar (TasksView is WindowFrame's isAppWindow; its own dev/open passes --title-bar hidden --size 1100x720), so its line in apps.list now carries those two options (local, pushed after run 50780190681 ends).
  - The demo has no bar of its own (the conformance suite's app: tabs, no WindowFrame), so with its title bar hidden it would have no controls and nothing to move it by. It keeps the compositor's frame, like zenity; the coordinator rules whether it stays in the set.
  - No shadow under any window: the painter's refusal (corner 58, reach 104) is the painter app's (it takes its reach from the shadow token, the compositor allows 48); the painter agent has passed it to the kit coordinator as a T258 follow-up. Not fixed at main's head: paint.tsx is unchanged there.
  - Messages under the strip: at 54089050 a new window is centered in the usable area plus 32 points a step and never clamped; main's compositor source (b260992b, T120) fits a window too big and clamps it inside the area. But main's rouge/compositor.bst is still at 54089050, so only a move of that element to bac858f4 or later brings it.
  - The strip is meant in the chrome tone (bg-chrome, ordinary buttons), so light beside light apps; it draws dark, so the appearance does not reach the shell surface as it reaches a window. Not yet traced further than the view's cx.system_dark().
- 2026-12-21T10:32Z What can be run locally before a base push, and now is:
  - os/tools/service-check users ROOT on a scratch root holding the play unit and its link (with a one-line etc/passwd and group): passes now; on the tree before cfa11d38 it names rouge-dev-apps.service as not covered by the reserved list, the first run's lint failure.
  - A check's grep pattern against the producer's own format string: the compositor writes painter: switched to set with the name in backticks (desktop/compositor/src/painter.rs at 54089050); G7's pattern now matches it. The saved artifacts do not hold that journal line, so the source is the reference.
  - The length of each workflow run block that holds expressions, dedented, against GitHub's 21,000: the refused version measures 21,208 (GitHub said 21,207); the lint step is 20,060 now, 940 to spare.
  - integrity.py parsed with Python's ast.
- 2026-12-21T10:34Z The coordinator opened G7-opened.png (first run) and ruled on what it shows:
  - Tasks and Demo carried the compositor's bar because the play list started them with the title bar shown; Tasks now starts without it, as Files and Messages do. The demo keeps the compositor's frame: it has no controls of its own, and it shows one of our apps framed.
  - No shadows: T329 (the painter's reach against the compositor's limit; the fallback drawing nothing).
  - Messages under the strip: fixed in main's compositor since the image's pin; reaches the image when the compositor's element moves.
  - The strip dark: T330 (the appearance does not reach shell surfaces).
  - The pin: after the run in progress ends (it is not cancelled: a cancelled base run can leave an empty cache entry), the branch moves the compositor's and painter's pins to main's head, with the shadow fix if it has landed by then, in one push with the list's fix.
- 2026-12-21T10:34Z Rulings of the kit coordinator (#539), in short:
  - The demo stays in the set, framed by the compositor; Tasks without its bar (42516b57).
  - Shadows are T329 (the compositor agent); the dark strip is T330 (the shell surfaces' owner).
  - No push while run 50780190681 is in progress. When it is green, one push: 42516b57, the compositor and the painter at main's head (the kit pin with them), and G7 checks for what that pin makes checkable (a too-tall window fitted above the strip; a shadow once T329 is in).
  - Then, by hand in the VM, the first click with a GTK window and one of ours.
  - Found: neither Cargo input set moved since the pins, so only the git refs move; the commit to pin is asked of the kit coordinator.
- 2026-12-21T10:35Z G7's new check written (local commit, not pushed): a Messages window asking 980x1400 on the 1280x800 screen must be listed within 60 s shorter than 1400, its top at 0 or below it and its bottom at or above the strip's top line, read from G7-play.png; picture G7-fitted.
  - The strip's top read by the same scan on the saved G7-play.png and G7-opened.png: row 767 of 800 (strip 38,38,38, its line 60,60,60).
  - On G7-opened.png Messages reaches row 800, so at 54089050 this check fails; it is meant for the compositor at main's head.
- 2026-12-21T11:14Z Base run 50780190681 green (46.9 min; G7 seven of seven). The pin push is held for the shadow fix (T329, pushed, runs in progress): the first image the owner meets should have window shadows. By-hand VM checks on the green image go ahead meanwhile.
- 2026-12-21T11:15Z Run 50780190681 (base/kit-play at cfa11d38): green, every job, accounts O included, 46.9 min. G7 passed its seven checks.
  - Image jobs with the play set and the painter cached: x86_64 21.4 min, aarch64 19.9. The cold run (50766574972) was 50.6 and 32.4, of which node-host at the new pin 18m08s and 13m16s; launcher, play and painter 4 to 8 s each.
  - TEST image against main's run 50771433539: +1.85 MB x86_64, +1.94 MB aarch64 (uncompressed tar). Product images the same size to the byte.
  - The report os-coordinator asked for (#430) is sent: the opener's launch line, the failing-unit case, absence by name and by file, the costs, the pictures.
  - The pin push is held for T329's shadow fix, by the kit coordinator's ruling.
- 2026-12-21T11:29Z For T330 (the dark strip), asked by the painter agent, read in a session with ours on the play image (run 50780190681, VM):
  - The image has xdg-desktop-portal 1.22.1 and no backend at all: no /usr/share/xdg-desktop-portal, no portals.conf, no impl.
  - So the portal exports no org.freedesktop.portal.Settings: ReadOne of org.freedesktop.appearance color-scheme fails at once with 'No such interface'. Outside a session the portal does not start (it wants graphical-session.target) and the call times out after 25 s.
  - The portal is started by D-Bus activation, asked for by a kit-react process of the shell, about 0.19 s after the strip's process started.
  - A shell surface draws dark without an answer; a window falls back to light. Sent to the painter agent.
- 2026-12-21T11:31Z By hand in the VM, on the image of run 50780190681 (compositor at 54089050, so the first click and the fit of a too-tall window wait for the pin push):
  - Tasks opened as the coming list line opens it (--size 1100x720 --title-bar hidden): its own toolbar with the three controls, no second bar, radius 18, the drag region and controls declared. At this pin its bottom (row 775) is under the strip's top (767), which the compositor at main's head fits.
  - Tasks' zoom control: maximized to the usable area, 0,0 1280x767, above the strip, no radius. The first press on an inactive window only activated it, as at this pin.
  - Full screen: no app of ours can ask for it on Linux (the framework has no request for it), and zenity's dialog does not. A GTK 3 window from Python that asks for it: fullscreen at 0,0 1280x800 over the strip. The way out is a pointer press with Control and the logo key held (the keys alone do nothing): it came out at once to normal, 600x400 under the pointer, framed by the painter, flagged as taken out. Its close control then closed it.
  - The control socket: none left after rouge-session stop (wayland-1, its .control and .lock all gone); after a kill of ours the restarted compositor makes wayland-1 again and the stop after leaves nothing.
  - Pictures kept locally: Tasks without its bar, the GTK window in full screen and after the way out, Tasks zoomed.
- 2026-12-21T11:54Z The pin is named to the image agent: main's f2016807, which holds the window shadows (T329) and the scroll edge fix's renderer pin; display scale (T292) is not waited for. One push, then the base run.
- 2026-12-21T11:57Z The last push of base/kit-play (head 2bf98aec, run 50795208818), with the OS coordinator told its files first:
  - 42516b57: Tasks opens without its title bar (--size 1100x720 --title-bar hidden).
  - d35b0b2c: G7 checks that a window asking 980x1400 is fitted above the strip.
  - 2bf98aec: the compositor, node-host, launcher, play and painter pinned to main's f2016807, the commit the kit coordinator named (the window behaviours, the first click, shadows; the renderer at d4eb1a3f). node-host's cargo-vendor digest moved with kit's Cargo.lock (tracked on main 91b4b01a, whose Cargo inputs are the same; a source fetch at the pinned refs passed). G7 also checks a shadow under the active window and no 'could not paint' line.
  - Local checks before the push: integrity.py parses; the workflow is unchanged (lint block 20,060 characters).
  - Waiter bounded at 90 minutes (the cold run took 77).
- 2026-12-21T13:07Z Second image push prepared on base/kit-play, local only (two commits, not pushed):
  - the five elements pinned to main 3fe20749; the node-host vendor digest recomputed (kit's Cargo inputs moved with the renderer at b928a1ff); a local source fetch of all five passes; desktop/compositor is the same as at f2016807.
  - G7 adds: the strip light beside light windows (its colour against Tasks' sidebar), and a misspelled word typed in Messages' field marked in its inspect tree, with en_US.
  - On today's image the strip reads 38,38,38 against the sidebar's 236,236,236, so the first check fails there as it should.
  - It waits for run 50795208818 to end and for the kit coordinator's word that main's kit run on 3fe20749 is read.
- 2026-12-21T13:10Z Second push's target moved to main 3b40a7a0 (kit coordinator, adds the cursor set, T312); the local pin commit now names it; vendored inputs unchanged from 3fe20749; a local source fetch of the five passes.
  - The cursor line for G7 waits on one fact read on the first image: whether a QEMU screen dump shows the pointer at all (virtio-gpu may put it on its own cursor plane). The check is written from that.
- 2026-12-21T13:13Z G7 cursor line written (local commit, not pushed), as the kit coordinator asked for the 3b40a7a0 push:
  - G7's VM gains a USB tablet and keyboard so QMP input reaches the session (the spelling check types through it too).
  - Two screen dumps per spot, the pointer there and then far away; the changed pixels around the spot give the cursor's box from its hot spot: the arrow over empty desktop, a resize shape 4 points outside a framed window's edge at a spot no other window covers; and no 'could not paint' line.
  - A dump of the earlier image shows the pointer in the picture (seen in a by-hand picture), so dumps can read it.
- 2026-12-21T13:25Z Run 50795208818: its x86_64 graphics job sat 38 minutes in an artifact download; the kit coordinator cancelled it and reran that job (attempt 2, the other 20 jobs kept as passed). Waiting on attempt 2, bounded at 40 minutes (the job took 13 minutes in the branch's previous run).
- 2026-12-21T13:32Z Run 50795208818 attempt 2: every job green but integrity graphics, where G2 to G7 pass (G7 with all its checks) and G1 fails in one part, together:
  - with anvil's four test clients at once, the shm client's colour covers 402 pixels against a floor of 2464; the shm window was covered by the others.
  - The branch changes nothing G1 uses; the branch's previous run passed G1. Reported to both coordinators to decide on a rerun.
  - The VM disk is being made from this run for the by-hand checks.
- 2026-12-21T13:33Z The first push's run (50795208818, attempt 2 after a hung download) ended red on one check the branch does not touch: G1's four test clients together under the example compositor, where the shm client's window was covered by the others. G2 to G7 passed, G7 in full: the play set, the too-tall window fitted, the shadow under the active window, no could-not-paint line.
  - Coordinator's reading: no rerun; this run's image is used for the by-hand checks and the coordinator's own boot; the merge rides on the second push's run, which names no job. The OS coordinator decides the merge.
- 2026-12-21T13:33Z OS coordinator: the red job of run 50795208818 (attempt 2) is G1's part with four clients at once, and the fault is the check's: anvil places new windows at random, so one may lie under the others (402 of 49280 pixels of the first showing, all four drawing). The check is changed to ask for 5 frames from each and one colour over half a window; it rides on the branch's second push as its own commit. No rerun; the merge is judged on that push's run
- 2026-12-21T13:58Z Main's kit and desktop runs on 3b40a7a0 are green and read by the coordinator, so the second push may go: the five elements pinned to 3b40a7a0 (the strip's appearance, spell checking, our cursors), three new checks on the image, and the OS coordinator's fix to its own check.
- 2026-12-21T13:59Z Second push on base/kit-play: 343aeba4, run 50816662621, naming no job (the five pins at main 3b40a7a0; G7's strip colour, spelling and cursor lines; the OS coordinator's G1 commit). Waiter bounded at 100 minutes (the elements rebuild cold).
  - First image's VM disk made from run 50795208818 (third try: the first two hit the loop-node race fixed on main; main's make-disk-subvol was used for the make only). Offered to the kit coordinator to boot first.
- 2026-12-21T14:03Z Seen by the coordinator: the first image (run 50795208818, the pins at f2016807) started in a VM with no window, the session started as documented (rouge-session start dev).
  - What shows: the background, the strip at the bottom (light, as the windows), Tasks with its sample folder (16 tasks) in front and Demo behind, each with its shadow; window buttons in the accent color, minimize off; no failed unit; warnings only of Bluetooth and two portals without a backend; 1.0 GB of 3.9 in use.
  - Tried through the VM's own pointer: dragging Tasks by its bar moves it; pressing Files in the strip opens it in front, focused, above the strip.
  - One fault: the two windows opened at the session's start are placed against the whole screen and sit 24 and 26 points behind the strip (T351).
  - Not in this image, by its pins: our cursors and the strip's appearance fix (they are in the second push).
- 2026-12-21T14:12Z By-hand checks on the first image (run 50795208818, compositor and apps at f2016807), Mac VM, input through the VM's own USB tablet and keyboard:
  - First click, one of ours: a press on Demo's Motion tab while Tasks was in front left Demo behind while held; at the release Demo came forward and the tab had switched (the click reached it).
  - First click, GTK: a press on a button of a GTK 3 window behind Demo left it behind while held; at the release it came forward and the button had counted the click.
  - A menu at once: a right click on a row of Files behind Demo opened its context menu at once, and Files came forward with it.
  - A drag out of a background window: a GTK text drag (drag-begin, drag-end) out of the GTK window behind Demo, dropped over Demo: the GTK window stayed behind during the drag and after the drop. A plain drag in Tasks' or Files' content (no system drag: our apps start none yet) brings the window forward at the release, as a click does.
  - A window too tall: Messages asking 980x1400 opened at (278, 0) 980x767, exactly above the strip.
  - Shadows: under each window, in the pictures (vm-p3-*.png in build/t257 of the main checkout, untracked).
  - No failed unit; no 'could not paint' line.
  - At the start the two windows sit behind the strip on 3 starts of 3 (T351, logged there).
  - The cursor check's reading tried on this image: the built-in arrow reads as the arrow over the desktop (box 0,0 to 11,18 from the hot spot), and over Demo's left edge too, so the new G7 cursor line fails on this image as it should.
  - One remark for the kit coordinator: a press 7 points above Tasks' top (on Demo's tab, behind) did nothing at all: it falls in the compositor's 8-point resize band around Tasks, which is drawn by nothing.
- 2026-12-21T14:12Z By-hand checks on the first image, by the image agent: the first click in a window behind (ours and a GTK 3 one) acts and brings it forward at the release; a context menu opens at once; a text drag out of a window behind leaves it behind; a window asking 980 by 1400 is fitted above the strip; shadows under each window. Three starts of three show T351's fault.
  - One remark kept for the owner's play: a press within 8 points outside a window's edge belongs to that window's resize, so what shows there of a window behind takes no click; our cursors (second image) show the resize shape there.
- 2026-12-21T14:12Z Kit coordinator on the 8-point band: by design (a press there starts the window's resize; nothing showed it on the first image because its pointer is the built-in arrow). To check on the second image's disk: the pointer over the band shows the resize shape, 9 points above the edge over Demo's tab the arrow, and the tab takes the press.
- 2026-12-21T14:27Z Third push of base/kit-play, queued: T352's session scale patch (the scale agent's, read by the OS coordinator with three changes asked); its G3 line needs the compositor's set_scale, on main from 23d8fd09, so the third push's pin must be at or after it. Waiting on run 50816662621 and the kit coordinator's target.
- 2026-12-21T14:31Z Third push, prepared: the scale agent's revised T352 patch applied as local commit e9c4f001 (bash -n and ast parse pass); not pushed. Its pin moves to T351's landing when the kit coordinator names it.
- 2026-12-21T14:38Z Run 50816662621: both images green (about 35 min); its test jobs queued for runners at 14:37. Making the VM disk from it now.
  - Third push, prepared locally: T352's scale commit e9c4f001 and T351's G7 line 5f79be85 (start windows above the strip); pins to move to T351's landing when named.
- 2026-12-21T14:54Z Second image (run 50816662621, pins at 3b40a7a0) in the Mac VM:
  - The band: over Tasks' top band a resize shape, 9 points above it the arrow, and a press there switches Demo's tab and raises Demo at the release; over a left edge band an ew shape; over the desktop the arrow.
  - The strip is light beside light windows; 'wrnog' is marked in Messages' field (picture and inspect tree); an I-beam over the field.
  - Finding: Messages opens with no text field focused; typed keys go nowhere until a click (told the kit coordinator).
  - My fault: the new G7 spelling line types without focusing, so it most likely fails in this run. Fixed locally in 8916c73b (G7 focuses messages-field through the inspect interface first; tried by hand), for the third push.
- 2026-12-21T14:56Z Seen by the coordinator on the second image (run 50816662621's image, the pins at 3b40a7a0), in the VM with no window: our cursors (the arrow over content, the resize shape over a window's top band), the strip light, Messages opened from the strip in front and above the strip; no failed unit. Its message field has no focus at start (T353), and the session's first windows are still behind the strip, which T351 fixes.
