---
id: T2397
title: Image: Software is an app of the image, started from the launcher
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
parent: T508
---

## Goal

Software is the app in which a person looks for apps and installs them. The owner approved its first version on 2026-12-28.

This task is the base system's half: the app in the image's own app installation, sandboxed, its grant for the apps service, its helper that reads a catalogue, and the test.

The app is the folder apps/app-store, with the app id com.rougeos.Store. It is packaged as delivery/test-app.bst is, not built as a plain program the way Settings is.

It waits for two tasks: T515, whose second stage brings the image's own installation, and T516, the apps service and the grant for it.

Apps brings the app itself (T508), and Kit takes it into the desktop's build. Its package asks for the apps service itself (T2400).

Software asks the service for everything. It opens no source's folder by itself.

## Done when

- [x] Software is built from apps/app-store into the image's own app installation, in the test and development images
- [x] It opens from the launcher, shows the catalogue through the apps service, and holds no right of its own to install
- [x] Its helper that reads a catalogue (delivery/app-store-catalog-reader.bst) is in the image for both kinds of processor (T2069)
- [x] Test G7 opens it on an image and reads the picture
- [x] It is on the test PC

## Log

- 2026-12-28T14:16Z started
- 2026-12-28T14:17Z Read how Software could enter the image: the packaged form needs the image's own Flatpak installation (T515, second stage), which is not built yet. No element work started; the coordinator has the findings.
- 2026-12-28T14:24Z Settled with Apps: this element, and not the packaging tool, adds Software's one request to its package (the apps service's socket, read only), before signing.
  - The build stops if the tool writes any other right than it does today. The image's own grant for this app comes with T516.
- 2026-12-28T14:25Z Changed after Kit's answer: Software's request for the apps service is declared by the app and written by the packaging tool (T2400), so that nothing edits a package once it is made and checked. The element adds nothing to it. The image's own grant stays as it was.
- 2026-12-28T14:41Z reworded the goal; it was:
  - Software is the app in which a person looks for apps and installs them. The owner approved its first version on 2026-12-28.
  - This task is the base system's half: its element, its entry, its place in the image, the helper that reads a catalogue, and the test. It follows os/docs/apps.md, with Settings (T2387) as the model.
  - Apps brings the app itself (T508), and Kit takes it into the desktop's build. What it needs from the apps service is T516 and T2377.
  - Software asks the service for everything. It opens no source's folder by itself.
- 2026-12-28T14:41Z reworded item 1 of 'Done when'; it was: Software is built from apps/software into the test and development images, as Settings is
- 2026-12-28T14:41Z reworded item 3 of 'Done when'; it was: The helper that reads a catalogue is in the image for both kinds of processor (T2069)
- 2026-12-28T14:41Z blocked: Waits for T515 (the image's own app installation) and T516 (the apps service and its grant).
- 2026-12-30T04:31Z assigned: t2397-software
- 2026-12-30T04:31Z started
- 2026-12-30T04:31Z The image's own app installation has been in the test image for a while, with a sample app; nothing keeps Software out of it. Begun, for image 32. The first version reads the catalogue; installing comes with T516.
- 2026-12-30T04:32Z Started: element for Software on the image pins, in the image's own app installation, on base/software-app.
- 2026-12-30T04:44Z Built on base/software-app (2dd7487d81): delivery/app-store.bst, in the image's own installation of the test and development images, and checks of Software in G7. Image run 52681183929 is going; no result yet. Image 31's pins are enough.
- 2026-12-30T04:44Z Seen while building: nothing asks a source for its catalogue yet, so a person's Software shows none. It needs the service or Software to fetch it; G7 fetches a source of its own.
- 2026-12-30T04:45Z assigned: os-coordinator
- 2026-12-30T04:45Z Software is packaged into the test image on a branch, with only its window, the graphics card and the apps service. Its first run on an image goes now; nothing is shown yet. Found: nobody fetches the list of apps for it. The apps service will do so by itself (T516).
- 2026-12-30T06:33Z Software's first image run is part of the browser's trial now, on both processors: its own run would have stopped at a test of another service.
- 2026-12-30T09:14Z The trial run with Software in the image, x86_64: Software's own checks in G7 failed because the test's stand-in catalogue could not be built. The apps team's repair of the test is taken into the next run (T2731).
- 2026-12-30T10:47Z Software's red check in the full desktop test was the test's own fault, found by the apps' team: an earlier check had added another source with the same name, and Software was given that one's list. The test source has a name of its own now, and a name that exists already is an error.
- 2026-12-30T14:54Z In image 32, whose full run goes since 14:56Z (52774644614).
- 2026-12-30T19:30Z G7's two red Software checks on image 32 had two causes in the test: its source's tree lacked the export folder, and the image's own source filled the first page. The test now searches for its app; G7 passed whole on a hosted x86_64 runner, repairs to land on joint-33.
- 2026-12-30T19:32Z The Software test's two repairs are taken into image 33.
- 2026-12-31T04:34Z checked: Software is built from apps/app-store into the image's own app installation, in the test and development images
- 2026-12-31T04:34Z checked: It opens from the launcher, shows the catalogue through the apps service, and holds no right of its own to install
- 2026-12-31T04:34Z checked: Its helper that reads a catalogue (delivery/app-store-catalog-reader.bst) is in the image for both kinds of processor (T2069)
- 2026-12-31T04:34Z checked: Test G7 opens it on an image and reads the picture
- 2026-12-31T04:34Z checked: It is on the test PC
- 2026-12-31T04:34Z done

## Result

Software is an app of the image on both processors. Its test opens it on an image, and main's run of image 33 is green. On the test PC an app was installed and removed through it. The faults seen there are in T851.
