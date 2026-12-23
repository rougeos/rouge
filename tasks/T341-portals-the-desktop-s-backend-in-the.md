---
id: T341
title: Portals: the desktop's backend in the image (element and wiring)
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-23T23:30Z
---

## Goal

The desktop's portal backend is in the image and wired, when the desktop's coordinator has it (its task T340): one session service of ours for the portal interfaces that show or hold something of the desktop's, the appearance settings first.

Found on 2026-12-21: the image ships xdg-desktop-portal with no backend, so nothing can ask whether the system is light or dark.

The service is the desktop's code. Ours: its element, the portals.conf that names it for each interface it implements and nothing for the others, its unit in the session, and the two outside readings before it merges, since every sandboxed app reaches it.

## Done when

- [x] An element for the backend, in the TEST image
- [x] portals.conf names it for the interfaces it implements; a portal with no backend answers at once that it is not there
- [x] A sandboxed app reads the appearance through the portal, under the Flatpak ceiling
- [x] Both outside readings done before the merge

## Log

- 2026-12-23T13:53Z Coordinator: the owner's answer on T692 (2026-12-23, option 1: 'Use the shared desktop portal service') adds the file dialogs to this service. An app's Open and Save requests go through it to Files, and Files draws the dialog.
  - The base's part stays as written, with one addition: the service starts Files' dialog program when it is not running, and a stalled Files or a stopped service gives the waiting app an error, never a silent wait. Both are tested in the image.
  - Waits for T340, the service itself, which has no one on it today.
- 2026-12-23T13:59Z started
- 2026-12-23T13:59Z Coordinator: Kit has given the portal service to an agent (T340), and its wiring is settled before the code: names, unit, files, and that it only reads one settings folder.
  - Step 1 is light and dark, the accent, contrast and reduced motion. File dialogs and notifications come later in the same program.
  - The base's part can begin now: the configuration with no backend at all (an app then gets a clean 'not there' at once), and the folder ~/config/desktop, made at each sign-in for every account.
  - The rest waits for the program's first commit. Both outside readings are mine to run on it.
- 2026-12-23T14:30Z Coordinator: the owner's answer on keeping the screen on is D241: any app may, while its window can be seen, and the menu bar shows which one. It holds for the portal's request too, so the image's portal has to pass a sandboxed app's request to the compositor, which knows what is seen. A closed lid and Sleep always win. The portal's half comes after its first step (light and dark).
- 2026-12-23T15:07Z started
- 2026-12-23T15:10Z Plan, after reading the program, the check and the image's own files:
  - One element, `services/portal/portal.bst`, from the pinned commit: the program, its user unit with its link, the bus's file and the front end's two files. A second one for Inter and Fira Code, beside the Noto fonts of the TEST image. The folder `~/config/desktop` in a user-tmpfiles.d file beside the one for the apps' temporary folders.
  - The tests go in part FP of the account tests, as F15 (F14 is taken on another branch).
  - The TEST ceiling already lists the Settings portal, so no permission is asked for.
  - Taken over from the App Store service's branch: the commit that teaches `service-check` the word `person`, which main does not have yet.
- 2026-12-23T15:12Z OS coordinator: both outside readings of the portal service are done (T340, at 68ed1e3ec).
  - Nothing found lets a caller write, read something private or hold up an answer.
  - Seven small changes went to its author. The most important: if the part that tells apps of a change stops, the service must end and be started again, instead of going on silently.
  - Two serious-looking findings were checked and are wrong. One was measured on the lab machine: the service is really confined there.
- 2026-12-23T15:36Z The program is pinned at f377f97fb, which the coordinator has accepted, in place of 68ed1e3ec.
  - Written and committed on base/portal-service, not pushed yet: the element, the fonts, the settings folder at sign-in, the rule in service-check (accepted), test F15, and one line in the session test G3. The fonts' element builds; the portal's is being built for aarch64.
- 2026-12-23T15:48Z Waiting for a slot of the build lock since 15:40Z, for the portal's element and for the test machine's disk; other areas' builds hold all three.
- 2026-12-23T15:48Z Correction: one of the three slots is this task's own, the test machine's disk; the element's build waits behind it.
- 2026-12-23T16:15Z Pushed base/portal-service at 4dc5f3f7e, a selective run: both images and their lint, the accounts tests (F15), the graphics group (G3), F1 and S1.
  - Checked locally first, on aarch64:
  - The element builds from f377f97fb, its own tests pass in the build, and service-check passes on what it installs (157 files). It first failed on an empty licence folder; repaired in the element.
  - F15's steps in a test machine, with the new files laid over an image of main: all 18 parts true, twice.
  - From inside a sandboxed app: a change is told 1 ms after the file is replaced. The front end's start takes 27 ms with the service and 13 ms with it masked.
  - A memory limit for the portal's front end is in: 512 MB. In ordinary work it holds 13 to 15 MB.
  - Found, not caused by this branch: an app that asks the portal while the session's target is down waits 120 s, and so does every app that asks in those 120 s, also when the session is up again. Reported to the coordinator with a proposal.
- 2026-12-23T16:16Z OS coordinator: the branch is pushed and in its run (4dc5f3f7e). All 18 parts of its test pass in a virtual machine.
  - Found on the way, and older than this work: an app that asks the portal before the session is up holds every other app's questions for two minutes. The cause is one line in the portal's own unit. It is taken out in our element, with a test that an early start loses nothing later.
- 2026-12-23T16:16Z The coordinator's answer: yes, on this branch, after the run that is going has ended.
  - The front end's unit loses the one line in its own element, which fails if the line is not there exactly once. F15 gains a part: asked before the session's target is up, the front end answers at once, and the same process still offers every portal afterwards.
- 2026-12-23T16:21Z OS coordinator: the branch is read whole at 4dc5f3f7e: the elements, the presets, the units' limits, the rule for a service that runs as the person, and both tests (F15, and the read in a real session). Nothing to repair.
  - What is left before it lands: this run's result, then the early start of the portal's front end, then one push.
- 2026-12-23T16:25Z The front end's element is written: upstream's unit without its Requisite= line, and the build fails if the line is not there exactly once. The desktop's name and the memory limit stand in one drop-in.
  - Measured in a test machine with that unit: asked before the session is up, and while the compositor is down, the front end answers in 105 to 164 ms, and the same process then offers the same nine portals as one started in the session.
  - F15 and G3 have the new parts; os/docs/service.md has a section on the front end. The local build is running.
- 2026-12-23T16:38Z Committed locally, not pushed: the run on 4dc5f3f7e goes on.
  - The element builds: the files are upstream's but for that one line of the unit. F15 passes in a freshly started test machine with the built files, all 20 parts.
  - Asked before the session is up: 97 ms. Asked while the compositor is down: 57 ms. Each time the same process serves the session afterwards, with the same nine portals.
- 2026-12-23T16:49Z Waiting: the shared GitHub API budget is spent since 16:42Z, so the state of run 51379116087 is not known. At 16:38Z both images were green and the tests were running. The one waiter goes on; the next commit is ready and not pushed.
- 2026-12-23T16:59Z Run 51379116087, so far: both images, the products, both lints, three of five accounts jobs and integrity's boot group are green. Two reds, both faults of a test's own code and repaired:
  - G3: the app read dark through the portal in the real session, but my comparison took in the console's prompt.
  - F1: a bare hyphen starts a size in a font pattern, so the test asked for a family "system" and never for system-ui.
  - Found on the way: the image's Inter has the family name "Inter Variable", and the service tells apps "Inter 9.75", which leads to no font of ours. Told to the coordinator.
- 2026-12-23T16:59Z OS coordinator: in the real session a sandboxed app read "dark" through the portal. The two red checks were faults of the tests' own code, both repaired.
  - Found with it: the service tells apps the font "Inter", and the files' family is "Inter Variable", so an app would draw in another font. The portal's author is asked to change the name; it comes with a later pin and does not hold this up.
- 2026-12-23T17:04Z Run 51379116087 has ended: all five accounts jobs green, F15 among them on x86_64. Its only reds were the two tests repaired since.
  - Pushed 2773bfbdc with main merged, run 51389495544: accounts, integrity's graphics group and F1.
  - F15 has a font check as well: inside the sandbox "Fira Code" leads to our file, and "Inter" to FreeMono. The first is judged now, the second once the service says "Inter Variable".
- 2026-12-23T17:46Z Run 51389495544 on 2773bfbdc: all five accounts jobs green (F15 with all 22 parts), F1 green, and in the graphics group G3, with the desktop's name compared, and all others but G6.
  - G6 is red on one check of 12, and not by this branch: in the TEST compositor, which places windows at random, the play set's Tasks window opened after the test's client and covered half of it (51 % seen, 90 % wanted; seen in the picture).
  - Handed to the coordinator: whether to land on this run, or first hold the play set back in G6.
- 2026-12-23T21:42Z From T935, tried with real Flatpak apps and today's two portal files: a sandboxed GTK 4 app can neither open nor save a file (nothing appears, nothing in its log). A GTK 3 and a Qt 6 app show their own dialog on the sandbox's empty home, and what is saved there is gone once the app ends. With FileChooser named and served, the GTK 4 and the Qt 6 app open and save in Documents. The runs are in T935's log.
- 2026-12-23T23:27Z checked: An element for the backend, in the TEST image
- 2026-12-23T23:27Z checked: portals.conf names it for the interfaces it implements; a portal with no backend answers at once that it is not there
- 2026-12-23T23:27Z checked: A sandboxed app reads the appearance through the portal, under the Flatpak ceiling
- 2026-12-23T23:27Z checked: Both outside readings done before the merge
- 2026-12-23T23:27Z On main in 7ea169eed. The run's one red, G6, is not this branch's: the TEST compositor places windows at random, and one lay over the test's client. Its repair goes with T1108.
  - The file dialog stays refused at once until Files serves it (T659).
- 2026-12-23T23:27Z done
- 2026-12-23T23:30Z Landed by the coordinator. Cleaned up: the scratch folder with the test machine's disk and the build cache (17 GB), the worktree and the local branch. Nothing of another agent's was in them.
