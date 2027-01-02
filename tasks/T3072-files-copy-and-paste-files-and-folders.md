---
id: T3072
title: Files: copy and paste files and folders
status: in-progress
owner: apps-files
area: apps
created: 2027-01-01
updated: 2027-01-02T03:44Z
waiting: the owner
preview: canvas kit/files-copy-open: Try Copy and Paste; Try it with no window for a quick paste; A folder copy cut off by a sign-out, at the next start; A folder stopped, incomplete and out of space; Proposed: when the clipboard refuses
---

## Goal

The installed Files has no way to copy or move a file: no menu item, no key, no drag. Found in the sweep on image 40, 2027-01-01. New Folder, Rename, Move to Trash and opening are there.

The engine for it is largely written and decided: requests kept in Files’ database (D529), one window for all transfers (D550), the names of folder copies (D536), stopping one (D549), moves between disks (D548), drags (D563). What is missing is the way in. T797, T856, T1155 and T2283 wait for it.

First Copy and Paste inside the personal folder. Moving, dragging and other disks come after.

## Thread

- 2027-01-01T20:57Z agent, iteration 1: Does copy and paste in Files feel right, and should a quick paste open a window?
  - Files can now copy and paste files and folders, with the keys, the menu bar and a right-click. Everything in Open Preview works on made-up files.
  - In “Try Copy and Paste”:
  - Click Holiday plan, press Command-C, then Command-V. “Holiday plan 2” appears beside it.
  - Right-click Large recording and choose Copy. Open Documents, right-click the empty space and choose Paste. This one is slow on purpose: the cross beside it stops it.
  - Copy Reading list and paste it in Documents, where that name is taken. You are asked what to do.
  - Copy Photos and paste it in Backups. A few of its files can’t be read, and the window says how many were copied.
  - The choice: as it is now, a small window with the progress opens for every paste, even one that is done at once. It closes by itself three seconds after the last copy. “Try it with no window for a quick paste” opens it only if the paste is still going half a second after you press Paste, or at once if there is a question or a problem. The new file is then selected, so you see where it went. I’d take this second one.
  - The other three examples are about words. One is what you see after signing out in the middle of a copy: it doesn’t go on by itself. One shows folders of which only a part was copied. In the last, press OK to go through what Files says when copying or pasting isn’t possible. Tell me any sentence you would change.
  - “Not all permissions and details were kept” will be rare. It is for a disk that can’t store who may open a file, or the tags on it.
  - Pasting between Files and other apps comes later.

## Done when

- [x] What exists and what is missing is written down, with the smallest first piece that a person can use
- [x] Copy and Paste in the Edit menu, by their keys and in an item’s menu copy files and folders from one folder to another, and an existing item is never replaced unasked
- [x] A long copy shows its progress in the approved window (D550), and can be stopped
- [ ] Seen on an installed image, on both processors

## Log

- 2027-01-01T16:00Z started
- 2027-01-01T16:13Z Read and measured what is there. The queue copies files safely: a taken name, a full disk, a cancel and a kill left the existing and the destination as they should (runs 53163170323, 53163400120; 179 transfer tests pass on arm64, run 53163695792).
  - Nothing in the running app puts work in the queue. Folders are refused: no folder copy is written yet.
  - The approved transfer window and conflict rows are built and checked on kit/apps-transfer-zoom, never landed. Proposed first piece: bring them to today's code with Copy and Paste of files in the personal folder, then the folder copy.
- 2027-01-01T16:13Z checked: What exists and what is missing is written down, with the smallest first piece that a person can use
- 2027-01-01T16:14Z Plan read and accepted. What the owner approved in T797 (the window, the sidebar’s summary, a name that is taken, the question at Quit) is built on kit/apps-transfer-zoom and was never landed; it is brought over now, with Copy and Paste for files, for desktop 94. Folders follow at once, by a second agent: no folder copy is written yet.
  - Work cut off by a crash or a power loss leaves the original alone and no partial file. Files does not report it until the notice in T1689 is approved, though D524 asks for it. The record of it is kept.
- 2027-01-01T16:14Z Kit makes the clipboard for files for desktop 94 too (T3076), and its shape is agreed. So Files keeps no memory of its own of what was copied: the system’s clipboard is the one place, also between two windows, and a paste takes the file as it is at that moment.
- 2027-01-01T16:22Z Brought the approved transfer window and sidebar over to kit/files-copy (0a5d14db2c).
  - File Copy and Paste written on top (d5227b4da4), with an in-app stand-in for Kit's clipboard. Linux checks running.
- 2027-01-01T16:23Z The approved window for transfers is brought over onto desktop 93’s code (kit/files-copy, 0a5d14db2c), and Copy and Paste for files is on top of it. A second agent writes the copying of whole folders, with no interface of its own, on kit/files-folders.
- 2027-01-01T16:34Z Folder copy engine written on kit/files-folders, with no interface; types pass on the Mac. Running its tests on btrfs and ext4, both processors.
- 2027-01-01T16:53Z Copy and Paste of files are written on kit/files-copy (eb513dee05): window check with real keys, transfer tests on btrfs and ext4, canvas pictures. Final hosted runs under way.
- 2027-01-01T17:05Z Folder copy engine passes on btrfs and ext4, arm64 and x86_64: 227 of 227, none skipped (runs 53168495938, 53168493546), head 04ac545563. It has no interface; Paste still refuses folders until it is joined. 20,000 small files take 11 to 62 seconds, nearly all of it the file copies.
- 2027-01-01T17:05Z Copying whole folders is written (kit/files-folders, 04ac545563) and passes 227 of 227 with real files on btrfs and ext4, on both processors (53168495938, 53168493546). It is being joined with Copy and Paste.
  - 20,000 small files take 11 to 54 seconds, nearly all of it for writing each file safely to the disk. Copying several at once may be faster; not tried.
  - Extended attributes and access lists are not copied, as for single files today.
  - Before it goes to Kit, somebody who did not write it reads the whole for loss of data.
- 2027-01-01T17:05Z What a copy loses until Kit’s T3079: extended attributes and access lists, for example where a download came from. The original always stays, as Files does not move between disks yet; that move (D548) waits for T3079 too.
- 2027-01-01T17:18Z Joined the folder engine into kit/files-copy (69e7bc91a3): Paste takes folders. Hosted checks under way. Show in Files (D549) for a stopped folder is not done yet.
- 2027-01-01T17:27Z Joined state at 69e7bc91a3 is checked on both processors: Files suite, transfer tests on btrfs and ext4, window check with real keys.
  - Not done: Show in Files on a stopped folder, Kit's clipboard, an installed image.
- 2027-01-01T17:27Z Copy and Paste take files, folders and both together (kit/files-copy, 69e7bc91a3). Files’ suite passes on both processors (53171750242, 53171764564), the copying with real files on btrfs and ext4 too (53171776591, 53171779105), and real keys in the window (53171757671, 53171772865).
  - A reader who did not write it now looks for any way to lose data.
  - The owner’s preview is being prepared: the menus, the window for transfers with its new sentences, and four sentences for when the clipboard refuses.
- 2027-01-01T18:14Z Review of kit/files-copy at 69e7bc91a3: nothing found that replaces or removes a person's files.
  - To settle before it ships: a half-copied folder left by sign-out or a crash is never reported; Finished comes before the last entries are on disk (199 of 200 after a simulated power cut).
  - Also: pasting thousands of files takes time that grows with the square of the count; some Incomplete and Not copied words are untrue; a folder stopped early is called a file.
  - Probes on kit/files-copy-review, runs 53173665178 and 53175598972.
- 2027-01-01T18:15Z Read by somebody who did not write it, who tried to make it lose data. Nothing that exists is ever replaced, merged into or removed. Before it lands these are repaired:
  - A folder whose copy was cut off by a crash or a sign-out says so when Files opens again. So far nobody said it, and the originals could be deleted in good faith.
  - Finished is said only once everything is safely on the disk.
  - Thousands of single files take far too long.
  - Two sentences that are not true in rare cases.
- 2027-01-01T19:15Z Reviewer's findings 1 to 6 are fixed on kit/files-copy (82b33018de), each with a test.
  - A folder copy that was cut off is said at the next start; its folders are written out to disk before it is called copied; many items now take time in step with their number (1,000 in 5 s, 4,000 in 10 s, 16,000 in 52 s); a stopped or incomplete folder has Show in Files.
  - Node tests 1,123 pass, 0 fail, 5 skipped, and the Files window check 240 pass, on both processor types. Quit during a copy is covered by the queue's test only, not in a real window.
- 2027-01-01T19:23Z Everything that the reader found is repaired (82b33018de), and the same reader looks again.
  - After a crash or a sign-out Files says at its next start which folder was cut off, with the count, and leads to it.
  - Finished comes when everything is on the disk: 200 of 200 after a simulated power cut.
  - 4,000 loose files take 10 seconds instead of three minutes.
  - 1,123 tests, 241 with real files on two file systems, and 240 in the window pass on both processors (53185572916, 53185588931, 53185604781, 53185607612, 53185647105, 53185654945).
  - The preview is nearly ready for the owner; the coordinator sent back two things in it: a folder’s row has a file’s icon, and the clipboard’s sentences are to be shown where they would appear.
- 2027-01-01T19:23Z Kit makes windows that open by themselves leave the keyboard where it is (T3100, desktop 95 or sooner). Until then the variant without a window for a quick paste also avoids it. Which of the two it is stays the owner’s choice, in the preview.
- 2027-01-01T19:46Z Handoff at kit/files-copy 28debe5179: folder rows show the folder's icon; one switch brings the transfer window only after half a second (off by default); the preview's entries were driven with real keys. Left: the refusal entry does not draw off screen; btrfs and ext4 to be run again.
- 2027-01-01T19:50Z Second reading, at 82b33018de: nothing loses data, and the repairs hold on both file systems (53187387145, 53189395940). One new thing stands in the way: after a cut-off copy, Show in Files can lead to another folder that has taken the name since, and a person could delete that one. The made folder’s identity is saved and compared before showing, and where nothing can be found Files says so (D549).
  - What changed after that reading (28debe5179) is read too before it lands.
  - The owner’s preview works with real keys (53189353735), but for the clipboard’s sentences, which are being repaired.
- 2027-01-01T19:54Z Carried on by a fresh agent at 28debe5179. First Show in Files compares the folder it made before it shows one, then the preview's last entry, then both processors and both file systems again.
- 2027-01-01T19:58Z Show in Files now saves the made folder's identity as soon as the folder exists, shows only that folder, and says where it cannot be found. A quick paste selects the new item after Keep Both too. Node tests and types pass on the Mac.
- 2027-01-01T20:00Z The preview entry for the clipboard's sentences draws its still again: its dialog was not inside a preview. Hosted checks started at bab3dc5d5a: Files suite 53191614204 and 53191633560, window check 53191624819 and 53191642190, btrfs and ext4 53191649299 and 53191646952.
- 2027-01-01T20:04Z Drew the preview's five entries in English and German, light and dark, and looked at each. The clipboard's proposed sentences are English in the German stills, as they are not in the app. The preview branch follows at bab3dc5d5a.
- 2027-01-01T20:05Z Kit's copies that keep attributes, permissions and access lists (T3079) are read and go into Copy and Paste now. The owner's preview stays on the commit before, as it needs no new native build. Copy and Paste is expected in desktop 95: it also needs the owner's word on the preview and the system's clipboard (T3076), which is being repaired.
- 2027-01-01T20:09Z Merged Kit's copy engine (2c4d8daf57) into kit/files-copy: copies keep permissions, attributes and access lists (T3079). The preview branch stays at bab3dc5d5a. Hosted checks started at 83a3523081: Files suite 53192719613 and 53192761905, window check 53192740728 and 53192780781, btrfs and ext4 53192785482 and 53192787840.
- 2027-01-01T20:37Z Hosted checks at 83a3523081 on both processors: Files suite 1140 pass, 0 fail, 8 skipped (53192719613, 53192761905); window check 242 pass (53194314170, 53194335584); btrfs and ext4 261 of 261 and the power cut held (53192787840, 53192785482).
- 2027-01-01T20:39Z Show in Files now leads only to the folder that the copy made, and says so when it cannot find it. Copies keep permissions, attributes and access lists (Kit's T3079, merged at 83a3523081).
  - Green at 83a3523081 on both processors: Files' tests 1,140 pass and 8 not run there (53192719613, 53192761905); the window's check 242 (53194314170, 53194335584); btrfs and ext4 261 each (53192787840, 53192785482).
  - A reader who did not write it goes over everything after 82b33018de. Before the preview goes to the owner, its examples are driven once more with real keys at bab3dc5d5a.
- 2027-01-01T20:53Z Third reading, at 83a3523081: nothing found that loses or damages files, and Show in Files no longer leads to another folder (hosted runs 53196695407, 53196699486, btrfs and ext4, arm64). It may land; left as small follow-ups: with several pastes only one row says that details were not kept, and Stop is not heard while read-only folders are finished.
- 2027-01-01T20:56Z The reader found nothing that loses or damages a file, and says it may land (kit/files-copy-review, 2819938e04). Four smaller faults are repaired first: Stop is not heard while permissions are set at the end, and three cases where the window does not say, or says wrongly, that permissions and details were not kept.
- 2027-01-01T20:57Z Repaired what the second reading of the permissions work listed: Stop is heard while permissions are set, an incomplete copy sets them on its whole folders, and what was not kept is said once for each paste and not called just finished in the sidebar (fa9e10c138). Hosted checks are running.
- 2027-01-01T20:57Z preview: canvas kit/files-copy-open: Try Copy and Paste; Try it with no window for a quick paste; A folder copy cut off by a sign-out, at the next start; A folder stopped, incomplete and out of space; Proposed: when the clipboard refuses
- 2027-01-01T20:57Z Seen by the coordinator with real keys and presses at a71595f961 (hosted run 53197603675): every example the owner opens does what its text says. Before that a finished row stayed too long in the preview while another copy went on; repaired there, Files itself had it right.
- 2027-01-01T21:30Z A drive's number and the Files folder's name now follow a change of language. All checks pass at 5aee34760a on both processors: Files' tests and types, the window's check, and btrfs and ext4.
- 2027-01-01T21:31Z The four smaller faults from the review are repaired at 5aee34760a on kit/files-copy, and two names now follow a change of language. Files 1,147 tests pass on both processors, 8 skipped (53200127803, 53200156258), the window check 242 (53200140826, 53200168459), and the copies on btrfs and ext4 266 each (53200172350, 53200175092).
  - I read the change. The reader who found the faults now checks the repair; after that it goes to Kit for desktop 95.
- 2027-01-01T21:34Z Clipboard part taken up on kit/files-clipboard, from kit/files-copy with Kit's T3076 merged in.
- 2027-01-01T21:40Z Copy and Paste in Files now use the system's clipboard on kit/files-clipboard, with new tests and window scenes. Hosted checks on both processors are next.
- 2027-01-01T21:53Z The repair of the four faults was read by the one who found them: all four are gone, nothing is lost or wrongly called kept, and it may land. Two small things are repaired first: a row that must name the missing file had no room for it in German, and a folder moved during the copy is to be named as not fully kept.
- 2027-01-01T22:01Z An incomplete copy's row now keeps the missing name and the count in sight, with what was not kept on a line of its own (82997cd586, current main merged). Hosted checks are running.
- 2027-01-01T22:11Z All checks pass at 82997cd586 on both processors: Files' tests and types, the window's check, and btrfs and ext4.
- 2027-01-01T22:12Z Both repairs are in, at 82997cd586, and were read by the coordinator. The row of an incomplete copy shows what is missing and how many more, in all three languages, and below it that not all permissions were kept.
  - Files’ 1,149 tests and 242 window checks pass on both processors, and the copies on both kinds of disk (53206071757, 53206093227, 53206082430, 53206104621, 53206140143, 53206145096).
  - Kit joins it for desktop 95. What is open is the owner’s answer on the preview.
- 2027-01-01T22:12Z Approved landing in Desktop 95 once joint-95 is green on both architectures (lead-coordinator, 2027-01-01): owner already approved the copy/move window and dialogs in T797, all 1,149 unit + 242 window + 268 btrfs/ext4 checks passed on both arches, and 4 independent review passes are clean. Keep the quick-paste window preference and wording question open for the owner to refine afterward.
- 2027-01-01T22:12Z The lead coordinator’s word (not the owner’s): Copy and Paste goes onto main with desktop 95 as soon as that is green on both processors. The owner approved the window and its questions in T797. The question about a very quick paste, and the clipboard’s sentences, stay open for the owner, and a change from the answer comes with desktop 96.
- 2027-01-01T22:22Z Clipboard branch: Files' tests pass on both processors before the merge. Merged the final kit/files-copy (82997cd586). One window scene fails: a paste by key in a second window does nothing; looking into it.
- 2027-01-01T22:45Z Found: a paste in a second window is not answered while the app's first window is wholly covered, and completes when it shows again. The fault is in Kit's clipboard read (T3076), not in Files. Final hosted runs are on the joined head.
- 2027-01-01T22:58Z Clipboard part done on kit/files-clipboard at a7f78f0fc3, with kit/files-copy 82997cd586 in it. Both processors: Files' tests 1,164 pass, 0 fail, 8 skipped (53211322970, 53211345311, run one commit earlier; only the window check changed since); window check 268 pass (53211520824, 53211550806).
  - Open for Kit (T3076): a paste is not answered while the app's first window is wholly covered by another; it completes when that window shows again. With the first window closed, paste works.
- 2027-01-01T22:59Z Files copies and pastes through the system’s clipboard, so also to and from other apps: kit/files-clipboard at a7f78f0fc3, read by the coordinator, green on both processors (53211322970, 53211345311, 53211520824, 53211550806). For desktop 96.
  - It waits for a repair of Kit’s: Paste in a second window does nothing while the first is wholly covered by it.
  - Two sentences are new and go to the owner with the others: “There are too many items to copy at once. Copy fewer items and try again.” and “Only items in your Files folder can be pasted here.”
  - A file whose name is not valid text has no Copy for now.
- 2027-01-01T23:23Z Copy and paste inside Files is on main with desktop 95 (238692235e).
  - Left: to and from other apps (kit/files-clipboard, for 96 after Kit’s T3135), the owner’s answer on a quick paste, and a look on an installed image with desktop 95.
- 2027-01-01T23:23Z checked: Copy and Paste in the Edit menu, by their keys and in an item’s menu copy files and folders from one folder to another, and an existing item is never replaced unasked
- 2027-01-01T23:23Z checked: A long copy shows its progress in the approved window (D550), and can be stopped
- 2027-01-01T23:44Z Pasting files copied in Files into an app in a sandbox does not work yet: the app gets addresses that it cannot open. Found by reading the code; the repair is designed in T3142 (Kit and OS).
- 2027-01-02T00:40Z kit/files-clipboard at 192b9e122b, with the Trash view (kit/t2885-land fc325c2f8f) in it, is green on both processors: Files' tests 1,229 pass, 8 skipped (53222035738, 53222052887); window check 316 pass (53222030015, 53222817109). Copy and Paste are off in Trash. The covered-window paste still waits for Kit's T3135.
- 2027-01-02T00:40Z To and from other apps: given to Kit for desktop 96 at 192b9e122b. Green on both processors: 1,229 unit tests each (53222035738, 53222052887), 316 checks in the window each (53222030015, 53222817109); the last one read by the coordinator.
  - Left: the owner’s answer, a look at Paste with a covered window in Kit’s joint run, and the installed image.
- 2027-01-02T01:33Z On main with desktop 96 (042263a54c). Left: a look at it on an installed image, 46.
- 2027-01-02T02:25Z On the build of 53219419430, x86_64 VM: Copy and Paste by keys in one folder and by the menu into another are right. Command-V after choosing a folder in the sidebar does nothing (gh-53234012825).
- 2027-01-02T03:11Z On the build of 53219419430, x86_64 VM (gh-53238264536): a name that is taken asks (Keep Both, Skip) and nothing is replaced; Keep Both makes 'reading 2'. After a place was chosen in the sidebar the keys and the Edit menu do not paste (T3185); after a press in the list they do. Stop and progress not judged yet: the 2.4 GB folder was copied at once.
- 2027-01-02T03:44Z On the build of 53219419430, x86_64 VM (gh-53242195641), a folder of 120,000 small files: a window with Stop comes; Stop ends it and says 'Stopped · N of 120,000 copied', 2 of 2, nothing more is written; after Command-Q right after Paste the window stays and the copy goes on.
  - The bar stays empty the whole time ('0 bytes of 12 MB', the total shrinking): shared data is not counted as written, and no count of files is shown.
