---
id: T681
title: Pictures: one call to the picture helper for every app
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-28T01:38Z
---

## Goal

One call for every app that shows a picture it did not make: Quick Look, Files' rows, Preview.

It starts the base's picture helper (T675) with an open file and gives back pixels the framework can draw, or a typed error. No app starts the helper by itself.

Asked by the apps side on 2026-12-23, after both sides read the helper's proposed interface.

## Done when

- [x] The call takes an open file, a size in display pixels, fit or fill, and a page; it can be canceled; it gives a DecodedImage with the original size, the number of pages and the kind, or one of the helper's error words
- [x] What the helper sends is checked before it is believed: one short line, whole sizes no larger than asked, exactly that many bytes
- [ ] A picture being looked at does not wait behind thumbnails; canceled helpers do not pile up while an arrow key is held (measured)
- [x] An app in a sandbox of its own: how it reaches the helper is settled with the OS coordinator, or written as a limit
- [x] On main, with its entry in changes.md; the apps coordinator told

## Log

- 2026-12-23T07:38Z Two requirements from Files' thumbnail queue (T524), taken for the call's interface
  - A canceled call settles only when its helper has gone: the queue holds one of its two slots until then. The picture being looked at does not wait behind thumbnails.
  - The call never closes the caller's open file: Files compares the file's metadata before and after the decode. Quick Look closes its own file itself.
- 2026-12-23T07:53Z Asked by the Preview side, to go in the proposal: the caller names the kinds it accepts.
  - The picture helper has it since e2da60c9a: another kind is unsupported, judged from the first bytes, before a decoder starts.
  - So a PDF named .jpg never starts the PDF decoder for a thumbnail.
  - The proposal will have the caller state it each time: a listing names its kinds, a viewer says it takes all.
  - The number of requests at once stays with the app.
- 2026-12-23T07:56Z The OS side measured the picture helper on the lab machine (T675), a 24-megapixel JPEG to its last byte.
  - 84 ms at 975 x 650 pixels, 96 ms at 1950 x 1300, 226 ms for a progressive one, 100 ms from inside a Flatpak.
  - For the proposal: a request says whether it is background work, and the pixels are read on a native thread.
  - Reading them through Node's pipe holds the JavaScript thread for 4 to 7 ms.
  - The 100 ms bar is not shown to be met: it runs from key press to picture on screen, and the panel's own share is not measured.
- 2026-12-23T07:57Z Ruled by the kit coordinator: T681 starts with Node's own pipe, no native thread in the proposal.
  - An app's JavaScript runs in a worker, so the 4 to 7 ms of reading delay no frame. This corrects my entry before this one.
  - The pipe is measured on a list of thumbnails before a native thread is proposed.
  - Every thumbnail is a background request; the opened picture never is.
- 2026-12-23T08:01Z Asked by the apps side, to go in the proposal: a request for the facts alone (the picture's own size and page count), with no pixels.
  - Preview wants it when it opens a document, to size its window before the picture is ready.
  - Quick Look stays at one call: the facts come with its picture.
- 2026-12-23T08:08Z Proposed for the open file that Quick Look and T681 take: a small type with the descriptor and close, which Node's FileHandle already satisfies.
  - A file opened by native code (T690) then fits, with no path opened again. As far as known, Node has no public way to make a FileHandle from a descriptor.
  - T681 never closes the file; whoever opened it does, once the call has settled. Quick Look closes what its caller's open gave it.
  - Waiting for the kit coordinator's word on the type.
- 2026-12-23T08:41Z Asked by the apps side: what if a file is changed in place while it is decoded, before the folder's watch has said so.
  - Proposed: T681 does not recheck, since only its caller knows what the picture is for.
  - Quick Look compares the open file before and after the decode, and decodes once more if it changed. It comes with the step that puts T681 behind the panel.
  - A thumbnail store rechecks before it keeps a picture. Another file under the same name is told by a new id, from the app.
  - Waiting for the kit coordinator's word.
- 2026-12-23T08:41Z The Preview side proposed that a caller of Quick Look can say, after the decode, whether the file is still the current one.
  - Answered against it: the panel could only wait for a new id, which the app can give at once with the same knowledge, and the look at the folder would cost time before each picture.
  - The kit coordinator decides.
- 2026-12-23T08:42Z The Preview side improved the proposal for a file that changes while Quick Look decodes it, and it is taken.
  - At most two decodes. If the file changed during both, the panel shows the icon and says the file is still changing, until the next id.
  - So nothing half-written is drawn. The words are for the design round. Waiting for the kit coordinator's word.
- 2026-12-23T08:42Z Ruled by the kit coordinator: T681 rechecks nothing. Quick Look compares the open file around the decode and decodes once more if it changed, with no new prop.
  - A caller does not recheck inside the panel: it gives a new id when dev, ino, size, mtimeNs or ctimeNs changes. A store rechecks before it keeps a picture.
  - A folder without watch events shows what was read until it is opened again: accepted, to be said in the component's doc.
  - Asked: whether a file that changed during the second decode too shows its result, as ruled, or the icon, as the apps side and the author agreed since.
- 2026-12-23T08:42Z Ruled: a file that changed during both decodes shows the icon and the ordinary line for a file that cannot be shown, until a new id.
  - Words of its own for it are for the design round. T681 gets a check that a second decode from the same open file works.
- 2026-12-23T10:09Z The call's shape is agreed as a draft between the kit coordinator and the author, so that Preview can start (T710)
  - readPicture(request) answers a picture with its original size, page, pages and format, or one word for why there is none.
  - Changed from the first draft: the file is an OpenFile and not a number; formats is one word in the request and the answer; isBackground is required; no bound on calls at once inside.
  - failed also covers a sandbox that could not be made and an answer that does not check out; the call logs which.
  - Once the signal has fired the answer is canceled, after the helper has ended.
  - Open: whether a question for the facts alone is wanted (left out for now), and the package it lives in.
  - No code yet. The written interface comes after T102's full run.
- 2026-12-23T10:09Z Correction to the entry before: the shape is the author's answer to the kit coordinator's draft. The coordinator has not ruled on the changes yet.
  - The apps side uses it provisionally (T710).
  - Calls at once stay each app's own count: two for Preview; for Files two thumbnails beside the picture looked at, fewer on a machine with 4 processors.
- 2026-12-23T10:09Z Ruled by the kit coordinator: calls at once are a budget by purpose, for each process. The caller keeps to it; the call holds no queue and counts nothing.
  - One for the picture being looked at, which never waits.
  - One ahead of it, only when nobody waits for the first.
  - Two in the background, for rows. Two is ours until a measurement asks for more.
- 2026-12-23T10:10Z Ruled by the kit coordinator: the interface is settled as the author wrote it, and Preview may build on it (T710)
  - A question for the facts alone comes later, and only if Preview measures that the facts with the first picture come too late.
  - The package is still to be proposed with the written interface. The coordinator leans to a package of its own, beside @rouge-kit/fs.
- 2026-12-23T10:44Z Ruled by the kit coordinator: one place in each process for the picture being looked at, over all Quick Look panels
  - It is held in the library, not by a panel. The newest showing comes first.
  - An item no longer shown is canceled at once, and its place is free only when its helper has ended. So a quick run of arrow keys decodes the item it stops on, and at most the one already running.
  - Thumbnails keep their own two places in the background. No read-ahead for now.
  - Its check: two panels, twenty quick changes, never two helpers for the panels, and the last item is shown.
  - This replaces the author's proposal to let two panels decode at the same moment.
- 2026-12-23T10:44Z Corrected by the kit coordinator: the rule in the entry before is taken back
  - One picture being looked at means one for each panel shown. Panels do not know of each other, and the library keeps no shared place for them.
  - A panel ends its earlier read when its item changes or it closes. Files does no canceling of its own for the panel; it says which item each view shows.
  - The check is for one panel: twenty quick changes, never two helpers that both go on, and the last item is shown.
- 2026-12-23T11:15Z Asked by the Preview side for a later thumbnail cache (T758): the checked pixels themselves, to save them
  - Proposed: a second function, readPixels, with the same request and the same answers, giving width, height and rgba in place of a DecodedImage.
  - readPicture stays as settled. Not needed now; the kit coordinator says whether and when.
- 2026-12-23T11:16Z The written interface is with the kit coordinator to read; no code
  - It has the settled call, how the helper is started and its answer checked, canceling, the panel's step, the Flatpak step, the checks and what is measured.
  - Found: an app cannot read its window's scale, and the call asks for display pixels. Proposed that useDisplayScale (T668) is built whatever the answer on T685 is.
  - Asked: the package's name, where the checks with the real helper run, whether the panel shows a PDF's first page.
  - In a Flatpak the call is a step of its own; until then it answers unsupported there.
- 2026-12-23T11:24Z started
- 2026-12-23T11:24Z Step 1 is written: readPicture in a package of its own, @rouge-kit/pictures, on kit/t681-pictures at 35738c8dd
  - 36 checks pass on macOS against a stand-in for the helper: each broken answer is refused for its own reason, and a canceled call answers only once the program has gone. The same checks are in line on Linux.
  - Added to the interface: noRoom, for an app that already holds too many decoded pictures. It is no fault of the file.
  - A failure is logged without the file's name or path.
  - Not checked: the real helper. Nothing uses the call yet.
  - Ruled: useDisplayScale is built whatever the answer on T685 is, as a task of its own; the checks with the real helper are a script run by the base's image tests.
- 2026-12-23T11:27Z A script for the checks with the real helper is written, for the base's image tests: packages/pictures/test/realHelper.mjs, at 086279893
  - It runs the code that apps run, with Node alone. It has not met the real helper, nor run on Linux yet.
  - The build machine takes no new job for now (13 GB free, a run needs 15); told to the coordinator. The first Linux job of the 36 checks is still in line.
- 2026-12-23T11:30Z The 36 checks of readPicture pass on Linux too, three times of three (job 20261223-112441-e91d at 35738c8dd)
  - The same at the new head 086279893, and a trial of the real-helper script with a correct stand-in, are in job 20261223-113020-a3c0.
  - The OS side runs the script against the real helper in its next set on the x86_64 test machine.
- 2026-12-23T11:41Z The call gives up a helper that hangs: 15 s, at a5ce1c0ba on kit/t681-pictures.
  - The helper's own limit is 10 s and is kept by the helper itself; nothing outside ends one that sleeps.
  - Answer: failed, with the reason in the log. The interface is the same.
  - Five new checks; four of them fail with the limit taken out, the fifth looks for a timer left behind.
  - 41 of 41 pass on the Mac, three times. Not yet run on Linux at this commit.
  - The script for the base's image tests ran on Linux (arm64) at the commit before, with a stand-in helper: 15 of 15 lines pass, and it fails when there is no helper.
  - Still open: the real helper.
- 2026-12-23T12:47Z On main as a2f6ffe69, read green on arm64 and x86_64 (41 tests of the package pass on main). Left: the run against the base's real helper, which the OS coordinator makes on the test PC, and the measure of held arrow keys with it.
- 2026-12-23T12:47Z checked: The call takes an open file, a size in display pixels, fit or fill, and a page; it can be canceled; it gives a DecodedImage with the original size, the number of pages and the kind, or one of the helper's error words
- 2026-12-23T12:47Z checked: What the helper sends is checked before it is believed: one short line, whole sizes no larger than asked, exactly that many bytes
- 2026-12-23T12:47Z checked: On main, with its entry in changes.md; the apps coordinator told
- 2026-12-23T12:48Z The real helper passes the framework's script on the x86_64 test machine: 15 of 15, exit 0.
  - The helper takes 91 ms for the 24-megapixel JPEG at the panel's size. The bar of 100 ms runs from the key press to the screen, so 9 ms are left for everything else.
  - A miss of about one frame is expected for that photo: an estimate, not a measurement. The thumbnail stands in the panel meanwhile.
  - Told to the coordinator before anything is built around it. It is measured from key press to screen in the panel's step.
- 2026-12-23T12:49Z The helper's 91 ms is a median of 20 runs, 87.7 to 93.6, timed until its process has closed.
  - The call waits for that close too, since the exit status is part of the check of an answer.
  - For the panel's step: measure the time from the last pixel to the close, and only then judge whether the picture can be handed over before it.
  - The base's side offers to look at the decoder if the panel, measured from the key press, misses the bar.
- 2026-12-23T12:49Z The coordinator's word on the bar (12:49Z): nothing changes now.
  - A miss of one frame on the heavy photo is accepted, if the thumbnail stands until the picture is there and the change is not seen as a jump.
  - Decoding the next row ahead stays out.
  - For the panel's step: figures from the key press to the picture on screen, for the heavy photo and an ordinary one; and a check that thumbnail and picture fill the same box, with no empty frame between.
- 2026-12-23T13:12Z Step 1, the call itself, is on main as a2f6ffe69, the same as the branch.
  - Left: the panel and the apps on it, the figures from the key press to the screen, and the call from inside a Flatpak.
- 2026-12-23T20:10Z Apps T1014 is packaging the T910 Preview window. The current helperPath returns unavailable for any Flatpak, including for ordinary PNG and JPEG images. The viewer needs dimensions and a picture from the same selected document under D239. Please confirm the planned delivery of the Flatpak part of this task. The PDF programs in the extension can follow separately.
- 2026-12-28T01:38Z Back in the queue, with one thing left.
  - How long a picture waits that a person looks at while thumbnails are read: Apps measured it (T988). All 64 first reads began beside two thumbnails, and a progressive photo took more than 100 ms even with nothing beside it. What is missing is the rule that lets it go first.
  - In a Flatpak the helper comes with the framework's shared extension: an app there reads a JPEG, a PNG and an AVIF through it, each in a sandbox of its own (T1017).
- 2026-12-28T01:38Z checked: An app in a sandbox of its own: how it reaches the helper is settled with the OS coordinator, or written as a limit
