---
id: T802
title: Settings — Show where disk space goes by app, file and user
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-23
updated: 2027-01-01T21:40Z
blocked: In Settings → Storage, does the order of the colored bar and the lists below help you find what’s taking up space? Try finding Projects on the shared computer and in “Storage for one person”.
waiting: the owner
parent: T498
preview: canvas kit/t802-storage-preview: Storage when space is low; Storage when the disk is almost full; The notification when space is low; Storage; Storage for one person; Storage while measuring; Storage with account totals; Storage with missing figures
---

## Goal

The owner, 2026-12-23

“For settings: good storage management (to understand what takes space, what apps, what files, what users, and so on).”

Start with a storage overview and interactive drill-downs on generated data. Distinguish installed app size, private data, retained data and cache. Find large personal files and reveal their location. Keep other users’ contents private.

## Thread

- 2026-12-23T12:38Z agent, iteration 1: Storage shows what takes up space and how much you can still use. The surrounding Settings layout is in T372.
  - Choose Show All under Apps for the breakdown. Open Trail Maps to see data kept after removal, then go back.
  - Under Large Files, Test machine.img is a 120 GB file that uses 28 GB on disk. Show All lists the folders.
  - Switch to Storage with account totals to see separate totals for other people, or Storage with missing figures for a partial reading.
  - All names and sizes are made up. This preview can’t clean up space or open real files.
  - your turn: When space runs low, does this show you where to look first?
- 2026-12-23T13:49Z agent, iteration 2: App Data ranks apps by space used in your account. The bar shows your 314 GB account within a 512 GB disk.
  - Choose Show All for the 64 GB breakdown and two separate installation estimates, 10 GB for programs and 12 GB for shared runtimes and extensions.
  - Open Photo Editor for its 20 GB of data and 4 GB program estimate, or Trail Maps for retained data.
  - In Storage with missing figures, measured sizes stay visible and missing ones say Unknown. The examples are read-only and made up.
  - Is it clear which numbers count toward your account?
- 2026-12-26T08:00Z owner: That's pretty good. A few details:
  - I don't think we should really call out "app data", that space should be app install + app data, and just be called Apps. From the user's point of view, both are kind of the same bucket. Will break both down when viewing a specific app. By doing this we can also remove the whole "estimated install sizes section". Shared runtimes can count towards the apps total.
  - It's a good start. In the future, we might want to call out images/videos/other docs, and that might include specific app categories (the photos app might count towards "photos", while all messages app might count toward "messages").
  - Not sure I love the "large files" section. Showing just 3 files isn't super useful. We need to find a better top-level visualization that can then be opened to view the details down to specific files.
  - People section is good.
  - This whole "settings section" component with header, rows, subtext needs to become part of the base component library, as I'm sure apps could benefit from using it.
- 2026-12-26T08:00Z agent, state: seen
- 2026-12-26T12:02Z agent, state: I’ll group programs, data and shared runtimes under Apps, with details per app. I’ll keep People and replace the three-file sample with an overview that opens into the full list. Kit is working on the shared settings section in T1589.
- 2026-12-26T12:19Z agent, iteration 3: Apps now includes programs, data and shared runtimes. Open an app to see its breakdown. Only the data counts against your account in this example.
  - Files shows space by folder. Choose Show All to see individual files and where they live. People stays as before. The sections now use Kit’s shared components.
  - Does the folder chart make it easier to decide where to look? The numbers are examples.
- 2026-12-27T03:13Z owner: Could we try a single gauge that combines the space for apps, space by folder, and space from other users?
- 2026-12-27T03:14Z agent, state: I’ll try one storage bar for Apps, your folders and other users, with free space alongside them. I’ll keep the breakdown below it and show what happens when some figures are missing.
- 2026-12-27T03:19Z agent, iteration 4: One bar now shows Apps, each folder, Other People and System on the same 512 GB disk. The example separates 80 GB free in your account from 84 GB that other accounts can also use.
  - Try “Storage with missing figures” to see what stays unclassified, or “Storage with account totals” to see the breakdown by person. Show All Files opens the individual files.
  - Is it easier to see where the space goes with this single bar?
- 2026-12-31T05:06Z owner: - Let's make sure we don't show the "People" section when there's only one user.
  - Let's support a hover state on the bar where we "light up" the hovered section + the same item in the legend underneath.
  - We won't instantly have these counts, so we need a loading state while we're measuring.
  - Let's see if we change the order so that we can end with an unbounded list of apps:
  - 1. System
  - 2. People
  - 3. Your files, broken down by category (one row each).
  - 4. Apps.
  - Match the order in the bar of course.
- 2026-12-31T05:07Z agent, state: I’ll match the bar, legend and sections in that order, highlight the matching label on hover and show the full app list last. I’ll include examples for one person and for a measurement in progress.
- 2026-12-31T05:14Z agent, iteration 5: The bar and the page now start with System, then People, Your Files and Apps. Each file category opens its own list. Scroll down for the full app list.
  - Hover over Projects in the bar to highlight its label. “Storage for one person” drops People entirely. “Storage while measuring” shows what appears before the figures arrive.
  - Does this order make it easy to find what’s taking up space? The figures are examples.
  - the canvas around it is older than main's
- 2027-01-01T21:40Z agent, iteration 6: Is this the right warning when less than 10 GB is left?
  - You asked for it with the swap files: a notification, and a notice in Storage.
  - “The notification when space is low” is a picture of it, light and dark. A press on it will open Storage.
  - “Storage when space is low” has the same words at the top of the page, and says where to begin. It has no Close: it goes by itself once there is room again.
  - Under 2 GB both get stronger: “The disk is almost full”.
  - Later they also say that fewer apps can stay open. That is true only once the swap files are in the system.
  - The rest of the page is as you last asked for it: System, People, Your Files, then Apps, in the bar and below it. Does that order help you find what takes up space? Hover over Projects in the bar to see its label light up.
  - The figures are examples.
  - the canvas around it is older than main's

## Done when

- [x] Try a capacity breakdown with figures that reconcile, largest apps and files first, per-user totals and a return path. Distinguish space used from space a person could free and show unknown or incomplete readings.
- [ ] Coordinate the T372 Settings design and OS accounting. Keep this review read-only. Review cleanup actions separately.
  - Connect authorized real sources and verify the installed screen and both architectures.
  - With T2297, check an app whose only saved file is in its own Home. Count it once under the app and once in the same total after removing the program, now as retained data. Exclude it from personal folders and reclaimable cache.
  - Open Storage from each low-space warning with Kit T1781 and OS T2479. Check a cold launch and an existing Settings window.

## Log

- 2026-12-23T12:20Z started: Coordinating a read-only storage view with the T372 designer and T803. All examples use generated data.
- 2026-12-23T12:21Z Agreed with T372 on a Storage section below the capacity bar, 572 points wide. App, file and people views stay inside that design.
  - Proposed separate totals for shared data, space used and space a person could free to OS T803. No live data or destructive actions.
- 2026-12-23T12:22Z The T372 designer proposed six categories. Trash counts under Your Files and shared app resources count once under Apps. T805 covers visibility of other accounts.
  - The current base has no matching local host. Using kit/t802-storage-preview from f0c1236a6 for offscreen work with its matching host, the loader fix and the same canvas source as main. No native build.
- 2026-12-23T12:23Z OS T803 found that the disk can look full because free space is assigned in advance. Show the person’s available space and disk capacity separately.
  - Rank personal files by space on disk. Leave out Trash and File History until measured. T805 still holds the visibility choice.
- 2026-12-23T12:26Z Drafted the account breakdown and the detail sections for installed apps, retained data and file locations.
  - The bar splits only the account’s current allocation. A partial report leaves missing figures out and labels the remainder. Cache savings stay outside the bar.
- 2026-12-23T12:28Z Connected the read-only overview to the app and file lists, individual size details and a return path. Targeted TypeScript check passed.
  - Generated examples include a removed app, a file whose allocated size is smaller than its logical size, combined or individual account totals and partial data.
- 2026-12-23T12:29Z Seven examples drew offscreen in light and dark on the matched preview host. Sent Apps and T372 the samples for review before registration.
  - The account example shows 170 GB of files, 64 GB of app data and 80 GB free in its 314 GB allocation. It can grow by 72 GB.
- 2026-12-23T12:31Z Apps and T372 reviewed the first samples. The incomplete report still listed apps with totals despite missing category measurements.
  - The next pass uses one row design and a single app page, puts file locations in rows and shows combined other accounts by default.
- 2026-12-23T12:33Z Agreed on a read-only report with T813. An incomplete app inventory has no aggregate size, and shared runtimes sit outside app totals.
  - T372 recorded the need for long grouped lists in T279. These generated groups have at most six items.
- 2026-12-23T12:33Z T372 recorded virtualized navigation rows under T279 for long lists. A fixed number of sample rows suffices for design. T813 owns the accounting independently of the UI.
- 2026-12-23T12:36Z Revised the pane after design review. App rows lead to one app page with Back. The full list explains the estimated 74 GB as 10 GB of programs and 64 GB of account data. Shared resources stand apart.
  - File rows show their folders and both sizes when they differ. The partial report omits unavailable groups. Other accounts share a single total pending T805.
  - The targeted TypeScript check passed. All nine design examples drew offscreen in light and dark. Sent Apps and T372 the large and small examples for review before registration.
- 2026-12-23T12:37Z Signed local commit 506b17638 on kit/t802-settings-storage. Design branch kit/t802-storage-preview at ad297a3b7 has identical Settings source on its compatible canvas host.
  - No user data, system changes or cleanup actions. T813 confirmed its calculation matches the generated reports. Real measurements and installed verification remain open.
- 2026-12-23T12:38Z preview: canvas kit/t802-storage-preview: Storage; Storage with account totals; Storage with missing figures
- 2026-12-23T12:38Z checked: Try a capacity breakdown with figures that reconcile, largest apps and files first, per-user totals and a return path. Distinguish space used from space a person could free and show unknown or incomplete readings.
- 2026-12-23T12:38Z Registered iteration 1 after Apps and T372 reviewed the samples. Preview --print lists Storage, Storage with account totals and Storage with missing figures in that order. Thread show confirms the post.
  - The canvas overlay matches main. The preview loader matches 235667e48. Dependency hash and workspace links match the design checkout, the existing native host matches its inputs and both socket paths fit.
  - The matched preview drew all nine examples offscreen. The owner opens the window. No design verification until signoff.
- 2026-12-23T12:39Z Prepared a separate local integration worktree for the battery controller and storage pane. Resolved the two Settings dependency conflicts by keeping both dependency sets and the battery test script.
  - The registered design branch is unchanged. T813 will integrate separately after it lands.
- 2026-12-23T12:39Z Reviewed the updated overview, app breakdown, missing readings and account variants. The installed size estimate separates the 10 GB program total from 64 GB of account data and 12 GB shared. Confirmed the registered three-entry canvas and the first thread iteration.
- 2026-12-23T12:39Z Signed local integration 043efca6d on kit/t802-settings-integration combines 506b17638 and 23251e6d6. The targeted strict type check passed for the storage pane and battery controller together.
  - All three T802 worktrees are clean. The design round remains on ad297a3b7.
- 2026-12-23T12:39Z blocked: Waiting for the owner’s review of iteration 1. T813 integration follows its landing. T803 and T817 cover live measurements.
- 2026-12-23T13:24Z For live totals, withhold the app sum until the private usage inventory and active program list agree. Do not collapse duplicate app IDs, treat missing measurements as zero, or count an image program as account space. OS T803 has the coverage question. The visual sample is unchanged.
- 2026-12-23T13:26Z OS confirmed the T803 requirements. A measured empty set differs from partial coverage. An app installed over an image copy has two locations and one active copy. Only measured whole categories get totals. Shared runtimes and unmatched space remain separate. The form of the fields is pending.
- 2026-12-23T13:36Z The 74 GB combined sample in this design is superseded. T803 separates 10 GB of estimated installed files from 64 GB of allocated account data. Keep both visible separately. T813 is correcting the independent model before another design iteration.
- 2026-12-23T13:41Z assigned: Files actions agent
- 2026-12-23T13:41Z Preparing the next generated preview to correct mixed measurements. Keep the same three entries. The private data ranking can stay visible even when an installed size estimate is unavailable. The live calculation and verification remain separate.
- 2026-12-23T13:42Z unblocked: Checked the registered ad297a3b7 worktree. No local edits. Canvas matches main and the loader matches 235667e48. The local module is absent, but addon-inputs found an exact match for offscreen work. Staging the correction separately before registration review.
- 2026-12-23T13:44Z The registered branch is still clean. Using a matching local host for offscreen drawings of a separate generated copy. The original nine samples drew after shortening the temporary socket path under build.
  - The updated ranking is 20, 16, 14, 6, 5 and 3 GB of app data. The two installation estimates are 10 GB of programs and 12 GB of shared runtimes and extensions. The partial report keeps measured apps visible even when a program estimate or an app’s data total is missing.
- 2026-12-23T13:47Z Staged the three generated previews and their detail pages for review. App Data ranks 20, 16, 14, 6, 5 and 3 GB. The 64 GB total excludes the two installation estimates of 10 and 12 GB.
  - Focused types and offscreen draws passed in both themes on a matching existing host. Nine states plus two partial drilldowns keep measured data visible when the program or cache size is missing. Awaiting review before changing the registered sample.
- 2026-12-23T13:49Z Signed local a8348a58c on kit/t802-storage-preview. Iteration 2 labels the 314 GB account bar separately from disk capacity and formats 0 bytes with the localized long byte unit.
  - Focused types passed. Nine registered-source examples drew in light and dark on the matching host. Reviewed the small window and both additional partial drilldowns offscreen. Preview --print lists the three original entries in order.
  - No live data or owner windows. T813 is separate. Verification awaits design approval.
- 2026-12-23T13:49Z blocked: Waiting for the owner’s review of iteration 2.
- 2026-12-23T14:25Z The overview puts 512 GB disk next to a bar whose segments add up to 314 GB for this account, with another 72 GB of possible growth. Label what the bar represents and separate disk capacity. Preserve the distinctions between retained data, estimates, missing measurements and occupied bytes.
- 2026-12-23T14:29Z Correction to the preceding entry. That drawing was from a superseded pass. The registered a8348a58c iteration already labels Your account · 314 GB and Disk capacity · 512 GB separately. Confirmed in storageCapacity and the current overview and partial render. Keep the distinction.
- 2026-12-23T15:03Z The independent storage calculation landed in 75adced0b. Both Linux architectures passed 14 checks. Real totals depend on T803. Visibility of other accounts remains open in T805.
- 2026-12-23T19:45Z Storage’s Back button is simulated in the preview. On integration, let Settings handle its navigation and command availability.
- 2026-12-23T21:02Z T1040 found two lookalike folder labels that led to different directories. A normal folder launch can leave a previous selection in place. Keep Show in Files in the preview only for now.
  - OS T803 covers referring to the measured item. Kit T1041 covers returning the outcome to Settings. Apps T1042 tries selection with filters and history.
- 2026-12-23T21:09Z T1042 showed how to reveal a file hidden by the current search and return to the search with Back. The visit can store the proof it matched once. Kit T1041 proposes waiting for the frame that shows the selection. OS T803 still needs a comparable identity.
  - Forward could select a later replacement by name. T1049 checks whether ordinary history has the same problem.
- 2026-12-23T23:07Z In T1097 a reinstall during measurement could make Settings mislabel active data as retained. Withhold obsolete program lists entirely and treat the corresponding bytes as unmatched until measured together. T803 has the request for consistent readings. This used generated answers only.
- 2026-12-24T00:03Z Owner, 2026-12-24 UTC, answering T805
  - Only administrators see individual account totals. Everyone else sees a combined total for other users.
  - The existing Storage with account totals sample is the administrator view. Storage shows the combined amount. Neither presentation opens another account.
- 2026-12-24T00:34Z The trial in T1129 shows why both the group total and each administrator row need to distinguish a complete number, a lower bound and a missing reading. Do not present a partial zero as a complete zero. Keep the current design round unchanged until feedback.
- 2026-12-24T02:16Z T1082 is considering a separate private Home for each app. Its contents can include user documents and app settings. If adopted, measure it once within the app’s account storage and include it in retained data. Do not infer a document count from directory names.
- 2026-12-24T03:32Z T617 can temporarily refuse a write while free space is still visible. Keep measured usage and available space separate from whether a save will succeed. A genuine full disk can also continue to refuse.
- 2026-12-24T05:19Z T1243 measured 16 MiB plus 8 KiB of distinct file data. Adding the sizes shown against each name counted 32 MiB plus 8 KiB. Even grouping hard links left an extra 8 MiB from a clone. Use a separate total, with coverage from T803.
  - Deleting one of two names for a 5 MiB file returned nothing. A snapshot also kept all 8 MiB of another deleted file. The ranking describes file allocations and cannot predict savings. The trial used a generated uncompressed Linux volume.
- 2026-12-24T05:21Z OS accepted the T1243 requirements in T803. It will measure the files total separately, distinguish logical and allocated sizes, and separate row IDs from file identities. Rows must not promise how much space deletion will free.
  - The first service step after T617 is account totals. The large-file listing follows.
- 2026-12-24T06:10Z T1270 measured why the storage bar needs a separate figure. On the first test disk, five names represent four files holding 120 MiB, taking 16 MiB plus 8 KiB in distinct live data. Counting the allocation once per file still adds 8 MiB twice.
  - The private model preserved file details and app data independently and cleared details on account changes. What people see and which number sorts the files still await the design.
- 2026-12-24T06:11Z OS confirmed in T803 that only figures known to be separate belong in the account bar. A change of account or access replaces the complete reading. OS starts that work once T617 lands.
- 2026-12-24T06:17Z The sign-out change in T617 is on main at 3a5c63823. No current app code branches on the old account states. A closing account can still be releasing space. Wait for the storage reading before changing a total.
  - OS next integrates private Trash in T783, then the account figures in T803.
- 2026-12-24T07:26Z T1303 found that three matches and four can return the same first three rows. Show All needs a separate indication of further rows. Missing measurements can still leave the reading partial even when there are no further ranked rows.
  - With generated entries a short initial answer kept the independent totals and cut 13.2 MB to 906 bytes. A new account, access change or replacement listing invalidates older pages. OS T803 has the measurements. Ranking and the design remain open.
- 2026-12-24T09:13Z T1350 found that the current collection example expects a complete list. Keep unmatched usage separate while either source is incomplete. A missing app row alone does not prove the remaining data belongs to a removed app.
- 2026-12-24T10:05Z OS accepted the T1378 review. T1379 covers the Kit reader and T1380 checks the new quantities. Free is writable now. Shared is an upper bound. A missing or stale report clears previous details.
- 2026-12-24T12:07Z On T1430 I confirmed six persistent samples after Remove App Only, even with the same empty app list as before installation. Program and data rows need their own common reading. A disk reading can arrive separately. Sent the findings to OS and Kit.
- 2026-12-26T12:07Z The original three examples are clean on the designated preview branch. I am keeping a recovery copy and checking compatibility with current Kit before editing.
- 2026-12-26T12:07Z unblocked
- 2026-12-26T12:07Z started
- 2026-12-26T12:08Z Current main brings the T1589 section controls into the preview without a merge conflict. I found an existing matching module and package lock. The previous sample and its local dependencies are preserved.
- 2026-12-26T12:10Z Replaced the sample’s own settings groups with Kit Section and SectionRow, including named Show All actions. The app totals now include the program and data. Shared runtimes appear once in the full list.
  - The overview shows a breakdown by Home folder. I am waiting for local memory pressure to ease before drawing it offscreen.
- 2026-12-26T12:11Z Signed the local merge of current Kit and main at 463be09f3, keeping the design changes separate. The merge retained all nine original Storage sources.
- 2026-12-26T12:14Z The Storage type check passed. All nine generated pages drew in light and dark. Apps shows about 86 GB, including 12 GB of shared runtimes counted once. Photo Editor opens into its 4 GB program estimate and 20 GB of data.
  - The measured account has 234 GB used and 80 GB free. Its possible growth of up to 106 GB stays outside the account bar. The Files overview shows folder shares of 170 GB.
- 2026-12-26T12:17Z The local design revision is 7809f4624. The narrow legend now wraps in two balanced rows and the Apps note explains which 64 GB counts toward your account. The incomplete example leaves the total unknown.
  - A background drawing timed out under load. The final low-priority pass drew all nine light and dark examples in 3.8 seconds. Scoped strict types passed. The coordinator has the gallery for review. No interactive verification yet.
- 2026-12-26T12:19Z Owner, 26 December 2026
  - “I don't think we should really call out "app data", that space should be app install + app data, and just be called Apps.”
  - “Shared runtimes can count towards the apps total.”
  - “We need to find a better top-level visualization that can then be opened to view the details down to specific files.”
  - “People section is good.”
- 2026-12-26T12:19Z Reviewed the generated Storage examples on 7809f4624. The account shows 234 GB used, made up of 64 GB of app data and 170 GB of files. The Apps estimate adds 10 GB of programs and 12 GB shared once. Missing measurements remain unknown. Uses the shared Section and SectionRow.
- 2026-12-26T12:19Z blocked: Waiting on the owner’s review of the Apps total and Files breakdown in iteration 3.
- 2026-12-26T14:25Z OS T803 can temporarily omit the shared bytes during account changes. Kit T1379 already accepts a busy figure. A direct test of diskUsage on main kept free space measurable, withheld the upper limit and left the gap unmeasured while shared or both shared and system were busy. Complete readings recovered.
  - Use a calculating state for missing shared bytes. Check the installed view against T803 when it lands.
- 2026-12-26T15:30Z T1041 now provides the Kit protocol. The running Files app has no handler yet. T1710 tracks selecting the measured file and confirming its frame. Keep the sample action separate from an installed result.
- 2026-12-26T19:03Z T1129 confirmed a complete report through the installed Kit helper on the test PC. It returned no rows for other users on that administrator account. The partial and ordinary-user views still rely on generated examples. Check visible totals and row removal after review.
- 2026-12-26T22:05Z T1710 confirmed Show in Files with a test requester on the installed desktop. One press selected the measured row and focused Files with or without an existing browser. Keep the live action unavailable until Storage can provide both identities and handle uncertain replies.
- 2026-12-26T22:29Z T1811 exercised the public Show in Files call across two simulated Settings windows. Keep one request in flight across the app. Retire the visit as soon as a new reading begins or the view closes. Only a current shown answer confirms the visit.
  - The real PersonalFile row needs the original folder and entry bytes and both measured identities. Keep the action unavailable without them. Recheck from installed Settings with and without an existing Files window.
- 2026-12-26T22:51Z T1822 keeps unambiguous files in order when a row ID repeats and records that the reading is partial. A missing reading and a known empty one stay distinct. All 62 local Settings checks passed. The revised report still needs both Linux checks. The preview is unchanged.
- 2026-12-26T23:21Z In Kit run 52021633394 both Linux targets passed all 62 Settings tests. The Large Files report distinguishes partial, missing and known empty lists. T1822 still needs the landing check. The real scan and the design review are separate.
- 2026-12-26T23:24Z T1838 confirmed that a repeat below the last visible file can still change coverage. Repeating the top seven removed all seven and promoted ranks 8 through 14. On an available reading, apply the display limit after the full report has checked IDs. The nested scan remains on hold.
- 2026-12-27T00:45Z T1822 landed on main. Both Linux targets passed all 62 Settings checks. Repeated file identifiers now leave unrelated valid rows visible with a partial reading. T802 still needs the installed visit.
- 2026-12-27T03:14Z started: Preparing one combined storage gauge and checking which numbers can be added without counting anything twice.
- 2026-12-27T03:14Z The owner in T802, 27 December 2026
  - “Could we try a single gauge that combines the space for apps, space by folder, and space from other users?”
- 2026-12-27T03:16Z The preview now uses the current focused canvas (T1616, signed locally as 7f23f0d1c). Its source matches main.
  - The new example will use the 512 GB disk. A separate measurement for programs and shared runtimes lets Apps include them once. Space free in this account stays distinct from possible shared growth.
- 2026-12-27T03:18Z The draft shows one disk bar with Apps, each folder, Other People, System, shared space and free space in the account. The Files row opens individual files.
  - The scoped type check passed. The missing-figures sample leaves 262 GB unclassified alongside 170 GB in measured folders and 80 GB free.
- 2026-12-27T03:19Z Scoped types passed and all nine examples rendered offscreen in both themes with the matching local module. The legend wraps from three columns at 620 points to two at 470.
  - The full disk shows 86 GB Apps, 170 GB across four folders, 60 GB for others, 32 GB System including the reserve, 84 GB shared and 80 GB free in the account. Per-app estimates stay outside the gauge.
  - Sent the pictures and changes to Apps for review. This uses generated figures only.
- 2026-12-27T03:19Z Apps independently checked the types and reviewed the light and dark pictures. Signed the seven-file design locally as c1a3417e9 on kit/t802-storage-preview. The worktree is clean and the three preview titles are unchanged.
  - The coordinator has the design for the next owner review. Real disk measurements and installation checks remain open.
- 2026-12-27T03:19Z unblocked: Reviewing the single disk gauge requested after iteration 3.
- 2026-12-27T03:19Z I verified the signature on c1a3417e9 and reviewed the seven files. A separate type check and 18 offscreen pictures of the nine examples agreed with the design branch.
  - The example counts app data once, alongside programs and shared runtimes. Real per-app estimates can overlap. The live gauge will need disjoint measurements before assigning the same space to Apps.
- 2026-12-27T03:19Z blocked: Waiting for the owner’s review of the single storage gauge in iteration 4.
- 2026-12-28T05:26Z The owner chose a Home for each app in T1910 (D448). Check how the storage report accounts for its contents while installed and after removal. Keep the single gauge under review.
- 2026-12-28T05:32Z reworded item 2 of 'Done when'; it was: Coordinate the T372 Settings design and OS accounting. Keep this review read-only. Review cleanup actions separately. Connect authorized real sources and verify the installed screen and both architectures.
- 2026-12-28T05:32Z The Settings calculation uses one private data reading per app ID. It checks the breakdown against that account’s app data total. A complete list of installed programs is needed to label kept data after removal.
  - The installed T1129 check covered account totals. It did not measure an app’s Home. Include that folder inside the existing data reading when the live per-app source is connected. The single gauge stays in review.
- 2026-12-28T07:31Z For T2297, compare an App Home with only empty mount points to one with a saved document. The three mount points alone do not count as documents. Include any files moved aside in app data.
  - Check the same reading after Remove App Only. A link must not count its target again. The live per-app measurement is still pending.
- 2026-12-28T21:11Z T2479 needs the low-space warnings in T1781 to open Storage. The two warnings already read capacity, free and shared from storage.report. The installed Settings window opens Power and Sound. Kit’s Settings links do not accept Storage yet.
  - Keep usable space now separate from possible growth. Check that space OS holds back for recovery is excluded from what the person can use. The existing gauge preview is unchanged.
- 2026-12-28T21:11Z reworded item 2 of 'Done when'; it was:
  - Coordinate the T372 Settings design and OS accounting. Keep this review read-only. Review cleanup actions separately.
  - Connect authorized real sources and verify the installed screen and both architectures.
  - With T2297, check an app whose only saved file is in its own Home. Count it once under the app and once in the same total after removing the program, now as retained data. Exclude it from personal folders and reclaimable cache.
- 2026-12-29T04:18Z T1630 at b8c1c9b5a5 supplies SectionPart on Kit’s branch. Its own inset is 12 pt on each side. When it lands, put the gauge, legend and explanation in one part. Remove the extra background, corners and padding in StorageCapacity and keep the accessible group name.
  - Pass the search highlight through isMarked as for battery history in T372. Keep the navigation arrow on Show All Files. Iteration 4 is unchanged.
- 2026-12-29T18:15Z Image 28 keeps a Flatpak app’s temporary files on disk after it quits (T2546). The app’s temporary folder and /tmp refer to the same files. The storage calculation already counts the reported temporary bytes once.
  - When the real source is connected, check the total after quit and after the first sign-in following a restart. Image 28 also reports zero free space if a folder cannot create another file (T2494). The case that borrows space from other accounts is scheduled for image 29.
- 2026-12-29T19:50Z OS T770 proposes a separate list of removed apps. Sent the draft to Kit for T1331. This gives Settings an app identity for retained data. The disk measurement still supplies the bytes.
  - When stable and beta share one App Home, count it once. If the list is unavailable, keep the breakdown incomplete. The gauge preview is unchanged.
- 2026-12-29T20:32Z In the T770 draft, a positive data reading can mean the app has saved settings. It gives no file size. Ask the storage service for the bytes.
  - OS agreed to distinguish an unreadable index from an empty one. The list also says when it omits apps beyond the first 200 (T2655). Leave unmatched bytes unattributed on incomplete readings. Keep a complete account total.
- 2026-12-29T20:37Z At 9a28e1f2b6 on the OS branch, kept_apps says whether the saved index was readable. A new account with no index is known and empty. An unreadable index is unknown even if kept_left_out is zero. Keep that separate from a known index with additional entries beyond the first 200.
- 2026-12-29T22:40Z Image 31 is the first planned trial of OS T770 and Kit T1331 together. An install can leave the data field unknown for every app. A scan can stop after 2,000 entries for one app. Neither means zero bytes. Use the storage reading for size and count the shared Home once.
- 2026-12-31T05:07Z unblocked: Prepare iteration 5 with the new order, hover feedback, one-person view and loading state.
- 2026-12-31T05:07Z Owner, 2026-12-31 05:06 UTC
  - Let's make sure we don't show the "People" section when there's only one user.
  - Let's support a hover state on the bar where we "light up" the hovered section + the same item in the legend underneath.
  - We won't instantly have these counts, so we need a loading state while we're measuring.
  - Let's see if we change the order so that we can end with an unbounded list of apps:
  - 1. System
  - 2. People
  - 3. Your files, broken down by category (one row each).
  - 4. Apps.
  - Match the order in the bar of course.
  - 2026-12-31T05:07Z agent, state: I’ll match the bar, legend and sections in that order, highlight the matching label on hover and show the full app list last. I’ll include examples for one person and for a measurement in progress.
- 2026-12-31T05:08Z started: Preparing the fifth read-only design on the existing preview branch at c1a3417e96. I’ll check the generated examples offscreen.
- 2026-12-31T05:08Z The owner’s instructions above end with “Match the order in the bar of course.” The line marked 05:07 UTC is my reply. The existing data is only for the preview.
- 2026-12-31T05:09Z The old example used the same missing value when other accounts had no reading. I’ll represent an unknown total separately from having no other account.
  - The preview has Section and SectionRow. I’ll use them for the capacity card and lists and keep the four measured folders as file categories.
- 2026-12-31T05:09Z Updated the local preview controls at b0a58f7848 with the minimum window width and tabs for switching between examples. The layout changes are separate.
- 2026-12-31T05:10Z The first pass draws all four sections with category rows, the full app list and a separate measuring state. The scoped type check passed. All 12 entries drew offscreen in both themes on the matching module.
  - For one person, 32 GB of system space plus 170 GB of files, 86 GB of apps and 224 GB free make the full 512 GB.
- 2026-12-31T05:10Z Compared the focused preview with the last standalone tab change af1b0c1da3. Its window code, tab component and remembered page state match byte for byte. The board still reports the older dropdown and width changes as missing. Asked Kit about that comparison. The remaining window differences from main are the new Tasks import path and the controls for adjustable previews.
- 2026-12-31T05:13Z Signed local design 86bb83dc8 on kit/t802-storage-preview after the focused canvas update. Worktree clean. All 12 entries drew in both themes and the scoped type check passed.
  - The generated one-person example omits People. A missing reading leaves the total unknown. Projects opens the two files that use 62 GB on disk.
  - A scratch render with Projects highlighted shows the segment and legend together at 470 and 620 points. No pointer input, live measurements or workflow checks. Sent Apps the galleries for review.
- 2026-12-31T05:14Z preview: canvas kit/t802-storage-preview: Storage; Storage for one person; Storage while measuring; Storage with account totals; Storage with missing figures
- 2026-12-31T05:14Z I reviewed the overview, one-person, measuring, account and missing-data pictures. The Projects highlight follows the bar segment in the separate dark example. Both the full list and the smaller window are scrollable. The hover picture fixes the state for inspection. A real pointer still needs review.
  - The three standalone canvas changes are in b0a58f7848. Keeping the older framework with that preview while Kit reviews the comparison.
- 2026-12-31T05:14Z blocked: Waiting for the owner to review the order, hover feedback and one-person and measuring examples in iteration 5.
- 2026-12-31T05:15Z Kit confirmed the board comparison was reporting superseded changes. The correction is due on main. The Storage entries already use the current tabs.
- 2026-12-31T05:19Z Retested with the board fix in b32ffd4860 and the toolbar subtitle color from main. The board now reports zero missing standalone changes. The five Storage entries themselves are unchanged.
- 2026-12-31T07:05Z blocked: In Settings → Storage, does the order of the colored bar and the lists below help you find what’s taking up space? Try finding Projects on the shared computer and in “Storage for one person”.
- 2027-01-01T21:29Z Storage preview: a notice at the top while the account's free space is under 10 GB, and a stronger one under 2 GB, with two new entries (T3118). Existing entries draw pixel for pixel as before; not yet posted to the owner.
- 2027-01-01T21:31Z The notice for low disk space is in the preview (T3118): “Storage when space is low” with 7.4 GB left and “Storage when the disk is almost full” with 1.2 GB left. I looked at both, light and dark, and the figures agree with the bar and the rows.
  - Changed after that: while sizes are being measured, the notice no longer says that the largest files are below.
  - The round goes to the owner as soon as Kit’s picture of the notification is here, so that one answer covers both.
- 2027-01-01T21:39Z preview: canvas kit/t802-storage-preview: Storage when space is low; Storage when the disk is almost full; The notification when space is low; Storage; Storage for one person; Storage while measuring; Storage with account totals; Storage with missing figures
