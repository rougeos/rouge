---
id: T102
title: Quick Look: see a file at once from anywhere files are shown (D168)
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-17
updated: 2026-12-23T14:16Z
---

## Goal

For the desktop's vision, not for now.

The owner, 2026-12-17: "To add to the DE vision: quick look/preview equivalents." (D168).

This task is the Quick Look half: from a selected file anywhere the desktop shows files (the Files app, an open or save panel, the desktop, an attachment), one key shows the file at once in a light panel, without opening an app, and the same key or Escape dismisses it.

Open points are Q163:
- which key and where it works,
- which kinds of file are shown at launch and how an app adds a kind (the previewer runs on files the user has not opened, so it must be sandboxed),
- what the panel offers (paging, zoom, play, open with, share, markup),
- and how it is drawn so that it appears instantly.

Created by the OS coordinator from the owner's message; the kit coordinator owns it.

## Done when

- [ ] A design put to the owner: where it works, the kinds of file at launch, how previewers are added and confined
- [ ] Space on a file in Files shows it and dismisses it, for images, PDFs, text, audio and video

## Log

- 2026-12-17T23:27Z assigned: kit coordinator
- 2026-12-17T23:27Z Taken by the kit coordinator; queued for the vision, not started (the owner: for the DE vision, not for now).
  - It leans on the Files prototype and on a sandbox for previewers, neither of which is there yet.
- 2026-12-23T06:37Z assigned: t102-quick-look
- 2026-12-23T06:37Z Moved to the front of kit's plan. The owner, 2026-12-23, in T118: "Quick look is more important than preview by the way. Even though they will probably share some code."
  - Files is the first place to try it (T650, the apps side), in one round with the owner, in Files.
  - Who ships the panel is the owner's open choice in T651 (with Files, or in the desktop). Kit's part is the same in each case: the interface an app calls (show, update, dismiss), and what the framework lacks for such a panel.
  - First step: that interface as a one-page proposal, sent to the apps side before anything is built on it. PDF is left out of the first sample, on the OS side's advice (T640).
- 2026-12-23T06:37Z started
- 2026-12-23T06:38Z Stage 1 started: the interface proposal, on kit/t102-quick-look cut from main at 5b2fd15d2.
  - Read so far, from the code and not run: the Window element, the overlay prop, popups in a surface of their own (T535), the Files app, the table's keys, the compositor's focus on a new window.
  - An app has one window today, and a new window takes the keyboard when it is mapped: the two facts that decide what can carry the panel.
- 2026-12-23T06:42Z The proposal is written and pushed: kit/docs/proposals/quick-look.md on kit/t102-quick-look at de97ec8f8. Read from the code, nothing run.
  - The interface is a component, <QuickLook item onStep onOpen onClose>: rendered it shows, new props update it, removed it is dismissed. The caller owns the selection.
  - It holds for each of T651's answers, because its props are data and handlers. On macOS and in the canvas only the caller's own process can draw the panel.
  - A panel inside its window needs no new primitive. One that leaves its window needs a popup that takes no keyboard, a centered placement and T535's default.
  - By the code, Space is not claimed by a focused table: it reaches the window's commands, and a table's onKeyDown never sees it.
  - Waiting for the coordinator's word before any code.
- 2026-12-23T06:43Z Stage 1 is on main: kit/docs/proposals/quick-look.md, read whole and accepted by the coordinator.
  - A picture on the panel follows from what the app renders: shown while it is rendered, gone when it is removed, so a late picture has nowhere to go.
  - One correction: while a name is being typed to select a file, Space belongs to the name, not to Quick Look.
  - Stage 2 started: the panel in the app's own window, with sample pictures, for the round in Files (T650).
- 2026-12-23T06:43Z The apps coordinator accepts the interface as the first proposal for Files. Its precisions are in the page, at 0ed646954:
  - from A to B and back to A, the second A is a new request; a file replaced under the same name gets another id; a file opened after the panel has gone is closed.
  - The Files sample also binds Space as a command, so the key may work there; its table handler for Space is redundant by the code.
  - Still waiting for the kit coordinator's word before any code.
- 2026-12-23T06:43Z The coordinator accepted the proposal (it is on main) and gave the word for stage 2, in this order, one commit each:
  - a. <QuickLook> drawn in the caller's own window, its rules checked with a delayed picture, and a canvas entry with pictures made in code;
  - b. Space belongs to a type-select while one is running;
  - c. the repeat bit of the key event; if the renderer lacks it, only a note of what the patch would be.
  - Started with a.
- 2026-12-23T06:57Z Space on a focused table or list never reached the window's commands (the owner's report in T650).
  - The renderer keeps Space for pressing the focused control and drops it when that element has no press. Found by reading an older checkout of it.
  - The proposal said the opposite in its section 4; it is corrected with step a.
  - Step b done first, at 09c4def675: the list and the table take Space, give it to type-select while a name is typed, and hand it on to the window otherwise.
  - Type check and unit tests pass, and three of the four new tests fail before the change. A run with real keys on the remote machine follows.
- 2026-12-23T06:59Z Steps a and c are pushed: 6f18aafa76 (the panel in the caller's window, its commands, tests and canvas entries) and 8557e05072 (the repeat bit).
  - Step c needed no renderer patch: the renderer already says when a key repeats.
  - Side effect of c: a held chord such as Mod+Z now acts once, as commands.md documents.
  - Type check and unit tests pass. The Rust lines of c are not compiled yet; no real key was pressed and nothing was drawn yet.
  - Waiting on two remote runs for that, 20261223-065729-ee60 and 20261223-065904-a525, queued at places 5 and 7 of 7.
- 2026-12-23T07:02Z Up and Down in a list or table whose app holds the selection: fault found and fixed (16930b0a08)
  - The list's own cursor never followed the app's selection. With a preset row, the first Down went to the first row and the first Up to the last.
  - After a step made by a button, the arrows went on from the row pressed last.
  - Five new unit tests; the main ones failed before the fix. All 81 component tests and the type check pass.
  - Not checked yet: a real key. Two remote runs are waiting in the queue.
  - For T665: the entrance scale has one fixed start, 0.85; the motion page says 4%.
- 2026-12-23T07:07Z Check of all three steps started ahead of the queue, on the coordinator's word (branch head afe91910dc)
  - The owner's report is two faults of the picture element, T672: a source changed in place, and a new element with the same test id. The branch has the fix for the first.
  - The check now steps with Up and Down with the panel open, from a table and from a list, and reads what has the focus and the picture's color at each step.
  - A held key or chord acts at each repetition again, as before; only Quick Look's Space acts once a press.
  - Type check clean. 155 unit tests pass; one garbage-collection test failed in the full run and passed twice alone.
  - Not known yet: real keys, and the Rust lines of step c compiled.
- 2026-12-23T07:12Z First run with real keys (at afe91910dc): the arrows work with the panel open; 12 checks failed
  - Works: Space opens it, Up and Down move a row at a time from a table and a list, the focus stays there, each row's own picture is drawn.
  - Two faults of the panel: a press went through to the row under it, and a press on its controls took the keys from the list. Fixed at 30491d7a21 by a view property, isPalette; the fix has not run yet.
  - The other failures were the check's own (a press outside the window, the shortcut table, a table left scrolled), corrected.
  - The canvas entry that waits for its picture is blank, where the thumbnail should be: likely T672, not proved.
  - A new run is waiting in the queue.
- 2026-12-23T07:14Z The corrected check is restarted at the head of the queue, on the coordinator's word (at 30491d7a21)
  - The meaning of the new view property isPalette was sent to the coordinator for a ruling before it lands.
  - The picture fix of T672 is pushed and is merged here after this run.
- 2026-12-23T07:19Z All checks pass with real keys and a real pointer (at 30491d7a21, Linux): 26 for Quick Look, none failed in the tables
  - A press on the panel stops there; Space held shows it once; the list keeps the keys after every press; each row draws its own picture.
  - Not covered: macOS, and the Files app's own panel.
  - T672's picture fix is merged; a run that looks at the entry that waits for its picture, and at the image checks, is in the queue.
- 2026-12-23T07:20Z The view property is named isFloatingPanel, the coordinator's word; its meaning is accepted (at bf82458c82)
  - A run at this head is in the queue: it compiles it with T672's fix, and looks at the entry that waits for its picture.
  - Files integrates the panel once that run has passed.
- 2026-12-23T07:22Z The panel is not for a person's own files until the confined decoder of T675 is behind it; the docs say so
  - It decodes in the app's own process today.
  - T640's figure, 131 to 144 ms for a 24-megapixel JPEG at full size, is over the proposed 100 ms. The same file decoded to the panel's size is not measured yet.
- 2026-12-23T07:26Z The coordinator settled the bar and the next step
  - 100 ms holds for the first picture at the panel's own size at the display's scale, a 24-megapixel JPEG included. Full size may follow later and has no bar. If T675's figure misses it, the coordinator hears before anything is built around it.
  - The panel takes decoded pixels (T642) as a step of its own, after T642's step b lands.
- 2026-12-23T07:36Z Read the interface of the base's picture helper (T675): it fits the panel as it is, no change for callers
  - Asked for two timings: the start as an app's own thread pays it, and arrow keys held (25 starts a second, each ended by the next).
  - The call that Quick Look, Files' rows and Preview would share is not part of this task; suggested as a kit task of its own.
- 2026-12-23T07:37Z The coordinator's answers on the picture helper: a progressive JPEG and a large AVIF may come after 100 ms, with the thumbnail or the icon until then
  - The shared picture call is T681, this agent's, after T642's step b.
  - Corrected a misreading: the panel's picture area is 520 by 325 points, so 1040 by 650 pixels is its size at scale 2. The final size is the design round's (T650).
- 2026-12-23T07:44Z Run at 534e88374 read: all quick-look and images checks pass on Linux, one fault is open.
  - Pointer, focus, held Space and each row's pixels pass, from a table and from a list.
  - The canvas entry Waiting for the Picture is still blank: no thumbnail, and the window never goes idle.
  - T672's two fixes do not cover it, so the earlier explanation was wrong. The cause is not known yet.
  - A traced run of that entry, alone and after the others, is queued on the build machine.
- 2026-12-23T07:46Z Answered the Files agent on fit, the extra buttons, the close button and motion for the round (T650).
  - The look changes in the component itself; the interface stays as it is until the round is settled.
  - If the round drops the step and open buttons, onStep and onOpen have no caller: the kit coordinator decides then.
- 2026-12-23T08:00Z The blank thumbnail is on macOS too, seen by the Files agent with a matching module at 534e88374.
  - Drawn alone, the entry shows its thumbnail in 49 ms; after the entry that shows the same picture it stays blank and never goes idle.
  - So it is no painter's fault. It is the moment the last element showing a picture leaves and a new one asks for the same picture.
  - The count of the bytes in JavaScript was read and is correct. The traced run is to show what the native side is told.
  - To add with the fix: a check that dismisses the panel, shows the same item again and reads the pixels.
- 2026-12-23T08:03Z Checks written for the blank thumbnail: the same item dismissed and shown again at once, while its picture loads and after it is on screen.
  - Also a step between two items that have the same thumbnail. Each reads the color drawn.
  - They are committed locally and not pushed, since no push is wanted until the full runs are read.
  - They run as a patch on the pushed head: 20261223-080350-8bad, waiting for a slot.
- 2026-12-23T08:04Z The kit coordinator lifted the hold on pushes. The checks for a picture shown again are pushed at 8fdf6f192.
  - They have not run yet. The full run stays held until the blank thumbnail is explained.
- 2026-12-23T08:09Z An item now opens an OpenFile, a descriptor and close, as the kit coordinator ruled: 81fa46d25.
  - Node's FileHandle still fits, so no caller changes. The panel reads through the descriptor and closes the file once.
  - 119 component and command tests pass, the panel's on real files. Not run in a window yet.
- 2026-12-23T08:14Z The blank thumbnail is explained and fixed: 85c87962c. The fault was in the JavaScript side of the framework, and is on main too.
  - React reports a removed element twice when it rendered more than once, and each time its picture's bytes were given up.
  - So a second element with the same bytes lost them, and stayed empty at its next decode.
  - A new test of the reconciler fails before the fix and passes after; 159 tests pass.
  - Not seen on screen yet: a Linux run waits for a slot, 20261223-081425-f912. The waiting run without the fix was stopped.
- 2026-12-23T08:16Z The fix is confirmed on screen on macOS by the Files agent, with only the changed file taken from 85c87962c.
  - The waiting entry shows its thumbnail in 121 ms, where it was blank and never idle. A second dialog on the same picture shows it too.
  - The light pictures of both were looked at. The Linux run still waits for a slot.
  - The head for the full run is given to the kit coordinator, with the question of when to merge main.
- 2026-12-23T08:18Z Main is merged, with T672 in it, and pushed: 1f4d39503. It is the head for the full run, macOS included.
  - The type check and 159 tests pass on the merge. Its native code has not been compiled yet.
  - The fix for the shared picture goes to main ahead of the rest, by the kit coordinator. Nothing more is pushed until the run is read.
- 2026-12-23T08:19Z The kit coordinator started the full run on 1f4d39503, macOS included. The targeted Linux run was stopped, since it would show the same.
  - The fix for the shared picture runs ahead of the rest in a joint run and lands as its own commit.
  - Waiting for the coordinator to read the run. Nothing is pushed until then.
- 2026-12-23T08:44Z The full run on 1f4d39503 ended red on arm64. macOS and three of the behaviour jobs are green.
  - To explain: two of the new reopen checks, a canceled press that still activated, the tree of tables, a label off center in the canvas entry, and four entries' first frame.
  - Reading the logs now.
- 2026-12-23T08:46Z The red run is explained, but for one part. None of it is the panel or the framework.
  - The two reopen checks pressed End, which scrolls a list and selects nothing: the check was wrong and now steps with Down.
  - A stored tree lacked a readout added for the Space check. A label in the canvas entry stood beside the panel. Three entries did not say that their picture loads after the first frame.
  - The canceled press that activated looks like a runner that stood still for 0.7 s; 71 earlier runs pass. It is repeated nine times to see.
  - Pushed: fe73340d3. The four parts wait for a slot: 20261223-084622-178f.
- 2026-12-23T09:12Z Files T650 can be waiting for a folder refresh when the person steps to a different picture. Open High noon.jpg and rename another file alongside it during that open. Dismiss Quick Look before the refresh reaches Files.
  - Could the panel pass its existing AbortSignal into item.open so Files can stop waiting? A file that still arrives belongs to the panel to close as today. Files is testing a bounded retry with the current interface.
- 2026-12-23T09:16Z The four red parts: two green, two fixed, a second remote job is running
  - quick-look, assistive and first-frame pass on x86_64 at fe73340d3.
  - blur: a fault of the test session, not a runner stall as logged before. The input tool's own keyboard kept the focus after the quick-look part. The session's blur now removes it too.
  - snapshots: a sample file name tipped the centering check by 0.9 pt. The sample is renamed, the check is unchanged.
  - An item's open is now given a signal that fires when it is no longer shown, with two tests.
  - main is merged. Type check clean, 161 Node tests pass. The two fixes are not yet shown by a run: job 20261223-091611-cb91 at 880076193.
- 2026-12-23T09:51Z The panel takes decoded pixels (T642 is on main); committed in the work folder, not pushed yet
  - The thumbnail is a DecodedImage. The file's picture is pixels with the size of the file's own picture, or the file's bytes until T681.
  - Pixels replace the thumbnail in the frame that is given them. A new test shows it and fails without the change.
  - The canvas samples are drawn as pixels, when an entry is first shown.
  - Type check clean, 173 Node tests pass. Nothing native has run on it.
  - It is pushed once job 20261223-091611-cb91 has been read; the job was 6th in line.
- 2026-12-23T10:16Z Job 20261223-091611-cb91 read: blur is fixed, two reds left, both changed since
  - blur passes right after quick-look and held-typing, the order that broke it.
  - snapshots: the centering of one sample's row. The first rename did not help; the sample has another name now, and the next job prints every row's reading.
  - first-frame: the thumbnail was decoded after the first frame while it was a file's bytes. It is decoded pixels now; the next job runs the part three times.
  - Pushed at c2c317997, with the panel on decoded pixels. Short job 20261223-101615-b74a is in line.
- 2026-12-23T10:53Z Short job 20261223-101615-b74a at c2c317997 is green, and its pictures were looked at
  - quick-look and snapshots: 0 failures. first-frame: green three times of three.
  - The renamed sample's row reads the same as the rows around it: 0.24 to 0.27 pt at scale 1, 0.25 at scale 2.
  - The samples as decoded pixels are right in light and dark.
  - Not covered: arm64 and macOS at this head, the 100 ms bar, a file's picture through the confined decoder (T681).
  - Next: main is merged once T706 and T690 are on it, then the head goes to the coordinator for the full run.
- 2026-12-23T10:54Z Correction: the remote jobs ran on arm64, not on x86_64 as logged above
  - The build machine is arm64 only (kit/docs/remote.md). This holds for all the remote jobs of this task.
  - Not covered at c2c317997: x86_64 and macOS, which the full run checks.
  - Waiting for T690, T706 and T707 on main; then one merge, and the head goes to the coordinator.
- 2026-12-23T11:12Z The head for the full run is b68b1d7c6, on main with T690, T706 and T707
  - The open file is now the type of @rouge-kit/fs; the panel's own code that runs is unchanged since the green short job.
  - Type check clean, 174 Node tests pass, 21 need the native module. It merges and type-checks with the Files branch (T709).
  - Seen, not of this task: early-close.test.mjs under StrictMode (T569) fails at times on a loaded machine; told to the coordinator.
  - Not run on this head: anything native. The full run is the coordinator's to start.
- 2026-12-23T12:30Z The full run 51318282845 is green: 26 jobs, none failed.
  - The joined list and table selection (T763 with this task) was read: Space and type-select are whole, and T763's memory of the app's selection replaces the one written here.
  - On the joined code 270 Node tests pass and the type check is clean.
  - A fault found: with an app that answers late, a quick Down and Up leaves the app on the wrong row, and the next Down does nothing.
  - Reported to the coordinator and to T763's agent, with a suggested fix; nothing changed yet.
- 2026-12-23T12:58Z The owner's words on the motion (T650, 12:56Z) read, and the Files agent answered; nothing changed here.
  - By reading: the design branch still gives the panel a picture file's bytes, which are decoded only after the panel is mounted. Decoded pixels are drawn in the first frame.
  - Closing: the framework's exit classes draw a removed panel until its exit ends, so the interface can stay as it is.
  - Not checked anywhere yet: a picture in a leaving panel, and an exit on an overlay in a real window.
  - The landing of this task does not wait for the new round.
- 2026-12-23T12:59Z The coordinator's word on the new motion round (12:59Z), for after the owner says the motion is right:
  - This task writes the waiting rule and two checks in a real window: a picture inside a leaving panel, and a first frame that is never empty.
  - If the owner keeps a start smaller than 96%, this task adds the scale as a value of the panel, not as a new class.
  - The first frame shows the picture or its thumbnail. Waiting at most 200 ms and then showing the icon is a proposal to feel, not settled.
  - Until then nothing changes here.
- 2026-12-23T13:00Z The Files agent's trial of the motion was looked at, in two still pictures from the canvas: the picture stays whole in the panel, opening and leaving.
  - The preview runs an older framework, where the exit shrinks to 85%; on main it is 96%. The Files agent is asked to record both sizes with the owner's answer, so that what is approved is what lands.
  - Not shown yet: the exit on an overlay in a real window.
- 2026-12-23T13:12Z On main as e62ff6e85: the panel, the keys, the decoded pictures. Compared with the branch: the panel's files are the same.
  - Next is the panel on readPicture (T681, on main too). It needs the display's scale (T762), which is not on main yet.
  - The coordinator is asked whether it may start on T762's branch. Nothing is written until the answer.
- 2026-12-23T13:14Z The coordinator's yes (13:13Z): the panel on readPicture is started on kit/t102-panel-pictures, cut from main with T762's branch merged in.
  - Nothing of it lands before T762.
- 2026-12-23T13:19Z The panel reads its picture through readPicture: ef6775d8d on kit/t102-panel-pictures, with T762's branch in it.
  - Nothing is decoded in the app; the picture is asked for at the panel's size on its display, and released when its showing ends.
  - A file that changes while it is read is read once more; one that changes again is given up until its item has another id.
  - Twenty quick changes, with real programs in the helper's place: never two that go on, the last item shown, no file and no process left.
  - On the Mac: 270 Node tests pass, 32 native ones are skipped, the type checks of the framework and of Files are clean. Each new rule was taken out once, and a test failed.
  - On Linux: the window check and the pictures are started, not read yet.
- 2026-12-23T13:39Z The picture helper is on main (T675), in the TEST and dev images.
  - The coordinator is asked how the times from the key press to the picture are measured: a script written here, run by a coordinator on the x86_64 test machine.
  - The Linux window check of ef6775d8d still waits for a place on the build machine.
- 2026-12-23T13:49Z The coordinator's yes (13:48Z) to a measuring script for the key press to the picture: one command, a table, two minutes at most, run by the OS coordinator on the x86_64 test machine.
  - The OS coordinator is asked for the form of the bundle, the photos behind the 91 ms, and how keys may be pressed there.
  - Read: on Linux the framework's presented time is the compositor's confirmation of the frame, so the figure is to the screen.
- 2026-12-23T13:50Z The OS coordinator answered (13:49Z): one folder in a tar with a run.sh, run in the machine's own session as the development account, on the real screen.
  - They have the two 24-megapixel photos behind the 91 ms, and copy them in. The bundle brings its own x86_64 build of the framework's module.
  - The measuring app is written and type checks; it has not run. The script waits for how the keys may be pressed: the compositor takes keys only from the kernel on a real screen.
- 2026-12-23T13:53Z The measure of the time from key press to picture is written, not run yet (f590111f1)
  - Two scripts: one, as root, makes a keyboard and presses the keys; the other, as the person of the session, runs the app and prints the table
  - It ends by itself: 74 s of keys for two photos, 115 s at most
  - A trial with no screen is queued on the build machine, with a slower decoder in the helper's place: it proves the scripts and gives no figure
  - The run of the panel's window checks waits since 13:19Z, 7th in the line
- 2026-12-23T13:53Z The panel's starting and leaving sizes need no work of their own in the framework
  - T310 has classes for any size from 50 to 110 percent, on its branch (17994a2a5), not on main yet
  - They cover 75 and 85 percent, the sizes in the owner's round; used here once the owner says the motion is right
- 2026-12-23T13:54Z The measure's script for root is read whole and approved by the OS side at f590111f1; it is unchanged since
  - The table now leaves out every press after the app's window has lost the keyboard, and fails (3c0b397bf)
  - Checked with made-up times only: a whole run, a lost keyboard, a key astray, a missing picture. Its look at the compositor's windows has not run
  - The coordinator's plan: the panel joins the next joint run once 1223w is on main; main is merged here first
- 2026-12-23T14:16Z The panel on the picture helper passes on Linux arm64 (ef6775d8d, run 20261223-131904-f9bb)
  - Node tests of the panel and the helper's call: 62 of 62, three times; types clean; all window checks of Quick Look pass; every canvas snapshot was drawn with no failure
  - The seven pictures of the panel were looked at in light and dark, at scale 1: right
  - In these checks a stand-in gives the pictures; the real helper in a running app comes with the measure
