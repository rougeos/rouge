---
id: T1224
title: Files — Check folder navigation with Orca and the corrected table row count
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:48Z
parent: T1105
---

## Goal

The original T1105 environment had no screen reader. Kit T1122 has now exercised real Orca in a hosted session. Use its text output to check what a person would hear while browsing generated files.

Use only an isolated Linux session and current shared sources with T1112. Keep the owner’s desktop untouched. No audio, native settings changes or production code.

## Done when

- [x] Prepare a bounded replay using the existing T1105 Files trial and Kit’s hosted reader work. Identify the source revisions and distinguish the actual reader output from AT-SPI state.
- [x] Check actual row names, count, selection and action after entering a folder and going Back. Report differences to Kit. Keep any unavailable image, braille or device checks explicit.

## Log

- 2026-12-24T04:26Z started
- 2026-12-24T04:29Z Shared kit/joint-g1 at 02425fd8d has the Files first-Open repair (80247b576), Kit reader changes (2fc648b76) and the renderer pin carrying the Linux table repairs (80080eac1). The T1213 list and launcher changes are separate. Preparing one private hosted session that records AT-SPI state independently of Orca text.
- 2026-12-24T04:32Z Kit’s previous hosted log had genuine SPEECH OUTPUT lines even with Speech Dispatcher absent. The new replay checks that condition, prints the in-window line count and rejects zero. It uses the current Files contract with a private per-app data folder, separate from generated Home. Time limit is six minutes including setup.
- 2026-12-24T04:34Z Prepared the single bounded hosted command for Apps and Kit (SHA-256 d7d039bb67dbfe2579dc345eb36bc15de9d0d471b6a0bde2c8060370f939881f).
  - A simulated run exercised Open on Study with Readme.txt selected and one Back. Negative controls caught a true action reply without navigation, lost selection, an Open on a file, wrong counts including after Open, missed words and no reader output.
  - The parser read five real table lines from Kit’s previous gh-51496846763. These were Kit’s sample rows. No live Files reader trial, audio, downloads or job launch here. Apps and Kit own the hosted check.
- 2026-12-24T04:34Z checked: Prepare a bounded replay using the existing T1105 Files trial and Kit’s hosted reader work. Identify the source revisions and distinguish the actual reader output from AT-SPI state.
- 2026-12-24T04:34Z blocked: Waiting for Apps and Kit to review and run the isolated hosted Files and Orca command.
- 2026-12-24T04:34Z Verified the generated controls, including failure on zero reader lines, false counts and a lost selection. Started gh-51510205509 at 02425fd8d on arm64 with matching modules from 51506102329. Check once by 04:50 UTC if still outstanding.
- 2026-12-24T04:34Z unblocked
- 2026-12-24T04:34Z blocked: Waiting for the arm64 reader transcript from gh-51510205509 at 02425fd8d. Check by 04:50 UTC.
- 2026-12-24T04:37Z unblocked
- 2026-12-24T04:37Z gh-51510205509 failed on one wrong count. The public table reported Home with 3 rows, Study with 1 and Home with 3. Folder and file actions, the first Open and selection on Back all passed.
  - Orca formatted 20 lines in Files. Open alone was silent. When Marker.txt was selected it announced Study and Marker.txt but gave the old count of 3 rows. Back announced Home, 3 rows and Study. Speech Dispatcher was disconnected.
- 2026-12-24T04:37Z Sent the raw comparison to Kit with T1226. Prepare a growing folder as a control, keeping automatic Open and deliberate selection separate.
- 2026-12-24T04:40Z Prepared a single expanded hosted replay (SHA-256 38f9242970aca3924b93b43e4f6894b3366477732f249dd8694713c6eaff1f45). From Home after Back, Open Change, explicitly select its fifth file, then go Back once.
  - Each phase distinguishes reader words, table identity, NRows, row setsize and posinset, and filtered signal counts. Missing row attributes show as unavailable.
  - Offline controls caught the prior incorrect Study count and simulated errors in the growing folder. Only preparation and offline checks here. The coordinator handles the hosted run.
- 2026-12-24T04:40Z Confirmed the earlier transcript trips the count check. Started gh-51511071602 on the same arm64 revision and modules to compare changing folders from three rows to one and then to five. Check by 04:54 UTC.
  - This time record the table identity, each row’s position and set size if available, and counts of table, selection and child notifications. No raw event payloads.
- 2026-12-24T04:40Z blocked: Awaiting gh-51511071602. Check at 04:54 UTC if necessary.
- 2026-12-24T04:44Z unblocked
- 2026-12-24T04:44Z The expanded command exited 124 at 111 seconds, consistent with the 110-second package download limit. The reader and Files never ran.
  - Retried the same trial in gh-51511646459 with stage markers and a 210-second download limit. The reader checks are unchanged. Check by 05:00 UTC if still outstanding.
- 2026-12-24T04:44Z blocked: Awaiting the growth comparison in gh-51511646459. Kit T1226 is investigating the original result.
- 2026-12-24T04:48Z unblocked
- 2026-12-24T04:48Z Read the 33 Files speech lines from gh-51511646459. The same table exposed 3, 1, 3, 5, 3 rows through AT-SPI and each row’s set size agreed. Orca gave 3 every time.
  - Study opened silently. Selecting Marker.txt named Study and Marker.txt. Change opened with the wrong count before selection and its fifth item spoke as Echo.txt. Both Back actions selected and spoke the right folder.
  - Shared the observations, including the descendant child changes and table notifications, with Kit for T1226.
- 2026-12-24T04:48Z checked: Check actual row names, count, selection and action after entering a folder and going Back. Report differences to Kit. Keep any unavailable image, braille or device checks explicit.
- 2026-12-24T04:48Z done

## Result

Orca reported the original three rows after opening both a smaller and a larger folder. The first Open action, spoken names after selection, and both returns to Home worked. The reader check failed on counts and Kit is tracking the fix in T1226.

The comparison used real Orca text output and the public accessibility tree on hosted arm64. It did not test audio, braille, physical devices or the installed image.
