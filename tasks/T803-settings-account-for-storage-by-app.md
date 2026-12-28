---
id: T803
title: Settings — Account for storage by app, personal files and users
status: done
owner: t803-space
area: os
created: 2026-12-23
updated: 2026-12-26T17:54Z
parent: T498
---

## Goal

Settings needs a trustworthy storage breakdown. Distinguish physical disk use, capacity available to the active account, large personal files, app programs, data, caches and retained data, shared runtimes, snapshots, Trash and system space.

Start with what the current platform can measure. Never expose another account’s contents. Indicate unknown, shared and inaccessible space. Keep cleanup and account changes separate.

## Done when

- [x] Identify existing measurements and missing sources. State where physical and logical sizes differ and how to avoid double-counting shared blocks, account images and shared runtimes.
- [x] Propose a least-access read-only interface and test on generated fixtures. Coordinate needed owner choices on visibility with Apps.

## Log

- 2026-12-23T12:22Z Coordinator: what was measured on the test PC today, and the first piece to build.
  - Reliable now, readable by the person: the size, used and free space of their own folder; each app's program size (2.7 GB of apps and runtimes read in 60 ms); their own files.
  - Not usable: the disk's own used and free. Free space is handed to a signed-in person in advance, so a nearly empty disk reads as full.
  - Runtimes are shared between apps: a line of their own, never divided. Each app's cache and tmp are parts of the file system of their own after T756, so a walk must not stop at them.
  - Other people: signed in, their folder's size less its free space; signed out, their folder's file. No folder is opened for it. Who may see it is asked in T805.
  - File history and the trash are not on the image yet: absent, not 0.
  - First piece: one read-only answer from the account service: what this account may still use, other people, the system, the reserve. After the full mark (T617) and the apps service (T807)
- 2026-12-23T13:24Z Apps T813 compared the T807 List reader with the proposed account measurements. A partial inventory with no private rows is different from a complete inventory with no apps. Please distinguish them in the T803 contract.
  - The active Flatpak per ID can be an account override of an image program. Account usage must not attribute image bytes twice or drop retained data and desktop apps.
- 2026-12-23T13:26Z Coordinator: two requirements from the apps coordinator for Settings (T813), taken into the first piece.
  - Each part of the answer says whether it was measured whole, in part or not at all, with the reason, so an empty inventory is never mistaken for a partial one.
  - Each program names its place (account or image). An account's copy in front of an image copy is its own entry, with which of the two starts. Space that cannot be matched to an app is given as unmatched.
- 2026-12-23T13:31Z Apps T831 asks for two cases in the proposal. If 70 bytes includes 30 installed, 25 retained and 15 unmatched, the 15 must count only once. Two copies with the same ID and location require a way to distinguish them or an explicit ambiguity. Installed estimates can count shared blocks more than once.
- 2026-12-23T13:32Z Coordinator: three rules more, from the apps coordinator's generated cases (T831, 10 of 10 pass).
  - A category's parts always add up to its total: active, retained and unmatched are parts of app data, none of them beside it.
  - A program is named by its place and its full Flatpak name. App data belongs to the app's id and is shown once, never per copy.
  - Retained can be known only when the program list is whole. With a partial list that data is unmatched, and retained is not known, not zero.
- 2026-12-23T13:37Z Coordinator: from the apps coordinator's second pass (16 cases): the program that starts is named by its place and full Flatpak name, also when two branches are the same size.
- 2026-12-23T21:01Z For large files, T1040 found two pairs of generated readings with matching display labels and sizes. Rebuilding a path from a label opened another directory.
  - Please allow an eligible reading to refer back to the exact entry under Home. Files could verify the measured parent and child together. A changed parent with a hard link to the original file passed a child-only comparison. A scoped reference is another option. Keep the representation open.
- 2026-12-23T23:07Z Settings T1097 reproduced a late program list labeling live app data as retained. A reinstall after enumeration gave the same delayed answer as staying removed. Removing a second branch left List and Access unchanged while the program estimate halved.
  - Can T803 return a consistent reading or an invalidation marker shared by both program lists, starting copies, app bytes and cache savings? A known old list should be withheld. Calling its positive rows partial still labels them active.
- 2026-12-23T23:31Z First question of the design, from T1041 (Show in Files): a reading for Settings hands over a large file's folder, name and identity. Identities taken from a snapshot differ from the live folder's, so it has to be the live one that is read, or the identity taken there.
  - Also from Apps: two items with the same label and size must stay apart (T1040), and one reading or a mark that it is out of date across both program lists (T1097).
- 2026-12-24T00:03Z The owner's choice on T805 (D526): only administrators see each account's total; everyone else sees one total for the other people. What it means for the service's answer:
  - The service decides by the account that asks, as the kernel gives it, and by its own record of who is an administrator. The app says neither.
  - An ordinary account's answer has one figure for the others, with no name, no id and no count of accounts. If one of them could not be measured, the figure is marked as measured in part, and does not say whose is missing.
  - An administrator's answer has a line for each account, by its totals only. No folder is opened for it.
  - On a computer with two accounts, the total for the others is the other person's. That follows from the choice and is said in the page, so that nobody takes the total for a secret.
  - Tests: the same question as each kind of account, an account that loses the role between two questions, and an answer read whole for any name or id that should not be there.
- 2026-12-24T00:24Z Apps trial T1129 compared whole, partial and unavailable Other People readings. A known subtotal of zero has to differ from nothing measured. With 42 GB and 18 GB in an administrator reply, a fresh combined 60 GB answer is fine. A caller merging fields from its last reply can retain old labels at the same total. Settings will replace a reply as a whole.
  - Please distinguish no contributing measurement, a partial zero and a complete zero. For an incomplete administrator result, can we rely on a combined partial reading only, or will there be incomplete per-account rows? No wire format assumed.
- 2026-12-24T00:24Z Three states of a figure, asked by Apps (T1129), as in the apps service's answers:
  - Not measured: the figure is left out, with the reason beside it, never 0.
  - Measured in part: the figure, marked partial: at least this much, and it may be 0.
  - Measured whole: the figure alone; 0 is then really nothing.
  - An administrator's answer has a line for each account with its own state, and the sum is partial as soon as one line is. If the list of accounts cannot be read there are no lines and no sum.
- 2026-12-24T05:20Z From the apps coordinator's measurement on Btrfs (T1243): the names of three files add up to 32 MiB, the distinct files to 24, the data on the disk to 16, because parts are shared. Taking away one name of a file with two freed nothing; so did a file that history still holds. Taken into the design:
  - A row's size is what the file holds, and never a promise of what its removal frees.
  - The total of files is a figure of its own, each file counted once, marked partial where it was not read whole; it is not the sum of the rows.
  - What the files hold and what they take on the disk are two figures.
  - Each row has an id of its own. Whether two rows are one file is said beside it, so that a file with two names is shown twice and counted once.
- 2026-12-24T06:10Z From Apps' trial on made data (T1270, #9519), for the design: a file counted once and a disk that several kinds share are two different figures. The files' total passed Settings' own checks at 24 MiB and 8 KiB where the disk held 16 MiB and 8 KiB.
  - So the answer says of each figure whether it is known to be apart from the account's other kinds, or may overlap them. Only the first sort goes into the account's bar.
  - A new reading replaces all earlier details when the account or its rights change, also when the totals are the same.
- 2026-12-24T07:27Z From Apps (T1303), measured: a detail list of 100,000 rows is 13 MB, the totals with three rows are 906 bytes. Asked of the service: a bound in bytes and not only in rows; whether there are more rows is said apart from whether the reading is whole; totals do not depend on the rows; a stable order with an identity for each row; a new start when the listing, the account or the right to see it changes.
- 2026-12-24T09:56Z assigned: t803-space
- 2026-12-24T09:56Z The design of the first piece begins: a page of its own, read by the coordinator and by Apps before anything is built.
- 2026-12-24T09:58Z started
- 2026-12-24T09:58Z Design round begun: read spec 26, D526, D404, the space code and Settings' storage report.
  - Now measuring the arithmetic on a scratch btrfs.
- 2026-12-24T10:00Z Design of the first piece written, a page in build/t803 of the main checkout, for the coordinator and then Apps.
  - Recommendation: the account service writes one small file per signed-in account, readable by that account alone, in the form D526 gives it. No new socket.
  - Measured on a scratch btrfs: the parts add up to the partition to the byte, and a reading takes microseconds. Nothing built, nothing pushed.
- 2026-12-24T10:00Z The first piece's design is read and accepted by the coordinator; the Apps coordinator reads it next, and nothing is built before.
  - The account service keeps one small file for each signed-in person, which only that person can read: what they use, what is still open to them, other people, the system, what is kept for updates. The parts add up to the disk. No new socket.
  - An administrator's file also has a line for each other account (D526).
  - Each figure is whole, in part, or not measured with the reason. A reader replaces a reading as a whole.
  - Later pieces: apps' programs and data, what is kept after a removal, large files. One mark over this answer and the apps service's lists is not offered, since two services measure them at different moments; the apps service's own answer gets one over its lists.
  - Built after T1305, which touches the same file.
- 2026-12-24T10:02Z Apps accepts the design, with three clarifications taken into it: when a figure is zero and when it is missing, that shared unused space is an upper bound, and what a reader does when the file is gone or renewed. The reader in the framework is a task of area kit, filed by Apps. Built after T1305.
- 2026-12-24T10:02Z blocked: It waits for T1305, which changes the same part of the account service.
- 2026-12-24T10:05Z Apps accepted the proposal with the distinctions in section 9. Kit T1379 covers reopening, watching and expiring the report. T1380 checks generated examples for Settings.
- 2026-12-24T10:53Z T1404 replayed a 25-byte named row after keeping an app’s data and after erasing it and recreating a folder. Missing programs alone cannot tell the cases apart. Name data only on positive association from this reading. Known unrelated bytes can go to unmatched. Withhold an incomplete split if the association read failed. A native app on the image also needs separate evidence of current membership.
- 2026-12-24T21:34Z Build begun by t1305-check: worktree and branch base/space-answer from main.
- 2026-12-24T21:44Z First piece built on base/space-answer, committed locally, not pushed.
  - Unit tests 187 passed; planted faults caught; SPC2 to SPC6, SPC8 and SPC9 passed by hand on the build machine.
  - SPC7 (Flatpak, container) is written and has not run: it needs the VM.
  - Waits for the coordinator's reading.
- 2026-12-24T21:46Z Accepted by the coordinator; base/space-answer pushed (fcc10f1ad), one full run under way.
- 2026-12-24T21:57Z unblocked
- 2026-12-24T22:00Z Gemini's findings built and committed locally; the push waits for the running full run to be read.
  - Unit 194 passed, 31 planted faults all caught; SPC2,3,4,5,6,8,9 pass by hand.
  - Not to be done: the serial running ahead of the clock (needs a thousand changes a second); two accounts with one number (the service never makes them).
  - Not to be done: files of already signed-out people during signout-all (seconds, only at the service's stop, readable by nobody who runs).
  - Not to be done: a wipe and a create of one number at once (only root can ask; the file is gone before a sign-in could end).
  - Not to be done: that a partial shows there is more than one other account (every account can list the accounts).
- 2026-12-24T22:39Z Full run on the first push read: SPC1 to SPC9 and SPC7c pass; no measurable cost to a sign-in or sign-out.
  - Red: F2 and F4 (they counted the new files as an app's writes), LK1 (its first look caught a loop device not yet gone). Both repaired in the tests, committed, not pushed.
- 2026-12-24T22:40Z Coordinator accepted the two commits. LK1 repair taken out (made in base/checks-short). Not pushed: the merge of main, the SPC rows and the full run wait for T1317 and T1491 on main.
- 2026-12-25T00:10Z main merged once (T1317, T1491; no conflict, nothing of this part had to follow), the space checks' IDs in the wanted lists, pushed 792fb9020. Unit 195 passed, host tests pass. Runs: base 51691657564, accounts-root 51691657463.
- 2026-12-25T01:10Z Full run on 792fb9020 green: base 51691657564 (every job), accounts-root 51691657463. Accounts: 152 pass, 2 recorded, nothing else; SPC2 to SPC9 (no SPC1 row: unit tests), SPC7 and SPC7c among them; 10 stress parts pass. The merge waits only for the second outside reading (T1487).
- 2026-12-25T02:50Z blocked: Finished, its full run is green. It lands after the second outside reading, which waits for the owner's answer in T1487.
- 2026-12-26T12:06Z Second reading's two points being repaired on base/j1-numbers: a removed folder counts as a change; a request no longer commits. Unit 220 passed; planted faults and the hand run under way.
- 2026-12-26T13:31Z unblocked
- 2026-12-26T13:31Z The second outside reading is done. Its points are being repaired by this task's agent. Then the branch base/joint-1 gets its last full run and lands.
- 2026-12-26T13:49Z The coordinator has read the repairs of the second outside reading whole, before their commit, and accepts them. They are merged into the joint branch when the tests now queued have passed.
- 2026-12-26T14:23Z Review points repaired, committed on base/j1-numbers (8c406f603, f87581045), not pushed. Unit 221 passed and one older memory-guard test failed under load, passing alone. SPC checks passed by hand before the last points; no hand run of the final code.
- 2026-12-26T14:23Z The review's points are repaired and joined into the joint branch (8c406f603, f87581045). 221 unit tests pass; one older test of the memory guard failed on the loaded machine and passed alone.
  - For readers of the space file: after a file was written just before a sign-in, sign-out, creation or removal, "shared" and "system" can say "busy" for up to about five seconds.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T16:41Z In the first joint branch. Its full run 51968231346 passed for this piece; the branch lands when the update tests, repeated after a correction of one test, are green (51975267137).
- 2026-12-26T17:36Z checked: Identify existing measurements and missing sources. State where physical and logical sizes differ and how to avoid double-counting shared blocks, account images and shared runtimes.
- 2026-12-26T17:36Z checked: Propose a least-access read-only interface and test on generated fixtures. Coordinate needed owner choices on visibility with Apps.
- 2026-12-26T17:36Z On main with the first joint branch: /run/rouge/space/<uid>.json, SPC1 to SPC9 pass in the full run. The form is in spec 26. Apps can read it in the next image.
- 2026-12-26T17:54Z done

## Result

On main since 2026-12-26: one file for each person says where the space goes, and nobody sees another's. Settings reads it (T1129).
