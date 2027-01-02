---
id: T3143
title: Files: drag files and folders out of the window into another app
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T03:46Z
parent: T3142
---

## Goal

Nothing can be dragged out of Files yet. Kit has what it takes: rows of a table and of an icon grid can offer their files, with the whole selection (T1627, T2888), and the renderer offers them in the two forms that apps read. Files does not use it.

This is the part of T3142 that belongs to Files. The owner, 2027-01-01, on dragging files into any app: "Yeah that could work. Go."

It is a copy in every case: what is dragged stays where it is. Apps in a sandbox that only read plain file addresses get them through the compositor, which is the other part of T3142.

It comes after the Trash view (T2885), as both change the same rows.

## Done when

- [x] A file, a folder and a selection of several are dragged out of Files into another app of ours and a GTK app, in the list and in the icon view, and the original stays
- [x] Nothing in Trash can be dragged out, and a row whose name is not valid text offers nothing
- [ ] A large folder stays as fast as before, measured
- [ ] Seen on an installed image, also with a drop into an app in a sandbox

## Log

- 2027-01-01T23:39Z Kit asks that this lands only after OS has read the security design of T3142, so it waits for that as well as for the Trash view (T2885). The design also covers pasting copied files into an app in a sandbox, and says what happens when a selection is too large: all of it or nothing, and the person is told.
- 2027-01-01T23:44Z Order from Kit, for security: this is built but does not land before the compositor’s first piece of T3142 is on main and Kit says so. The design is with OS.
  - A drag already offers files in the form that sandboxed apps can read. The clipboard does not, so pasting copied files into an app in a sandbox needs work in the renderer and the compositor, which is part of T3142.
  - Building starts on the Trash view’s last head (T2885).
- 2027-01-01T23:50Z started
- 2027-01-01T23:54Z Built on kit/t3143-drag-out (not to land before Kit says so): offer on the List and Icons views; unit tests for the rows and a window scene (check.py drag) are written; hosted runs next.
- 2027-01-02T01:01Z Built and pushed: kit/t3143-drag-out at 20167e4c97. Not to land before Kit says so.
  - A file, a folder and a selection drag from the List and Icons views, as a copy. Trash, disks, links and names that are not text offer nothing. Columns view offers nothing yet.
  - Hosted, both processors, all pass: files-home with the new drag scene (30 checks, into Kit's drop target and GTK 4), typecheck and 74 unit tests (runs 53223427118 arm64, 53223448052 x86_64).
  - 10,000 files, three arm64 runners: first draw +5 to +13 ms, arrow key +0.3 to +2 ms with the offers not asked again, Select All +7 to +12 ms.
  - Over 1 MiB of addresses a GTK app gets all 2,000; a Rouge window that takes only files gets nothing, and one that also takes text gets the list of paths as text, which drags.md does not say. For Kit, with T3142.
- 2027-01-02T01:01Z checked: Nothing in Trash can be dragged out, and a row whose name is not valid text offers nothing
- 2027-01-02T01:01Z checked: A file, a folder and a selection of several are dragged out of Files into another app of ours and a GTK app, in the list and in the icon view, and the original stays
- 2027-01-02T01:02Z Read by the coordinator: yes to kit/t3143-drag-out, 20167e4c97. It lands only with T3147 and the system’s part, image 47.
  - Checked on both architectures with a pointer, into a window of ours and a GTK 4 window.
  - A folder of 10,000 files draws 5 to 13 ms later, and Select All takes 6 to 12 ms longer: accepted. The arrow keys are not slower beyond the spread of the runs, but for one of three in the list (2 ms).
  - Next, not for 47: Columns view, and external disks together with Copy there.
  - To be seen on an installed image: a sandboxed app as the target.
- 2027-01-02T03:46Z On main with desktop 97 (6dded88ba7), which comes with image 47. Left: a look at it on that image.
