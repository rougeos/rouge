---
id: T851
title: Store — Show one Install action and distinguish staged updates
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-30T08:08Z
blocked: OS has restarted T516 for installation, updates and removal in image 32. Waiting for that grant and the signed Software package in T2397. T807 covered the original reads and has finished.
parent: T508
---

## Goal

Apply D410 to the T508 catalog design. Keep a single clear Install action on the app’s own page. The system checks the signed Store. A first launch still asks for permissions. Store removal always keeps data.

Show when an update is installed while the earlier version is still running. Keep the current preview available during the design round. Use generated data until the OS service and Kit support the actions.

## Done when

- [x] Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- [ ] Check one activation per request, reconcile a lost reply and confirm the installed behavior from main with the signed Software package (T2397), the changing calls (T516) and Kit.

## Log

- 2026-12-23T14:15Z started: Applying D410 to the Store design. Keeping the current preview available while preparing the full catalog in scratch.
- 2026-12-23T14:18Z OS proposal for T516 stage B uses a job that outlives the window. A Watch result replaces the whole jobs list. Use the service’s restart flag for the next-start message, allowing several active versions. Store removal always keeps data.
- 2026-12-23T14:27Z The simulated queue survives page navigation in this window. Press Install on the product page to wait, download, install or cancel. Library and Updates show available updates and an installed version waiting for the next launch. A refused install, removal with retained data and the featured product drew in light and dark. No live jobs or service.
- 2026-12-23T14:34Z The design is in 9f16f65c1 on kit/t508-app. Install appears on product pages only. Waiting, download, cancellation, refusal, retained data and next-launch update states are simulated in the sample window.
  - No installation, permission grant or persistent change takes place. Lost replies, service lifetime, activation checks and real behavior remain for integration after review.
- 2026-12-23T14:45Z checked: Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- 2026-12-23T14:45Z blocked: Awaiting the Store design round on T508 and the installation service in T807. The sample exercises no live install.
- 2026-12-23T15:38Z unblocked
- 2026-12-23T15:38Z Resuming the independent job model with controlled replies from the stage B proposal. The registered Store design and its owner turn are unchanged. No transport, install, data removal, permissions or live account.
- 2026-12-23T15:39Z Requested clarification from OS about job identity across restarts, explicit retries during the retention period and changes between Look and Install. If an interrupted reply cannot be matched, the Store must not issue a second request automatically.
- 2026-12-23T15:39Z The design uses the same sample state for Cancel and Remove. The service instead separates Cancel(job) from Remove(id, installation), and its job can outlive the window.
  - Sent the open contract points to Apps. Install names no offered commit. Watch has no request token or resulting commit. An unchanged List and absent job after a lost reply cannot establish refusal.
- 2026-12-23T15:41Z OS clarified stage B while this trial was underway. Install must pass the commit from Look. Changed requires a new Look and activation. Update takes the latest build, with an installation guard when available.
  - Job IDs never recur, including across service restarts. Repeating a finished call creates a new job. The trial will reconcile Watch and List before allowing an explicit retry.
- 2026-12-23T15:41Z OS confirmed jobs keep unique IDs across restarts. A repeated call joins active work but creates a new job after it ends. Install requires the commit from Look. If it changed, refresh the app page before a fresh choice. Pass the current installation when requesting an update or removal. These are service plans, not live capabilities.
- 2026-12-23T15:43Z Eight controlled cases and the model typecheck passed. Duplicate presses and an old action after a page change made no second request. Whole Watch replacement removed expired jobs and rejected old observers.
  - A Cancel that raced installation left the job installing until completion. The update case followed the service restart flag through multiple open builds, unknown and finally false. Remove passed the installation ID only and had no erase path.
- 2026-12-23T15:46Z The real branch fields in the T817 reader at ad2c7b2fd now feed the trial. A failed Install can report Changed in Watch before the start call returns. Leaving and returning to the same page exposed a stale Look that could replace that result.
  - Reproduced once, retired the affected Look on the first changed-job delivery and repeated the run. All eleven cases passed. A fresh Look plus another explicit click can submit the new build.
- 2026-12-23T15:46Z The final focused typecheck and 13 controlled cases passed. An unknown removal followed by reinstallation could not remove the replacement. An update refused after reinstallation required a fresh inventory and another activation. A late cancellation reply from another observation could not unlock the current request.
  - The trial uses the public List and Look readers with generated Store rows. Stage B jobs, installation IDs and running builds are simulated. No installation, permission grant or data deletion was attempted.
- 2026-12-23T15:46Z blocked: Waiting for T508 design approval, T807 Stage B service calls and matching Kit support before checking the installed Store on main.
- 2026-12-23T15:47Z Coordinator replay passed typechecking and all 13 cases. If the offer changes while Install starts, a delayed result from the earlier page can no longer restore that offer. A lost reply requires a new job list and inventory before the person may retry.
  - The trial used simulated jobs. Installed behavior and persistence through process exit still need the real service.
- 2026-12-24T01:50Z T1162 checked the new service responses. Only an explicit yes from a fresh offer permits an install. A list can be fresh but incomplete. Do not infer absence if the system part is unknown.
  - An older service can explicitly claim an update despite missing system information. Recheck the app and its source before any operation. A missing system reading is separate from an empty installation.
- 2026-12-24T05:35Z OS T516 now has a working branch. Kit T1254 covers the matching reader and actions. T1252 checks the existing trial against the new format.
  - Install takes the commit from Look. Remove takes every installation identifier. Supply the same set for Update. Match Watch by job even when a job appears before its reply.
- 2026-12-24T05:36Z OS confirmed the service contract at 9b99af1b5 before landing. A background download may go back to Waiting and restart progress. Keep each failed app visible even when Update All succeeds overall. An update with parts that all fail reports failure.
  - Cancellation ends at Installing or Removing. After T1250 a new language can require an update even when the app build stays the same.
- 2026-12-24T05:39Z Replayed T1252. Reject stale offers after a refresh and require a new press after any change of installation. Use Kit installationsOf for a full Update or Remove guard. Remove keeps data and can still act on a known account copy when the image inventory is incomplete.
  - The service identifies a personal job with person. T1256 checks how this affects Watch and cancellation.
- 2026-12-24T05:43Z OS confirms the repeated Remove after a lost reply may finish with a new job for the same app, no source and no change. Keep that row. A job does not name the Update All it belongs to, so report each app’s error separately.
  - Kit now has the methods on a work branch at 58dc1475c. It withholds a complete installation set both for two copies of an app row and for an installation claimed twice.
- 2026-12-24T05:43Z In T1256 the shared runtime alone could complete, leaving the whole request marked done and both apps failed. Report each visible failure. Do not claim that every app is current without a fresh List.
  - Prefer the returned job ID for matching an action, as a personal job may have come from another caller. Keep a replacement watch separate from its predecessor. A later percentage may legitimately be lower.
- 2026-12-24T05:45Z T1261 brings the read-only job stream from Kit into Store. Show current progress without assuming it can only rise. Check actions separately against a fresh active page and installation evidence.
- 2026-12-24T05:53Z The Store job reader in T1261 keeps one subscription for the Store. T1264 will compare the exact offer and the latest reading before starting an installation. A lost reply needs local observation and a fresh explicit press before another write.
- 2026-12-24T06:04Z T1264 started two independent generated downloads without blocking another app. Following a lost reply, my socket saw only one local Watch and inventory check. T1268 follows Cancel through its acknowledged job.
  - Keep the installation controller mounted above the app pages. Other windows and real installs still need a check with the signed Store.
- 2026-12-24T06:10Z T1268 is signed on its work branch. The two readers can share one Cancel while the acknowledged installation waits, prepares or downloads. Only Watch reported cancellation after a deliberately lost answer.
  - No installed recipient or new UI has been tested. T1271 continues with program removal and retained data.
- 2026-12-24T06:16Z T1271 shares one Store controller for Install, Cancel and Remove. Removal carries the complete installation set without any option to erase data. T1273 continues with a single app update.
  - After an unanswered request the Store rereads local evidence. A fresh cancellation is possible if Kit confirms nothing reached the service. Actual app data retention still needs a signed installation check.
- 2026-12-24T06:20Z T1274 replayed the read-only path against six OS examples. A new answer replaced all five old jobs. A Busy or unsupported Watch looks unknown through the Store. Keep a failure separate from an empty job list in the design.
- 2026-12-24T06:24Z T1273 now requests one update across the complete account installation set. A previous completion can still say a restart is needed while the current inventory says otherwise. Use the current inventory for running builds. T1279 will bring the confirmed automatic update setting to the same reader.
- 2026-12-24T06:29Z T1279 keeps both Store pages current when Settings changes automatic updates. An explicit on or off confirms the value. Not readable means automatic updates pause. A missing answer must leave the setting unknown. The T508 preview still uses examples.
- 2026-12-24T06:38Z A local read after reconnect is worth the cost even if the same jobs are still reported. T1286 follows the exposed stale Update and Remove actions from T1281. Kit has queued T1273 and T1279 after T516.
- 2026-12-24T06:40Z The T516 OS checks stopped at a 15-minute test deadline. OS measured about 700 seconds waiting for a test source name to resolve and is rechecking that part. The joint Store build still waits for the service.
- 2026-12-24T06:46Z T1286 at 5f69ad732 retires the old controls and permissions when another window changes the selected installation or the app service reconnects. Verified against generated socket replies. Live service and joint Linux verification remain outstanding.
- 2026-12-24T07:19Z OS T516 measured an install waiting 60 seconds in Preparing when another source cannot resolve, then succeeding. A blocked source produced SourceDown after 300 seconds. This happened when the app needed a runtime.
  - The job names the app’s own source. Check what the service identifies before naming the unavailable source in the Store. Keep Preparing cancellable until the service moves on. The repaired OS test took 88 seconds in the VM, with a hosted rerun pending.
- 2026-12-24T07:22Z OS confirmed that SourceDown on a job or a lookup may name no specific supplier. Do not use the app’s source title to identify which one failed. The service notes will reflect this.
- 2026-12-24T07:35Z T1310 passed nine controlled cases. The waiting job stayed cancellable after navigating back to the original offer, including while its lookup was pending. Only a fresh press after a new inventory and offer could retry. The service outcome takes precedence over an unanswered or late Cancel.
  - The action controller remembers the app across sources. Use the source-specific job list for the page. A source failure still does not identify the supplier. T1316 checks reopening during work.
- 2026-12-24T08:19Z blocked: T516 is on main. T1254 and the Store actions are in the combined Kit run. T508 design approval and the installed Store trials are still open.
- 2026-12-24T08:21Z With T1332 I verified 24 generated group and page cases. T1337 adds one owner for an explicit Update All. The choice to take over automatic work is in T1338.
  - An active service job can be shared across callers. A group can end successfully with app failures, so the individual outcomes remain visible.
- 2026-12-24T08:57Z blocked: Store actions landed in 175e31b88. T1320 awaits x86_64. T1349 covers the disposable installation test. T508 design and the installed window remain open.
- 2026-12-24T09:09Z blocked: The controllers passed the Apps checks on both Linux targets. OS T1335 and Apps T1349 still need the disposable image run. The T508 design and installed window checks remain open.
- 2026-12-24T09:54Z T1372 showed that a terminal job can correctly record a restart was needed when the newer inventory would no longer ask for it. T1375 refreshes the local reading on return to that page. For a page left open, keep the last checked value distinct from the job result and retain the local check.
- 2026-12-24T11:40Z Both disposable accounts passed the T1349 controller trial on OS 0f501fc3e and Kit 076c9059f. On x86_64 the driver counted the Store trial among all 61 successful checks. On arm64 the app reported build 1 and three jobs completed with the last inventory empty.
- 2026-12-24T11:40Z blocked: T508 design review and checking the installed window from main remain. T1349 verified the controller on both architectures.
- 2026-12-24T12:36Z T1443 measured List after normal exit on two private arm64 guests. The first completed readings at 52 and 63 ms agreed that the old version was gone. The completed job continued to describe the update. T1445 checks the open page.
- 2026-12-27T20:24Z T2166 landed in 37362e621. All 188 Software tests passed on each Linux architecture. Include an installed page with an update round but no job for that app when checking the approved window.
- 2026-12-28T01:51Z T2275 found a deferred shared update can finish after the automatic group without a named app. Check both Updates and an installed app page before using the wider T1662 flags. The same shared download may serve more than one app.
- 2026-12-28T01:51Z T2277 covers shared changes from deferred jobs and named operations on another app. OS confirmed that installing another app can change the shared engine with only the new app named.
- 2026-12-28T02:04Z T2277 caught five missed refreshes with the current code. All 198 tests passed with the repair on each Linux architecture. The change is on a branch pending Kit review.
- 2026-12-28T02:21Z OS T1662 is testing the individual Update button when only the engine has a newer build. In the trial contract an extension or a missing language can make an update available. The app page already uses the service flag even when the app build is the same.
  - Check one old and one new copy together, then close the old copy. Only the affected app should have asked for a restart. Also check a framework update which affects several apps. These are installed checks after integration.
- 2026-12-28T02:22Z OS confirmed that removing another app affects no remaining app’s components. When wiring the shared inventory, coalesce completed changes into a local List for all visible installed details and Updates. Keep the online lookup of an uninstalled offer independent and preserve the checks for missing receipts.
- 2026-12-28T03:10Z T2277 landed at 352ad4178. I confirmed that the Software tree on main matches the one in Kit run 52210602832. Check the installed window after a shared repair, with the previous browser build still running and after reopening.
- 2026-12-28T06:20Z The owner approved the Updates flow in T508 at 06:14 UTC on 28 December. During implementation, animate items moving between lists and show icons from the local cache synchronously across page changes.
  - Check that completion moves the item once into Recently Updated, that returning to the list shows no icon flash, and that reduced motion keeps the final order.
- 2026-12-28T06:25Z Kit confirmed that T1925 is targeted for desktop 52. Review a short download on the new native version when available. Iteration 7 still uses the earlier native version from T508.
- 2026-12-28T06:44Z Reviewed the T516 read-only proposal with OS and Kit. Confirmed com.rougeos.Store for Software, matching the existing icon and T1903. Keep the test reader on its own ID.
  - The current controller prefers 64 px in lists and 128 px on a page. Try batches of up to 24 catalog or 16 installed images within the call limit. Give the open page priority. Decode installed SVG and PNG through Kit in the app.
  - Asked OS to check missing art without repeated inventory reads, a catalog swap mid-reply and an installed app with an SVG alone. No permission to install or update has been enabled. T527 and the T516 read-only service still need to land before the installed trial.
- 2026-12-28T06:44Z OS accepted all three cases. The service will report a catalog change once at the end of the batch. A missing icon alone never triggers another List. The separate request for the open page will not queue behind a list batch. OS will share the exact calls before landing them.
- 2026-12-28T07:19Z Desktop 52 brought T1925 to main. Drew the iteration 7 Software sample offscreen with the native module from 52245876529. The first light and dark drawings of Updates and Automatic update matched all four earlier images byte for byte.
  - The first frame shows 42% before the 300 ms delay. At 74% the ring is filled to match. At installation the same accessibility node becomes a status without a percentage. Tally appears once in Recently Updated after completion.
  - Also tried a copy starting at 98%. The download reached 100% and became Installing by 830 ms. These are generated updates, separate from the installed check.
- 2026-12-28T08:14Z Kit T2330 proposes a shared AppIcon. Confirmed the 36, 44, 52, 56 and 84 pt boxes, decoded catalog images and decorative use where the row already names the app. Requested a comparison for opaque art with details near the edge.
  - Keep a bounded cache across page changes. A picture already cached should appear on the first frame. Never reuse the wrong picture after a catalog change. The T508 review still uses its own drawing.
- 2026-12-28T08:37Z Read the T2330 control on the Kit branch at 49a48b8ad. Use decodeAppIcon on catalog pixels before caching them. A generic DecodedImage lacks the information that AppIcon uses to round opaque square artwork. Omit the accessibility label beside the name.
  - Keep the collection card border. The shared control owns the icon shape and fallback. Leave iteration 7 unchanged during review.
- 2026-12-28T09:06Z Checked the FlatPort handoff against Software’s catalog reader and the 37 source manifests. There are 32 dual-architecture apps and five for x86_64 only. Only 11 specify a tested version. Requested validation codes and test scope in the signed catalog for offline use, separate from publisher status and permissions.
  - Software already keeps sources distinct and matches an exact bundle. T1600 asks whether the system includes this source by default and which offer to show first for a new install. Existing installs retain their origin. No change to the preview or configured sources.
- 2026-12-28T09:07Z The proposed FlatPort fields cover tier, display system, sandbox, disclosure codes and the tested version, architecture and date. All ten disclosure codes in the 37 manifests are accounted for. Asked for the published metadata to match the curated records. Read it only for the system’s FlatPort source with matching source and catalog marks.
  - A version and architecture do not identify an exact build. Rebuilds may retain the version. Keep the actual test scope and do not infer that a second architecture was tested. T1600 and the Software design review are still open.
- 2026-12-28T09:12Z The owner chose option 1 on T1600, 28 December 2026 UTC.
  - “New consumer machines will get three repos: rouge, flatport, flathub. In that order of priority in case of conflicts. On managed machines, where we want to provide more guarantees, it might be limited to just rouge, or just rouge and flatport.”
  - The app page identifies the source and offers the other available copies. Keep each installed origin. The managed subset is open. Asked OS how the service reports preference order. The earlier note about an open consumer choice is superseded.
- 2026-12-28T09:14Z Checked the current Apps service and Software index. The service lists our own sources first and the others alphabetically, which would put Flathub ahead of FlatPort. A name match can also rank ahead of a description match in search. Recorded the ordering issue in T1600.
  - Use all eligible offers for the ID when choosing a default, independently of search order and page boundaries. Verify an explicit Flathub choice across a refresh and update. Wait for the OS contract and published catalog before checking the installed flow. Iteration 7 stays unchanged.
- 2026-12-28T09:15Z Recorded the consumer source order, the alternative source choice, existing installations and the FlatPort metadata trial in the Software spec on main (834fdd46c). Verified the links and whitespace. Documentation only. No installed source, UI or runtime behavior changed.
- 2026-12-28T09:18Z OS recorded the owner’s order in D459. The image will set it once and List.sources will report it. Skip sources marked off. Wait for the revised service before relying on this order. Carry an explicit source through Look and Install. Managed choices remain open in T2338.
  - Compared the seven agreed fields in all 37 local FlatPort AppStream entries at f27f8ce with their curated records. All IDs and fields matched. There are 36 x86_64 hardware test records. Resolve Studio has only a build check and correctly omits hardware test fields. No arm64 hardware evidence. The signed, published catalogs and installed Software are still to be checked.
- 2026-12-28T09:31Z Read OS’s T1600 proposal against the Software controller and Kit decoder. No new fields required. Kit preserves List order and accepts a confirmed maker without a publisher address. Never use the catalog author as that address.
  - A change to sources_mark already prompts another List. The index leaves out a source with an unknown mark. A visible Flathub result alone therefore cannot tell us whether a higher priority offer is absent. Asked OS about first sign-in with missing keys and catalog reuse when all keys change. No service change on main yet.
- 2026-12-28T09:32Z OS clarified T1600. Skip a disabled source. If an earlier enabled source has no usable catalog or source mark, leave the default undecided. A person can still choose an available source explicitly.
  - During key replacement List may retain the source mark while reporting no catalog. Reviewed both catalog readers on main. Checking that transition against saved listings, the app page and an open second window.
- 2026-12-28T09:34Z Six focused checks passed against the Software sources on main. Four temporary cases kept the source mark unchanged and removed the catalog. The saved listing, details and icon disappeared. Using an old Install action sent no request.
  - The old listing stayed hidden across a late import, reopening the database, a failed refresh and conflicting replies in two windows. The alternative remained available. A new catalog mark required a matching import. Sent OS and Kit the results.
  - These checks used simulated service replies. The source picker, published catalogs and installed image still need review. Updated the Software spec with the default choice and cache rules.
- 2026-12-28T10:54Z The Flatpak coordinator reported checking both published catalogs against the project’s two signing keys after run 52264479163. All 37 x86_64 entries and 32 arm64 entries carry source details. There are 36 hardware test records on x86_64. Resolve Studio has no test fields.
  - All 32 arm64 listings report tests on x86_64. The installed page must preserve that distinction. Apps still needs to check the published entries as consumed by the OS and the actual display.
- 2026-12-28T11:23Z T826 and T2357 put the install offer in Software. D432 covers development apps and apps that request host commands, in an account with developer mode on.
  - The proposed OfferLink takes the app ID, successful install job and installation that job created. Check one offer per job, replacement before answering and refusal. A declined or failed offer leaves the installation successful. Kit presents the dialog. Wait for the OS and Kit interfaces.
- 2026-12-28T12:08Z unblocked: T508 iteration 7 is approved. Connect the current job and inventory controllers to the approved screens, then verify the installed app separately.
- 2026-12-28T12:08Z started: Review live update, install and removal handling against iteration 7 for the shared T508 branch.
- 2026-12-28T12:11Z The service reports per-app download progress weighted by planned sizes. The group percentage counts finished jobs, so it cannot fill an app’s ring.
  - Watch keeps ended jobs for ten minutes or until their group finishes. It reports creation order and no completion time or installation identifier. Recently Updated can identify named changes during that window without dates.
- 2026-12-28T12:12Z The owner approved Software iteration 7 in T508. Work now shares kit/t508-integration. Use the live inventory, Watch and action controllers for the product page, Library and Updates.
  - Watch retains recent jobs but has no completion timestamp. Show only confirmed updates. Never infer an update date from when the app was installed.
- 2026-12-28T12:13Z The status reader uses the per-app job and the exact installed source. It withholds updates when installation guards are incomplete and restart advice unless List and Watch agree about open builds.
  - The scoped Software type check passed. Generated cases will exercise group handoff, changing progress, interrupted jobs and replacement of an installed copy.
- 2026-12-28T12:16Z All 188 checks in the status, jobs and access suites passed on Node 26, including nine new status cases through Kit’s decoders. The Software type check passed.
  - A retained removal or reinstall blocks an older update result, even for the same source and build. Watch alone cannot detect a same-source replacement made outside the service. The installed window remains unverified.
- 2026-12-28T12:17Z The live controller now follows one shared job stream. It reads the action guards on the selected page and matches active jobs and recent updates to a source as well as an app ID.
- 2026-12-28T12:21Z The live search test selected the second of two suppliers offering the same app. The service selected its beta branch. Two presses produced one Install request for that supplier and commit. This used Kit decoders and a generated reply, with no installation.
- 2026-12-28T12:30Z Library stayed usable with no catalog text. Opening an installed app requested only its current access. When it was reinstalled, the old Remove action did nothing. Two presses on the new action sent one request for that installation only.
  - Checked with generated replies. The signed Linux launcher and the service still need testing together.
- 2026-12-28T12:32Z All 227 Software tests passed locally, including the active update when the old update offer disappears and the replacement during Remove. The 470 KiB app bundle built with no warnings.
  - The first OS delivery covers List, Watch, Text and Art. Current access, offers and changes still need the later service permissions.
- 2026-12-28T12:40Z The installed Library, app page, job progress, pending changes and update history are connected locally in ea971145b. Watch supplies retained jobs without completion times. Software shows recent confirmed updates without inventing dates.
  - The read-only service test showed no Install action after Look was denied. A signed installation, lost-reply check and both Linux targets remain open.
- 2026-12-28T12:40Z blocked: Waiting for the signed Software package and T516 access to Look, Access and changes after the read-only stage. Confirm one request, recovery and staged updates from a clean installation.
- 2026-12-28T12:55Z Compared the published FlatPort fields with the local Software integration at ea971145b. The native reader and CatalogEntry carry icon declarations but omit the seven FlatPort fields. The hardware test information cannot yet reach the app page.
  - Include these fields in the catalog import and check them through T2069 against the matching system source and bundle. The arm64 catalog currently reports x86_64 tests. Resolve Studio has no hardware result to show.
- 2026-12-28T13:33Z unblocked: The OS team has the FlatPort source in progress. Connect its published validation fields to the reader and index while the signed install checks wait for T516.
- 2026-12-28T13:36Z The reader and index now agree on an optional FlatPort record attached to a single Flatpak bundle.
  - A component with several Flatpak bundles keeps every listing but cannot identify one tested build. The reader will withhold the record in that case.
- 2026-12-28T13:37Z Checked the T1600 and T516 source contracts. List uses image sources. Refresh checks FlatPort’s address and keys. Text checks the supplier and catalog marks before and after reading.
  - Keep the exact source and bundle on import. If List ever admits sources added by the user, Kit will need to distinguish them explicitly.
- 2026-12-28T13:39Z Three new reader checks failed against the previous binary. It returned the ordinary listings with no FlatPort record, even for a complete example.
- 2026-12-28T13:40Z All 12 native checks passed on macOS. The reader keeps x86_64 evidence on an arm64 listing and omits incomplete, repeated, oversized or ambiguous records.
  - The compiler could not strip symbols on the first build. Repeating the check with the compiler library path supplied directly.
- 2026-12-28T13:41Z The Software importer now binds FlatPort details to the marked Text reply and its bundle. Each rating stays with the tested version, architectures and date.
  - The scoped type check passed. FlatPort gets a new cache version so an older completed import cannot hide the new fields.
- 2026-12-28T13:43Z The stripped Mac reader built without warnings and passed all 12 checks under the shared lock. Two generated Kit Text transfers then passed through the reader and Software’s resolver.
  - The arm64 listing retained the x86_64 test only under FlatPort. An untested app had no rating. Conflicting or invalid fields and a changed catalog lost the details while ordinary names and icons survived.
  - The signed package, published catalogs and installed Linux checks stay with T2069.
- 2026-12-28T13:44Z The catalog reader README now describes the optional fields and their limits. Rust formatting and the reader whitespace check passed. The temporary Node cache was removed.
- 2026-12-28T13:45Z All 18 Software catalog reader tests and 21 index tests passed with generated inputs.
  - SQLite kept the x86_64 result on the Arm listing and selected the exact branch returned by Look after restart.
  - A new source mark, a stale catalog or a duplicate source withdrew the row. Disputed tests left the preferred offer in place without a rating.
- 2026-12-28T13:46Z Final Software type check and all 248 tests passed under the shared Mac lock. The source and bundle checks also rejected an unstamped test and an unsupported platform.
  - This uses generated catalogs and the T2377 Kit overlay. Published records and the installed display on both architectures still need verification.
- 2026-12-28T13:56Z Reviewed and signed the native and SQLite import together in 2a9bfecca. The Kit T2377 overlay is separate. The app page still needs to display the result for the selected offer.
- 2026-12-28T13:57Z Next, check the catalog choice against the ordered sources in T1600. Keep the default unset if a higher source is unavailable. On the product page, show any past FlatPort test separately from the install prompt and permissions.
- 2026-12-28T13:58Z The product page can present the last FlatPort rating with its version, architecture and date. The reader already withholds the result if the evidence is incomplete.
  - A separate section keeps FlatPort’s disclosures distinct from package permissions and publisher information.
- 2026-12-28T13:59Z For a new install the service order must be checked before choosing a search result. A completed empty catalog permits trying the next source. A missing catalog or disputed copy does not.
  - The app page will keep the selected supplier mark through a refresh and check the indexed branch again before allowing Install.
- 2026-12-28T14:01Z Software now saves one source choice per app ID with each complete catalog. A disputed preferred branch gets its own record so it cannot look like an absent app.
  - Search can now count and page one row per app with the first supplier in List order, including matches from another source. The page reads the exact branch returned by Look.
- 2026-12-28T14:01Z Three focused rendering cases passed for the FlatPort report. A January 1 test stayed on January 1 in Pacific time, selecting another offer removed the old result, and all disclosure labels changed in Kit’s pseudo-language.
  - The component passed the structure and localization checks. A later app typecheck sees the source chooser wiring still underway.
- 2026-12-28T14:02Z After the source chooser was connected, the Software typecheck passed. All three FlatPort rendering checks passed again, including suppression for an empty architecture list. Kit extracted 15 messages without diagnostics.
  - These checks used generated reports. Installed display on both architectures and comparison with published results remain for integration.
- 2026-12-28T14:03Z TypeScript and all 25 index tests passed. The same app on two sources appeared once, including a search by the second name.
  - An unavailable earlier source left the choice unset. A selected Flathub copy survived refresh. After its branch disappeared, an earlier Install action sent no request even before rendering the change.
  - An installed copy opened its own Access only. These are generated service replies.
- 2026-12-28T14:06Z 14 market tests passed. When another window installs the app from a different source, the open page now shows the actual installed copy and drops the old offer and its Install action. A refused request no longer prevents trying a different source.
- 2026-12-28T14:07Z All 259 Software tests and the scoped type check passed. A disagreement between windows withheld the default and retired the prior Install action. The other source remained available by explicit choice.
  - The SQLite trial returned 3,500 distinct IDs for 10,500 generated listings. The query plan reads full payloads only for the requested page. Older catalogs need one new import to account for disputed copies.
  - The real service order and installed behavior on both targets still need checking.
- 2026-12-28T14:10Z Reviewed the signed change 5076026b2 on kit/t508-integration. All 259 Software tests, types, structure and localization passed with a fresh offline dependency install. The app built to 499 KiB without warnings.
  - Read the offscreen app page with two sample sources. With one chosen it shows a single Install and the report above permissions. With the first missing, it names the unavailable source and shows no Install until a choice.
  - The real List order, live package actions and installed display are still open. T2377 remains outside the Apps commits.
- 2026-12-28T14:11Z OS confirmed the apps service reads the reserved names. Software receives no file. Show a single reason for a Reserved reply before or during installation. A failed job can also name a system component required by the app.
- 2026-12-28T14:13Z Signed 613e8f9d1 locally. A system app has a plain explanation instead of Install or a source chooser. If a job reports a reserved component, the message includes that possibility. There is no private copy of the system list.
  - The initial test held three copies of a shared Watch at once. Splitting the cases gave each a clean start. All 262 tests passed, plus TypeScript, structure, localization and a 500 KiB build.
- 2026-12-28T14:13Z blocked: Waiting for T516 and T2377 to check the real catalog on both architectures with T2069, and for T807 to exercise installation and removal on the installed system. The design round stays separate on T508.
- 2026-12-28T14:34Z unblocked
- 2026-12-28T14:34Z blocked: The Kit client is on main. T2069 still needs the installed package and the service grant on both Linux architectures. T516 stage C permits only List, Watch, Text and Art. T807 follows later for installation and removal.
- 2026-12-30T04:29Z reworded item 2 of 'Done when'; it was: Check one activation per request, reconcile a lost reply and confirm the installed behavior from main with T807 and Kit.
- 2026-12-30T04:29Z blocked: OS has restarted T516 for installation, updates and removal in image 32. Waiting for that grant and the signed Software package in T2397. T807 covered the original reads and has finished.
- 2026-12-30T05:39Z OS gave the image 32 install contract in T516. Use the selected source and the exact build returned by Look for Install. Follow the job via Watch, and read again if the offered build changed.
  - Software can cancel its own jobs. It cannot read or change the automatic update setting. Keep withheld permission answers separate from a refusal.
- 2026-12-30T06:04Z The current Install controller already passes a reviewed build to Install and follows jobs. Keep the packaged app in browse mode until T516 and T2397 are verified. T508 records the automatic Refresh that must be addressed before enabling management on metered networks.
- 2026-12-30T08:04Z Checked the management controller against Kit T2729. It requires Look to say yes, passes the offered build and source, and checks Watch. A changed offer needs a fresh Look and a new press. The current notice still gives the same message for a full disk and an unavailable service. Include the space warning in the T508 design preview before the grant is enabled.
- 2026-12-30T08:08Z T508 iteration 8 includes the compact Disk full example. A failed update now explains that it needs more space without saying Installed underneath. The design branch distinguishes Busy, Changed and a cancellation that Software cannot make. Actual job checks await the service grant.
