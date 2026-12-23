---
id: T704
title: Image: the desktop's work of 2026-12-23, its packaging command, and a private /tmp for each app
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:22Z
---

## Goal

The image and the app-delivery elements take the desktop's work of 2026-12-23, at 4b175fa05 or later.

What it brings: no window is shown before its first content (T590), the blur behind a real app's window (T530), the Projects folder for apps (T689), a program of the image with a private /tmp takes launches (T661), and the desktop's own packaging command, kit-react package (T656).

## Done when

- [ ] The eight refs of the desktop's elements are at 4b175fa05 or later, and the image's checks that look at an app window's color or first frame pass on the new behaviour
- [ ] The TEST app is packaged by kit-react package; our stand-in and its files are gone
- [ ] An app of ours that needs no folder does not get ~/user on the TEST image, though every other app does (T701), shown with the TEST app
- [ ] Each app of the image has a /tmp of its own (T657): Files starts, takes a launch and a second start, opens a Flatpak app and a file, and a program in no scope calling it is refused; or it is written why not
- [ ] Files' first frame is not later than before by more than 10 percent, measured in the image test

## Log

- 2026-12-23T09:51Z started
- 2026-12-23T09:51Z Work begins on base/desktop-pin4, from main at e3d10f374, in a fresh worktree. Order: A the pin, B the packaging command, C the TEST app's own override, D the private /tmp, a commit for each. First: how the last pin (T633) was made, and what changed between the two pins.
- 2026-12-23T09:56Z Pushed to base/desktop-pin4: A, B and C, a commit each. First run names G7 (it records G7 to G10) and DL1.
  - A, 257a8113f: the eight refs at 4b175fa05. Only the framework's Cargo lock changed (the renderer's fork moved), so one digest is new. Kit now builds menus in a surface of their own by default; the image names its own features and still leaves that out.
  - B, f7851048e: the TEST app is made by kit-react package; app-files.mjs is gone. Its icon needs the image's SVG loaders at the export, so they are a build dependency of the repository. Not tried here: they are not in the public cache for aarch64 and would have compiled on the Mac.
  - C, 05d5eb4ca: os/files/flatpak/no-folders.list, with com.rougeos.TestSample on it. The image makes each app listed an override of its own. New test DL4.
  - D is being read now: what a caller in a user namespace is to our own services, first.
- 2026-12-23T09:58Z D, the three readings, before anything is built. Read in the code, and tried in the build machine's user manager (systemd 259; the image has 261).
  - What our own services see of Files. os/peer takes the caller's user from the socket, holds the process by its descriptor and reads its control group's path. All three are the kernel's answers in the service's own view, so a user namespace that maps the person to themselves changes none. The unit's group stays app-com.rougeos.Files.service under the person's slice: Files is still the person's program, with no sandbox. os/peer never reads a caller's root or namespaces. The image test will ask the example service from such a unit.
  - The other way round, a program with a private /tmp cannot read another process's root. In our code only the framework does that, and T661 changed it.
  - TMPDIR stays as it is. A path under it means the same file to every program of the person, so an app can hand a temporary file to another program or to the document portal. A path under a private /tmp names nothing outside the app. TMPDIR is also what is kept apart per app under the session's memory folder. The private /tmp then only catches a path written in an app's code.
  - What a child of Files inherits: the same private /tmp and the same user namespace, where the person is the only user.
  - Files at this pin starts no program at all, so nothing a person does in it today depends on this.
  - A nested sandbox (bwrap, which flatpak run uses) starts.
  - sudo refuses: root's files look like nobody's there. pkexec should fail the same way (not tried).
  - Rootless containers get one id and not their range: podman says so and goes on with a single mapping. So an app of the image that is a terminal or an editor could not have this setting as it is. None ships today.
  - A unit started through the person's service manager is outside all of it: the system's /tmp, the ordinary ids. That is the way out for a command that needs the real /tmp.
  - Seen in the trial: a literal /tmp path was in a folder of the unit's own, mode 700, gone after the stop.
- 2026-12-23T10:41Z Run 51303258492 stopped at the build of delivery/repo.bst (B). Flatpak's export refuses the sample's icon: 'Format not recognized'. The SVG loaders are there now, so the likely cause is their own sandbox, which cannot start inside the build's; being read. No test ran, so nothing on A or C yet.
- 2026-12-23T10:45Z The icon (B): found and fixed in a57d40bb6, pushed with D (a commit of its own, the last on the branch); a run with G7 and DL1 is on.
  - The loader that reads an SVG starts a sandbox of its own. Inside the build's sandbox that one cannot start, and its words are not among those the loader takes for 'not allowed here', so it fails. Reproduced in the build machine with the same loader release (2.1.5), and the words read in a real build there. For the export alone the build now answers in words the loader knows; it then reads the icon without a sandbox of its own, inside the build's.
  - D, something to weigh: the trial of a private /tmp left the build machine's rootless Podman broken for later commands, until it was put back. Podman's commands share one process that holds their namespaces, made by the first of them, and mine was made inside the private /tmp. So an app of the image that is the first to call Podman could break it for the person's whole session. The image test (G11) now checks this. If it is so on the image, D should wait or have an answer to it.
  - The build machine: Podman there failed from about 01:57 to 03:00 local time on 2026-12-23 by that trial of mine. Its earlier process is back in use and a build ran after it.
- 2026-12-23T10:45Z Correction to the last entry: Podman in the build machine failed from about 01:57 to about 02:43 local time, not 03:00.
- 2026-12-23T10:45Z OS coordinator: ruled for the private /tmp: if a first call of Podman from such an app breaks Podman for the session on the image too, it goes only to apps we name (Files today), never to one that starts the person's commands; the shared setting keeps TMPDIR alone
- 2026-12-23T10:45Z OS coordinator's ruling, on D, B and trials:
  - D: if Podman breaks on the image when an app with a private /tmp calls it first, PrivateTmp goes only to apps named in one list, a line of reason each (Files today), and the shared drop-in keeps TMPDIR alone. An app that starts a person's commands is never on that list. If Files alone breaks something a person does, D is left out and T657 says why. If G11 passes, T657 says what makes the image differ, read and not guessed.
  - B: the stand-in for bwrap is accepted. It stays inside the element, with its reason, and the build now checks that no exported commit holds a bwrap (committed, not pushed: a push would cancel run 51312656938).
  - No trial of this task uses the shared machine's rootless Podman any more.
- 2026-12-23T10:48Z On D: Podman's code read at the image's release, and why the image should differ from the build machine is written in T657. G11's result decides.
- 2026-12-23T11:28Z Run 51312656938 read (G7 to G11 and DL1 to DL4 only): the image builds with the pin and the framework's own packaging. G7 to G10 pass, G11 and DL1 to DL4 fail.
  - A: no color check of the booted desktop fails. The pictures were looked at: Files' and Messages' chrome shows the blur. Tasks' does not: it is one flat #fafafa, because the app paints bg-chrome under the whole window (kit/apps/tasks/src/main.tsx, line 55), and the tint lies over that. For Kit. Pictures kept in build/t704/.
  - A, a finding: Files' cold start, first commit 125 ms (main 244), first frame 748 ms (main 283). One reading each, and this one had the private /tmp too. The next run has it out, and takes three.
  - B: the sample's icon passes the export, in the build.
  - C: DL1 to DL4 fail by a fault of my test: the ordinary app it makes had no export folder, so the setup stopped before anything was published. Fixed. The image does carry the TEST app's own override.
  - D: left out, reverted; the reason is in T657.
- 2026-12-23T11:30Z Files' late first frame: where the time goes, from the recorded evidence and the sources at the pin. The full run's three starts will say how much, without the private /tmp.
  - What changed: on main an app's window is drawn by the CPU painter in the VM (Messages' drawnOn says cpu). At this pin it is drawn by software Vulkan (Messages' drawnOn and Files' journal say gpu-software).
  - Why: since T530 (e2b84dd2b) an app's window on our compositor is opened transparent, so that the blur can show through. The renderer lets only an opaque window start on the CPU painter; a transparent one goes to the GPU whenever there is one, a software one included (its opens_on_cpu, at the pinned commit).
  - So the first frame now waits for the GPU's device and its programs, where it was painted by the CPU at once. The first commit comes earlier and is not the matter.
  - With a real graphics card, by the same rule, the CPU no longer paints the first frame either: it waits for the driver there too. How long is not known; the lab PC can say.
  - For Kit: a transparent window that starts on the CPU painter. The renderer has one already, used only when no GPU can be had.
- 2026-12-23T11:30Z Coordinator: the late first frame is Kit's T766 (a see-through window does not start on the CPU painter). The pin waits for the three readings of the full run and for Kit's word on a quick fix
- 2026-12-23T11:31Z Coordinator: on the lab PC's RTX 5080 a window that does not start on the CPU painter shows its first frame at 161 ms instead of 82 (middle of five, Messages on main's image). Details in T766
- 2026-12-23T11:32Z Coordinator: the landing waits for Kit's next pin of the renderer, expected today: it lets a see-through window start on the CPU painter (T766), and brings T668, T593 and T684 with it. Nothing urgent waits for this pin, and a real card showed 161 ms against 82, over the 10 % allowed.
  - The full run goes on: it settles B and C and everything else of the pin, so that only the renderer's part is looked at again
- 2026-12-23T11:45Z Coordinator: since the pin moves once more anyway (T766), that move takes main as it is then, and the tests change with it:
  - G8: Files refuses a path outside Home with com.rougeos.Launch.NotInHome (T631; T630 at 91c3f27d, T632 to land).
  - The registry test's kept list: wp_security_context_manager_v1 (T609 at a793d4b40), and the idle notice if it has landed (T764), offered to the shell's own pieces only.
  - T643's and T759's work on Files needs nothing in the image
- 2026-12-23T12:00Z Coordinator: the desktop coordinator's list of what the next pin holds besides the renderer's part:
  - T661 (2310ebc4): a second start hands over only to a copy of the same app that lists itself. Checks 11 to 19 of kit/docs/proposals/second-start.md are the image's to run; 17, 18 and 19 need a real sandbox.
  - T630 (91c3f27d) with T632, T688, T697, T135; and xdg_activation_v1 (T511) if it lands today: the owner answered that every app may ask for a window to come forward, under the rule of the person's last press (as relayed).
- 2026-12-23T12:13Z Full run 51320947539 on 56f3fe0b4: every job passes but one, integrity memory, where DL4 alone fails.
  - C: the image carries the TEST app's own override; the TEST app does not see ~/user and keeps its own data; an ordinary app still reads and writes ~/user. DL1 to DL3 pass.
  - What fails is the file opened through the entry: the app did not start. A fault of my stand-in platform, by the framework's own rule: a file's kind is read from /usr/share/mime, the stand-in had none, and a file of no known kind is refused. The stock platform has that database. Fixed.
  - B: delivery/repo.bst was built in this run with its new check, so nothing it hands on holds a bwrap.
  - D: G11 passes for apps as they are.
  - A: Files' first frame at 684, 651 and 663 ms in three cold starts without the private /tmp (first commit 109, 117 and 124). Main: 283 (first commit 244). So it is the pin.
  - Pushed: the fix, and in G8 one start of Files more with no graphics driver offered, each start's lines with their times. Both are tests only; the run names the two groups they are in (memory, graphics).
- 2026-12-23T12:13Z Coordinator: the full run 51320947539 at 56f3fe0b4 is green but for one check of DL4 (a file opened through the app's entry); its cause was the test's own stand-in platform, and the two test groups run again (51329220570). The landing stays held for the desktop's next renderer pin (T766): Files' first frame is at about 660 ms with this pin against 283 ms on main
- 2026-12-23T12:36Z Coordinator: for the next pin, from Kit: the song's picture (T677) adds a program, kit-artwork, that the image must hold; appFolders() (T757) is in it, which T756's second part needs; asking for a window to come forward (T511) lands soon.
  - Later, and nothing to change before Kit sends a commit: the desktop's parts become one program and the background's program goes away (D236), so one shell unit in the image instead of several
- 2026-12-23T12:47Z Coordinator: OOMPolicy=continue for the compositor's unit goes with the next pin: tried on the lab PC, with systemd's default a memory kill of one part ends the whole unit, and so the session (asked from T809)
- 2026-12-23T12:48Z OOMPolicy=continue for the session's compositor unit, with a check in G3 that the running unit reads it, as the OS coordinator asked. Written and committed aside (local branch desktop-pin4-next), not pushed and not tested yet: it goes in with the commit that takes Kit's next pin (T766).
- 2026-12-23T13:00Z Run 51329220570 read (memory and graphics groups): graphics passes whole; DL1 to DL4 fail, by the test's own disk space.
  - The account made for the test had 1 GB, Flatpak keeps 500 MB of it free, and my addition to the stand-in platform (the whole MIME database) was too much: the TEST app's install was refused. The account has 2 GB now, and the platform takes only the three files the framework reads.
  - A: where Files' first frame waits, timed now, in a start as shipped (592 ms, two others 590 and 628; first commit 100 to 105):
  - about 250 ms from the first commit to the end of the graphics drivers' search for a card;
  - about 170 ms more until the window is drawn by the software one;
  - about 65 ms more until the frame is on screen.
  - So all of it is the driver, as read. Kit's fix (T766) lets the CPU painter draw the first frame.
  - The start with no driver offered never ran: Files' unit allows three starts a minute and this was the fourth. Taken out, since Kit has measured the same with its patch (125 ms before, 68 after, on its build machine).
- 2026-12-23T13:36Z Run 51338353759 read (3f09b26fb, memory and graphics groups).
  - C: DL1 to DL4 pass, each check. The TEST app does not see the person's folder and keeps its own data; an ordinary app beside it reads and writes the folder; a file opened through the entry reaches the TEST app as a document, and its neighbour does not. 24 kills of the sign-in script: 12 absent, 12 checked, 0 unchecked.
  - G3 failed, by the test's own reading. The shell's prompt came late on the serial console and stood in front of the next answer, so the test read a key named '$ sid' and found no session. The recorded evidence shows the session right (c3, seat0, tty8, active).
  - Fixed in the shared helper (os/tools/vmtest.py), with tests of the rule; every VM test reads through it. Pushed with the graphics group named.
  - Files' first frame in that run, on a slower machine: 678, 726 and 782 ms.
- 2026-12-23T14:11Z Run 51345535313 (209b32767, graphics group): green, G1 to G11. With run 51338353759, A to C are seen green on this branch, except for the first frame, which is recorded and not judged.
  - Files' first frame in that run: 801, 839 and 852 ms, the slowest machine so far; the driver again.
  - The branch conflicts with main in one file now, os/tests/integrity.py.
  - Not run on the newest commit: the other test groups and aarch64. The full run comes with Kit's next pin (T766), with OOMPolicy beside it.
- 2026-12-23T14:17Z The branch is being made ready for Kit's next pin, on desktop-pin4-next, with no push (coordinator).
  - main is merged in (4a40ef4fd). The picture helper keeps G11; what an app of the image starts is G12, in the docs too.
  - DL4 now looks at each of the six folders an installed app has (T756): each a mount of its own, where its variable leads, taking a file that is then in ~/apps/<id>. The TEST app must keep all six and lose only the person's folder.
  - G8 measures five starts of Files beside five of the Files that main last published, on the same machine, taking turns, with the medians. Main's files come from the published image: only the layers that hold them, about 40 MB in 6 s.
  - It is being tried in a VM of my own, with the image of run 51320947539.
- 2026-12-23T14:34Z Coordinator: Kit's patch that takes the background program out of the image (T810, kit/t810-image) is read and accepted. It goes in with the commit that moves the pin, because an older compositor would leave the screen black. Kit's next pin, with T766, is in its last run.
- 2026-12-23T14:40Z The merge of main (4a40ef4fd) is committed on desktop-pin4-next, 99db3eebc, signed and not pushed. It holds G12, DL4 for the six folders and G8's comparison.
  - The VM's making was cut off when the session closed. Nothing of it was left running; the disk is being made again from run 51320947539. Then the graphics test with the comparison, then DL1 to DL4.
  - The patch that takes the background program out (b49f9aa40, T810) was tried on top of the merge: no conflict, and nothing under os/ still names the program but G3's own check. It goes in with Kit's pin, in one commit.
- 2026-12-23T15:03Z The graphics test ran in a VM of my own, on the aarch64 image of run 51320947539 with the tests of 99db3eebc.
  - G7 to G10 and G12 pass. G11 (the picture helper) fails only because that image is older than the helper.
  - G8's comparison works, in 21 s and 6 s of download: Files' first frame, five starts each, taking turns on one machine.
  - main's (96c35739): median 222.9 ms (172.6 to 353.0), drawn on the CPU.
  - the current pin's (4b175fa0): median 632.1 ms (564.4 to 1220.9), drawn on the software GPU. 2.84 times main's.
  - So the bar is measurable in the full run. This is the old pin, without T766.
  - DL1 to DL4 are running in the same VM.
- 2026-12-23T15:06Z The desktop as one program (T809) is prepared, not pushed, as a commit of its own (21145038b on the local branch desktop-pin4-parts, on top of T810's patch). It goes into the pin's commit only if the pin holds kit/apps/shell.
  - The program takes the menu bar's place in the image; the bar's folder and its piece file are gone, and nothing in the image names them.
  - Tried against adc72d254 with the element's own build steps: the bundle builds (289 KiB) and the piece file has its four expected lines. Not tried on an image.
  - New check in G7: exactly one piece reserves space along the top, and every piece whose file says it reserves space got its zone. A piece's file does not say which edge, so the check reads the compositor's log. It reads the VM's real log right, and its tests hold a case with two bars.
  - DL1 to DL4 in the VM: the setup is done (46 s), the TEST app's install is running.
- 2026-12-23T15:23Z Kit's next pin (a870cf48c, not landed yet) is prepared on desktop-pin4-next with T810's patch, not pushed. main is merged (2f19bbf2f).
  - Tried before any run: the pin's compositor, framework and apps laid over the image of my VM, from Kit's own arm64 programs (run 51361676102) and our elements' JavaScript steps.
  - G3, G5, G7, G9, G10 and G12 pass. The wallpaper is on the screen, no background program is installed or runs, and OOMPolicy reads continue.
  - G8 had one outdated check, which would have made the full run red: Files now refuses gio open /usr and says why (T630). The check expects that now (T631).
  - N1 ran an old script by a slip of mine, and G11 needs a newer image. N1 and G7 are running again.
  - Files' first frame: 785 ms against 751 for main's, on a very loaded Mac. It is measured again.
  - The compositor's and the helper's digests stand, vendored again. The renderer's new one is being computed.
  - Not in this commit: kit-artwork (T677). It needs a socket, a unit and both outside reviews.
- 2026-12-23T15:33Z The fetch that gives the renderer's new digest runs outside the locks now, at low priority, as the coordinator asked: it only downloads.
  - N1 and G7 to G12 run again in the local VM with the pin's desktop laid over the image. The pin is committed once G8's corrected check has passed there. Nothing is pushed.
- 2026-12-23T15:36Z Two slips of mine, found and put right.
  - The first fetch of the renderer's crates passed with the old digest, and that pass proved nothing. The cargo-vendor source keeps vendored trees by digest, so with the old digest in the element it took the old tree and never looked at the new lock file. All three digests (renderer, kit/system, compositor) are now being computed for real, with an impossible digest set for the trial.
  - My first VM run left its holder of a shared build slot behind: one of the three slots was kept for about 12 minutes with nothing running. It is ended and the slot went to the next agent.
  - Cause: os/tools/mac-vm watches one file name per folder, so a second run within two seconds of the first keeps the first holder alive. A name of its own for each run would cure it; not changed here, for the coordinator to decide.
- 2026-12-23T15:44Z The next pin is committed locally, on Kit's a870cf48; nothing is pushed.
  - The renderer's crates have a new digest, 05419290, vendored fresh and compared. The digests of kit/system and the compositor were computed again for real and stand.
  - In the local VM, with the pin's desktop laid over the image: N1, G7, G8, G9, G10 and G12 pass. G8's corrected check read Files' refusal of /usr, exit code 2. G11 fails as expected: that image is older than the picture helper.
  - That run took no first-frame figure. Two trace lines had cut into each other in the journal, which ended the comparison, and G8 passed without it because the figure is only recorded. The reading passes over a cut line now, with unit tests; the group runs once more in the VM to see it measure.
- 2026-12-23T15:48Z Each mac-vm run's slot holder watches a file of its own now, as the coordinator asked, on the branch and not pushed.
  - A harness test starts a second run right after a first and expects the first's holder to end. It fails on the old single name and passes now; all 47 harness tests pass.
- 2026-12-23T16:03Z The first-frame comparison measures in the VM now, and its first figure is not good: the pin's median is 466 ms against main's 209, 2.23 times, over five starts each. Every start of the pin was slower than all of main's.
  - It is not settled. The pin's starts ranged from 257 to 1,074 ms on a loaded Mac, and its own cold start just before took 239 ms. The earlier trial gave 1.05 times.
  - The same group runs once more with 20 starts a side, and the sides now take turns at going first. G7, G8, G9, G10 and G12 passed again.
- 2026-12-23T16:08Z OS coordinator: the pin goes to a full hosted run now, at Kit's a870cf48c, without waiting for Kit's next commit.
  - On the owner's loaded Mac, Files' first frame came out at 466 ms against 209 for main's (five starts a side, limit 1.10 times). It may be the load. The hosted run measures it on a quiet machine.
  - Kit names its next commit at about 17:45Z if its run is green. If not by 19:00Z, this pin lands and Kit's work is the one after it.
- 2026-12-23T16:10Z The full run of the next pin is on: 51377918332, on 2fde57690, pushed once with no job words. It has main merged in and a870cf48 in the eight refs. My measurement on the Mac is out of the queue.
  - G8 compares Files' first frame with main's over two minutes of starts now, five a side at least and forty at most. It reports each side's values, median and worst, the median of each traced step, and the processor time of a start. Over 1.10 times is written as a finding and does not fail the check.
  - Files' script, from main's 96c357391 to the pin's a870cf48, by the bundler's own list: 335 to 382 thousand bytes.
  - Files itself: 24.6 thousand bytes more, of which folderCache.ts 10.3, the new transfer queue 3.4 and windowState.ts 2.6.
  - The component library: 9.2 more, with Quick Look, the table and the editable cell.
  - The React renderer: 6.3 more, of which reconciler.ts 4.5.
  - The file package: 5.0 more, with copying, moving and renaming without replacing.
- 2026-12-23T16:17Z The full run 51377918332 was lost to a check of ours, found by the coordinator. The licence step of kit/system.bst expected one package of our own, and since the pin kit-system links the library half of kit-artwork.
  - It expects the two by name now, so a third still fails (2202f1837). The new full run is 51379389958, again with no job words.
  - The licence steps of all three crate elements were run for real against the pin, without a compile, and pass:
  - kit-system: 58 crates compiled of 81 vendored, and our two packages.
  - The renderer: 118 compiled of 274 vendored.
  - The compositor: 143 vendored, 143 in its lock file.
  - My VM trial had not gone through these steps. The steps of the five elements that build JavaScript are next.
- 2026-12-23T16:17Z OS coordinator: Kit's renderer pin is on main at 46d500b7d. The commit with the rest of the day's desktop work comes by 17:45Z, or Kit says that it will not.
  - Kit knows of nothing between main's pin and this one that adds work before Files' first frame. One change in it takes work away: 177 to 135 ms with 12,000 files, on a runner. So the quiet run's figure decides whether something is wrong.
- 2026-12-23T16:18Z The other elements at this pin were checked for the same kind of count, by running their own steps on the pinned sources.
  - Launcher, painter, play set, Files and the delivery test app: every build and install step passes, with only the npm packages the image's build has.
  - The renderer's and the compositor's licence steps pass, and so do the renderer's four word lists. The module and kit-system link only libraries the extension's list has.
  - Not checked this way: the compiles themselves, and the framework extension's own steps, since those need the image's Node. The full run does both.
- 2026-12-23T16:22Z For the compositor's coming change (T511): the play set's test closes the session's demo together with Tasks, before the tall window, so neither that window nor the spelling step opens beside a window that has the keyboard.
  - No other start in the tests types or judges the active window. It is committed on desktop-pin4-next, not pushed while run 51379389958 is going, and is tried in the local VM with today's compositor.
- 2026-12-23T16:22Z OS coordinator: the image test's change for the coming window rule (T511) is ready at 0596ccfb9, not pushed. It goes with Kit's next commit, or with the next pin.
