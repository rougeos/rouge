---
id: T935
title: Portal: another app's open and save dialogs are ours, shown by Files
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-31T19:58Z
blocked: the base system's part, the notice on the screen (T1599) and the dialog in Files (T659); then the last item, on the image
---

## Goal

An app that asks to open or save a file gets our dialog, whichever toolkit it is made with (D509, D521; the owner, 2026-12-23, on T692).

The app asks the desktop portal. Our backend takes the request (org.freedesktop.impl.portal.FileChooser) and hands it to Files, whose own process shows the dialog. The backend waits, gives the answer back, and says so when Files does not answer.

First a design page and no code: what passes between the backend and Files, who may ask, how the dialog is tied to the asking window, what happens when Files stalls or ends (D504: an error, not silence), a request that is closed, and what a sandboxed app is told of a file's place. Apps designs the dialog itself and reads the page first.

## Choice

When a program asks for a file, our own window opens and you choose. Two things about it need your word.

**A. A program asks for a folder, and you pick one.** May it then read and save everything inside, as it may with a single file you pick? A photo editor would ask this for your photo folder. My recommendation is yes, with one limit: your whole home folder cannot be picked this way.

**B. The window cannot open, because Files hangs or crashed.** You decided that the program gets an error, so that it can explain. We have now read how the programs' own toolkits handle it: GTK 3, GTK 4, Qt 6 and Firefox all treat that error as if you had pressed Cancel. So you would press Attach, and nothing would say why. My recommendation is that the desktop says it itself, in one short notice: Firefox asked for a file, but Files is not responding. Try again.

1. Yes to both
2. A yes, but no notice
3. The notice yes, but a picked folder can only be read
4. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-26T09:37Z wrote: A. Yes, but could we offer both readonly and read-write dialogs? And maybe even provide a choice to the user within the dialog? (With the default being what the app requested). B. Yes for desktop showing a reason.

## Thread

- 2026-12-26T09:38Z agent: Yes, both can be done. The dialog gets one small choice, Read and Save or Read Only, for files and for folders. It opens on what the app asked for, and you can change it before you press Open.
  - If the window cannot open, the desktop says so in one short notice that names the app and Files.
  - Next is a page on how the parts talk to each other, then the look of the choice comes to you as a round of its own.

## Done when

- [x] A design page in desktop/portal/docs, read by Apps, by the coordinator, then by both outside readers
- [x] The backend's half, with a stand-in for Files: open one, open several, open a folder, save, save several; canceled, closed, and a Files that stalls or ends
- [ ] With the real Files: a GTK app, a Qt app, Firefox and a sandboxed app open and save a file, on the image
  - Before an image offers the dialogs: the desktop says on the screen why one could not open, "Files is not responding" (the coordinator, 2026-12-26, on the owner's answer B)
  - Before an image offers the dialogs: the framework's half knows the word for the choice of rights, and folders; until then it refuses every Open of a sandboxed app (the coordinator, 2026-12-26)
- [x] Both outside readers on the code before it merges

## Log

- 2026-12-23T17:19Z started: Reading. The design in kit/docs/proposals/file-dialogs.md (T625, step 2) answers most of the page's questions and holds the owner's rulings. - The page builds on it: the exact messages between the service and Files, the checks on each side, and what an app is told of a file's place, read in the source of the portal's front end.
- 2026-12-23T17:26Z The design page is written and out for reading: desktop/portal/docs/file-dialogs.md, branch kit/t935-file-dialogs, 93bfbde93. Nothing is built.
  - It holds the messages between the service and Files with their limits, who may ask, how a chosen file is handed over, the life of a request, what the app learns, the threats and the checks. It builds on T625's page.
  - Found while reading: GTK 3, GTK 4, Qt 6 and Firefox treat the portal's error exactly as a cancel. So when Files fails, the asking app says nothing (D504 asks for an error, not silence). A question for the owner, with the coordinator.
  - A second question for the owner: what an app may do with a folder a person picks for it (left open by D239).
  - With Apps, the kit coordinator and T625's agent for reading; both outside readers after them.
- 2026-12-23T17:29Z asked: When a program asks for a file, our own window opens and you choose. Two things about it need your word. **A. A program asks for a folder, and you pick one.** May it then read and save everything inside, as it may with a single file you pick? A photo editor would ask this for your photo folder. My recommendation is yes, with one limit: your whole home folder cannot be picked this way. **B. The window cannot open, because Files hangs or crashed.** You decided that the program gets an error, so that it can explain. We have now read how the programs' own toolkits handle it: GTK 3, GTK 4, Qt 6 and Firefox all treat that error as if you had pressed Cancel. So you would press Attach, and nothing would say why. My recommendation is that the desktop says it itself, in one short notice: Firefox asked for a file, but Files is not responding. Try again. (1: Yes to both; 2: A yes, but no notice; 3: The notice yes, but a picked folder can only be read; 4: Not yet: I will say more in the thread)
- 2026-12-23T17:32Z The page has the points of its three readings (Apps, the kit coordinator, T625's agent): 72a0a39a9 on kit/t935-file-dialogs.
  - Changed most: Files is started first and each message goes to that one connection. What Files serves is said once, filters as a word of their own, and the rest is refused before any dialog.
  - An item's identity is taken when it is selected, and compared before the dialog closes. A link is never handed over. One disk that does not answer takes one thread, not all.
  - T625's page keeps the types for Files' code; four small points there are to follow this page.
  - The outside readers' prompt is written, with nothing in it that names the project. The coordinator starts the readers.
  - Nothing is built or tried.
- 2026-12-23T17:47Z Both outside readings are answered (37 points) and worked into the page in one go: cfb3ed458 on kit/t935-file-dialogs. Nothing is built or tried.
  - One point was refused: the portal opens a file for reading only, so its test for writing cannot differ from ours.
  - Off at first: folders (the owner's question) and several names to save (the portal can lose which answer belongs to which name).
  - New rules: nothing confirms in a dialog's first 500 ms; the whole place of a save is shown; what has changed is never part of a choice; an app that asks too often is refused; a message is measured before it is kept.
  - Two of my own statements were wrong and are corrected: our bus carries 16 descriptors in a message, not 253, and an id does not prove which choice an answer holds.
  - To try on the image before the unit is changed: what the service sees through a folder that Files has opened.
  - Waits for the kit coordinator and Apps to accept the page. Then the service's half, with a stand-in for Files.
- 2026-12-23T17:49Z Apps has accepted the page for the service's half with a stand-in for Files. One point of theirs is in: before a deadline ends a request, the service asks once more (725cc802a). Waits for the kit coordinator's word to start.
- 2026-12-23T17:56Z The kit coordinator accepted the page too (725cc802a). Started: the service's half in desktop/portal, with a stand-in for Files.
- 2026-12-23T18:12Z The service's half is written and in its first hosted run:
  - desktop/portal/src/bus.rs, dialogs.rs and dialogs/: the measured reading from the bus, the requests' life, the look at the disk.
  - desktop/portal/test/dialogs.py: a stand-in for Files, 13 steps side by side. Still to write: dead disks.
- 2026-12-23T18:20Z The framework's half (serveFileRequests, pinChoice) is written on kit/t625-default-apps and compiles for the first time in a hosted job. Next: its checks on a bus of the test's own, faults put in, the README.
- 2026-12-23T18:28Z The service's half passes its checks with a stand-in for Files:
  - 38 unit tests; 14 steps side by side in 135 s, the real front end (1.22.2) and disks that stop answering among them.
  - A flood of messages: 10 MB at most instead of 259, for a message past 512 KB is no longer kept.
  - A page's rule was missing: a Files that said it is ending and stays is asked again after 5 s.
  - Under way: the deliberate breaks, and both checks on x86_64.
- 2026-12-23T18:42Z The framework's half, on kit/t625-default-apps at cc8830531; its checks and 48 deliberate faults run now, on hosted arm64 machines.
  - First full pass, at 83b310928: the core (314 tests), the bus's own and the real app's check passed. Three of the package's twelve new tests failed, all three by mistakes in the tests.
  - The faults of that pass were all caught, but four of them only by tests that failed anyway. The script now refuses to begin unless everything passes whole.
  - Repaired since: a normal end no longer aborts the request's signal (found by the apps side's trial, T966). pinChoice waits while the look gets on: 5 s with nothing done, 30 s in all, as the page has it now.
  - Next: one trial of the real service against this real half, then both heads to the outside readers.
- 2026-12-23T18:42Z Correction: the faults running at cc8830531 are 52, not 48 (36 in the core, 11 in the package, 5 on the bus).
- 2026-12-23T18:56Z - The service's half passes with a stand-in for Files at a258e9cdf: 39 unit tests, 88 checks of the service, 175 of the dialogs; the disk step apart, in a Linux machine, also confined by the unit's own lines.
  - A fault of the page and the code, found by the x86_64 run and repaired: two healthy choices at the same moment on one disk, and the second was refused. It now waits its turn, and ends only behind a disk on which nothing was done for 5 s.
  - The deliberate breaks: each one is seen to fail. Three had gone unseen and got a check; two guards that made no difference are gone.
  - Next: one trial with the framework's real half, on its author's word; then one full run, and the head goes to the coordinator.
- 2026-12-23T18:58Z The framework's half is green on hosted arm64 at cc8830531 (gh-51409807486): core 319 of 319, the package's tests 132 passed, 0 failed, 1 skipped, three times over, and launches.from-bus.dialog.
  - The trial of the real service against it can begin. Still going: its 52 deliberate faults (gh-51409826771). Not run: x86_64.
- 2026-12-23T19:06Z Framework's half: the 52 deliberate faults on cc8830531 are read (gh-51409826771, arm64).
  - 51 are caught. One was not: an app that fails to list its requests could have been answered with an empty list and no check would have seen it.
  - The code was right, the check was weak: its 'nothing was answered' was measured against a refusal that always comes first. It now waits for the next question, which goes the same way behind the first.
  - Head 2d983d02a, a change to that one test only. gh-51414651452 runs on it on x86_64, the first there for this half: all the checks, and the package's 11 faults again.
- 2026-12-23T19:07Z - The first trial of both halves together, on hosted arm64: the service at a258e9cdf with the framework's real half at cc8830531. 15 of 17 lines pass.
  - One fault, in the framework's half: where a folder has no lasting identity, a save under a new name is answered as changed at every try. Told to its author, with a proposal.
  - The other line was the check's own mistake (it asked for something no overlay file system can tell). Repaired; the trial runs again on tmpfs and on overlayfs.
- 2026-12-23T19:10Z The trial of both halves found a fault in the framework's half: in a folder on a disk that proves no file (a USB stick, a network folder, a container's own disk) no new name could be saved.
  - There `identifyEntries` said 'cannot tell' for a name that is not there, and the choice then came back as changed at every try.
  - Ruling of the kit coordinator: it answers 'missing' for such a name on every file system. The Files uses were read by the apps coordinator: nothing to change there.
  - Written, not run yet. The same change closes a second case that nothing had shown: a file that takes a free name on such a disk before the person confirms is now said, not handed over.
  - New checks: on the temporary folder's disk in the core and in the package, and on real FAT and exFAT volumes in the workflow's volumes step.
- 2026-12-23T19:11Z For after the present head (kit coordinator, from T664's design): when Files' JavaScript stands still for 3 seconds, the framework takes the modal mark off its dialog, so that the window that asked is not held by it. Not begun, and not part of what the outside readers get.
- 2026-12-23T19:13Z - The trial on tmpfs passes whole. On overlayfs the one fault stays until the framework's half has its repair; x86_64 shows the same as arm64.
  - The trial asked for no change in the service. Its head 77361eedd has its full desktop run now (51415912973).
  - Next: the same step on the framework half's next head, then both heads go to the coordinator together.
- 2026-12-23T19:13Z Pushed: 625e180be, the framework's half with the repair. Its checks run as gh-51416022071 (arm64). The trial of both halves is run again on it by the owner of this task.
- 2026-12-23T19:21Z The trial of both halves passes whole on 625e180be with the service at 77361eedd: 17 lines on tmpfs and on overlayfs, arm64 (gh-51416036403) and x86_64 (gh-51416058652), as its owner read them. The framework's own checks on that head are still running (gh-51416022071).
- 2026-12-23T19:23Z The framework's half on x86_64, its first run there (gh-51414651452 on 2d983d02a, the head before the repair): green.
  - Core 319 of 319, the package's tests 132 passed and 1 skipped in each of three runs, the launches 194 passed and 4 not judged (that machine makes no namespaces).
  - All 11 faults of the package are caught, the one that had slipped through included. The other 41 were caught before, on arm64.
  - Left for the framework's half: the checks of the repaired head 625e180be (gh-51416022071).
- 2026-12-23T19:26Z - The service's half is one head for the outside readers: 77361eedd. Its full desktop run is green (51415912973), the dead and slow disks included.
  - Both halves together pass whole, with the framework's half at 625e180be: tmpfs and overlayfs, arm64 and x86_64. The one fault is repaired.
  - For the base system: the unit has no private /tmp any more, for no file there could be given; its memory limit is 128 MB, with 10 MB measured at most.
  - Under way: the whole check of this head on x86_64. Then the outside readers, whom the coordinator starts. The image and the real Files come after.
- 2026-12-23T19:29Z The framework's half is ready for the outside readers: 625e180be, green on arm64 (gh-51416022071), together with the service's 77361eedd.
  - Core 321 of 321, the package's tests 134 passed and 1 skipped in each of three runs, @rouge-kit/fs 60 of 60, the launches 194 passed and 4 not judged (no namespaces there).
  - The 16 faults run on this head are caught, the new one for a name that is not there included. With those run on earlier heads that makes 53, each caught.
  - Not judged yet: FAT and exFAT, whose checks are in the kit workflow's volumes step, and the whole kit workflow on this head. On x86_64 this head ran only in the trial of both halves; the framework's own checks ran there one commit before.
- 2026-12-23T19:33Z - x86_64 passes on the service's head 77361eedd (gh-51418619034), all but the step with dead and slow disks: that container has no FUSE. That step has run on arm64 only.
  - The head waits for the outside readers now; nothing else is under way on the service's half.
- 2026-12-23T19:39Z - Read by the first outside reader; repairs are under way. The second reader is still at work.
- 2026-12-23T19:40Z Read by an outside reader, repairs under way in both halves.
- 2026-12-23T19:54Z The framework's half: read by two outside readers, the repairs are written (f7eadf24c). A hosted job compiles and checks them now; the check that each one fails without its repair comes after it.
- 2026-12-23T20:03Z - The second outside reader is done too. The service's repairs for both are written, each with a check; unit tests and all checks pass on arm64 at cc1a51595, also confined by the unit's lines.
  - The question to Files (`Alive`) now answers with a number instead of yes or no: the dialog is prepared, the person has it, or the choice is being handed over. Agreed between both halves, and on the page.
  - Under way: all deliberate breaks on this head. Then one trial with the framework's repaired half.
- 2026-12-23T20:09Z The framework's half compiled and its checks passed on Linux arm64 at f7eadf24c (hosted job gh-51424170083): core 332 of 332, files 60 of 60, the apps package 139 with 1 skipped, three times over, launches 194 passed and 4 not judged there.
  - The branch is at 23078596c now, one unused import less. On it run the faults put back one at a time (gh-51427114962, gh-51427137266, gh-51427157522) and the same checks on x86_64 (gh-51427175912).
- 2026-12-23T20:20Z The branch holds the joint tree now (c81658a1d), so it no longer trails main. Two places were settled by hand: the list of changes, and the volumes' check, which keeps both sides.
  - The new native functions are in the interface's list (shared.json).
  - Of the faults, 27 of the 29 in the second job were caught. One had not compiled, a fault of the fault. One was missed: nothing noticed when a mount on the way was asked whether it is a link. The code was right, the check has the case now.
  - Checks of the merged head and these two faults run next; the other faults and x86_64 of 23078596c still run.
- 2026-12-23T20:26Z The framework's half at 23078596c, before the merge, is checked on both architectures.
  - x86_64 (gh-51427175912): core 332 of 332, files 60 of 60, the apps package 139 with 1 skipped, three times over, launches 194 passed.
  - Faults: the package's 17 and the bus's 7 are all caught (gh-51427157522). Of the core's 58, 56 are settled; the last two run as gh-51430550633.
  - The merged head 0afdf5624 cannot be checked in full: the joint tree at c2c449a1d does not build by itself. The coordinator has the two places.
- 2026-12-23T20:30Z The coordinator has read both halves' repairs line by line against the 28 points of the two outside readings and accepts them. What is left before the landing: both on one tree with the new renderer pin, and the joint trial on arm64 and x86_64.
- 2026-12-23T20:31Z The framework's half is ready for the trial of both halves: 1171d6f14 on kit/t625-default-apps, merged with the joint tree at 57991db97.
  - Before the merge every check passed on both architectures, and all 82 faults put back one at a time were noticed.
  - The merged tree's own checks run as gh-51431133716.
- 2026-12-23T20:38Z - The service's half after both outside readers: the coordinator has read the changes and accepts them.
  - The full desktop workflow is green on abf151a0c (run 51430142667, all seven jobs; the portal's job: 88 and 231 checks). The same checks pass on x86_64, without the step for slow and dead disks, which needs a mount the container there does not allow (gh-51428496146).
  - 58 deliberate breaks, each seen to fail a check.
  - The branch now holds both halves: 0fd00d366, merged with the framework's 1171d6f14 on the joint tree. The trial of both together runs on arm64 (gh-51432776375) and x86_64 (gh-51432792145).
- 2026-12-23T20:47Z - Both halves together pass on arm64 (gh-51432776375) and x86_64 (gh-51432792145), on two kinds of file system each, at 0fd00d366 on kit/t935-file-dialogs. The head is with the coordinator for the next joint tree.
  - Not checked yet: the step for slow and dead disks on x86_64, the real Files, and the image. The last two are this task's third step.
- 2026-12-23T20:50Z The merged head of the framework's half is read: 1171d6f14 passes the core's 20 test programs (gh-51434296721), and the module, the package, files and launches (gh-51431133716), on arm64.
- 2026-12-23T20:52Z - Both halves are in the joint tree, by the coordinator.
  - Next: whether the portal's front end takes the dialogs when Files is there, as far as a Linux machine shows it: the two files we install, with the dialogs named in them; the real document portal; an app in a sandbox; a GTK app that asks by itself. So that only the image is left for the third step.
- 2026-12-23T21:07Z - The front end takes the dialogs when Files is there: tried by hand in a Linux machine with the image's version (1.22.1) and 1.22.2, the real document portal, both halves, an app in a sandbox and a GTK 4 app. The results are on the page, section 10 (9c70611e6).
  - The front end goes by its two files alone. So the dialogs are named there in the same image change as a Files that serves them, never before: otherwise apps get no dialog at all.
  - Left for the image: Flatpak's proxy and the permission ceiling, the service and Files within their units, and Qt, GTK 3 and Firefox. This waits for T659 and T341.
- 2026-12-23T21:09Z - Asked by the coordinator: what a person sees at Open and Save in an installed app on today's image, with no file dialogs offered. A hosted trial with a real Flatpak runs: one GTK 4, one GTK 3 and one Qt 6 app of the store, with the portal files of today, and the same apps with the dialogs named as the control (kit/t935-flatpak-trial, never to land).
- 2026-12-23T21:42Z What an installed app does today at Open and Save, tried with real Flatpak apps (hosted runs gh-51441243344 and gh-51442857978, arm64): Flatpak 1.18.6, front end 1.22.1, access to the home folder taken away.
  - With today's two files, FileChooser not named:
  - GTK 4 (Text Editor): nothing appears at Open or at Save. The portal answers that the interface does not exist; the app's log says nothing of it.
  - Qt 6 (KWrite): its own dialog, on the sandbox's empty home folder. Its log has one line, that the FileChooser version could not be read. A file saved there is gone once the app has ended.
  - GTK 3 (gedit): its own dialog, the same empty home, nothing in its log, and the saved file is gone in the same way.
  - GTK 3 through GtkFileChooserNative (a few lines of our own in gedit's sandbox, not a published app): nothing appears, and the program aborts on an assertion in GTK, by its source when it lets go of the dialog.
  - With FileChooser named and a stand-in for Files that chooses: Text Editor, KWrite and the GTK 3 lines open one.txt and are given Saved.txt in Documents; the two apps' words are in it.
  - gedit never asks the portal, also when the dialogs are named: its files are still lost then. Serving the dialogs does not repair such an app.
  - Not covered: our image (its patched Flatpak and its ceiling), our compositor, x86_64, and the real Files. The apps were ended with flatpak kill, not from their own menu.
- 2026-12-23T21:42Z Correction to the entry above: "the two apps' words are in it" says more than was seen.
  - Both apps saved under the same name, Saved.txt, and the file was read once, at the end: it holds the words typed.
  - For KWrite, the last to save, that is the proof. For Text Editor the proof is its own title, which became "Saved.txt (~/Documents)".
- 2026-12-23T21:44Z The trial with installed apps is in section 10 of the page: 0b7c78b0c on kit/t935-file-dialogs, Markdown only, with what it did not cover. It applies to kit/joint-e0 without conflict.
- 2026-12-23T21:44Z started: A choice that overtakes the reading of the app's entry is given read only: repair in the service
- 2026-12-23T21:48Z The red line in the tree's portal job (run 51443101524): a choice that Files answers within milliseconds can overtake the reading of the app's entry, and the file is then given to read only.
  - Looked for another cause and found none: later requests in the same step, for files of the same person, came back writable.
  - Repaired in the service, 05afcacc3 on kit/t935-entry (from kit/joint-e0): the choice waits for the entry, one second at most after its look. A save, or a file the person cannot write, waits for nothing.
  - New checks in the step disks: a reading held back for 0.3 s gives the file to write; a disk that never answers gives it after a second, to read only.
  - Not run yet: the hosted check and nine deliberate breaks are started.
- 2026-12-23T22:05Z The repair of a choice that overtakes the reading of the app's entry, checked (kit/t935-entry, head 8a24c513c):
  - The step disks was run in a Linux machine of ours, on arm64, since a hosted container has no FUSE: 32 lines pass with the repaired service, built by hosted run gh-51445963833.
  - Without the wait three of them fail, and the first gives what the red run gave: DONE, the right address, writable False. Nine deliberate breaks in all, each seen.
  - One break was not seen at first, by a mistake in my check: a request beside it read an entry too. Repaired in 8a24c513c, the check alone.
  - The rest in the hosted run: 40 unit tests, clippy, 88 and 204 checks; disks is the one step that could not run there.
  - Not reproduced by itself: the step gives, 240 times with the wait and 240 times without it, eight at a time on four processors, failed in neither (gh-51447670014). So the cause of the red line is by reading, by elimination and by holding the reading back, not by catching it again.
- 2026-12-23T22:14Z gedit after a clean exit and after a forced stop (asked by the apps coordinator): the first run, gh-51449369666, says nothing about it.
  - The Save dialog never closed: the typed name arrived, the Return key did nothing. So no file was saved.
  - My control file was found in one of six cases: gedit runs in several sandboxes, and the search went into the first one only.
  - Both are repaired in the trial, and it runs again.
- 2026-12-23T22:21Z gedit's own Save dialog, a clean exit, a forced stop and a new start (asked by the apps coordinator; hosted run gh-51450850037, arm64): the file is lost either way.
  - gedit 51.1, stock Flatpak 1.18.6, front end 1.22.1, no access to the home folder. A new file name and new bytes each time; three clean exits and three forced stops, one of each without the file dialogs named and two of each with them.
  - While it is open: the title shows the file's name, and the exact bytes are in the sandbox's home. Nothing is in the person's home folder.
  - Clean exit, by its own close button: it ended by itself with code 0, with no question and no warning.
  - After a clean exit and after a forced stop (flatpak kill, code 137): the bytes are nowhere in the home folder, the app's own folder in it included. In a new start of the app they are not there either.
  - gedit made no FileChooser request in any of the six. Only the name is left, in its list of recent files; its Open dialog shows an empty list all the same.
  - Controls: a file written into the app's own folder was found after each end, so the search works. A few lines of GTK 3 in the same sandbox that ask the portal were heard asking, and with the dialogs served their file is in Documents.
  - So Files cannot help gedit: the Save never reaches it.
  - Not covered: our image (T1071), its patched Flatpak and ceiling, x86_64, a logout or shutdown with the app open, and other ways to quit it.
  - The page says it too: a5aba1086 on kit/t935-entry, Markdown only.
- 2026-12-23T22:44Z checked: A design page in desktop/portal/docs, read by Apps, by the coordinator, then by both outside readers
- 2026-12-23T22:44Z checked: The backend's half, with a stand-in for Files: open one, open several, open a folder, save, save several; canceled, closed, and a Files that stalls or ends
- 2026-12-23T22:44Z checked: Both outside readers on the code before it merges
- 2026-12-23T22:44Z The service, the framework's half and the page are on main. Files does not serve the dialogs yet (T659), and the image does not offer them (T341). Read by both outside readers, page and code.
- 2026-12-25T08:26Z From the base system: the file that says which program answers a portal (rouge-portals.conf) becomes the image's own, with ours as the first for everything (T402).
  - So the file chooser is served as soon as rouge.portal names it, and its line in that file is no longer a step here.
  - It lands after outside readings, not before 26 December.
- 2026-12-26T00:37Z On main in 7f95b284d: the check of a bus that stands still no longer trips over the program's end; kit run 51867236382 and desktop run 51867239540, read job by job.
- 2026-12-26T01:31Z The file dialogs' check failed twice in one run (desktop 51875964419), in the case where Files quits with its dialog open.
  - The program did right: a Files that quits before it has said that its dialog is before the person is waited for.
  - The check's stand-in quit before that answer. It now waits for the answer, in three places (branch `kit/t935-quit-check`).
  - A job repeats the old and the new check side by side, also with the answer held back.
- 2026-12-26T01:48Z The second red line of the dialogs check is explained: repeated 72 times each (gh-51878545842), with the stand-in's answer made late on purpose.
  - The old check: the first line red in 72 of 72, the second ("and serves them") in 37 of 72. The repaired check: 72 clean rounds, 2,376 lines, none red.
  - So the second line only follows from the first; the dialogs themselves have no fault here. The repair is in the next build.
- 2026-12-26T02:18Z On main in 1b313a631: the dialogs check waits until the program has heard who shows the dialog, before its Files quits; kit run 51878237684 and desktop run 51878240395, read job by job.
- 2026-12-26T09:37Z answered: A. Yes, but could we offer both readonly and read-write dialogs? And maybe even provide a choice to the user within the dialog? (With the default being what the app requested). B. Yes for desktop showing a reason.
- 2026-12-26T09:38Z The coordinator, on the owner's answer: a picked folder may be read and saved into, but not the whole home folder; the person may choose reading only in the dialog, with what the app asked for as the default; the desktop says why when the dialog cannot open.
  - It refines D239, which had turned a box for reading only down; the record follows with the page.
  - Next: the page says what an app can ask for in one request, what passes between the service and Files, and who shows the notice until the desktop has notifications of its own (T1599). Then the service's half.
- 2026-12-26T09:38Z Started on the owner's answer: the page first (#10842), then the service's half
  - read in the front end's source (1.22.1 and its main branch): an app has no word for reading only in a request; the backend's answer does carry the right to write
- 2026-12-26T09:41Z The page has the owner's answer: section 13, 5a6454208 on kit/t935-access (Markdown only, nothing built)
  - an app has no word to ask for reading only, so the default comes from its entry, or for our own framework's apps from a word of ours that goes through the portal's extra menus
  - one key between the service and Files, both ways; no control for an app that only shows files, nor for one outside a sandbox
  - a folder given for reading only is held to it at every depth, and picking it again changes the right (read in the portal's source, not tried)
  - the notice: a line in the journal until the desktop's notifications exist (T1599)
  - with the kit coordinator for reading, before any code
- 2026-12-26T09:51Z Section 13 is read and accepted by the coordinator (#10852). The service's half is being written now, with the stand-in for Files
  - our own word through the extra menus is not in this version
  - the notice on the screen is a condition of this task: no image offers the dialogs before it, unless the owner says so
  - the two added sentences go to the owner with the control's round (T659)
  - to look at while building: an app's entry that is slow to read must not leave an editor without saving for no visible reason
- 2026-12-26T09:55Z Two faults found in section 13 while reading for the code, both told to the coordinator before anything is built
  - the person's Home is `~/user` in the account's folder (D25), and the page's rule for folders spoke of the account's folder alone: it would have let the whole of Home be picked, and the settings beside it. The rule now says what may be given (inside `~/user`, and mounted disks) and refuses the rest
  - reading only cannot hold an app that already reaches the person's folder, which today is every installed app. Proposed: no choice in the dialog for such an app, since nothing would keep it
- 2026-12-26T09:56Z reworded item 3 of 'Done when'; it was: With the real Files: a GTK app, a Qt app, Firefox and a sandboxed app open and save a file, on the image
- 2026-12-26T10:08Z The service's half of folders and of the choice between saving and reading only is built on the branch (430577d12, simpler since)
  - hosted run gh-51931954581: 17 steps with the stand-in for Files, the real front end among them, 70 unit tests and clippy, all green
  - the step with dead and slow disks runs in a Linux machine next, and 30 deliberate faults are on a hosted runner
  - the app's entry is read before Files is asked, 5 seconds at most; the journal names the app that then can only read
- 2026-12-26T10:20Z reworded item 3 of 'Done when'; it was:
  - With the real Files: a GTK app, a Qt app, Firefox and a sandboxed app open and save a file, on the image
  - Before an image offers the dialogs: the desktop says on the screen why one could not open, "Files is not responding" (the coordinator, 2026-12-26, on the owner's answer B)
- 2026-12-26T10:20Z The coordinator accepts the rule for folders and the rest of the four points (#10894)
  - an app that has the person's folder anyway gets no choice in the dialog; the service asks Flatpak, which was measured: 5 ms, some 10 MB, and it works under the lines of the service's unit
  - asked for in addition: an app that may only read the person's folder has the choice, and can save what it is given through the dialog
  - a folder that cannot be given is explained in the dialog, not shown as a dead button (for Files)
- 2026-12-26T10:25Z The checks are seen to fail, and the rights are tried with the real document portal
  - 24 deliberate faults on a hosted runner (gh-51932553008) and 6 with slow and dead disks in a Linux machine: each one is seen, the code as it is has none
  - document portal 1.22.2 and Flatpak 1.18.6, called as the front end calls them: a folder given for reading only is held to it at every depth, and picking again changes the right both ways
  - an app that has the person's folder gets the plain path even when the answer says reading only, so the dialog rightly offers it no choice; one that may only read there can save what it is given
  - the question to Flatpak is on the branch (1ecaae6a2), its own faults are running (gh-51934348798)
- 2026-12-26T10:43Z The service's half is whole on the branch (f2623194b), the full desktop run is going (51936230077)
  - hosted run gh-51935300158: 17 steps, 70 unit tests and clippy green; the step with slow and dead disks green in a Linux machine
  - one fault of my own found on the way by a check: the journal named only the first of two apps with the same trouble within ten seconds. Now each app is named, and a program that makes up a hundred ids gets a line or two
  - 39 deliberate faults in all, each one seen
- 2026-12-26T11:00Z The full desktop run 51936230077 on f2623194b is green (arm64): 288 checks of the dialogs, with folders, rights, dead disks and the real front end
  - the coordinator has accepted the service's half for the two outside readers, who start after 22:24Z today
  - until their findings come the branch does not move
- 2026-12-26T12:40Z blocked: waiting for the two outside readers of the service's half, whom the coordinator starts after 22:24Z on 2026-12-26
- 2026-12-26T14:34Z Both outside readers have the service's half (f2623194b) now. Their points come to the agent through the coordinator, after each is checked in the source.
- 2026-12-26T14:51Z unblocked
- 2026-12-26T14:51Z Both outside readers are done with the service's half; the coordinator has checked their points in the source
  - the repairs come as few commits on the same branch, each with a case that is seen red without it
  - first a few questions are answered from the sources and by a trial, then the code
- 2026-12-26T15:05Z The service's repairs after the outside reading are on the branch (2525cdc2b), checks running
  - a request beside another one, whose app's entry is still being read, now also goes to the next Files when one quits
  - a Files that has given its name away keeps its two seconds for what it has
  - Flatpak's answer counts only when it ends well, and a hanging one is ended after the five seconds, so the next app has its turn
  - a save asks whether the person can read the folder; an empty HOME counts as none
  - the page has three sentences more: errors behind Ending, the person's own entries, why the choice of rights holds in every folder
- 2026-12-26T15:31Z The repairs are whole at d334f0ff3; the full desktop run is started
  - 75 unit tests, all 19 steps of the dialogs' check and clippy green on a hosted runner (gh-51967562004), the step with dead disks green in a Linux machine
  - each repair has a case that fails without it: the program from before fails the new steps, and 24 deliberate faults are seen
  - one more order is covered: a Files that loses its name before it says that it quits no longer ends a request whose app's entry is still being read
  - not seen: anything on the image
- 2026-12-26T15:31Z A number corrected: the deliberate faults of this round are 22, not 24, each seen
- 2026-12-26T15:33Z The repairs after the outside readings are read by me in the source and accepted (kit/t935-access d334f0ff3); the hosted job 51967562004 is green, the full desktop run on that head is under way.
  - Next: main is merged in, then it goes into the twenty-ninth build.
- 2026-12-26T15:49Z The full desktop run is green on d334f0ff3 (51968523037, arm64): portal 485 checks, 306 of them the file dialogs'; no failure in any job
  - main is merged, head 48cd1d550; no file was changed by both
  - on the image one line now offers the dialogs, FileChooser in rouge.portal: the base system's rouge-portals.conf takes each portal from the first service that lists it. Page and README say so
  - running on the merged head: the portal's check, and the step with both halves
- 2026-12-26T15:55Z The merged head 48cd1d550 is read and taken into the twenty-ninth build. Its own changes are two sentences and the line on which file offers the dialogs.
- 2026-12-26T15:57Z The merged head 48cd1d550 is green (hosted job gh-51970649026, arm64): the portal's whole check, and both halves together with main's framework; it is with the coordinator for the joint tree
- 2026-12-26T15:57Z blocked: waiting for the coordinator to take the service's half (48cd1d550) into the joint tree; the last item then waits for the framework's half of folders and rights, the notice on the screen (T1599) and the dialog in Files (T659)
- 2026-12-26T16:56Z The service's half is on main in a577f74ed: what the person chose, for reading alone or for saving, reaches the app and nothing more does. Whole runs: desktop 51973559755, the portal's part 485 checks, no failure. The dialogs are still offered to nobody: that waits for the other half (T1718), for T1701, and for Files' own work.
- 2026-12-26T18:02Z Both of our halves are on main: the service with the rights in a sandbox (a577f74ed, the twenty-ninth build), and the framework's folders and choice of reading only (T1718, 9bbce30d8, the thirtieth).
  - What is left is the last item, on the image with the real Files. It needs the base system's part, the notice on the screen (T1599) and the dialog in Files (T659).
  - Nothing to do here until those are in.
- 2026-12-26T18:02Z blocked: the base system's part, the notice on the screen (T1599) and the dialog in Files (T659); then the last item, on the image
- 2026-12-28T08:43Z To try on that image, moved here from T1016 by the kit coordinator: canceled picture reads in Files' real sandbox. In the chooser, step quickly through large pictures with Quick Look open, then dismiss it.
  - Seen so far only in a Flatpak on hosted runners (T1016): afterwards no picture helper may be left running, and the file last chosen is the one drawn.
- 2026-12-30T11:20Z Agreed with OS for a choice with a read-only file among others: the others stay writable. The front end registers a refused file again for reading only (T2782, OS); our service then says writable when changes are allowed and at least one file can be written. Ours lands with or after T2782, never before.
- 2026-12-30T11:24Z Kit's half is written on kit/t935-own-rights (239236252e), with its checks and the refinement of D239. Not run yet; for Build 82, with or after OS's T2782.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-31T12:12Z The dialogs come to the TEST image with image 37 (T2950). Kit's half is complete on main; read again today. Left is the trial with the real Files on an image.
- 2026-12-31T17:49Z The file dialogs' check failed now and then on 'an app that has none open: its first all the same'. It was the check: it could take one app's late dialog for the next app's. Repaired in build 87.
  - Proven by forcing that order on a hosted runner (53011084271): the old check is red 20 times of 20, with the same words as the reds seen, the repaired one 0 of 20.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - The check that failed now and then is repaired in it. Left: the real Files with a GTK app, a Qt app, Firefox and a sandboxed app, on an image.
