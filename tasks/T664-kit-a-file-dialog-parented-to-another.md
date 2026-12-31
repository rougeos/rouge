---
id: T664
title: Kit — A file dialog parented to another app with Quick Look inside
status: done
owner: t530-blur (the compositor's half); the wide content by a kit agent later
area: kit
created: 2026-12-23
updated: 2026-12-28T01:37Z
parent: T659
---

## Goal

Files ships the native Open and Save dialogs (D508, T651). The first example is attaching a picture in Mail. T659 is preparing the sample with no live client.

The current wide Dialog caps content at 480 pt. The Files sidebar takes 200 pt and the Kind column 160 pt. That leaves too little room for the list or a picture. The existing Escape action cancels the dialog even when an inner panel needs it first.

Please advise how Kit can present wide content attached to the requesting window with independent focus and cancellation. The portal still owns access to confirmed files. Keep permission and process decisions separate from this UI request.

## Done when

- [x] Agree with Apps and OS how a chooser stays above the requesting window and cancels on caller loss. Keep the choice of process layout open for the owner's review.
- [x] Show a wide folder list and a Quick Look panel in the same dialog. Escape should dismiss a visible Quick Look panel first, and only the next Escape should cancel the dialog.
- [x] Check two concurrent requests, keyboard focus returning to each caller and an existing Files window staying unchanged.

## Log

- 2026-12-23T06:56Z assigned: coordinator
- 2026-12-23T07:34Z Apps update for the first item. The owner chose the Files browser process to host the dialogs in T666 (D509). The separate decision about who answers the portal is still open. Kit will ask after the T625 trial.
  - The Attach a Picture and Save a Picture designs in T659 share Quick Look with T650. The designs run on sample files without a cross-app parent.
- 2026-12-23T07:35Z The coordinator's rule for a dialog above another app's window, for the design on kit/t625-default-apps:
  - The dialog holds its parent window while the request is alive, as on the classic Mac (D63). The hold ends with the request, so a file dialog that hangs holds a window for 15 seconds at most.
- 2026-12-23T07:38Z The coordinator's rule, simpler than the one before: the hold on the parent window belongs to the dialog on the screen.
  - It begins when the dialog is shown and ends when the dialog closes or its app stops answering, which the compositor already notices after 3 seconds. So a hung file dialog never locks another app's window.
- 2026-12-23T19:06Z assigned: t530-blur (the compositor's half); the wide content by a kit agent later
- 2026-12-23T19:06Z On it: the compositor's half, on kit/t664-foreign-dialogs from the joint tree 3818613bc. A design page first; no code until the coordinator has answered it.
- 2026-12-23T19:11Z started
- 2026-12-23T19:11Z The compositor's design page is pushed: desktop/compositor/docs/proposals/foreign-dialogs.md on kit/t664-foreign-dialogs, 5396b2e47. No code yet; it waits for the coordinator's answer.
  - Proposed: both protocols for every app; a hold worked out from the screen and never stored; an app in a sandbox gets only the place above, no hold and no keyboard.
  - Three picks to confirm: any program outside a sandbox may hold; the close button of a held window brings the dialog forward; a person who is typing keeps the keyboard as the dialog opens.
- 2026-12-23T19:12Z The page is accepted by the coordinator, with changes; the code starts.
  - The importer goes only to programs outside a sandbox, so a sandboxed app cannot place a window above another app's at all.
  - A held window's close button brings the dialog forward; Quit in the menu bar and the dock is never held.
  - Added: what was begun before the hold gets its end; a dialog carried off the screen comes back when the move ends; the lock screen and system prompts are above it all; the cost with 1,000 windows is measured on pointer motion too.
- 2026-12-23T20:19Z The code and its checks are on the branch (6cf400834, no run): the step `dialogs` is green with both painters.
  - 52 deliberate breaks, one at a time: 46 were noticed at once. Six were not: one was a line that did nothing (removed), five were checks too weak (sharpened).
  - Cost with 1,000 windows is in the page: the hold adds nothing that shows to a pointer motion.
  - Next: the sharpened checks against their breaks, real toolkits, the hosted run.
- 2026-12-23T20:37Z Real programs tried with the new protocols, all on the branch's page, section 8: GTK 4 and Qt 6 hold their windows by them; GTK 3 and Firefox are as before; Chromium's file dialog is now above its window. In a sandbox, with the importer missing, GTK, Qt and Firefox do the same.
  - All 51 deliberate breaks are noticed by the step.
  - kit/joint-e0 is merged in; the desktop workflow is started by hand on that head.
- 2026-12-23T20:52Z The compositor's half is ready for both outside readers: bf35cbe4f, with kit/joint-e0 merged in.
  - The desktop workflow on that head (51432480277): all parts green, 4,398 PASS, 0 FAIL, 284 unit tests, clippy clean.
  - Not verified: Files with the portal end to end (it needs T935 and this in one tree), and a real touchpad or screen.
- 2026-12-23T20:52Z Correction of the count of deliberate breaks: 52 in the first round, 45 noticed, seven not (my entry of 20:19Z said 46 and six).
  - Of the seven, one was a line that did nothing (removed) and six were checks too weak. Those six were sharpened, run again and noticed.
  - The 45 were not all run again after the check changed and the joint tree was merged.
- 2026-12-23T20:57Z On the coordinator's word: a Space right after a Tab is not typing, so "Open…" reached with Tab and pressed quickly gets its dialog with the keyboard. In activation.rs, its table and a check; 7b31c5954.
  - The steps dialogs and activation are green with both painters, 285 unit tests, clippy clean (build machine).
  - The slow search for what is under the pointer is a task of its own: T1039.
  - Next: all deliberate breaks again on this head, as soon as the build machine has room; then the readers' points.
- 2026-12-23T21:04Z Read by an outside reader, repairs under way. The second reading is still going.
- 2026-12-23T21:05Z The coordinator read it whole; the first outside reading is in and repairs are under way. The second reading is still going.
- 2026-12-23T21:31Z The repairs of both outside readings are written, with their checks; the repaired code compiles, clippy is clean and 291 unit tests pass on a hosted runner. The new checks have not run yet: the build machine is short of disk (14 GB free, a run needs 15). The pages meanwhile.
- 2026-12-23T21:55Z The repaired head is pushed (1140d3324, with kit/joint-e0 and the launcher's key merged in): clippy clean, 297 unit tests, 494 checks of eight steps pass on the build machine. The whole desktop run is started; the causes put in one by one run beside it.
- 2026-12-23T21:58Z Read whole by the coordinator at 1140d3324 and accepted. It goes into the fifth tree when its desktop run is green and its causes were each seen to fail.
- 2026-12-23T22:11Z In the fifth tree (kit/joint-e2, d04917fda). Its own desktop run 51447216250 is green: 4,633 checks pass. Two more cases for the checks are being added before the landing.
- 2026-12-23T22:20Z The desktop run on 1140d3324 (51447216250) is green: 4,633 checks, none failed or unjudged, 297 unit tests. All 88 causes put in one at a time are seen. A small commit on top (f8f754db5) has two more cases, a comment and the figures with 1,000 windows; the step dialogs passes on it with both painters. The landing is the coordinator's.
- 2026-12-23T22:21Z The coordinator has read and accepted f8f754db5. A limit on the dialogs over one window is left open for now, on the page's section 10 (3bce10832, the page only). Nothing more to do here until the tree's desktop run has ended.
- 2026-12-23T22:44Z checked: Agree with Apps and OS how a chooser stays above the requesting window and cancels on caller loss. Keep the choice of process layout open for the owner's review.
- 2026-12-23T22:44Z checked: Check two concurrent requests, keyboard focus returning to each caller and an existing Files window staying unchanged.
- 2026-12-23T22:44Z On main in 5e6e1226c: a dialog of one program stands over another program's window and holds it. Left: the second item, a wide folder list with a Quick Look panel in the same dialog, which comes with Files' dialogs (T659).
- 2026-12-23T22:48Z Read T455's branch beside T664's rules, for its merge. One point of T664's own code is with the coordinator before anything is changed.
- 2026-12-23T22:49Z A fault found by its author while reading T455: an app started from the launcher or a bar menu, while another program's dialog has the keyboard, opens behind and asks for attention. The dialog is only given the keyboard back as the launcher closes, and that ended the press that started the app.
  - The repair is accepted: only a dialog that takes the keyboard by itself ends an earlier press. Three checks, each seen to fail first. It goes into the sixth tree.
- 2026-12-23T22:49Z A fault of the landed code, found by reading: with another program's dialog having the keyboard, an app started from the launcher or from a menu of the bar opens behind it. Giving the keyboard back to the dialog ended the person's last press, as its taking it does. The repair is under way as a commit of its own, before T455's merge.
- 2026-12-23T22:59Z Repaired in 6fd6e8938: earlier presses end only where another program's dialog takes the keyboard by itself, not where it is given back. Four cases, each seen to fail before (a launcher, a menu of the bar, an app's first window that closes, another window of the asking app). Four steps with both painters on a hosted runner: 559 checks, none failed. It goes into the next tree before T455's merge.
- 2026-12-23T23:14Z Read T455's merge with T664 (128ba8c6f) for the six rules, as asked. The rules stand as they were settled.
  - Two cases are tried on hosted runners before I say more (gh-51461335910, gh-51461344814), both by reading so far:
  - nobody had the keyboard as an app was started, and a dialog of another app's window opens meanwhile: the app's window should still come forward;
  - a window has the keyboard under a dialog of its own that is not modal: it should have it back after a menu of the bar. This one is in T664's own order too, on main.
- 2026-12-23T23:16Z The first two trials (gh-51461335910, gh-51461344814) judged nothing: my script left out the step that fetches the libraries, so nothing was compiled.
  - The coordinator has read both cases and wants both repairs, each with its case. Written as two signed commits on the merge's head, not pushed while the desktop run on 128ba8c6f is going:
  - a dialog that takes the keyboard while an app opens ends no press (dialogs.rs);
  - one way to give the keyboard back, give_back in state.rs, after a menu of the bar too.
  - The checks run now without the repairs and then with them, on both painters: gh-51461713224.
- 2026-12-23T23:20Z Proven on the code that main has (gh-51461737931, 111 pass, 1 fail, the new check): a window has the keyboard under its own dialog that is not modal, a menu of the bar opens and closes, and then nobody has it. After a launcher it is right.
  - It came with T664's order: a dialog stands over its window now also while the window has the keyboard, and the menu's end looked at the window on top. The repair waits on T455's branch.
  - A third commit there corrects a check of T664's, as the coordinator asked: after a menu in which an app was started nobody has the keyboard until its window comes, and with no window the dialog has it back. All three run in gh-51462385325.
- 2026-12-23T23:27Z Pushed to T455's branch, kit/t455-hold at dfaac7f18: the two repairs and the corrected check, three signed commits.
  - Each new check was seen to fail without its repair, or with a fault put in (gh-51461713224, gh-51462385325).
  - With the repairs: nine steps on both painters, 827 pass and 1 fail, the old expectation; after its correction dialogs and opening_edges, 233 pass, 0 fail. 297 unit tests, clippy clean.
  - The step dialogs runs whole on pixman only, so the menu's case is seen on that painter alone. The whole desktop run is still to be done, on the head that takes these in.
  - The menu's fault stays on main until T455 lands.
- 2026-12-23T23:30Z Read the commit that makes Escape no typing (30a52dbbc), on the head that joins T455, T664 and T972 (ee09c6e93). It is right for the dialogs, and the three commits of T664 are in it unchanged. By reading only.
  - One effect beyond the dialogs, told to the coordinator: the same count decides whether a program was started for the last press. Letters and then a quick Escape count there now too, as Return does. No change asked for in the code; a sentence in activation.md would say it.
- 2026-12-24T02:26Z checked: Show a wide folder list and a Quick Look panel in the same dialog. Escape should dismiss a visible Quick Look panel first, and only the next Escape should cancel the dialog.
- 2026-12-24T02:26Z Giving the keyboard back to a dialog ends no press: 8285d4150.
- 2026-12-28T01:37Z done

## Result

The three points are on main; the last, that giving the keyboard back to a dialog ends no press, is 8285d4150.
Which windows of an app that is not ours may stand above another's is not ruled yet. It is a question of its own, asked when a case needs it.
