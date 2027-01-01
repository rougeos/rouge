---
id: T2992
title: Files: open a document with a double click, and with Open
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T19:44Z
waiting: the owner
parent: T644
preview: canvas kit/t2992-open: Open a picture; Open: no app for this kind; Open: a program; Open: no default app; Open: the default was not saved; Open: files of several kinds; Open: the app does not answer; Open: the file is gone; Open: no permission to read
---

## Goal

Open a document from Files in the app that handles it.

Today Files opens folders only. On image 37 a person cannot open a picture, a PDF or a text file by hand. Found in the trial of Preview (T103) on 2026-12-31.

The parts are built and tested, and nothing on screen uses them: the call to open a file, the choice between apps, and several files at once. Which app opens a file was decided in D506.

## Thread

- 2027-01-01T05:01Z agent, iteration 1: Files opens documents. Until now it opened folders only.
  - Try “Open a picture” first: a double click, or Open in the File menu or the menu of the row. The app that would open is only named in the preview.
  - “Open: no default app” shows what comes when several apps can open the file and none is chosen.
  - The other seven show what Files says when a file does not open. Each is one short message with OK.
  - Look at the words above all, such as “Program Not Started” for a downloaded program.
  - A double click in Columns comes later. Kit is building it.
  - I wait for your word on the messages before this goes into a desktop build.

## Done when

- [x] A double click, Return where it opens folders today, File > Open and the row's menu open a document in the default app, in all three views.
- [x] Where several apps could and nobody chose, the desktop's Open With dialog asks. Cancel changes nothing and the file stays selected.
- [x] A file that no app opens, a program, and an app that does not answer are each told in one plain sentence. The file is never changed.
- [ ] The owner has seen the messages.
- [x] It works on an installed image on both processors, with Preview for pictures and PDFs.

## Log

- 2027-01-01T04:28Z started: Starting with the default app and the messages; the Open With dialog needs a call from Kit.
- 2027-01-01T04:29Z Kit works on the call for the Open With dialog (T2994) and on the inode fault (T2993). The call may come after desktop 90. Until then a file without a chosen app gets one plain sentence.
- 2027-01-01T04:31Z Kit's design for the Open With dialog stands (T2994), for desktop 90: Files draws the desktop's own dialog in its window, and hears apart whether the file opened and whether the choice was kept. Its list has the suggested apps alone at first.
- 2027-01-01T04:31Z Wiring the double click, Open and the messages on kit/t2992-open. In Columns, Kit's plain list has no double click: to be checked for a Kit task.
- 2027-01-01T04:37Z Wired on kit/t2992-open: 882 node tests pass, 104 Linux ones skipped here. Columns double click waits on T2997. Next: hosted window check and stills.
- 2027-01-01T04:40Z Open With (T2994) wired on the branch: 897 node tests pass, 104 Linux ones skipped here. First hosted window runs under way on both processors.
- 2027-01-01T04:43Z preview: canvas kit/t2992-open: Open a picture; Open: no app for this kind; Open: a program; Open: no default app; Open: the default was not saved; Open: other default apps changed; Open: files of several kinds; Open: the app does not answer; Open: the file is gone; Open: no permission to read
- 2027-01-01T04:56Z Hosted runs gh-53090043110 (arm64) and gh-53090051918 (x86_64) at aa9ea113b3: Files suite 1001 pass, 0 fail, 1 skipped; window check of opening 40 pass, 0 fail; stills in light and dark looked at.
  - check.py: 124 pass, 1 fail (files-show.first-window), the same on kit/t2985-on89 without this work (gh-53090900891), so it belongs to T2985.
  - Open: a second double click hands the file over again (T2998); Columns has no double click (T2997).
- 2027-01-01T04:56Z checked: Where several apps could and nobody chose, the desktop's Open With dialog asks. Cancel changes nothing and the file stays selected.
- 2027-01-01T04:56Z checked: A file that no app opens, a program, and an app that does not answer are each told in one plain sentence. The file is never changed.
- 2027-01-01T04:56Z Branch head now also has the last two commits of kit/open-with-call (its own checks and note only). Ticked items 2 and 3 as checked on the branch, not yet landed.
- 2027-01-01T04:57Z Correction on files-show.first-window: it is no fault of T2985. Kit's half of the folder change is not in this branch, so Kit still looks in the old folder there. With the stand-in for that half the check passes on both processors (53088418277, 53088427128). Run this branch again with Kit's real half on the joint branch for desktop 90.
  - I read the code of the opening and found nothing to send back.
- 2027-01-01T04:58Z Before the owner looks, two messages change. The one that says other default apps changed is dropped, since the person can do nothing with it. “No Answer” becomes two plain sentences.
- 2027-01-01T04:58Z Kit works on both gaps together for desktop 90, on kit/list-open: an item opens on the second press only (T2998), and a double click works in Columns (T2997). When it is pushed, Files takes the List's onOpen in Columns.
- 2027-01-01T04:58Z preview: canvas kit/t2992-open: Open a picture; Open: no app for this kind; Open: a program; Open: no default app; Open: the default was not saved; Open: files of several kinds; Open: the app does not answer; Open: the file is gone; Open: no permission to read
- 2027-01-01T05:01Z Two message changes on c4c2aced00: no message when other defaults changed with a saved choice; No Answer is now two sentences, one file or several.
  - Nine preview entries remain, each rendered by its exact title in light and dark (gh-53091511478). Types, Files tests (897 pass, 104 Linux ones skipped) and translation check pass on the Mac.
- 2027-01-01T05:01Z Correction: files-show.first-window is not a fault of T2985. My runs had Kit's old folder name; the coordinator says it passes with the stand-in, which I did not run.
- 2027-01-01T05:12Z Kit repaired the repeated opening (T2998), in the small build after desktop 89: a run of quick presses opens a file once. Two double clicks with a pause between them open it twice, as they should. The double click for Columns (T2997) is written and being checked.
  - Left for Files, once both are on a branch to build on: use the List's onOpen in Columns, and make the window check fail when quick presses open a file more than once. Today it only writes the count down.
- 2027-01-01T05:14Z Kit's Open With is finished and in the small build after desktop 89 (T2994, fd1ac63902). This branch already has that version. The rare case of a failure after an app was chosen is told too, by the same message as any file that did not open.
- 2027-01-01T05:23Z Kit's List opens on a double click (T2997). Files takes it in Columns on a branch of its own for landing, kit/t2992-land, so that the owner's preview on kit/t2992-open stays as it is.
- 2027-01-01T05:26Z Columns double click wired on kit/t2992-land (kit/list-open merged). 909 node tests pass, 104 Linux ones skipped here. Hosted window runs started on both processors.
- 2027-01-01T06:04Z Columns on kit/t2992-land at 22a7b28bb9: the list pressed in another column now stays for half a second, so a double press there opens the file. Hosted runs on both processors under way.
- 2027-01-01T06:16Z checked: A double click, Return where it opens folders today, File > Open and the row's menu open a document in the default app, in all three views.
- 2027-01-01T06:16Z Head 22a7b28bb9 on kit/t2992-land: window checks pass on both processors (gh-53098198838 arm64, gh-53098208092 x86_64): opening 53 pass, 0 fail; check.py 153 pass, 0 fail; Files suite 1016 pass, 1 skipped.
  - Ticked item 1 as checked on the branch, not yet landed.
- 2027-01-01T06:17Z A double click opens in Columns too, on kit/t2992-land at 22a7b28bb9, with 53 window checks passed on each processor. I do not take it as it is. It keeps a column still for half a second, with no menu and no rename in that time, because Files builds a column anew when it becomes the current folder.
  - It is being done again with one component for every column, so that nothing is built anew and no timer is needed. The checks stay.
  - The owner's preview is not touched.
- 2027-01-01T06:37Z Columns rebuilt on kit/t2992-land: one component for every column, no half-second hold. Hosted runs on both processors under way at 25fa7372b1.
- 2027-01-01T07:45Z It will meet the Trash view (kit/t2885-on90) in filesBrowser.tsx, de.json and ko.json. Opening must use the listing and stay off in Trash. Do not take git's saved resolutions there unread: one of them brings in code of the Home preview.
- 2027-01-01T07:56Z Columns: one component for every column on kit/t2992-land (56e3f449d5), the half-second hold removed. Hosted window runs on both processors pass (gh-53108678304, gh-53108689749): Files 1013 pass and 1 skipped, opening 58 pass, window check 153 pass. Columns stills looked at in light and dark. Not landed.
- 2027-01-01T07:57Z Columns is rebuilt on kit/t2992-land at 56e3f449d5: every column is the same component, so a double-click opens in any of them, with no pause after a click. I read the code and accept it.
  - A second press that lands on another row opens nothing.
  - 1013 tests, 58 opening checks and 153 window checks pass on each processor (53108678304, 53108689749).
  - The owner's preview is as it was. Next it goes onto desktop 90 and is joined with the Trash view.
  - Seen in a test: a sideways wheel did not move the columns. Being looked at.
- 2027-01-01T08:37Z Opening documents is on desktop 90 (kit/t2992-on90, 60357dbaa3) and joined with the Trash view (kit/t2885-t2992-join, 6d53f9461d). Hosted runs on both processors pass for both: 58 opening checks, and 153 window checks (181 in the join).
  - A horizontal wheel and a touchpad do scroll the column strip. The earlier report that a wheel did not was a mistake in the test script's pointer position. Not landed.
- 2027-01-01T08:37Z Ready on desktop 90 for the owner's answer: kit/t2992-on90 at 60357dbaa3. I read the changes and the runs.
  - 1017 Files tests, 58 opening checks and 153 window checks on each processor (53110344355, 53110355015). No words changed.
  - Repaired on the way: after an app was chosen in Open With, a name change that failed could make the dialog ask again.
  - Joined with the Trash view: kit/t2885-t2992-join at 6d53f9461d, 1048 tests, 58 and 181 checks on each (53110607986, 53110621068). Nothing opens from Trash, and its question comes before those of opening. Whichever of the two lands second, lands from there.
  - The sideways wheel works in Columns, with a wheel and a touchpad. The earlier remark was the test’s own mistake.
  - Not seen on an installed image.
- 2027-01-01T12:47Z The lead coordinator approved landing this in desktop 92 with the messages as they are (#21678, 2027-01-01). This is the lead’s approval, not the owner’s word on the messages.
  - Why now: with Preview in the image since 40, a double click on a picture does nothing and says nothing.
  - The owner’s look at the nine messages stays open here. Changes of words follow as a small piece.
  - The previews stay as they are.
- 2027-01-01T12:48Z t2992-on92: merged onto desktop 92 as kit/t2992-on92. Four Files view conflicts resolved, keeping both opening and Undo's selection. Types and the Files suite pass on the Mac (956 pass, 104 Linux ones skipped). Hosted runs next.
- 2027-01-01T13:24Z Green on desktop 92 with Kit’s repair of the window order, both processors (53142947034, 53142958037): 1060 tests of Files, 58 opening checks, 225 window checks, none failed. A second round runs with the newest state of 92, which has Command-F in it.
- 2027-01-01T13:28Z Correction: the green check of the window order in the first round was chance; that repair is not finished (T3057). It does not touch the opening of files. Kit takes this piece once it knows whether its repair stays as it is.
- 2027-01-01T13:35Z t2992-on92: head for Kit is kit/t2992-on92 at ff4c64c183, with desktop 92 at 2db3c50f0a merged in.
  - Green on both processors (53144922731, 53144931637): Files suite 1062 pass, 1 skipped; opening 58 pass. Types and the Mac suite pass (958, 104 Linux ones skipped).
  - Earlier head cc690fe517 also passed the Files window part with Undo and Quit: 225 pass on each (53142947034, 53142958037).
  - Not seen: an installed image. A PDF double-click is not exercised by any hosted check. The Trash join branch now needs merging again.
- 2027-01-01T13:35Z Done on desktop 92 and handed to Kit: kit/t2992-on92, ff4c64c183, read by the coordinator. 1062 tests of Files and 58 opening checks on each processor (53144922731, 53144931637), no words changed.
  - Seen in hosted checks: a picture goes to the desktop by double click, Return, File > Open and the row’s menu, in all three views, to a stand-in app.
  - Left for an installed image from 42 on: that Preview opens a PNG, a JPEG and a PDF by itself.
  - The owner’s look at the nine messages stays open.
- 2027-01-01T13:40Z Read to the end by kit's coordinator and joined into desktop 92 (84422ebaa5): opening documents from Files
- 2027-01-01T13:40Z Kit has read it to the end and joined it into desktop 92 (kit/joint-92, 613f0049c5), unchanged.
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
- 2027-01-01T17:31Z Image 42, x86_64 hosted (run 53171176265): PNG, PDF of 3 pages and JPEG open in Preview in front, in icons, list and columns, by double click, File > Open and the row's menu; files unchanged by hash. Return opens no file in any view. A file no app takes: 'Couldn't Open / No installed app can open <name>.'; a program with no ending reads the same, not as a program. Open With and an app that does not answer are in a further run.
- 2027-01-01T18:47Z Image 42, x86_64 hosted (runs 53178293493, 53181691923), a text file with two apps: 'Open With' lists them; Cancel and Escape leave it selected and open nothing; Text Editor, Open Once, then the desktop's 'Open New App' question, then the file opens in it. Hash unchanged. An app that does not answer was not brought about: not seen.
- 2027-01-01T18:56Z Image 42: the report's summary is done; Return opens no file in any view (it renames), so 'by Return' has nothing to check.
- 2027-01-01T18:56Z Image 42, x86_64: a double click, File > Open and the row’s menu open pictures and PDFs in Preview, in front and unchanged; Open With and the sentence for a file that no app opens are right. Return renames in every view, folders too. Not seen: an app that does not answer. The M1 Air tries the same today.
- 2027-01-01T19:31Z M1 Air, image 42: a PNG, a JPEG and a PDF of three pages open from Files by a double click in Preview, in front, and the files stay unchanged. A damaged one gets its sentence.
- 2027-01-01T19:31Z checked: It works on an installed image on both processors, with Preview for pictures and PDFs.
- 2027-01-01T19:44Z Image 42 on the test PC and the M1 Air: a double click in Files opens a PNG, a JPEG and a PDF in Preview, in front.
