---
id: T3118
title: Disk space is low: say what follows, in the notice and in Storage
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:23Z
parent: T1781
---

## Goal

The owner, 2027-01-01, on T2865: “We will need to show some sort of low disk space warning when <10GB free that explains some of the consequences (through a notification probably+ a notice in the Storage page of the settings).”

The notice is there already (T1781): under 10 GB “Disk space is low” and “Delete files you no longer need.”, and under 2 GB “The disk is almost full”. It names no consequence under 10 GB, and it leads nowhere.

Two things are wanted. The notice says in one sentence what follows, and a press opens Storage in Settings. Storage shows the same state at its top for as long as it lasts, with what follows and where to begin.

What follows, as facts from the base system: an app may not be able to save when the space is used up. Once swap files are in the image (T2785, D583), fewer apps can stay open under 10 GB, and Rouge asks sooner to quit one. That last sentence is shown only from that image on.

The notice and the page have to go by the same figure, the person's own free space in the space file of the account service.

Kit does the notice, Apps the page (T802 has its design with the owner).

## Done when

- [x] The notice under 10 GB says what follows from it, and a press opens Storage
- [x] Storage shows a notice of its own under 10 GB, by the same figure, and it goes when there is room again
- [ ] The owner has seen both designs
- [ ] The sentence about fewer open apps comes with the image that has swap files

## Log

- 2027-01-01T21:27Z Apps draws the notice at the top of Storage now, in the preview of T802, so that the owner sees it with the page. Words proposed to Kit, so that notification and page say the same. The sentence about fewer open apps stays out until OS names the image.
- 2027-01-01T21:27Z started
- 2027-01-01T21:28Z Settled with Apps: the same words in the notification and on the Storage page, and the owner sees both at once, in T802's round.
  - Under 10 GB: “Disk space is low”, “7.4 GB is left. Once it is used up, apps may not be able to save your work.” Under 2 GB as today
  - A press on the notification opens Storage
- 2027-01-01T21:28Z New words under 10 GB are on kit/t3118-low-space with a canvas entry 'Little disk space'; the picture waits for the macOS module from a hosted job.
- 2027-01-01T21:38Z The notification is drawn with the new words, light and dark, and looked at by the coordinator. Apps shows it to the owner with the Storage page, in T802's round
  - The line is exactly 10 GB for the notification and the page, as the owner said and as swap has it. Until now it was 10 GiB, which reads as 10.7 GB
- 2027-01-01T21:39Z Both designs are with the owner in one round, in T802: the page’s notice, and a picture of Kit’s notification. Both go by the same figure, what the person can still use, under 10,000,000,000 bytes, which is also where swap stops growing.
- 2027-01-01T21:40Z Pushed to kit/t3118-low-space: line at 10 GB on every disk, the new sentence, a press that opens Storage once Settings has the page, translations (drafts). Node checks 65/0. Hosted run of the part under the compositor is next.
- 2027-01-01T21:59Z Kit's half is ready to land: kit/t3118-low-space at 8c6a915f06.
  - Under our compositor on a hosted runner, part notices: 65 PASS, 0 FAIL (gh-53204453389). The notice is no button while Settings has no Storage page.
  - With 'storage' put in the list of built pages for that one job: 65 PASS, 0 FAIL, and a press on the notice asked Settings for rouge-settings:storage and the notice went (gh-53204471421).
  - Left: Apps adds 'storage' to BUILT_SETTINGS_PAGES with the page; the sentence about fewer open apps waits for the image with swap files.
- 2027-01-01T23:23Z checked: The notice under 10 GB says what follows from it, and a press opens Storage
- 2027-01-01T23:23Z checked: Storage shows a notice of its own under 10 GB, by the same figure, and it goes when there is room again
- 2027-01-01T23:23Z On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947). The designs are with the owner in T802; the sentence about fewer open apps waits for the image with swap files
