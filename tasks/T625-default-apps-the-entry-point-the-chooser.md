---
id: T625
title: Default apps: the entry point, the chooser, and the portal's chooser backend
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-31T00:54Z
---

## Goal

Build what kit/docs/proposals/default-apps.md designs: one entry point that opens a file or a link in the right app, the chooser (Open With), the writer of the person's choice, and the portal's chooser backend.

Why it moved up, read on the image by the OS coordinator on 2026-12-23: with no backend, a sandboxed app's request to open a link or a file in another app fails outright. So today a link pressed in any Flatpak (a browser, a mail app) opens nothing.

Also read that day: an installed Flatpak can make itself GIO's default for programs through its own MIME package. Our entry point is safe only if it counts the kinds an entry declares and never asks GIO which apps are registered; that is a rule with a check here.

## Choice

When you give an app a file, may the app also save changes to that file?

You give an app a file in two ways: you pick it in an Open dialog, or you open it from Files with a double click or Open With. This is about apps in a sandbox, which see none of your files until you do that.

- If the app may save, an editor works as you expect: you open a file, change it, save it. The cost: an app you only meant to show a file to could also change it.
- If it may only read, no app changes a file you only wanted it to look at. The cost: an editor cannot save over the file you opened. We expect existing editors to show an error there, or to offer Save As, since most were not written for this.

A file opened from Files can already be changed by the app today. The app format we use always gives both rights there, but we can give reading only.

What others do: the GTK dialog, common on Linux, lets the app save unless you tick "Open files read-only". On a Mac, each app declares whether it reads or also saves the files you pick.

My pick is the first, for both ways. You chose that file for that app, and the file history we plan would let you go back. An app that only shows files, such as Preview, would say so itself and then get reading only.

1. Yes, read and save, both ways; an app that says it only shows files gets reading only (my pick)
2. Yes, read and save, with a "read only" checkbox in the Open dialog, as the GTK one has
3. No, reading only, both ways: the app has to ask again to save

Lean: 1

## Answer

- 2026-12-23T13:53Z option 1: Yes, read and save, both ways; an app that says it only shows files gets reading only (my pick)

## Done when

- [x] Step 1, the entry point and its outcomes, as the proposal's steps say, with the check that an entry reaching a kind only through sub-class-of or an alias is neither offered nor opened
- [ ] Step 2, the chooser and the writer of the person's choice (the platform's tool, started with checked arguments)
- [ ] Step 3, the portal's chooser backend: its design, with its bus names and what it asks of the session, read by the OS coordinator and by both outside readers before it is built; then built, and a sandboxed test app opens a link and a file through it on the image
- [ ] The apps coordinator told at each step; Files calls the entry point

## Log

- 2026-12-23T06:24Z assigned: t625-default-apps
- 2026-12-23T06:29Z started
- 2026-12-23T06:36Z The refusing entry and the rule that derives its kinds are in the design, on kit/t625-default-apps at 7c75fb6d2 (documents only).
  - The entry is rouge-not-opened.desktop, a name with no dot, so that no installed app can ship one of the same name.
  - The rule gives 20 kinds over the public database at the image's version (its 351 aliases match the count read on the image). Everything below the three program kinds would have been 51, JSON and notebooks among them, so text kinds are left off.
  - Uncovered, and written there: scripts, ordinary kinds and links, which an installed app can still take in the platform library's readers when no app declares them. Four readings are asked of the base system.
  - Read in public sources and computed, not tried on the image.
- 2026-12-23T06:44Z The entry point's interface for apps is written, on kit/t625-default-apps at 3931151fc: kit/docs/proposals/open-file.md (a document only, no code).
  - Three calls: open in the default app, open with a named app once, list the apps for a file. A path is text or exact bytes, and each outcome has its own name.
  - It runs in the calling app, with no new dependency and no service. Starting an app by its command line is designed, not tried.
  - Five choices went to the kit coordinator: where the reader of desktop entries runs, the package's name, text files, names that are not text in our own apps, and the outside readers. Waiting for the word before writing code.
- 2026-12-23T06:54Z The kit coordinator read the interface (on main) and gave the word to build step 1: the shared reader first with its hostile cases, then the bus call, then the binding and the package. The two untried points are tried first, in one job on the build machine.
- 2026-12-23T07:00Z OS coordinator: the transient scope works in a real session on the lab PC: the held program moves to its own scope, outlives the caller's unit, and the scope is gone when it ends. Not tried yet: from Files' own unit, and with flatpak run
- 2026-12-23T07:02Z Read on the image by the OS coordinator: a program held before it runs, given a scope of its own by the user manager, moves out of its caller's unit and goes on after that unit is stopped. Nothing refused it, and the scope went when the program ended.
  - Not covered by that reading: Files' own unit as the caller, and a Flatpak, which is expected to make a scope of its own. Both are to be tried with the real code.
  - The other half, our bus client asking for the scope and the held start, is a trial that waits for a slot on the build machine (run 20261223-065836-4f06).
  - The apps coordinator asks for two checks more: a stale saved choice with no other app, and with one other. In step 2, a way to choose a new default even when the present one works.
- 2026-12-23T07:05Z The shared reader of desktop entries and default lists, and the rules for which app opens a file, are written in the core with their tests, hostile files included. Not compiled or run yet: they wait for the build machine, after the first trial.
  - Three choices made in the reader, for the coordinator to read: a command line with a file code inside quotes is refused, since a shell would read the file name as a command; an entry with no place for a file is not offered; an entry that needs a terminal is not offered yet.
- 2026-12-23T07:07Z For the file dialogs (step 2): the portal, at the version of the image, never gives up on a backend that does not answer. It does tell the asking app when the backend dies. Read in its source, not tried.
  - So a small forwarder of ours is needed for a Files that hangs. Its design comes after the open-file call.
- 2026-12-23T07:13Z The trial of starting an app by its Exec line has run on the build machine. Both untried points work.
  - Our bus client writes the scope request correctly: another program on the bus read it back as the user manager expects it.
  - The app is held in under 0.3 ms and runs about 1 ms after the request. It gets its exact argument bytes, none of our open files, and goes on after the caller ends.
  - Refused, or with no such program: nothing runs, and the reason comes back.
  - A real user manager could not run in the container. The base system's coordinator tried that half on the image earlier, with a held process.
  - Found by it: a system with the user manager's bus file but no manager running gives another error than expected. The app is now started without a scope there too.
- 2026-12-23T07:17Z Two cases found on the image by T576 are answered in one proposal, sent to the kit coordinator. Read in the sources and computed, not tried yet.
  - An app that declares only plain text loses 36 of 37 text kinds in GIO's readers. Proposal: keep the list, and ship one small MIME package that puts plain text first among those kinds' parents. Computed: all 37 then open in the editor, and nothing else changes.
  - One package can make pdf stop opening from sandboxed apps. Proposal: accept it and write it down. A shorter list does not help.
  - The code of step 1 is on the branch at ab8f59eae: the reader, the bus call, the start by an Exec line, the binding and the package. Its first compile and test run waits on the build machine.
- 2026-12-23T07:18Z The kit coordinator decided both cases of T576; they are written in default-apps.md.
  - The image gets a MIME package of ours that puts plain text first for 37 text kinds, if a trial with the real tools holds. The base system builds it.
  - One installed package can stop an ordinary kind from opening in sandboxed apps: a known limit, accepted, with a filter at install as later work.
  - The remote job was restarted at 10a6e97a6 with that trial added: it compiles the code, runs its tests, and asks GIO about all 1,038 kinds with and without our package.
  - The package has its README, and open-file.md says what is built.
- 2026-12-23T07:22Z While the job waits in the build machine's line, three faults found by rereading the code are fixed, on the branch at 9b404ba0c.
  - An entry whose program is the file itself is refused: a click could have run the file.
  - An argument of a command line has a bound of 128 KB.
  - A program that begins late is now told as "no answer", since it may still take the file.
  - The outside readers' prompt is prepared from the sources; it goes to the coordinator once the code compiles and its tests pass.
  - A draft of step 2 is written, kit/docs/proposals/file-dialogs.md: who answers the portal for Open, Save and Open With, and how a hung Files is told from a slow person. A trial with the real portal is written and waits for the machine.
- 2026-12-23T07:23Z Waiting on the build machine: the job that compiles step 1 and runs its tests was queued at 07:18Z and is fifth of ten in the line.
  - Nothing of step 1 has been compiled yet. The branch is at 51d651c70, two rounds of fixes ahead of the queued job, so a second job follows it.
  - The step 2 draft is in the index of kit/docs and says that nothing in it was tried.
- 2026-12-23T07:35Z Step 2, the file dialogs: the design has one rule for a request's life (it ends when Files has not listed it for 15 s; no limit on a person's choice), ids of the service's own, and a section on the dialog above the asking window (T664).
  - The trial with the real portal now holds the three cases the coordinators asked for: a cold start, a late confirmation, and one dialog of two closing. It has not run yet.
  - The full readings of T576 agree with default-apps.md; two causes there are now marked as found by reading.
- 2026-12-23T07:37Z Step 2: the design now says how the dialog holds the window that asked (T664), as the kit coordinator ruled; the owner sees it in the dialogs' design round.
  - The hold belongs to the request, so a hung Files frees the window after 15 s at most.
  - A window that its app closes gives its request up; a handle that only expires does not.
  - T576's trial of the text package holds with the real tools: 37 of 37 text kinds reach an editor, a program stays refused. Written in default-apps.md.
  - The trial with the real portal, and the compile of step 1, still wait for the build machine.
- 2026-12-23T07:39Z Step 2: the hold on the window that asked is rewritten to the kit coordinator's rule. It follows the dialog on the screen, with the standard protocols only (xdg-foreign, xdg-dialog); the compositor's library has both at our pin.
  - Two gaps found and marked open: the compositor's ping does not see an app whose JavaScript alone is stuck, and the compositor cannot tell what was typed since the request.
  - Step 1's compile job is second of nine in the build machine's line.
- 2026-12-23T07:41Z Step 1 is compiled and run for the first time (the build machine, on the commit before the last fixes): 11 of the 12 package tests pass, and all of the shared reader's, the hostile ones included.
  - The failing test found a real fault: a program started for a file had its two outputs closed, since Node marks them so. The first file such a program opened could have received what it prints. Fixed at 42b49418a.
  - Hostile files: a file at the size bound is read in under 4 ms, 8,192 entries in 24 ms, 500 ordinary entries in 2.3 ms.
  - The second reading of the text package's trial agrees with T576's: with an editor every text kind reaches it, a program stays refused; with none, all are refused.
  - A second job runs on the head, with the trial of the real portal.
- 2026-12-23T08:12Z Step 1 passes on Linux at 42b49418a: the shared reader's tests, the hostile ones included, and all 12 package tests, with real programs and a real session bus. The branch is at dc486652a.
  - The outside readers' prompt is with the coordinator, who starts them.
  - Not run yet: a real user manager, a real Flatpak, Files' own unit as the caller, x86_64, and the kit workflow.
  - The trial with the real portal gave no result: a fault in its stand-in for Files. It is corrected and waits in the build machine's line.
- 2026-12-23T08:19Z First outside reader of step 1: it declined the security part and gave one finding, that entries marked NoDisplay are offered in Open With.
  - By the Desktop Entry Specification that is right: the mark keeps an entry out of menus and is meant for entries that only open files. The note in the code says otherwise and will be corrected, with a test.
  - Nothing is changed until the second reader has answered.
- 2026-12-23T08:31Z Both outside readers have read step 1's code. The coordinator judged the second one's 15 findings against the code.
  - 13 are fixed in one round, each with a check that fails without it where one can be written.
  - 2 are written down as known limits.
  - The fixed parts go back to that reader before a landing.
- 2026-12-23T08:31Z The second outside reader of step 1 has answered, the security part included: 15 findings. The coordinator read each against the code: 13 to fix in one round, two written as known limits.
  - Fixing them now, each with a check that fails without it where one can be written.
- 2026-12-23T08:35Z The trial with a real portal has run and agrees with the file dialogs design
  - A hung Files ends a request within the bound when the service is between, and never when Files answers the portal itself.
  - One gap found and closed in the design: a Close that reaches Files before its dialog is up.
  - The owner's two questions are with the kit coordinator.
- 2026-12-23T08:36Z asked: When you pick a file in an Open dialog, may the app also save changes to that file? This is about apps in a sandbox: they see none of your files until you pick one. Our Files app will draw the Open dialog for all of them. - If the app may save, an editor works as you expect: you open a file, change it, save it. The cost: an app you only meant to show a file to could also change it. - If it may only read, no app changes a file you only wanted it to look at. The cost: an editor cannot save over the file you opened. We expect existing editors to show an error there, or to offer Save As, since most were not written for this. What others do: the GTK dialog, common on Linux, lets the app save unless you tick "Open files read-only". On a Mac, each app declares whether it reads or also saves the files you pick. My pick is the first. You chose that file for that app, and the file history we plan would let you go back. (1: Yes, the app may read and save the file you picked (my pick); 2: Yes, with a "read only" checkbox in the dialog, as the GTK one has; 3: No, reading only: the app has to ask again to save)
- 2026-12-23T08:36Z The coordinator decided the other question of the trial: the desktop's one portal service (T340) answers for Open and Save, as already agreed there, and Files draws the dialogs (D509). A hung Files then ends only the requests that wait on it.
- 2026-12-23T08:43Z The fix round of the second outside review is written and pushed, not yet compiled
  - All 13 fixes are in, with checks for those that can have one; the two known limits are in open-file.md.
  - Its one job (form, tests, module, package, and real desktop entries through the stricter reader) waits on the build machine.
- 2026-12-23T08:59Z Found while reading what landed for T657: a program started from Files would have inherited Files' own temporary folder, which is removed when Files stops
  - TMPDIR is now kept back, like the other folders a unit gives its app. It goes with the fixes of the job that is waiting.
- 2026-12-23T09:08Z The fix round compiles and its checks pass: all core and hostile tests, and the package's 17 with real programs and a real bus (arm64)
  - The stricter reader was run over 2,117 real desktop entries: of 449 that declare a kind, 7 are refused, none of them a loss for files.
  - A second job, on the head with the coordinator's three rulings (whose choice the default is, choices that cannot be read, the text kinds), waits on the build machine.
- 2026-12-23T09:33Z A file opened from Files in a sandboxed app can be changed by that app, tried by the OS coordinator (T701): the same question as for the Open dialog
  - The kit coordinator is asked to widen the owner's question to both before it is answered.
  - Written as a known limit in open-file.md; step 1 does not wait for it.
- 2026-12-23T09:33Z reworded: When you give an app a file, may the app also save changes to that file? You give an app a file in two ways: you pick it in an Open dialog, or you open it from Files with a double click or Open With. This is about apps in a sandbox, which see none of your files until you do that. - If the app may save, an editor works as you expect: you open a file, change it, save it. The cost: an app you only meant to show a file to could also change it. - If it may only read, no app changes a file you only wanted it to look at. The cost: an editor cannot save over the file you opened. We expect existing editors to show an error there, or to offer Save As, since most were not written for this. A file opened from Files can already be changed by the app today. The app format we use always gives both rights there, but we can give reading only. What others do: the GTK dialog, common on Linux, lets the app save unless you tick "Open files read-only". On a Mac, each app declares whether it reads or also saves the files you pick. My pick is the first, for both ways. You chose that file for that app, and the file history we plan would let you go back. An app that only shows files, such as Preview, would say so itself and then get reading only. (1: Yes, read and save, both ways; an app that says it only shows files gets reading only (my pick); 2: Yes, read and save, with a "read only" checkbox in the Open dialog, as the GTK one has; 3: No, reading only, both ways: the app has to ask again to save)
- 2026-12-23T10:09Z The checks of the fix round, second look, and main merged (branch at 49c6d908e).
  - The check for a process without its own input and output let its fix be taken out unseen: the native module took the two numbers first. It now loads the module before it closes them, and looks at where the program's output goes.
  - Six other checks had failed with the fixes taken out only because a failed check left its app for the next ones. Each now clears its own.
  - One limit found in the merge and written in open-file.md: a program that an app with a private /tmp starts would inherit that app's namespaces (T657). No app of the image has a private /tmp today.
  - One remote job queued on the merged head: 20261223-100913-59b4, twelfth in the line.
- 2026-12-23T10:46Z Remote job 20261223-100913-59b4 on the merged head read: 16 of 17 package tests pass, and each of the five fixes in the native module, taken out alone, is held by its check.
  - One check fails, the one made stricter today. A program started from a process that closed its own input and output has a pipe as its output, where /dev/null was expected. What holds that number is not known yet: an experiment is queued (20261223-104528-537e). The head is not sent until it is.
  - Two weaknesses of the tests were found and fixed (91332f66b): a failed one left its image entry for the next, and signals 32 and 33, the C library's own, are ignored in anything started by timeout.
  - The type check complains on the build machine about main's DecodedImage, read there under two paths. On the Mac the same head has no type error.
- 2026-12-23T11:15Z The pipe is found, and it was a real fault in the code, not in the check.
  - The first of the two forks was the ordinary one, which runs the handlers of every library in the new process. Node's event loop has one that makes a pipe there, with the first numbers that are free.
  - In a process that had closed its own output, the started program had that pipe as its output, read by nobody: it would have ended by a signal as it printed. An app that keeps its input and output open was never concerned.
  - Both forks are now the one that runs no handler. The same check now also holds the second reader's finding on the second fork, which had none.
- 2026-12-23T11:15Z The proof of the fix (8988c0ef7) waits: the build machine refuses new runs, 14 GB free where a run needs 15. It is asked again every 3 minutes for an hour at most; the coordinator is told.
- 2026-12-23T11:23Z The owner's choice of folders of its own for each app (T682, T756, T757) touches the entry point: an app opened from Files would inherit Files' data and cache folders.
  - Flatpak also works out some permissions from those variables: the opened app would get Files' private folder where the person's was meant. So the base sets them for Files only once this is handled here.
  - Written, not committed and not run: an opened app gets the session's own values, which the base gives beside the app's (HOST_XDG_DATA_HOME and the others). The person's list of defaults and entries are read from the session's folders too. The coordinator is asked whether it goes into this round.
  - The proof of 8988c0ef7 still waits for room on the build machine.
- 2026-12-23T11:30Z The change for an app's own folders is in this round, on the coordinator's word (#5181): 47c5fcae3, with a unit test and an end-to-end one. One remote job runs on that head: 20261223-112452-cc88.
  - The OS coordinator read on the image what a private /tmp does to a program started from Files: a sandboxed app starts with no permission at all. No app of the image gets a private /tmp until opened apps are started through the user manager, which open-file.md names as the next step.
- 2026-12-23T11:55Z The head for the second reader is sent to the coordinator: df2106785, main merged.
  - Run on arm64: the core's tests and all 18 package tests pass (20261223-114048-af9e). At 47c5fcae3 each fix in the native module, and the change for an app's own folders, was taken out alone: only its own check failed each time (20261223-112452-cc88).
  - In the merge the opener took main's rule for starting a unit again (T693): less and less often, not every 200 ms.
  - Not run: x86_64, the kit workflow, a real user manager, a real Flatpak, Files' own unit as the caller. Formatting is unchecked.
  - Next: main's T630 is merged while the reader reads.
- 2026-12-23T12:01Z main merged into the branch: the check of who holds an app's name now follows main's rule for sandboxed copies (T661).
  - Then the coordinator's four points: `notInHome` is a reason of its own; T661's NotACopy stays 'refused by the app', held by a check; the README says that 39 of 449 real entries have no place for a file; an entry whose shell would run the file's name (`sh -c %f`) is left out.
  - Next: one remote job, with the count of the shell forms over the real entries.
- 2026-12-23T12:18Z The second reader's answer is judged, point by point, and sent to the coordinator.
  - Eleven of its twelve faults are real and will be fixed; the twelfth (a descriptor's number) is safe today and is made explicit.
  - The largest: an app started by its command line becomes a service of the person's manager, no longer a process forked from the caller. That part goes to a reader again.
- 2026-12-23T12:24Z The coordinator agreed to both leans: a name that is not text answers nameNotCarried, and an opened app gets the service manager's own environment.
  - The fixes are written, each with a check where one can be written; the remote job runs them, and takes each fix out in turn.
  - The base's coordinator extends the limit on an app's processes to the new units before this lands.
- 2026-12-23T12:25Z Waiting for the build machine: the job on 9562e83b6 is tenth in its line (two run at once).
  - Nothing of this head has been compiled yet. The next reader's prompt is written meanwhile, and is made again from the head that passes.
- 2026-12-23T12:47Z Found, on the coordinator's rule about binaries left in a build slot: my mutation jobs left the last native module they built, with one fix taken out, in the slot (slot 2 from 10:42Z, slot 1 from 11:39Z, each until the next build there).
  - The script now deletes it. The job in the queue was sent before that and will leave one more: told to the coordinator.
- 2026-12-23T12:47Z Correction to the entry before: slot 1 held such a module from 10:05Z as well, until the next build there, and again from 11:39Z.
- 2026-12-23T12:49Z The coordinator started a kit run with x86_64 on 9562e83b6: run 51336124569. It is the first compile of this head; I read it myself. The job on the build machine stays for what only it shows: each fix taken out, and whether a real user manager and namespaces work there.
- 2026-12-23T13:11Z 9562e83b6 compiles on arm64 and macOS. Two checks were red, both faults of the checks or of a name; d643384a7 fixes them, not run yet.
  - The test of a manager that does not answer waited for a file left by the test before it.
  - The result "cancelled" is now "canceled": names a developer writes are in American spelling. The spelling check now reads this package, and each type to its end.
  - Fixes taken out one at a time: 15 of 16 caught; the last one has its assertion now.
  - Not proven yet: that a started app is in none of the caller's namespaces. The test is skipped on the build machine and on the hosted runner, which let no process make one, and neither has a real user manager. It has to be read on the image.
  - Waiting: a new run on d643384a7 (the coordinator's), and room on the build machine, which has 14 GB free and needs 15.
- 2026-12-23T13:14Z d643384a7: the coordinator started the kit run (both architectures and macOS) and the outside reader. My short job on the build machine is 20261223-131203-8e56.
  - Asked the OS coordinator for the reading of the namespaces on the image, with a script that needs none of our code. Nothing else waits for it.
- 2026-12-23T13:15Z OS coordinator: the namespace check ran on the lab PC with main's image: a program started through the person's service manager is in none of the caller's namespaces, does not see its /tmp, has its variable unset and its own TMPDIR, and leaves nothing behind. Files itself is read once T625 is in an image.
- 2026-12-23T13:15Z Read on the image by the OS coordinator (x86_64, main's image of 2026-12-23, in a person's session), with the script that asks the manager for exactly what our code asks:
  - The caller had PrivateTmp=yes and a mount and a user namespace of its own. The started program had the ordinary service's two, not the caller's.
  - It did not see the caller's /tmp and did not have the caller's variable. Its TMPDIR was the image's folder for that unit, its group app.slice/app-ns.check@1.service, and nothing was left behind.
  - It stands for one start of a shell. Files itself, with our code, is read once this is in an image.
- 2026-12-23T13:24Z The outside reader answered on d643384a7: 13 findings, and it confirms the way of starting against systemd's source. The coordinator ruled on each; there is no third reading, the coordinator reads the repairs.
  - To fix: what counts as not started, a path that is another file for the started app, a manager absent for a moment, waits without an end, names that are not text on every path, kinds resolved each by itself, a missing program of an entry that takes no file, --files=%F.
  - Small: Restart=no is sent, a failure report survives an interrupted send. In words only: what giving a request up promises.
  - Then main is taken in, and one hosted run with Files' f3e504532.
- 2026-12-23T13:28Z The outside reader's second look is in, 13 findings; the rulings are with the agent. The main one: a canceled start is not proof that the program never ran, so it is told as no answer.
- 2026-12-23T13:33Z The rulings on the reader's 13 findings are written, on top of main: 3a5e68807, pushed, not compiled or run yet. Job 20261223-133313-ddea is in line.
  - New for callers: a file in /tmp or /var/tmp is given to no app, refused with the reason temporaryFolder. An app can have a private folder under those names, and the same path is then another file.
  - A start is said to have failed only when the manager's answer proves it; else noAnswer.
  - Not held by any check: the ends of three waits and of one interrupted message, which need a process stopped between two system calls.
  - Waiting on the coordinator: its reading, and the hosted run with Files' branch.
- 2026-12-23T13:53Z answered: option 1 (Yes, read and save, both ways; an app that says it only shows files gets reading only (my pick))
- 2026-12-23T13:53Z The owner chose the desktop's shared portal service for the dialogs (T692, D521), told by the apps coordinator. It is what the design has (file-dialogs.md, section 2); the paragraph now says so, to be committed with the next test results.
  - Still not built: the portal's backend waits for the coordinator's word and for both outside readers of its design.
- 2026-12-23T13:54Z The owner's answer of 13:53Z is D239 on main: an app reads and saves the file it is given, through a dialog and from Files; an app that says it only shows files gets reading only.
  - What is built already gives both rights from Files, so nothing changes in what lands now.
  - How an app says that it only shows files is designed next: one word in its declaration, read by both ways.
- 2026-12-23T13:54Z The base system's coordinator confirmed the split for the dialogs' service: Kit owns the service, its routing and the parent window (T340, T664); the base system owns its place in the image and the image's tests (T341).
  - Step 1 waits on three things: the coordinator's reading of the repairs (3a5e68807), the joint hosted run, and the build machine, where the job is tenth in line.
- 2026-12-23T13:57Z The owner's ruling on saving (D239) is in the designs, with a proposed form for how an app says that it only shows files: `opensReadOnly` beside the kinds it opens, written into its desktop entry (open-file.md, 31164137e, documents only).
  - From Files, our code gives the document with the right to read alone; in an Open dialog, the portal's backend answers so. Both read the installed entry.
  - Sent to the coordinator for its word on the spelling and on apps that are not ours. Not built.
  - Found by reading the portal's source: when a sandboxed app has a file opened in another app, the asking app decides about writing. D239 does not name that way; it matters once OpenURI is served.
- 2026-12-23T13:58Z Answered the apps coordinator on T845, from the dialogs' design: each request has a cancellation, also during startup. Files registers a request before any async work and lists it from then on.
  - Proposed, for the coordinator: a request canceled before Files is up is never sent, and Kit gives Files an AbortSignal for each request. Neither is in the design yet.
- 2026-12-23T14:01Z The coordinator settled three things: the word `opensReadOnly`, also for apps that are not ours; a dialog request canceled before Files is up is never sent; Files gets one AbortSignal for each request.
  - They are in the designs (ea911088b, documents only), with a draft of the typed interface Files gets, sent to the coordinator and to Apps for T845. Its types compile by themselves; nothing of it is built.
- 2026-12-23T14:02Z The coordinator settled two points of the dialogs' interface: it lives in `@rouge-kit/apps`, and the extra menus an app may ask for inside a dialog are left out at first, answered with the values the app sent.
  - Waiting for Apps on two: whether the draft fits Files' module (T845), and whether the first version can save several files into one folder.
- 2026-12-23T14:03Z Apps confirmed that the dialogs' interface fits Files' module (T845). Added to the design: a request that Files cannot draw yet fails and is never answered in part, at first the save of several files into one folder. Documents only; nothing of the dialogs is built.
- 2026-12-23T14:06Z The coordinator read and accepted 3a5e68807; in the joint run it compiled, and all of mine passed but two tests that had not followed the change.
  - Found a fault of mine in the older run (51340931841, unit-pictures on x86_64): with more than four files opened at the same moment, a healthy one can be answered as unreadable. The cap on reads stuck on a dead disk also counts healthy ones in progress. Being fixed; told the coordinator before the joint run decides.
- 2026-12-23T14:09Z The fix is pushed (85f827ec8): files opened at one moment wait their turn to be read, and one is refused at once only when all four places are held by reads that do not answer. New tests: sixteen files at one moment on two processors, 64 looks, eight files to one app.
  - The hosted run 51352112081, with x86_64, is on it, started at the coordinator's word. Opening several files in one call is T850, next after this step.
- 2026-12-23T14:33Z The build machine's job on 3a5e68807 has ended: each of the sixteen repairs, taken out by itself, was caught by its test. The two tests that failed there are the ones the coordinator has since repaired.
  - The real app entries come out as before: of 449 that declare a kind, 403 take a file, 39 have no place for one and 7 are refused.
  - A short job repeats two of the sixteen and adds six for the latest fix. The machine refuses it for now: 14 GB free, 15 needed.
- 2026-12-23T14:35Z The short job (two faults to repeat, six new) was refused by the build machine: 14 GB free, 15 needed. It waits for the coordinator's word; it may follow the landing.
- 2026-12-23T14:51Z On it again after the night's restart. The short job is accepted by the build machine.
  - Both hosted runs that hold the latest fix (85f827ec8) are still in the arm64 unit part after more than 25 minutes, where 13 are usual, and x86_64 has not begun in either. Taken for a hang in what that commit adds until shown otherwise; the coordinator is told not to land it as it is.
- 2026-12-23T14:52Z The short job was taken back before it began: it had no time limit and could have held a slot. One with a limit on every step takes its place, to show which test hangs.
- 2026-12-23T14:57Z The hang is found: a fault of ours, not only of the test.
  - A process forked while another thread is forking has a lock of the C library's held for ever (glibc 2.41 and later), and waited for it before it could begin. Twelve of sixteen programs started at one moment did not start. It is met only where there is no user manager, so in test containers and not on the image.
  - Repaired at 37e4510ab, with a second one from the same log: a user manager that ends just before it is asked is waited for, where the answer was that the start failed.
  - Every test of the file has a limit now. Hosted run 51362248199 and a job on the build machine are to show it; neither has a result yet.
- 2026-12-23T14:59Z Head 0a65f4799: one more fault, of the tests this time. A stand-in for the user manager that a test had ended was at times still on the bus when the next test called it absent (read by the apps coordinator in run 51351437019, x86_64). The tests now wait until it is gone.
  - Hosted run 51362524548, with x86_64, and a job on the build machine replace the two sent a few minutes before.
- 2026-12-23T15:26Z Head 0a65f4799 passed every arm64 part and macOS in hosted run 51362524548. Of this step's tests 26 passed and one was skipped (namespaces, which the hosted machine does not allow); the one that hung took 0.12 s.
  - Still open: x86_64 in the same run, and the build machine's job that runs the tests three times and takes each repair out again.
- 2026-12-23T15:37Z T625, build machine at 0a65f4799 (arm64): the module built, the package's tests passed three times over (27, 1 skipped: no namespaces there), and all ten faults put back one by one made their own test fail, tonight's two among them (glibc's `signal` in the child; a manager that is gone for a moment). Hosted run 51362524548: arm64 and macOS green, unit-pictures read; x86_64 built and its six parts are going since 15:29Z. I read them when they end and tell you. The commit to land stays 0a65f4799.
- 2026-12-23T15:49Z T625: x86_64 is read, and run 51362524548 at 0a65f4799 is green whole, both architectures and macOS. The package's tests on x86_64: 27, 26 passed, 0 failed, 1 skipped (namespaces, not allowed on that machine); the sixteen files took 0.17 s, and the test of a manager that is gone for a moment passed. No FAIL in any x86_64 part. The UNJUDGED lines there are not of this step: two in conformance on a slow runner (canvas.switch, scroll-bar.holds-after-glide), the rest are components' checks that need the compositor, which that part does not have.
  - Please land the commit 0a65f4799, not the branch by name: I have now pushed T850 on top of it (e71c005ff), which brings T714's branch and main in.
- 2026-12-23T17:29Z This task's own work landed on main (1ce391b4a). What is left waits for a word, and the work since then is on other tasks.
  - T850 and T773: with the coordinator, for the joint tree, at 4347faa88.
  - T646: with both outside readers, at 9b06f13fd.
  - The dialogs: T935 has the design page and the service's half. The framework's half is this agent's to build, once the page is accepted.
  - The portal's app chooser is not started: it waits for the coordinator's word.
- 2026-12-23T19:10Z No work left here: the default apps are on main. The same agent is on T935 (dialogs for other apps), where the log goes on.
- 2026-12-23T20:50Z The entry point is on main; the work since went into the tasks that use it, and is ready for the coordinator:
  - the dialogs for other apps (T935, the framework's half) and the apps for a kind with no file (T999, for Settings).
  - Not started, each waiting for a word: saving a choice, and the portal's chooser backend.
- 2026-12-23T20:50Z checked: Step 1, the entry point and its outcomes, as the proposal's steps say, with the check that an entry reaching a kind only through sub-class-of or an alias is neither offered nor opened
- 2026-12-23T20:55Z Step 2 begun, the part that needs no word of the owner's: saving the person's choice of app for a kind, by the platform's own command.
  - The chooser's window is a visual change: it waits for a design round with the owner.
  - Read in the platform's source before writing it: the command follows a list that is a link from the folder it runs in, so it has to run in the list's own folder; and it starts from an empty list when it finds groups in it but none it knows.
- 2026-12-23T20:59Z Written on kit/t625-save-choice (6a43907ff): saveDefaultApp(kind, appId) in @rouge-kit/apps, for Settings and an Always Open With.
  - The platform's command writes the list. The choice counts as saved once it is read back.
  - The list is read first by the command's own rules: one that it would empty is left as it is, and the answer says so.
  - The browser is saved for https and http together.
  - A hosted check of that head is under way, with the real command.
- 2026-12-23T21:11Z Saving a chosen app, first hosted check (gh-51436823489, arm64, 6a43907ff):
  - The package passes three times (137 tests, 1 skipped as before), with the real command, and so do the types.
  - The core's tests did not compile: a fault in one new test, repaired in cc1c91cfb.
  - The core's tests and 22 faults run now on x86_64 (gh-51439060875).
- 2026-12-23T21:20Z Saving a chosen app at cc1c91cfb: the core's tests pass on x86_64, and 22 faults put in it are all caught (gh-51439060875).
  - The real command was given 1,832 lists, each a byte or a line away from a good one: 529 of them lose a choice to it, and we call none of those whole.
  - The lock for two programs at once is T1051, on the same branch.
- 2026-12-23T21:45Z The writer is ready to land with T1051: ff68bb620 on kit/t625-save-choice.
  - Left of step 2: the chooser, whose window needs a design round with the owner.
- 2026-12-23T21:45Z The writer (ff68bb620) is in the joint tree. Two things follow:
  - For OS, with the first image that has it: save two choices in a row, from Settings or a test. The second one must not answer that it timed out. The lock goes only when the platform's command and all that it started have ended.
  - The chooser's design round begins: its window over fake data on a branch, nothing opened tonight, pictures for the coordinator first, then the question to the owner.
- 2026-12-23T21:49Z The chooser's design round, reading done: T644 (Files) already has this window in front of the owner, with radio buttons, and waits for an answer.
  - The round here takes its words and its settled rules and adds what it lacks: icons, many apps, the other apps after the suggested ones, the two answers beside each other, no app with the way to the Store. Asked both coordinators which task puts the question.
  - Also found: "all apps" cannot open anything today. An app is given a file only if it says that it opens the kind; an exception for an app picked by hand is the owner's to give.
- 2026-12-23T21:52Z The chooser's prototype is on kit/t625-chooser (c5b25354c): seven entries under Prototypes/Open With, types checked. Pictures are being made in a hosted job; nothing is opened on the Mac.
  - The apps' coordinator agrees to one design and one question, and proposes T644's thread for it, with this branch as its next preview.
- 2026-12-23T21:59Z First pictures looked at, light and dark: the list with icons, the suggested apps before the others, long names cut at their end, the window over Files, and the two answers one under the other.
  - Seen to be weak: in Files' smallest window (680 by 360) the list scrolls inside the dialog's own scrolling part, and "Always" is below the edge. A list in a dialog should take the height that is left; the library cannot do that yet.
  - c69768828 adds T644's six situations and a page to try them. Its pictures are being made.
- 2026-12-23T22:03Z The chooser's round is drawn: kit/t625-chooser at f50c59388, seven entries, pictures in light and dark looked at. Sent to both coordinators with a draft for T644's thread; nothing is posted or opened.
  - Lean: the list with icons over the radio buttons, and one new question for the owner: may a file be opened once in an app that does not say it opens the kind.
  - Not tried: any press or key, since only pictures were made.
  - If the list is chosen, the library needs three things first: a list with app icons and headings, a list that takes the height left in a dialog, and a dialog with one button.
- 2026-12-23T22:12Z The coordinators' points are in (kit/t625-chooser-preview, 113948fd6): the chooser alone on main, so a preview needs no build. A file is "sent to" an app, which may still decline it; after a save that failed, Settings shows the default; the two designs compared are named without a preference; the list gives way in a low window, so "Always" stays in view.
  - Being tried now with a real pointer and keyboard in a hosted job, at the usual size and at 680 by 360: presses, arrows, typing a name, a double press, Return, Escape, and "Always" on an app under Other Apps.
- 2026-12-23T22:22Z The chooser's design round is ready for its preview: branch kit/t625-chooser-preview, head c41184fb4 (from main, the prototype alone).
  - Hosted run gh-51451603249, green: 8 of 8 entries drawn in light and dark, the 19 structure and style checks, and 45 checks with a real pointer and keyboard.
  - Tried at the usual size and at 680 by 360: a press, Up, Down and typing a name choose; a double press and Return open; Escape cancels; "Always" goes off with another app and cannot be set under Other Apps.
  - The trial found one fault, repaired: a press on the row already chosen took "Always" away, because a template row keeps the handler of the first render.
  - A double press on another row opens once, whatever was ticked before.
  - Next: apps-coordinator sets the preview and posts on T644's thread, where the owner's answer is read.
- 2026-12-23T22:23Z The chooser is before the owner: iteration 4 in T644's thread, posted by apps-coordinator (kit/t625-chooser-preview, c41184fb4, eight entries). That thread is the one place for the answer; it is not approved yet.
  - The branch and its worktree stay as they are for the round. No code for the chooser, or for opening in an app that does not say it opens the type, before the owner's answer.
- 2026-12-23T22:29Z kit/docs/lists.md now says that a template row's handlers keep the first render's values, the fault the chooser's trial found: ac116aa38 on kit/t625-lists-doc, from kit/joint-e3, sent to the coordinator.
- 2026-12-23T22:44Z Step 2's writer is on main in 9ebf4be07. The chooser's look is with the owner in T644's thread.
- 2026-12-23T23:32Z The two questions about the image are answered by the OS coordinator, read on the test PC's image of 2026-12-23, and the code fits both without a change.
  - The names of kinds of file are there with their translations (59 languages for a PDF).
  - An installed app's entry is a link of the form the bound on one app's entries goes by.
  - Not tried: Settings or Files showing them on the image itself.
- 2026-12-24T01:12Z blocked: the owner's answer on the chooser's look, in T644's thread (iteration 4); the portal's chooser backend waits for the kit coordinator's word. Nothing else of T625 is open
- 2026-12-24T01:22Z On the lab PC (image 1.20261223.4324, desktop 829a6291): Files selects a web page's file, and Open does nothing. That version of Files does not have the opening of files in it yet. Tried again after the next pin.
- 2026-12-24T09:46Z On the test PC (image 1.20261224.4875, the seventh desktop build): a file selected in Files does not open with Control-O. The controller for it (useOpenSelection) is in the app, on main too, but the window does not use it yet. Tried again once it does.
- 2026-12-29T04:55Z unblocked
- 2026-12-29T04:55Z assigned: t625-links
- 2026-12-29T04:55Z Moved up: no sandboxed app can open a web link, seen with a real app on the test PC (T2055). The desktop's half is built now without the chooser's window: a web link goes to the default browser, only right after a press in that app (D255).
  - It is switched on only together with the base's change to the front program, so that the rule holds from the first day.
  - The chooser's look (T644) stays open for files.
- 2026-12-29T04:55Z Decided by the lead coordinator on 2026-12-28 (sent as #18195): the way back from a sign-in is open to browsers alone.
  - After a press, a browser may open an installed app's own kind of link. The first time for each app the computer asks: Open the app?
  - Other sandboxed apps are refused such links until that is decided by itself. It is the piece after web links.
- 2026-12-29T04:57Z started
- 2026-12-29T04:57Z Web links through the portal (step 3, links alone): design is a chooser module in rouge-portal that asks the compositor, by a small protocol of ours, whether the app had a press; started on kit/t625-links
- 2026-12-29T05:02Z Code written at bf65d7215d: AppChooser in rouge-portal, rouge_press_v1 in the compositor; first compile and unit tests run as hosted job gh-52453259862
- 2026-12-29T05:06Z Portal compiles, unit tests and clippy pass (gh-52453259862); compositor build needs runner libraries, so a temporary job on the branch (desktop run 52453814320, both processors) does compositor build and steps, the portal suite, the whole way and the faults
- 2026-12-29T05:27Z Web links: the first whole trial found an unused import that stops the compositor's build and a check that assumes a computer with no browser; both are repaired (32e81c590f) and the trial runs again on both processors (run 52456559427).
- 2026-12-29T05:38Z Both outside readings have started, over the desktop's half and the base's half together.
- 2026-12-29T05:43Z Both outside readings received, judged. One repair round on the desktop's half; the base's half stands.
- 2026-12-29T05:47Z Web links: both outside readings received, judged; the repairs are on kit/t625-links (25f6c203e5), and the branch's trial runs on both processors (run 52459068454).
- 2026-12-29T06:32Z Web links: the branch's own half is done on kit/t625-links (head b7d5b3fa48); the desktop run 52462369237 is green on both processors. Not on main: the portal does not name the interface until the base system's change to the front end.
- 2026-12-29T06:36Z Our half is joined into kit/joint-70: a press on a web link in a sandboxed app opens the person's browser. Whole desktop run green on both processors (52462369237). The base's half, the portal's line and the front end's patch, comes with the image.
- 2026-12-29T06:36Z assigned: kit-coordinator
- 2026-12-31T00:54Z For step 2, what Files needs of the call (the apps coordinator, 2026-12-31): the opening and the saving of the default end as two separate outcomes, so that a file that opened is not told as failed because the choice could not be kept.
  - The dialog is T2658's, and Files draws none of its own.
