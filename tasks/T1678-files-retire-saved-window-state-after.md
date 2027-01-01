---
id: T1678
title: Files — Retire saved window state after the restore offer expires
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2027-01-01T16:21Z
blocked: Coordinate installed expiry, a refused write and a crash during restore with T2370. Preserve pending offers through the version mismatch in T2920. A normal sign-out and sign-in passed on the image 35 PC.
parent: T1490
---

## Goal

Find out when Files can retire an old window without losing a folder that can still come back. The test PC retained 47 rows. Explicitly closing a window already removes its row.

The timing trial found that even after eight days the desktop can still offer a window. Check the desktop’s answer about each placement (Kit T1771) and whether Files still needs the row after a quit or crash. Protect late requests and windows that reused a position while the answer was on its way.

## Choice

Files crashes while you have two folders open. When you next open Files yourself, should it offer to reopen those windows, reopen them immediately, or start fresh?

I recommend offering once. You could recover both folders without automatically opening one that may have caused the crash. Windows you closed yourself stay closed. Unfinished transfers are handled separately.

1. Offer to reopen the windows once
2. Reopen them immediately
3. Start fresh

Lean: 1

## Answer

- 2026-12-27T13:40Z option 1: Offer to reopen the windows once; Let's make sure we only offer this after legit crashes.

## Thread

- 2026-12-27T13:43Z agent: I’ll limit the offer to windows lost in a confirmed Files crash. Quit, sign-out, a restart, Force Quit and an unknown exit won’t trigger it. A desktop restore has its own path. I’ve asked Kit to identify the exact run because the current fault report can also mean the system needed memory.

## Done when

- [x] Trace a late offer, an empty first reply, a delayed session decision and a restart with the clock moved back. Preserve active or requested windows, including an offer accepted shortly before expiry.
- [ ] Verify the retirement rules on the installed desktop after the controlled clock checks. Cover manual launch, Close, a refused save, expiry and a desktop restore. Keep uncertain rows and all unrelated work intact.

## Log

- 2026-12-26T14:45Z started: Checking the current Kit offer lifetime and the T1684 window lookup. I’ll compare a simulated eight-day grace period with late offers, active windows and restarts using generated state only.
- 2026-12-26T14:48Z T426 at de94dcd3d keeps set-aside windows out of the immediate reply and can defer an undecided question for five seconds. Kit 7051073c9 gives that exchange three seconds and may send no restore at all.
  - A later launch asks again. An accepted offer is exempt from normal expiry while it starts. Checking whether an eight-day Files date can conflict with the compositor’s own clock.
- 2026-12-26T14:51Z Four generated T1684 startup traces passed in the isolated host, with and without an initial empty restore on visible and windowless starts. The empty start hides the first frame, so a later loading window has no frame ID until it binds. The SQLite rows were identical before, during and after the load.
  - When active or loading, the one-browser handler returns before consulting later restore IDs. Protect every named row before that return, including names behind the front window. The local grace model now carries those claims separately.
- 2026-12-26T14:52Z The controlled clock found an unsafe cutoff without clock drift. Take the offer at second 604799 and end the session before Files hears it. With reopening enabled, T426 records a waiting window. A later sign-in on day eight can set it aside again. Files sees the same rows and no initial IDs as it would after expiry.
  - After a separate clock rollback and correction, Files reached day eight while the compositor still counted day four. Eight days can identify a candidate but cannot establish retirement.
- 2026-12-26T14:56Z Coordinator replay passed all six cases with identical evidence. The mounted Files examples exercised T1684. The timing comparison used a model of T426, without a live compositor.
  - Asked Kit how Files can distinguish a retired placement from one that can still arrive. Leave saved rows intact until an explicit close or reliable evidence of retirement.
- 2026-12-26T14:56Z Six generated checks passed on repeat with identical results. Before day eight no rows were due. At the boundary four were old enough, but two named rows and one held row left only one candidate. Only a hypothetical desktop confirmation allowed removing that one from a copy in memory.
  - Explicit close removed just its generated row and a fresh window reused the placement without inheriting its age. Session end retained the row. Preferences, unrelated windows, transfer and document stayed intact.
  - Replay and notes are in build/t1678. The launch host ran Files 70ee73461 against real SQLite. Desktop timing and sign-in were modeled from source. No schema change or production sweep.
- 2026-12-26T14:56Z blocked: Safe retirement needs Kit to confirm that a saved placement can no longer be requested, including offers accepted or set aside across sessions. Current restore replies can’t establish this. Files must also recheck pending and open window keys before retirement.
- 2026-12-26T15:03Z Kit confirmed that Files should keep the rows. After T1509 the desktop can consider answering which of the saved IDs are still held. Until that exists an empty offer cannot justify deletion.
- 2026-12-26T20:05Z OS found 47 retained window rows on the test computer. Some were created before the desktop could restore them. T1771 asks Kit for the missing distinction after T1509. No rows were removed.
- 2026-12-26T20:07Z Kit has proposed a complete list of held placements including deferred and partially accepted offers. A missing or broken answer says nothing about retirement. When T1771 settles the form, check a delayed reply across a new claim and preserve loading, open and newly reused placements.
- 2026-12-26T20:14Z unblocked: Kit has specified the answer in T1771. We can now test a delayed reply in a private copy. The real interface will follow Kit build 32.
- 2026-12-26T20:14Z Ask forgottenWindows about saved placements after launch. An unknown result means keep every row. For a named placement, check that the same key and placement still belong together and that neither is in use before removing anything.
  - Test with generated windows only. The desktop can forget an app that crashed five seconds earlier. Identify what Files can distinguish in that case. Keep this separate from the earlier timing trial and from cleanup on the test computer.
- 2026-12-26T20:15Z On Files 2275f1fe0 the launcher tracks a pending key and an active controller. A restore naming other placements while busy returns before looking them up. The database does not distinguish a recently crashed window from abandoned state.
  - The private trial will use the agreed forgottenWindows response plus independent generated evidence that Files can release each row. I will exercise changes before the answer and keep the earlier clock trial unchanged.
- 2026-12-26T20:16Z reworded the goal; it was:
  - A saved window may still be offered after an empty initial restore. Keep those windows eligible without affecting placement of a newly opened window. Retire obsolete window rows separately once Kit can tell Files which windows it is reopening (T426 and T1509).
  - Kit’s offer lasts seven days. Start the eight-day grace period when Files first sees an unclaimed row. Clear that date when a window is named or opened. Never age a row just because a session ended.
- 2026-12-26T20:16Z checked: Trace a late offer, an empty first reply, a delayed session decision and a restart with the clock moved back. Preserve active or requested windows, including an offer accepted shortly before expiry.
- 2026-12-26T20:16Z Independent storage check on Files 2275f1fe0. The closing callback passes the Kit reason through to FilesWindows. Only closed retires the key. Comparing all saved table rows with identical generated windows, then reading them in fresh processes.
- 2026-12-26T20:17Z Independent comparison on 2275f1fe0 passed ten cases in 30 short processes. Every saved SQLite row matched across Quit, session end, exit without a Files callback and a modeled decline with no IDs. Two fresh readers agreed for one and two browsers. Last active recorded focus only. Explicit Close retired just the first key and kept its layout.
  - A forgotten placement alone cannot show that Files owes no recovery. Positive release or completed recovery tied to that saved lifetime would suffice. Replay with bash build/t1678-recovery/replay. No live desktop or T1771 call.
- 2026-12-26T20:19Z My replay matched all ten comparisons. I repeated five with the other browser focused. A new window copied its Icons view and width 254 even after the first browser closed. The focus key says nothing about how the process stopped.
  - With 47 generated rows, a failed deletion of one row rolled the entire trial back. On retry, the window claimed during the delay kept its Columns view and width 289. The trial used an explicit simulated release for all the other rows. No live database was opened.
- 2026-12-26T20:19Z The isolated candidate now passes strict Files types and 14 generated checks. The first archive replay skipped its patch, so the replay checks both source files byte for byte before compiling. I also corrected a wait in the recording host.
  - On a windowless start with 47 generated rows, Files held one and asked about 46 placements. The reply returned 44, leaving the held row and two deferred rows. A failed deletion rolled back the whole batch.
  - The real startup, window controllers and SQLite ran under test. Both the future Kit answer and Files’ independent permission to discard a row were controlled inputs.
- 2026-12-26T20:20Z One extra control caught a failed local startup. A direct restore began during the check and failed before the reply, leaving no active or pending window to protect the key. The candidate now remembers that request through the reply.
  - Strict types and 16 of 16 generated checks passed twice. At five seconds, eight days, after clock rollback and again at five seconds the reopened database had identical durable facts. A trial that released every key lost the five-second recovery row.
  - T1771 answers whether the desktop can offer the placement. It cannot decide whether Files still needs the row after a quit, failed start or crash.
- 2026-12-26T20:21Z The final replay and private patch are in build/t1678-next. A v1 row migrated to v7 and a shared placement was reused with a different key. The unrelated window, transfer, generated document, last position and last-active view and width survived.
  - The real Kit function and a basis for Files to release a previously held row remain outstanding. The generated allowlist is only a test input. No cleanup ran on an installed system.
- 2026-12-26T20:21Z I replayed the revised trial with the extra rollback and late claim case. All 17 checks passed. The trial protects a failed local restore even when the request has ended by the time the desktop answers.
  - The release signal from Files and the desktop reply were both simulated. Releasing everything the desktop forgot lost a window five seconds after a crash. Keep all 47 existing rows until there is positive evidence that Files has finished with them.
- 2026-12-26T20:21Z checked: Exercise the grace period over restarts with a controlled clock. Explicit close still forgets the row immediately. Reclaim only obsolete window state. Keep unrelated windows, preferences, transfers and documents intact.
- 2026-12-26T20:21Z asked: Files crashes while you have two folders open. When you next open Files yourself, should it offer to reopen those windows, reopen them immediately, or start fresh? I recommend offering once. You could recover both folders without automatically opening one that may have caused the crash. Windows you closed yourself stay closed. Unfinished transfers are handled separately. (1: Offer to reopen the windows once; 2: Reopen them immediately; 3: Start fresh)
- 2026-12-26T21:18Z T1792 checked the proposed T1771 answer with generated names and the real Files controllers. A late answer can name a position already reused by a different window. Compare both the original window key and placement after the reply, retaining claims made during the request.
  - Keep the saved windows pending the recovery choice and a real Kit client check. No expiry rule or automatic cleanup was added.
- 2026-12-26T21:23Z T1794 exercised the Kit client from 45f999dea with a generated host. Keep every offered placement and local opening through the reply, including failed opens. Recheck the session and the original key and placement immediately before any change.
  - This establishes how to protect a pending restore. It cannot say which windows Files should offer on manual launch after a crash. No records were retired.
- 2026-12-26T22:14Z T1771 is on main in Kit 33. In the T1807 private replay the desktop could confirm forgotten placements but could not tell whether Files still needed a window. Without a local release all 47 records stayed intact. Q540 still determines whether someone gets another chance to reopen folders after a crash.
- 2026-12-26T23:45Z T1847 combined the private T1807 comparison and the signed T1841 startup fix. If the desktop replies and then offers a restore before Files continues, only the app sees both events in time. Keep every offered placement when deferring a restore. Without a local release all 47 rows stayed intact.
  - This generated check leaves Q540 and the installed delivery order open.
- 2026-12-27T13:40Z answered: option 1 (Offer to reopen the windows once); Let's make sure we only offer this after legit crashes.
- 2026-12-27T13:42Z The owner chose one offer on the next manual launch and added “Let's make sure we only offer this after legit crashes.” Checking which evidence can distinguish a crash from normal shutdown, Quit, a failed launch or an unknown exit.
- 2026-12-27T13:43Z Kit T1771 can rule out another restore request, but cannot establish that Files crashed. AppEnd groups crashes with memory pressure and expires at the next start. T2075 asks Kit for the missing evidence. T2077 checks the one-time offer with controlled inputs.
- 2026-12-27T13:45Z D559 records a single offer after a confirmed Files crash. Unknown or ordinary exits remain quiet. T1771 alone cannot authorize cleanup. Kit has started T2075 and Apps has started T2077. No installed records were removed.
- 2026-12-27T13:46Z blocked: Waiting for Kit T2075 to identify the previous run and Apps T2077 to check the recovery offer. Retain saved windows when either Files or the desktop might still use them.
- 2026-12-27T13:56Z In T2077 a saved row survived a refused Close deletion. The existing database then looked identical to the case where that window was still open. Asked Kit T2075 about identifying which windows the crashed run still had on screen. Unknown membership must stay out of the offer.
- 2026-12-27T13:57Z Kit has proposed remembering the window IDs still shown at the time of the crash and removing a closed ID before the app handles Close. A background start would leave evidence for the next manual launch. Asked about keeping the remaining IDs on a partial restore and matching a delayed answer to the right run. This is a proposal.
- 2026-12-27T13:57Z The Kit proposal now preserves evidence on a partial restore, clears only the named run and suppresses unknown or interrupted records. Check it against T2077 when it is available.
- 2026-12-27T14:02Z T2077 passed 20 scenarios and 11 more using the proposed Kit calls in a simulation. Reassign the saved lifetime to the current run upon restore. Suppress a second restore of a window closed during the same run even if the database still names it. Keep all uncertain records.
- 2026-12-27T14:58Z Kit T2075 has a candidate at 41d8e5242. An activation token indicates a requested launch but does not confirm desktop acceptance. Records contain at most 64 IDs of at most 128 bytes each. A missing record or a run outside an app unit gives Files no evidence.
  - T2077 used a stand-in. Check Files with the candidate’s actual record reader and clear operation. A later crash with windows replaces an older record. A crash with no windows leaves it alone.
- 2026-12-27T15:05Z T2100 matched the candidate Kit reader and release operation to saved folders. A closed window was absent from the offer even after a refused deletion. An older acknowledgement left a newer crash available.
  - The trial exposed two exceptions. A simulated late desktop request could reopen a closed folder by placement. Continuing after both a restored ownership write and a later Close deletion failed could bring that folder back into the offer. Guard both paths. Real delivery remains unverified.
- 2026-12-27T15:05Z blocked: Waiting for Kit T2075 on main and an installed check of startup, Close and desktop restore. Keep uncertain rows. Suppress reopening if Files cannot establish which window still owns the placement.
- 2026-12-27T15:06Z Kit proposed retrying a refused write on the next render in c1df5d909. Checking both an unchanged list of windows and the return to the original list after a failure.
- 2026-12-27T15:06Z The retry in c1df5d909 kept Reports after a temporary write failure. If a new window immediately reused the other placement, Kit still remembered the old pair as saved even though the failed write removed the record. The pair stayed unrecorded.
  - Sent Kit the four steps to reproduce it. In this case Files should remain silent because it has no record.
- 2026-12-27T15:07Z The immediate return to the previous pair of placements failed on c1df5d909 and passed twice on Kit 9471f90c9. Retrying the same list after a failure worked too. Both replays matched across 31 generated databases.
  - The two simulated Files cases still need their own checks. Kit has the result. The installed session remains untested.
- 2026-12-27T15:20Z T2105 tried blocking the closing window immediately, then saving its closed state separately before retiring the row. Both recovery paths left Plans closed and still opened Reports when the marker survived.
  - A failed change of owner, failed Close marker and failed deletion left the same saved evidence as a genuine two-window crash. Missing ownership also affects legacy rows. Decide how to preserve proof across a restart before relying on this trial.
- 2026-12-27T16:42Z T2075 landed in 17afccf22. The installed check still needs a manual launch, desktop restore and Close, including a refused write before a new run. Keep uncertain records until Files can distinguish the two histories from T2105.
- 2026-12-27T18:51Z blocked: Kit T2075 landed in 17afccf22. Check startup, manual launch, Close and restore on an image with desktop 42 or later. Keep records when Files cannot tell which window owns a placement after a failed write.
- 2026-12-28T02:44Z unchecked: Exercise the grace period over restarts with a controlled clock. Explicit close still forgets the row immediately. Reclaim only obsolete window state. Keep unrelated windows, preferences, transfers and documents intact.
- 2026-12-28T02:44Z reworded item 2 of 'Done when'; it was: Exercise the grace period over restarts with a controlled clock. Explicit close still forgets the row immediately. Reclaim only obsolete window state. Keep unrelated windows, preferences, transfers and documents intact.
- 2026-12-28T03:51Z Desktop 45 restored one open Files window after a normal sign-out. The placement alone cannot show which saved rows survived. Check explicit Close, a manual launch, refusal and expiry with the stored rows available for comparison.
- 2026-12-28T06:07Z The sixteenth base merge 8277486f4 pins desktop 47 at 1df86d3c0, including T2075. A restart now asks apps to close while the desktop is still running. After publication, compare that restart with sign-out, explicit Close, manual launch and a crash. Inspect saved rows as well as placement.
- 2026-12-28T21:06Z Image 8253 showed Home on manual launch after closing both windows in either order. Sign-out restored both open folders at their saved positions. OS also saw an open window return after a system restart.
  - The desktop pictures do not show which database rows survived. Refusal and expiry still require the controlled trial.
- 2026-12-28T21:06Z blocked: Compare saved rows across manual launch, explicit Close, restart, refusal and expiry on the installed desktop. Preserve uncertain records after failed writes.
- 2026-12-30T23:56Z unblocked: The image 33 TEST guest can show both the installed desktop and saved Files rows after manual launch, Close and session restore.
- 2026-12-30T23:56Z started: Check what the shipped Files package can demonstrate with disposable folders and the saved window records in a clean guest. Keep all recovery drafts private.
- 2026-12-30T23:57Z Image 33 includes the G7 desktop keyboard and window reader and the G8 SQLite reader. I will compare only generated folder names, saved keys and placements, including across a normal session stop and start.
- 2026-12-31T00:00Z Hosted trial 52866663896 on fc3f451f9a is using TEST image 52833758607. It checks the Files launcher, Ctrl-W and a desktop session stop and start with disposable Plans and Reports folders.
  - Saved window keys and placements are compared by first-seen numbers. The reader opens a temporary copy read-only.
- 2026-12-31T00:01Z The source run 52833758607 passed the play group in 24.7 minutes. Its G8 test already compares a single Files row across desktop sessions and expects no row after the title-bar Close.
  - The added trial checks the manual launcher, placement reuse and a second window. Files at f148979be1 does not consult the Kit crash or forgotten-window APIs.
- 2026-12-31T00:10Z The runner fetched image 33 in 22 seconds. The hosted trial has been running for ten minutes, including installation. The shared waiter is bounded at 17 minutes.
- 2026-12-31T00:11Z Hosted run 52866663896 passed with installed Files f148979be1. Background startup showed no saved rows. The launcher opened Home. After visiting Plans, Ctrl-W removed its row.
  - The next manual Home used a fresh key at the same placement. Its Reports row kept both identifiers while Files was stopped and when the desktop restored one window without input.
  - The restored window lacked keyboard focus. Opening Files from the launcher focused it without changing the row or adding another.
  - Ctrl-N opened a second window. After visiting Plans there, Ctrl-W left only the original Reports row. Closing Reports left none. The next manual Home again had a fresh key at the same placement.
- 2026-12-31T00:11Z The comparison covered a normal desktop session stop and start in a disposable x86_64 TEST guest. It did not exercise sign-out, a machine restart, a crash, a refused save or expiry.
  - Keep uncertain rows. Recovery still needs evidence after failed ownership and Close writes. No existing account or recovery draft was used.
- 2026-12-31T00:12Z I checked the stored rows in trial 52866663896 against the actual window counts. The same placement belonged to three different window keys over successive launches. A placement alone cannot identify which folder to recover. Keep the uncertain rows until the app has reliable evidence of which window closed.
- 2026-12-31T00:12Z blocked: Manual launch, Close and normal desktop restore passed on image 33. Refusal, expiry and crash recovery still need a way to distinguish Close from a crash when the app could save neither the new owner nor the Close (T2105). The installed package has no recovery path to exercise yet.
- 2026-12-31T00:13Z Two observations a second apart showed the Reports window focused before stopping the desktop. It still lacked focus three seconds after the restore check. We did not record other surfaces. Sent Kit the steps and the before and after readings for a focus check.
- 2026-12-31T00:14Z Kit confirmed a separate keyboard focus problem after desktop restore and opened T2827. The window and its saved row returned correctly. T2827 does not block checking how Files handles failed writes.
- 2026-12-31T00:51Z unblocked: T2105 is complete. Kit now has the crash record on main. Check the delivery order in the installed Files path to see where the old record can be retired before a window is used again.
- 2026-12-31T00:51Z started: Trace the shipped desktop and Files behavior when a restored folder is opened and then closed while Files cannot save changes. Find which evidence is still available, or the precise interface that is missing.
- 2026-12-31T00:52Z The shipping restore path can draw a named, closable loading frame before reading a folder. Any check that a new run owns the saved key and placement must happen before that first frame, including a delayed offer.
  - Kit removes a closing ID from this run’s list. It keeps the earlier crash list separately through process restarts in the same session. Files still has no run ID in its saved window rows.
- 2026-12-31T00:53Z Kit delivers Restore before a waiting press and may release the press after three seconds. The desktop drops an unanswered placement when Files finishes without making that window. A refused restore therefore needs a path to retry if the folder should still come back.
  - The existing API forgets a whole crash. Clearing it on a partial restore would take away the other folder’s offer. To show the restored window despite a refused ownership write, Kit would need to confirm removal of that placement for the named crash before display, preserving siblings and a newer crash.
  - Files can instead withhold that saved window when it cannot record the new owner. Keep older rows without a proven run out of crash offers and cleanup. A desktop request is separate evidence for restoring a known folder. This was a source review only.
- 2026-12-31T00:54Z Asked Kit whether any desktop request can reach a window still named in the previous crash record during that same session. A missed window can drop out of the desktop restore list. A later retry is not guaranteed.
- 2026-12-31T00:54Z blocked: Awaiting Kit confirmation of whether the same window can be in desktop restore and the crash offer at once. Verify refused writes and expiry on the installed app once Files can check ownership before showing a restored window.
- 2026-12-31T00:55Z Kit confirmed the overlap is possible in the desktop code. An app that crashed shortly before the compositor stopped can come back once. The earlier crash record can survive that restart. This has not been reproduced on the installed system.
  - T2835 asks Kit to exclude the restored window before it appears while preserving the other folders in the offer. Removing the entire offer would lose those folders. The remaining checks must include a failed write and a manual launch.
- 2026-12-31T00:55Z blocked: Waiting for the single-window crash record operation in T2835 to cover a refused ownership write. Keep uncertain rows. Verify partial restore, Close, a later manual launch and expiry on the installed desktop.
- 2026-12-31T01:00Z Kit supplied forgetCrashedWindow in the desktop 83 candidate at bfc8402f14. Mac unit checks passed. I asked Kit to cover an unreadable record on the final check after a failed update. Both Linux runs and installed behavior remain open.
- 2026-12-31T01:00Z blocked: Waiting for Kit to confirm the result after a failed read in T2835 and for desktop 83. Check refusal, partial restore, Close, manual launch and expiry on the installed desktop.
- 2026-12-31T01:03Z I checked the fix in c2f6c26a8f. Kit now treats a final read failure with the record still present as uncertain. Its regression covers a refused update, a refused removal and a failed final read together. Never use that result to reopen a folder.
- 2026-12-31T01:03Z blocked: Waiting for desktop 83 to deliver Kit’s T2835 change. The installed Files checks still need a partial restore, refusal to save, Close, a later manual launch and expiry.
- 2026-12-31T01:14Z Kit reproduced the focus loss in T2827 on image 33, run 52870999233. Both a session stop and an account sign-out preserved the keyboard focus record. An app that opened at sign-in took focus first.
  - Kit is testing the desktop repair. For the next installed check, observe all windows before typing. Files should leave keyboard focus to the desktop.
- 2026-12-31T01:47Z unblocked: Kit included the keyboard repair in the desktop 83 branch. We can prepare the repeat while the image and crash recovery work remain pending.
- 2026-12-31T01:47Z started: Adapt the installed session restart check to record which window has the keyboard before the first shortcut. The image 33 trial reopened Files if the restored window lacked focus.
- 2026-12-31T01:49Z I checked the image 33 comparison. Reports kept its key and placement with no focus. The launcher gave it focus before Ctrl-N.
  - The desktop reader can count focused windows across all apps. The repeat will check Reports before stopping and after starting the desktop while the same account stays signed in.
- 2026-12-31T01:51Z The new trial follows the same Reports surface for five seconds before the stop and ten seconds from its first appearance after startup. A later good sample cannot erase a failed one.
  - Ctrl-N is the first input after the restart. It must leave Reports in place and give a second Files window its own saved key and placement. The check then visits Plans and closes each window.
- 2026-12-31T01:53Z The repeat requires both Tasks and Demo to appear after restart. Kit’s image 33 comparison showed Demo holding focus at the first Reports sample and after two, five and ten seconds.
  - Shell, Python and read-only database reader syntax passed. I checked the order of input and the assertions against the earlier records. No guest or hosted job ran.
  - The installed result still needs the first TEST image with desktop 83. This trial covers a direct desktop stop and start only.
- 2026-12-31T01:53Z blocked: Waiting for a TEST image with desktop 83 to repeat the keyboard check (T2827). With T2835 available, verify a partial restore, a refused save, Close, manual launch and expiry separately in installed Files.
- 2026-12-31T02:46Z unblocked: Desktop 83 is in final checks at 8ae83a9a08. I confirmed that it contains T2835, its unreadable record fix and T2827. We can now connect Files to the single-window operation independently of the installed keyboard trial.
- 2026-12-31T02:46Z started: Check the owner of the saved window before its first frame. If Files cannot save the new owner, use the single-window result from Kit to keep that folder out of a later crash offer. Preserve uncertain rows. The keyboard check still needs a TEST image with desktop 83.
- 2026-12-31T02:47Z At 8ae83a9a08 the desktop path reserves a saved row, draws its frame and then awaits its folder. I will check its run, key and placement both at reservation and after the read.
  - The version 7 database has no run field. Use the existing migration transaction and Kit backup, leaving older rows without a guessed owner.
- 2026-12-31T02:49Z Kit can lose the whole crash list if it cannot rewrite one entry. A committed change of run already excludes the restored window, so ask Kit to change the list only after a refused owner write.
  - The launch test host can use Kit’s exported record operations with generated runtime data. The existing slow-restore check passed locally.
- 2026-12-31T02:49Z The Files startup check at 8ae83a9a08 starts from version 1, retries after a refused backup, then changes the version number to test refusal. It never opens a real version 7 database in the new app.
  - The Linux restore check also needs the test compositor on each architecture. Without it the script can exit successfully after skipping restore.
- 2026-12-31T02:50Z The new storage path records a fresh run on creation and transfers a saved window under the SQLite writer lock before the first desktop frame. After a refused deletion it remembers Close in memory and tries a separate marker.
  - I am exercising delayed offers and folder reads against the real run reader. An unsupported database must never trigger the fallback.
- 2026-12-31T02:52Z Nine new startup checks passed. SQLite refused all writes during both a loading Close and a mounted Close. Kit kept Home and dropped only Work. A successful owner write left Kit’s record intact.
  - A newer or unreadable record during the failed write showed no named frame. I am tightening the Close transaction and the direct saved-key path before handoff.
- 2026-12-31T02:54Z Prepared a hosted command for both Linux architectures. It checks Files types and native tests, startup refusals and restoring one and two windows under the test compositor.
  - The separate upgrade trial opens Work in version 7, selects a file and restarts without a window on version 8. It checks the saved row and backup, then checks that old Files refuses version 8 without changing either file.
  - The generated shell and Python parsed. No hosted jobs or installed tests ran for this preparation.
- 2026-12-31T02:55Z The writer-lock race passed for a loading frame and an active browser. A second connection took the same key and placement just before Close. Its new owner and row survived.
  - The version 7 rollback and retry kept both window rows and the pending transfer. 201 checks passed, 20 platform checks skipped locally. Files types, lint and 25 structure and style checks passed.
- 2026-12-31T02:57Z Signed 031f7ea963 on kit/t1678-ownership from desktop 83 at 8ae83a9a08. No push. The version 8 migration keeps older windows without inferring which run opened them.
  - The final local checks passed 241 tests with 20 platform skips across Files, Kit run records and structure. Strict Files types, lint, the Files component and controller checks and the Python startup script’s syntax passed.
  - The launch host and app unit identity were supplied by the tests. Installed startup, refusal, manual recovery and expiry remain open. If all Close writes fail, the in-memory guard ends with the process. No offer UI or cleanup was added.
- 2026-12-31T02:58Z I reviewed 031f7ea963 on the desktop 83 candidate. Close now rechecks the owner under the same writer lock as deletion. The fallback touches the matching crash record only after the ownership write fails.
  - Linux trials 52890230086 on arm64 and 52890245337 on x86_64 have started. Arm64 reuses the module from 52888502060. The x86_64 job needs a fresh build. Allow 5 or 13 minutes respectively, with deadlines at 03:13 and 03:21 UTC.
- 2026-12-31T03:01Z Arm64 run 52890230086 passed types. Two test bundles could not start. The file edit and navigation tests supply a window host without the three new Kit run operations. Asked for a test-only fix. The run stopped before the headless window and upgrade tests.
- 2026-12-31T03:01Z The arm64 Files run at 031f7ea963 found two launch hosts that lacked the new Kit run exports. I am checking all Files test hosts and the complete local suite.
- 2026-12-31T03:02Z Signed 8495b2bee4 changes only the editing and navigation test hosts. All three Files startup hosts now export Kit’s real run functions. The two affected suites passed 41 tests with 3 platform skips. Lint passed.
- 2026-12-31T03:02Z The full local Files suite finished in 22 seconds at 8495b2bee4. It passed 808 of 908 tests, skipped 100 and had no failures. Linux still needs the updated test hosts.
- 2026-12-31T03:03Z I checked that x86_64 run 52890245337 stopped at the same two missing exports. Both tests now use the real Kit run functions. Nothing in the app changed in the follow-up.
  - At 8495b2bee4, repeats 52890924951 on arm64 and 52890936009 on x86_64 started at 03:03 UTC. Allow around five and thirteen minutes respectively, with deadlines at 03:19 and 03:27 UTC.
- 2026-12-31T03:08Z The arm64 repeat 52890924951 passed 908 tests with one macOS-only skip, plus types, the Files window checks and one- and two-window restores under the compositor. I read the older app’s update warning and the upgrade results. The selection survived the upgrade, the older row gained no invented owner, and starting version 7 again left the database and backup byte identical.
- 2026-12-31T03:13Z The x86_64 repeat 52890936009 at 8495b2bee4 passed the same 908 tests with one skip, types, both window checks and the v7 upgrade and refusal. I checked the selected file in Work, the “Files Needs an Update” window and the saved rows. Closing Home left Work selected at first on both processors.
  - Both trials preserved the new database and the version 7 backup byte for byte when the older app tried to reopen. This checks the migration and window ownership. It does not activate a crash offer or remove expired rows.
  - The x86_64 command took 468 s including 123 s for the module and 147 s for the compositor. Arm64 used the existing builds and took 139 s. Kit’s desktop 83 x86_64 artifacts were still queued.
- 2026-12-31T03:13Z blocked: Waiting for the first TEST image with desktop 83 to check the restore keys in T2827. Group the Files change with the next Apps run after desktop 83 lands. The installed check still needs partial recovery, a refused save, Close, manual relaunch and expiry.
- 2026-12-31T03:47Z unblocked: Desktop 83 landed at 6d5310e686 with T2835. Grouping 031f7ea963 and its test fix 8495b2bee4 with Software for the Apps checks. Installed restore checks remain separate.
- 2026-12-31T03:48Z Signed e139cdc0b7 on kit/apps-short83 with T851. The Files tree matches 8495b2bee4. Desktop 83 on main matches the tested 8ae83a9a08 outside Markdown. Waiting for the native and compositor builds in 52896288187.
- 2026-12-31T03:49Z Checked run 52896288187 at 03:49 UTC. Neither architecture had both artifacts yet. The build normally takes four to six minutes. Check until 04:03 UTC, then ask Kit if the builds are still missing.
- 2026-12-31T03:55Z Both compilers and both compositors had published their files by 03:55 UTC. Pushed e139cdc0b7 on kit/apps-short83. Allow six and a half minutes for the short checks and ten more before checking with Kit.
- 2026-12-31T03:57Z The 15-second plan in 52897332399 selected the short path for e139cdc0b7. Four jobs running at 03:57 UTC, unit and screens on arm64 and x86_64.
- 2026-12-31T04:06Z Run 52897332399 passed at e139cdc0b7. I checked all four job summaries. Both architectures passed the unit and screen checks, including 336 component checks and two conformance checks apiece, with no unjudged results. Files matches 8495b2bee4.
- 2026-12-31T04:07Z Landed with Software at c21330eeac on main. Verified that the merged Apps tree matches e139cdc0b7. OS and Kit have the revision and database change. Full run 52898727777 queued at 04:06 UTC. Check by 04:34 UTC.
- 2026-12-31T04:07Z blocked: Needs the first TEST image containing c21330eeac. Check keyboard focus on sign-in, desktop restore, a refused write, a crash partway through restore, manual launch, Close and expiry. Preserve unrelated folders and uncertain rows.
- 2026-12-31T04:07Z OS confirmed c21330eeac for image 35, after image 34 lands. This will be the first installed check with the desktop and Files fixes together.
- 2026-12-31T04:09Z unblocked: I checked the image 35 trial against c21330eeac. Its preflight expects 81468113 as an ancestor. Desktop 83 landed in a combined commit and fails that test. Fix the preflight and check that restored rows belong to the new Files process before running on the image.
- 2026-12-31T04:10Z The image 35 candidate at c042363850 pins c21330eeac in Files, the Kit host and both compositor elements. Both landed changes are ancestors of that pin. The Files source matches 8495b2bee4 and all three compositor files from the keyboard repair match 4e1521f751.
- 2026-12-31T04:11Z Prepared the image 35 trial. It checks schema 8 and the running Files unit on both sides of each saved-row reading at the ownership checkpoints. Reports must change owner across the desktop restart before input while keeping its folder, key and placement.
  - The local preflight accepted c042363850 and rejected image 33. Shell, Python and the generated read-only G8 reader passed syntax checks. The focus sampling routines are unchanged. No hosted job or guest ran.
- 2026-12-31T04:12Z I compared the focus and observation routines with the image 33 follow-up. They are unchanged. I ran the revised preflight against three revisions. It accepts the image 35 candidate and rejects both image 34 and image 33. No installed result yet.
- 2026-12-31T04:12Z blocked: Waiting for the image 35 TEST artifact. Check focus, transfer of window ownership before input, Ctrl-N and Close after desktop restart. Sign-out and sign-in, a refused write, partial crash recovery, manual launch and expiry also need installed checks.
- 2026-12-31T04:14Z Full run 52898727777 was still queued after seven minutes behind desktop 83. I checked the earlier run. Kit has the one failed Pages sample. The Apps jobs on the short branch passed.
- 2026-12-31T04:22Z OS started full image 35 run 52900457815 at c042363850. I asked for the TEST artifact and matching work branch for the x86_64 check. Our full Kit run started at 04:17 UTC after 11 minutes in the queue.
- 2026-12-31T04:23Z OS confirmed base/joint-35 at c042363850 for the trial. Run it once the x86_64 image job in 52900457815 has passed and its TEST artifact is available. OS will send the result of the image job.
- 2026-12-31T04:34Z At the 04:34 UTC deadline, 16 jobs had passed and 25 were running. Both first-frame jobs passed. The previous Kit build took 31 minutes, and this run spent 11 minutes in the queue. Asked Kit about the remaining time. Check the specific run by 04:58 UTC.
- 2026-12-31T04:48Z Read main run 52898727777 at c21330eeac. All 43 active jobs passed. Total 40m36s, including about 11 minutes in the queue. The longest job was behaviour-3 on arm64 at 22m24s. Both first-frame jobs passed.
  - The Rust package tests could not judge the whole-disk restriction on either processor. I checked the separate filesystem job step for T2668. Both ran that test with mounts and passed. Two macOS display-scale cases had no result on the 1× display. No installed check yet.
- 2026-12-31T06:10Z unblocked: The image 35 x86_64 job passed. Verified the source and running the Files restore check on that TEST artifact.
- 2026-12-31T06:11Z The x86_64 image job in 52900457815 passed at c042363850. I checked the six relevant element pins and the merged Files and compositor sources. Hosted run 52913847894 started at 06:10 UTC on the TEST artifact. Allow ten minutes plus ten, until 06:30 UTC.
  - This checks the same signed-in account through a desktop restart. Compare Reports focus before any input, database ownership, Ctrl-N, closing each folder and a manual relaunch.
- 2026-12-31T06:55Z I read the installed image 35 comparison from x86_64 trial 52913847894. It passed in 512 seconds after 48 seconds of preparation. Reports kept its key and position. Its row kept the previous owner while Files was stopped, then belonged to the new process before any input.
  - All 11 samples through 10.519 seconds kept the keyboard in Reports even with Tasks and Demo mapped. Ctrl-N opened a second, focused Reports. Closing Plans removed only its own row. Closing Reports left none. A manual launch opened Home with a fresh key at the same position.
  - The account stayed signed in. A refused save, expiry and a crash during restore remain separate checks.
- 2026-12-31T06:55Z blocked: The normal restart and close sequence passed on image 35. Coordinate the remaining installed expiry, refused-write and crash cases with the reserved storage and temporary window work in T2370. A full sign-out and sign-in is still untested.
- 2026-12-31T10:21Z On image 35 the OS coordinator signed out and back in on the x86_64 PC. Files had the keyboard after three seconds. Typing selected a file with no earlier click. Six other windows came back without focus (T2827).
  - This check did not cover a crash. In the separate rollback test the saved Projects row survived but Files received no usable restore on return. Preserve uncertain rows while following T2920.
- 2026-12-31T10:21Z blocked: Coordinate installed expiry, a refused write and a crash during restore with T2370. Preserve pending offers through the version mismatch in T2920. A normal sign-out and sign-in passed on the image 35 PC.
- 2027-01-01T16:21Z Image 40, x86_64 (run 53151555182): after the Files unit was killed (SIGKILL, SIGSEGV) no window or offer came back by itself, and the dock opened a fresh window with all saved rows kept. Whether a unit killed this way counts as a crash was not established, so this settles nothing; expiry and a refused save were not tried.
