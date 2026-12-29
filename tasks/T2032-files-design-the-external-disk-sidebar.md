---
id: T2032
title: Files — Design the external disk sidebar and safe eject
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-29T14:12Z
parent: T2031
preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Matching disks; Apps/Files/External disks/Disk in use
priority: high
---

## Goal

Try a connected external disk in the existing Files sidebar. Let someone open a volume, recognize a read-only disk and eject the whole device. Make the difference between a busy drive, a safe eject and a lost connection clear.

Use generated data in a focused canvas. Include a disk with two volumes and another disk using the same label. Keep Home and Favorites separate from these locations.

## Thread

- 2026-12-27T11:51Z agent, iteration 1: Files groups volumes under each disk. The disks and the system’s busy message are simulated.
  - Open both Archive volumes. The one on Field SSD is read-only. Eject Field SSD from its sidebar row or the toolbar to eject both its volumes together.
  - Try Home or USB Drive while you wait. Compare the confirmation with Disk in use, No eject confirmation and Unexpected disconnect.
  - your turn: Is the grouping clear, and can you tell when it’s safe to unplug? What would you change?
- 2026-12-27T12:12Z agent, iteration 2: Matching disks shows two simulated 500 GB drives, both named “Atlas 7”. The sidebar and eject confirmation show Disk 1 and Disk 2 separately from the name.
  - With Archive open on Disk 2, eject Disk 1 from the sidebar. Disk 2 should keep its number and its files.
  - The toolbar names its target for screen readers. Kit is still working on the sidebar’s spoken names.
  - Is it clear which drive is safe to unplug and which is still open?
- 2026-12-27T14:22Z agent, iteration 3: In Matching disks, the sidebar now names the two Eject buttons for screen readers as Eject “Atlas 7” (Disk 1) and Eject “Atlas 7” (Disk 2). The read-only volume also has a spoken label. The five examples look the same.
  - With Archive open on Disk 2, eject Disk 1 from the sidebar. Is it clear which disk is safe to unplug?
- 2026-12-28T06:11Z agent, state: Trying drive status and a named app with a way to save and retry, following the T2036 reply.
- 2026-12-28T06:17Z agent, iteration 4: Each drive now tells you whether to keep it connected. In Browse and eject, choose Eject After Copying. You can cancel the eject while the copy continues.
  - Open USB Drive and watch its Safe to unplug label change. The unused drive shows a proposed feature that OS is still testing in T2305.
  - In Disk in use, Photos has Harbor.jpg open. Try Show Photos or Quit and Eject. Cancelling the save stops the eject. These are simulated drives and apps.
  - Can you tell which cable you could pull, and what to do about the other one?
- 2026-12-29T07:01Z owner: - This is more of a kit feedback, but the font for the section headers in the sidebar is too close to the item themselves. Give me options in a different task.
  - I don't want this in-content notifications. We have a notification system for a reason. We also already have another pattern for copies. So drop all this UI.
  - I don't like that we're showing drives with partitions under. No one does that. Show the partitions at the top level directly. Most drives will have a single partition anyway.
  - Do we really need to handle the no eject confirmation case? Does that actually happen?
- 2026-12-29T07:02Z agent, state: I’m flattening the sidebar, removing the in-window notices and copy controls, and checking what can actually interrupt an eject. I’ll send the heading comparison to Kit separately.
- 2026-12-29T07:03Z agent: Yes, an eject can fail. In the OS test, a simulated USB stick was pulled during eject and the system couldn’t confirm the last writes. A slow drive can also take minutes to finish. Waiting alone doesn’t mean it failed.
  - I’m removing the separate “No eject confirmation” screen. Files should check the result with the system and use a system notification if writes may be missing. Copy progress belongs in the existing transfer view.
  - Kit is preparing five heading options in T2555.
- 2026-12-29T07:05Z agent, iteration 5: Studio, Archive and Travel now open directly from the sidebar. I removed the drive rows, in-window notifications, copy controls and separate eject warning screen.
  - In Browse and eject, try opening Travel. Ejecting Studio or Archive removes both partitions on Field SSD. In Matching disks, Disk 2 stays open when you eject Disk 1.
  - The drives and the system dialog in Disk in use are simulated. Is it clear which partitions will disappear together?
- 2026-12-29T07:06Z agent: I checked the exact “no confirmation” case with OS. We’ve reproduced a lost reply only by interrupting the service or connection in tests. We’ve never recorded it on a physical drive. The earlier example of pulling a stick was a failed eject, which is different.
  - Files can ask the system for the result of that exact eject. It shouldn’t say it’s safe to unplug without a clear answer. If a write may have failed, the warning belongs in a system notification.
- 2026-12-29T08:07Z owner: So just to be clear: we only show the device name when either two partitions are on the same disk OR two partitions have the same name? Otherwise I don't think it should be visible by default.
  - Also not sure why the subtitle says Atlas 7 Disk 1. That's all too messy. We really don't need all that.
  - But yeah otherwise the statuses and dialog are good.
- 2026-12-29T08:09Z agent, state: I’m checking the labels in both examples and simplifying the matching disks. I’ll keep the statuses and dialog.
- 2026-12-29T08:09Z agent: Almost. The sidebar already hid the device name for Travel, but the subtitle still showed it. “Atlas 7” was the model name of both sample drives. The extra number told them apart.
  - I’ll keep the device name in the sidebar only when several partitions share a drive or when partition names repeat. If even the device names match, I’ll show just Disk 1 and Disk 2 there. The subtitle will keep the item count and Read Only when it applies.
- 2026-12-29T08:10Z agent, iteration 6: Travel shows just Safe to unplug. Studio and Archive show Field SSD because they eject together. Two identically named drives use just Disk 1 and Disk 2 in the sidebar.
  - I removed the model, disk number and capacity from the subtitle. Open Archive in Matching disks to see “Read Only · 3 items”. The statuses and dialog are unchanged.
  - Do these shorter labels work for you?
- 2026-12-29T09:51Z owner: Yes. Good. Ship it.
- 2026-12-29T09:52Z agent, state: I’ll keep iteration 6 as approved, verify it on both Linux architectures and carry it into the Files integration in T2031.
- 2026-12-29T10:16Z agent: I verified the approved labels and eject controls in light and dark on both Linux architectures. I also fixed the loss of keyboard focus when switching volumes. The branch is with Kit for integration. T2031 tracks the installed checks with two accounts and disposable drives.

## Done when

- [x] The design opens from the task and shows the actions and outcomes. The owner reviews the proposed interaction.
- [x] After design approval, verify the chosen design and hand it back for integration with the system in T2031.

## Log

- 2026-12-27T11:42Z started: Designing a Files preview with generated disks, including the difference between safe eject and a lost connection.
- 2026-12-27T11:43Z The Files browser already has nested sidebar items and a trailing action in Kit. T111 reserves the message naming the app for the system. The design will simulate that message separately from Files.
- 2026-12-27T11:47Z The proposal groups volumes under their disk and uses the same eject action in the sidebar and toolbar. A lock and an access column identify read-only storage. Only a confirmed eject permits the unplug message.
- 2026-12-27T11:50Z Eight states drew in both appearances with the existing native module. The first busy dialog blocked the canvas controls. Kit’s Preview wrapper fixed that.
  - The toolbar names the disk for assistive technology. T2038 tracks the missing per-disk action names in the shared sidebar. Next, replace the empty table during eject and keep the busy message inside the window.
- 2026-12-27T11:51Z The coordinator reviewed the revised pictures. Pending and unconfirmed eject now have separate instructions. Only a confirmed reply says the disk can be unplugged.
  - Focused Files types passed. The four preview entries drew offscreen in light and dark. The module matches the worktree and the preview socket paths fit.
  - The toolbar announces the target disk. Kit T2038 covers per-row names for the sidebar eject buttons. No real disk or system service was used.
- 2026-12-27T11:51Z preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Disk in use; Apps/Files/External disks/No eject confirmation; Apps/Files/External disks/Unexpected disconnect
- 2026-12-27T11:51Z blocked: Waiting for the owner to review the external disk grouping and eject states in Open Preview.
- 2026-12-27T12:08Z started: Adding a generated pair of identical drives to try the distinguishing number Kit proposed. No owner reply yet on the first iteration.
- 2026-12-27T12:08Z unblocked: The existing owner review stays open while the matching-disk case is added. Sidebar supports a secondary badge, so the identifying number can remain separate from the label.
- 2026-12-27T12:10Z The matching disks both use the literal label Atlas 7, a 500 GB capacity and the same two volume names. Disk 2 appears separately in the sidebar and outside the quoted label in the toolbar.
  - The simulated service keeps the second number with its attachment. Only the pending request itself can receive an eject confirmation.
- 2026-12-27T12:11Z Files types and the five focused entries passed the design checks. The tree gives the toolbar action the name Eject “Atlas 7” (Disk 2).
  - Separate offscreen examples show the same number after a reorder or after the first disk is ejected. Both light and dark drew. This is generated data only.
- 2026-12-27T12:11Z The first notice originally named only Atlas 7. That could refer to the disk still open. The revised preview identifies both as Disk 1 and Disk 2 once names match.
  - The focused type check passed and all five entries drew again in both appearances. A separate picture shows Disk 1 ejected while the toolbar still offers to eject Disk 2. Sent the pictures to the coordinator.
- 2026-12-27T12:12Z preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Matching disks; Apps/Files/External disks/Disk in use; Apps/Files/External disks/No eject confirmation; Apps/Files/External disks/Unexpected disconnect
- 2026-12-27T12:12Z Reviewed light and dark pictures, including each disk leaving and a change in row order. The confirmation names Disk 1 when Disk 2 stays open. The toolbar and heading still identify Disk 2. Both sidebar buttons still say Eject Disk. T2038 and T2046 address the remaining spoken names.
  - Open Preview now includes Matching disks alongside the previous four entries.
- 2026-12-27T12:12Z blocked: Waiting for owner feedback on the external disk sidebar and the two matching drives in Open Preview.
- 2026-12-27T14:14Z Kit landed T2038 and T2046 in d1042e094. The sidebar now supports a separate spoken name for each disk and action. Keep the five design entries and the existing visual choices in this round.
- 2026-12-27T14:16Z started: Saved the existing preview privately. Updating only the spoken disk names and Eject actions using Kit’s new sidebar support.
- 2026-12-27T14:19Z The preview uses the exact sidebar source from Kit d1042e094. Eject uses the same translated disk reference as the toolbar, keyed by attachment. The row and disclosure use the displayed number, and each read-only volume supplies its badge text.
  - German and Korean extraction kept all 48 messages in each language. Only the source locations changed.
- 2026-12-27T14:20Z All five entries drew offscreen in light and dark with the existing module. All ten pictures match the previous preview byte for byte.
  - The accessibility tree names each Atlas 7 row and disclosure by Disk 1 or Disk 2. The two actions say Eject “Atlas 7” (Disk 1) and Eject “Atlas 7” (Disk 2). Other buttons name Field SSD and USB Drive.
  - The read-only volume says Archive, Read Only. The writable volume says Archive. These are generated examples. Screen reader use and real disks remain unverified.
- 2026-12-27T14:22Z I compared all ten pictures and checked the Matching disks tree. The two Eject actions each identify their disk and Archive on Disk 2 stays selected in the opening view. No live disk or screen reader was used.
- 2026-12-27T19:54Z T2179 found two cases to include after the current review. Eject can close one volume before a second stays busy. A successfully ejected card can leave a powered reader in the list.
  - Keep the current feedback request and preview unchanged. The new examples in T2034 give each volume its own state.
- 2026-12-27T21:27Z For the next review, distinguish a failed eject after sleep from a disk that disappeared during sleep. The first means the system could not confirm all writes. If the same disk remains available, suggest opening a volume and ejecting again.
  - A busy service and a disk held by an app need separate explanations. Existing design drawings are unchanged.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T06:06Z T2034 on main now waits for partitions before reporting an unreadable disk. For the next review, show the current reading without a one-second delay and update it if more volumes appear.
  - After removal, yes and notKnown can both mean unwritten changes. A volume may already be closed after a failed eject. Keep that warning even if nothing was open. Suppress the unexpected unplug message for a disappearance during sleep and explain interrupted work separately. The current preview is unchanged.
- 2026-12-28T06:09Z started: The owner’s T2036 reply asks to see whether the drive is in use and whether it can come out. Try that status alongside a system message that names the app and offers a safe way to release the drive. This remains a preview with generated disks.
- 2026-12-28T06:11Z unblocked: The owner’s T2036 reply gives the next change to try. T2305 will assess whether the system can make an idle disk safe on its own.
- 2026-12-28T06:15Z Reviewed the first drawings for this round. Browse and eject shows a copying drive and a second drive the system has marked safe. Matching disks keeps both numbers. Disk in use offers to show Photos, cancel or quit and eject.
  - Hold the example copy until the person tries the action. Identify the open photo in the simulated system dialog. Kit owns the actual dialog in T111.
- 2026-12-28T06:17Z Reviewed iteration 4 in light and dark offscreen drawings, including the two matching drives, an unconfirmed eject and an unexpected removal. Additional pictures cover Home, cancelling an eject, the Photos save question and a confirmed eject while Disk 2 stays selected.
  - The focused type check passed. No physical drives, running apps, save operations or process controls were used. The sidebar’s unused state assumes a future system guarantee.
- 2026-12-28T06:17Z blocked: Waiting for the owner to review the drive status and the Photos dialog in iteration 4.
- 2026-12-28T11:04Z priority: high
- 2026-12-29T07:02Z unblocked: Owner replied to iteration 4.
- 2026-12-29T07:02Z started: Revising the focused preview and checking actual eject outcomes with OS.
- 2026-12-29T07:02Z 2026-12-29T07:01Z owner: - This is more of a kit feedback, but the font for the section headers in the sidebar is too close to the item themselves. Give me options in a different task.
  - I don't want this in-content notifications. We have a notification system for a reason. We also already have another pattern for copies. So drop all this UI.
  - I don't like that we're showing drives with partitions under. No one does that. Show the partitions at the top level directly. Most drives will have a single partition anyway.
  - Do we really need to handle the no eject confirmation case? Does that actually happen?
  - 2026-12-29T07:02Z agent, state: I’m flattening the sidebar, removing the in-window notices and copy controls, and checking what can actually interrupt an eject. I’ll send the heading comparison to Kit separately.
- 2026-12-29T07:05Z Kit took T2555 for a separate comparison of five section heading styles. T2034 recorded a virtual drive disappearing during eject. A slow write alone has no timeout.
  - The new preview lists partitions directly and keeps the physical disk as the eject target. Removed the parent rows, copy controls, content notices and separate missing-confirmation and disconnect screens.
  - The focused Files type check passed. All three entries drew in both appearances offscreen. I checked the pictures and the matching disk names. The drives and Photos dialog are simulated.
- 2026-12-29T07:05Z preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Matching disks; Apps/Files/External disks/Disk in use
- 2026-12-29T07:07Z OS confirmed that only tests have reproduced a missing reply. A failed write must still be reported. The separate warning screen is gone from iteration 5. Spec 16 records the routing for notices and copies.
  - Checked the spoken labels for the two disks and the read-only volume. Both draft catalogs have 38 messages with none missing or stale. Full checks wait for approval.
- 2026-12-29T07:07Z blocked: Waiting for review of iteration 5. Each partition has its own sidebar row. Kit is comparing heading styles separately in T2555.
- 2026-12-29T08:09Z 2026-12-29T08:07Z owner: So just to be clear: we only show the device name when either two partitions are on the same disk OR two partitions have the same name? Otherwise I don't think it should be visible by default.
  - Also not sure why the subtitle says Atlas 7 Disk 1. That's all too messy. We really don't need all that.
  - But yeah otherwise the statuses and dialog are good.
- 2026-12-29T08:09Z unblocked: The owner replied to iteration 5 about device names.
- 2026-12-29T08:09Z started: Simplifying the labels and keeping the accepted statuses and dialog.
- 2026-12-29T08:10Z Iteration 6 shows a device name only when volumes share a disk or a volume name repeats. If the device names match too, the sidebar uses just Disk 1 and Disk 2. Removed the device and capacity from the subtitle. Kept the approved statuses and dialog.
  - The focused type check passed. All three scenes drew offscreen in both appearances. I reviewed the shared drive, duplicates, read-only subtitle and Photos dialog. Both draft catalogs have 35 messages and no stale or missing entries. The disks and dialog are simulated.
- 2026-12-29T08:10Z blocked: Waiting for the owner to review the shorter device labels in iteration 6. The statuses and dialog are approved.
- 2026-12-29T09:52Z 2026-12-29T09:51Z owner: Yes. Good. Ship it.
- 2026-12-29T09:52Z unblocked: The owner approved iteration 6.
- 2026-12-29T09:52Z started: Freeze the three approved scenes, verify their behavior and hand them to T2031 for integration.
- 2026-12-29T09:52Z checked: The design opens from the task and shows the actions and outcomes. The owner reviews the proposed interaction.
- 2026-12-29T09:54Z Frozen on kit/t2032-external-disks at b0a0c7b555. Apps/Files/External disks includes Browse and eject, Matching disks and Disk in use. Each scene is 1028 × 648 with 24 px padding and a 296 px sidebar. A simulated eject lasts 1.4 seconds.
  - The verification branch kit/t2032-files-disks uses desktop 70 on main at 321a7949e8. It already has the shared Sidebar changes. Porting only the Files changes. Keep the Photos dialog in the example, with the installed dialog owned by the desktop.
- 2026-12-29T09:55Z The current Files canvas and the Linux checks can share the three approved entries. Each sample volume will hold a separate folder listing, with no disk paths in Home and no disk service calls.
- 2026-12-29T09:55Z The Files behavior test can open the three approved canvas entries directly in Kit’s headless Linux session. Its 120-second limit leaves room for both eject waits. The previous complete Files part took 55 seconds and 58 seconds on the two architectures.
- 2026-12-29T09:58Z Ported the three approved entries to the current Files canvas. Each volume has a separate root. The other previews have no disk service. The editing checks passed 28 of 28, along with Files types and component structure.
  - An in-memory React trial passed Home, whole-drive eject with Travel still usable, Disk 2 surviving Disk 1, cancelling Save, Save and Quit, and Show Photos followed by a deliberate eject. Linux pictures and installed media remain with the coordinator.
- 2026-12-29T10:00Z The existing Files Linux check now exercises Browse and eject, Matching disks, and Disk in use through the canvas entries. It checks keyboard selection, spoken labels, ejecting both partitions, keeping Disk 2 open, and cancelling the simulated Photos save.
  - The test entry built with no warnings and passed a focused TypeScript check. Python syntax and whitespace checks passed. Hosted Linux behavior and picture review remain with Apps.
- 2026-12-29T10:00Z The three scenes now render the current Files controls. The browser uses a separate folder root and temporary selection for each volume opening. All 49 focused Files checks for Columns, editing and tables passed. The full Linux trials and picture review remain.
- 2026-12-29T10:05Z Signed c18b94bdd1 on kit/t2032-files-disks. Hosted Linux trials 52497354372 (arm64) and 52497363239 (x86_64) use desktop 70 and Kit modules from 52495125885. Both will capture the approved scenes in light and dark appearances and exercise Files with the disk service stand-in.
- 2026-12-29T10:08Z Both hosted jobs have been running for three minutes. I’ve added a follow-up check for Up and Down after a volume switch, since opening a new folder root replaces the browser view.
- 2026-12-29T10:10Z The x86_64 trial passed 864 tests and all 18 disk checks. The sole macOS-only test passed locally. Reading the tree after one Down showed Archive selected but nothing focused. The next revision restores focus in Places and tests two more arrow presses.
- 2026-12-29T10:11Z The first arm64 trial also passed 864 tests and 18 disk checks, with the same focus loss. Signed df51840afd adds consecutive arrow checks, the slow-open check and a card that remains connected after eject so both rows must show fresh removal advice. All 67 focused local tests, types and the bundle passed.
- 2026-12-29T10:11Z Hosted follow-up on df51840afd is running in 52498270873 (arm64) and 52498280090 (x86_64). The two first runs matched pixel for pixel on all three canvas scenes in light and dark and on the remaining drive after eject.
- 2026-12-29T10:14Z Three minutes into the second Linux trials. The first pair took 129 and 148 seconds for the commands themselves, with another 43 and 89 seconds of runner preparation. Both follow-up runs are still within the expected time.
- 2026-12-29T10:16Z I reviewed the trees, logs and pictures from df51840afd. Both architectures passed 865 Files tests and 183 behavior checks, including 21 for disks. The macOS-only check passed locally. All nine pictures matched across architectures.
  - Down, Up, Down kept the sidebar focused. The second Archive stayed open after ejecting Disk 1. Cancel in the simulated Save question kept Studio open. The connected test card showed Safe to unplug on both partitions after the checks.
  - Handed c18b94bdd1 and df51840afd to Kit for the joint build and T2031 for the installed trial. Both the drives and the Photos dialog in this design check were simulated.
- 2026-12-29T10:16Z checked: After design approval, verify the chosen design and hand it back for integration with the system in T2031.
- 2026-12-29T10:16Z blocked: Waiting for the joint desktop build and landing on main. The approved design and its checks are with Kit, and T2031 carries the installed trials.
- 2026-12-29T10:16Z Kit accepted c18b94bdd1 and df51840afd for desktop 72 after the T2570 move. Kit will send the combined revision and run for review. The desktop keeps the busy dialog in T111 and the system notices in T2580.
- 2026-12-29T11:04Z Kit confirmed f2243c7556 on kit/t2554-files-72 will supply the combined Files changes for desktop 72. This includes all three disk commits and the separate startup work on T2554. The sidebar and New Window code still match e59dbbe24f.
- 2026-12-29T11:15Z The final combined Files revision 65d2a9cf16 changes only the startup test since f2243c7556. Both hosted runs passed all 24 disk checks, including New Window. Kit has the results for desktop 72.
- 2026-12-29T14:12Z unblocked: Desktop 72 landed at 5d1470103d. The Files source exactly matches the two-architecture checks on 65d2a9cf16. Its only test changes are the two accessibility role lines reviewed for T2607.
- 2026-12-29T14:12Z done

## Result

The approved disks sidebar and New Window action landed in desktop 72 at 5d1470103d. Both architectures passed all 24 disk checks with generated media. Files leaves the busy dialog to the desktop and checks the current attachment before showing that a disk is safe to unplug.

T2031 carries the image 27 VM trial and the installed desktop 72 checks.
