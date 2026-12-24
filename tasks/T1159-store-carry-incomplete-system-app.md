---
id: T1159
title: Store — Carry incomplete system app readings through the Kit apps reader
status: done
owner: t656-app-package
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
parent: T1156
---

## Goal

When the system app list cannot be read, Apps needs to preserve known account apps without suggesting the system supplied none. T1156 reproduced an unknown update turning into an available update. The current reader requires a boolean in_image and ignores additional coverage information.

Agree with OS on the answer for List and Look. Carry the difference between a confirmed empty list and an incomplete one to Store and Settings.

## Done when

- [x] Demonstrate complete, empty, incomplete and failed results through the public reader. Cover an account app with a possible second copy on the image, a delayed Look and the agreed behavior with an older service.
- [x] Give Apps the public types and migration guidance. Exercise both Linux targets.

## Log

- 2026-12-24T01:43Z assigned: t656-app-package
- 2026-12-24T01:44Z started
- 2026-12-24T01:44Z Agreed with the OS side's coordinator (its last word of 01:43Z):
  - List has one field at the top, always there, image_apps: known or not-known. The rows keep in_image as a yes or no, so the reader on main keeps working and no order of landing matters.
  - In the reader: with not-known, or with no such field (an older service), a row's false reads as not known; true stays true.
  - The service says update_missing and can_missing: not-known where it depends on an image it could not read.
  - Work starts on a branch of its own, from the seventh joint tree.
- 2026-12-24T01:46Z checked: Demonstrate complete, empty, incomplete and failed results through the public reader. Cover an account app with a possible second copy on the image, a delayed Look and the agreed behavior with an older service.
- 2026-12-24T01:46Z The reader is written and pushed: kit/t1159-image-apps 27948c9c3.
  - Plain tests over the package's fake service: read, none, not readable, an older service, a failed call, a Look asked by itself; six faults put in, all seen.
  - The reader also takes the service's own new interface file and its two examples (T1158), as they are before their run on an image.
  - Hosted runs on arm64 and x86_64 are going: gh-51485401714, gh-51485450332.
- 2026-12-24T01:48Z checked: Give Apps the public types and migration guidance. Exercise both Linux targets.
- 2026-12-24T01:48Z Both architectures pass at 27948c9c3 (gh-51485401714 arm64, gh-51485450332 x86_64): types, the system package 91, the App Store 40, Files' removal 9, no failure.
  - Not seen yet: the service's answer from a real image whose apps cannot be read. That comes with T1158's run.
  - Ready for the coordinator.
- 2026-12-24T02:58Z The service's interface file is on main (T1158): the test's stand-in lines are gone, on kit/t1159-service-file.
  - The test now reads the file by its settled name only, with no stand-in for the two new fields.
  - New: every answer recorded from the service (os/tests/apps-service-answers) is read, and nothing in it is lost as not known.
  - 13 tests pass on the Mac, none skipped; three faults put in the reader are each seen by both tests.
  - Only a test changed, so no hosted run was made.
- 2026-12-24T04:20Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z done

## Result

On main in 381dab0ba and 2b7ac522e; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
