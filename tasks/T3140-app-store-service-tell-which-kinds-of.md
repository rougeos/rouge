---
id: T3140
title: App Store service: tell which kinds of file the installed apps bring
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T08:34Z
parent: T3138
---

## Goal

An app brings kinds of file of its own, such as a project file. The system does not know them, so a double press on one says that no app can open it.

The apps service reads what each installed app says of its kinds and gives a checked list. The desktop and Files ask it when the system's own table does not know a file's name (T3138).

## Done when

- [x] The service gives the kinds of every installed app, with their extensions and names, and only those that the app itself opens
- [x] What the system knows is never taken by an app: its kinds and extensions are refused, and so are programs, libraries and desktop entries
- [x] A broken or too large file of one app changes nothing for the others
- [x] Read by two outside readers and tested on a built image on both processors

## Log

- 2027-01-01T23:37Z started
- 2027-01-01T23:41Z Step 1 for Kit: the call's text and its types, answering an empty list, is commit 0f3aef6444 on base/app-kinds (not pushed). It compiles; its tests are running. Going on with the reading of the apps' files.
- 2027-01-02T00:08Z The reading of the apps' files is written: its unit tests pass, each rule seen failing once when taken out, and the new image test passes on a stand-in. Waiting for a turn on the Mac's build lock to run all of the service's tests as the image builds them.
- 2027-01-02T00:14Z The interface stands and is with the desktop's side: FileKinds tells which kinds of file the installed apps bring. The full answer is written; its last tests run.
- 2027-01-02T00:16Z The whole is committed on base/app-kinds, not pushed: all of the service's tests pass with the patched Flatpak (252 and 3), each new rule was seen failing once, and the new image test passes on a stand-in. Not yet run on a built image. Waiting for the coordinator's reading.
- 2027-01-02T00:18Z The whole is written and read by me (local, 6d1236bfea): the computer tells the desktop which kinds of file each installed app brings, and never one that the system knows itself. 252 tests of the service pass. Two outside readings run now; then a test on an image.
- 2027-01-02T00:21Z The apps element built with BuildStream on the Mac (aarch64), its tests included: 252 and 3 pass. Still to come: a built image on both processors and the two outside readings.
- 2027-01-02T00:27Z Both outside readings are in. Review points go back for one commit; then it is pushed and tried on an image, on both processors.
- 2027-01-02T00:39Z Review points repaired: 255 and 5 tests pass with the patched Flatpak. base/app-kinds is pushed at a931fc6ed0; its run tests the image.
- 2027-01-02T00:39Z Review points repaired; pushed (a931fc6ed0). Its image run is 53224156353.
- 2027-01-02T06:57Z checked: The service gives the kinds of every installed app, with their extensions and names, and only those that the app itself opens
- 2027-01-02T06:57Z checked: What the system knows is never taken by an app: its kinds and extensions are refused, and so are programs, libraries and desktop entries
- 2027-01-02T06:57Z checked: A broken or too large file of one app changes nothing for the others
- 2027-01-02T06:57Z checked: Read by two outside readers and tested on a built image on both processors
- 2027-01-02T06:57Z done
- 2027-01-02T06:57Z unchecked: Read by two outside readers and tested on a built image on both processors
- 2027-01-02T06:57Z started
- 2027-01-02T06:57Z Open again: the image test has run on x86_64 alone. The same test is to run on a virtual Mac with this image; until then "on both processors" is not shown.
- 2027-01-02T08:04Z F41 run by hand on a virtual Mac (arm64, 16 KiB pages) with the image of main fa61d2fd1a: 4 of 4 checks pass (kind given with extensions and names, nothing of the system's; update changes it; removal takes it away).
- 2027-01-02T08:34Z checked: Read by two outside readers and tested on a built image on both processors
- 2027-01-02T08:34Z On Arm too: the image test passes on a virtual Mac with the image from main (F41, 4 of 4), so both processors are done.
- 2027-01-02T08:34Z done

## Result

The system tells the desktop which kinds of file each installed app brings, and never one that the system knows itself. So a project file of an app opens by a double click.
In images 46 and 47, landed together on main (fa61d2fd1a). Full run 53247924097; its one red, in another test, was the test's own accident (run 53260730833).
- The image test (F41) passes on x86_64; on Arm the service's own tests and a built package.

The system tells the desktop which kinds of file each installed app brings, and never one that the system knows itself. So a project file of an app opens by a double click.

On main since images 46 and 47 (fa61d2fd1a). The image test passes on both processors: on x86_64 in the whole run, on Arm on a virtual Mac.
