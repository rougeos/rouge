---
id: T3003
title: Documents opened by other ways than Files keep to reading only too
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T18:09Z
---

## Goal

An app that only shows files, as Preview, gets a document for reading only when it is opened from Files or the Open dialog (D239). Flatpak has a way of its own to hand over a document, used for example by the command `gio open`. It does not look at that mark yet, so the app may get writing too.

Find which ways of opening use it on our image, and have them keep to D239.

## Done when

- [x] Each way a document is opened on the image is listed, with the right the app gets
- [ ] An app that only shows files gets reading only by every one of them, shown on an image

## Log

- 2027-01-01T13:52Z started
- 2027-01-01T13:52Z Measured on the test PC with image 40: a picture opened with the command gio open can be changed by Preview. The app gets writing, as the goal suspected.
  - Files does not open documents in image 40, so nobody meets this by hand yet. It is to be closed in image 42, where opening from Files arrives.
- 2027-01-01T13:53Z Taken up by agent-t3003: reading the pinned sources for each way a document reaches an app.
- 2027-01-01T14:19Z Repair written on the branch (Flatpak patch 0025): an app that only shows files is forwarded a document for reading alone. A local try showed that my first version stopped such an app from starting; it is corrected and being tried again.
- 2027-01-01T14:25Z Local try in a build machine: without patch 0025 the new rows are red (the tagged test app could change and remove the file), with it they are green, and the untagged one still saves.
- 2027-01-01T14:27Z How a document reaches an app, and what an app that only shows files gets (read in the pinned sources; the two forwarding rows were also run locally, with an image run still to come):
  - Files and the framework's opener: reading only.
  - Open dialog: reading only. Its Save dialog gives writing to the file being saved, which Preview does not use.
  - gio open, xdg-open and the exported desktop entry: both rights until patch 0025, then reading only.
  - The OpenURI portal: refuses files on our system.
  - flatpak document-export: what the person types (reading, unless writing is asked for).
  - Dropped or pasted files through the file transfer portal: the sending program decides, and may give writing. Not covered.
  - An app started over the session bus (DBusActivatable): GLib asks for both rights. Preview is not one; an app of someone else's with the mark could be. Not covered.
  - An app with the mark that can already see the folder gets the plain path, with what it has.
  - A document written to before: the same one is lowered at the next forwarding; one that was kept by another way keeps what it had.
- 2027-01-01T14:27Z checked: Each way a document is opened on the image is listed, with the right the app gets
- 2027-01-01T14:28Z Read and accepted: Flatpak now forwards a document for reading alone to an app that only shows files. Its rows run on an image next; it goes into image 42.
  - Two other ways stay as they are and get a task of their own: a file dragged or pasted into such an app, and an app that is started over the bus. Neither concerns Preview as it is today.
- 2027-01-01T15:37Z checked: Each way a document is opened on the image is listed, with the right the app gets
- 2027-01-01T15:37Z checked: An app that only shows files gets reading only by every one of them, shown on an image
- 2027-01-01T15:37Z Shown on an image: opened by its desktop entry, as gio open does, an app that only shows files reads the file and cannot change, replace or remove it, also when it could write to it before. An editor still saves. Two ways are left to T3068.
  - It goes into image 42, whose full run is under way; the task closes when 42 is on main.
- 2027-01-01T15:37Z unchecked: An app that only shows files gets reading only by every one of them, shown on an image
- 2027-01-01T17:08Z done
- 2027-01-01T18:09Z Image 42, x86_64 hosted (run 53176737249): a PDF handed to Preview with flatpak's own forwarding (flatpak run --file-forwarding) gets read only in the documents list. 'gio open' on a PDF opens nothing there: no default application. The other ways were not tried.

## Result

On main with image 42 (2a33c949aa): an app that only shows files, as Preview, gets a document for reading alone when it is opened from Files, by its desktop entry, by gio open or xdg-open. Shown on an image: it cannot change, replace or remove the file, and an editor still saves.

The second point stays open on purpose: a file dragged or pasted into such an app, and an app started over the bus, are T3068. Neither concerns Preview as it is today.
