---
id: T2992
title: Files: open a document with a double click, and with Open
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T04:40Z
parent: T644
---

## Goal

Open a document from Files in the app that handles it.

Today Files opens folders only. On image 37 a person cannot open a picture, a PDF or a text file by hand. Found in the trial of Preview (T103) on 2026-12-31.

The parts are built and tested, and nothing on screen uses them: the call to open a file, the choice between apps, and several files at once. Which app opens a file was decided in D506.

## Done when

- [ ] A double click, Return where it opens folders today, File > Open and the row's menu open a document in the default app, in all three views.
- [ ] Where several apps could and nobody chose, the desktop's Open With dialog asks. Cancel changes nothing and the file stays selected.
- [ ] A file that no app opens, a program, and an app that does not answer are each told in one plain sentence. The file is never changed.
- [ ] The owner has seen the messages.
- [ ] It works on an installed image on both processors, with Preview for pictures and PDFs.

## Log

- 2027-01-01T04:28Z started: Starting with the default app and the messages; the Open With dialog needs a call from Kit.
- 2027-01-01T04:29Z Kit works on the call for the Open With dialog (T2994) and on the inode fault (T2993). The call may come after desktop 90. Until then a file without a chosen app gets one plain sentence.
- 2027-01-01T04:31Z Kit's design for the Open With dialog stands (T2994), for desktop 90: Files draws the desktop's own dialog in its window, and hears apart whether the file opened and whether the choice was kept. Its list has the suggested apps alone at first.
- 2027-01-01T04:31Z Wiring the double click, Open and the messages on kit/t2992-open. In Columns, Kit's plain list has no double click: to be checked for a Kit task.
- 2027-01-01T04:37Z Wired on kit/t2992-open: 882 node tests pass, 104 Linux ones skipped here. Columns double click waits on T2997. Next: hosted window check and stills.
- 2027-01-01T04:40Z Open With (T2994) wired on the branch: 897 node tests pass, 104 Linux ones skipped here. First hosted window runs under way on both processors.
