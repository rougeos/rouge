---
id: T2031
title: Files — Browse external disks and eject them safely
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-28T08:46Z
blocked: Waiting for sidebar review (T2032), shared disk support and removal status (T2305), chooser handoff and document access (T2035, T2325) and an image with desktop 50 or later.
parent: T117
---

## Goal

The owner, 27 December 2026

“For the files app: correctly manage external disks.”

Let a person find a connected disk, open the right volume, use their files and know when it is safe to unplug. Keep Home available if the disk disappears. Never send an old operation to a different disk with the same name.

Start with a focused design round and the interface with the system. Check the installed app on disposable volumes before calling this ready.

## Done when

- [x] Agree with OS and Kit how Files learns about permitted disks and volumes, requests access and ejects a device. Respect the existing limits on opening paths from other apps.
- [ ] Review the sidebar and the connected, read-only, busy, removed and ejected states with the owner. Distinguish multiple volumes and disks with the same name.
- [ ] Browse and use the same authorized volume from Files and the native chooser. Check write refusal, saved state, recent folders, previews, open documents and cancellation during removal.
- [ ] Exercise a busy disk, interrupted copy, surprise unplug and reconnect with disposable media. A failed move keeps the original. A successful eject requires confirmation for the entire disk.
- [ ] Verify both architectures and inspect the installed result on main.

## Log

- 2026-12-27T11:41Z started: The current Files browser starts from Home. T322 checks that asking for the disk service finds a USB disk. That leaves the access granted to Files and the eject result to establish.
- 2026-12-27T11:42Z T2032 is the first design round. T2033 checks what happens to old work when a disk returns.
  - OS T2034 and Kit T2035 cover the disk service, the authorized volume and the desktop handoff. The current refusal of arbitrary folder requests outside Home stays in place (D504). T1931 already asks about dragging between disks.
- 2026-12-27T11:43Z OS confirmed on-demand disk detection and will try the service with disposable media. Kit plans a shared disk interface for Files and the chooser. The desktop owns the explanation of a busy disk.
  - A sandboxed editor needs access only to the selected document. T2036 asks when to mount an unlocked volume. T2032 and T2033 can proceed under either choice.
- 2026-12-27T11:43Z The existing file identity check excludes FAT and exFAT. Even a disk copied block for block can have its predecessor’s file identities. Asked OS and Kit to check an open directory and document handoff on removable media, including a renewed mount on the same device.
- 2026-12-27T11:45Z OS will exercise one FAT and one exFAT volume on the same device. The planned interface distinguishes each connection from each mount and signals closing before attempting to unmount.
  - Kit T2037 is testing how to hold the selected item during an action. Kit already allows an unproven identity in the chooser. Copy and Move require stronger proof.
  - The Files session shares its transfer queue across windows. Give up idle handles when a disk starts closing without interrupting a write on another disk.
- 2026-12-27T11:49Z The first design draws two volumes called Archive on different drives. Each drive has an eject action.
  - The accessibility tree announces the same generic action twice. Asked Kit for a per-row name in T2038. The toolbar can name the device now.
- 2026-12-27T11:50Z Reviewed the proposed OS interface. A volume can reopen at the same path while a drive stays connected. Requested proof of the current mount when Kit opens the folder and a way to check a missed eject reply.
  - D239 covers a chosen document or subfolder. The whole external volume as a grant is a separate question. D504 still governs folder requests from another app.
- 2026-12-27T11:52Z OS and Kit agree to check the active mount on both sides of opening the root. A new service run invalidates old state. A numbered result lets Files recover a missed reply. The desktop resolves busy holders through T113.
  - T2033 reproduced stale data on path reuse. The model kept Home and the second drive usable. Both transfer endpoints need the current mount throughout the queue.
  - I reviewed all eight design states. The four focused entries rendered in both appearances in 856 ms. The disk names, access rights and eject outcomes are simulated.
- 2026-12-27T11:52Z checked: Agree with OS and Kit how Files learns about permitted disks and volumes, requests access and ejects a device. Respect the existing limits on opening paths from other apps.
- 2026-12-27T11:52Z blocked: Next are the T2032 design review, the mounting choice in T2036 and the system trial in T2034. Connecting Files requires the Kit volume and item interfaces in T2035 and T2037.
- 2026-12-27T11:59Z T2039 checks a copy waiting through a remount. Two different disks can both have a folder with the same relative path. Files currently reuses the first open folder for an equal path. The check must include the volume.
  - Asked OS and Kit to cover a drive swapped during sleep. A fresh list alone may not establish that the same physical drive is present after waking.
- 2026-12-27T11:59Z OS proposes a check after wake before work can resume. While the result is pending, hold queued work and new choices on the affected volume. A changed mount invalidates both.
  - Verifying that the check precedes the first access is still open. An exact clone may be indistinguishable after sleep.
- 2026-12-27T12:03Z T2039 kept both original mount references through queueing, a name conflict and a retry. On restart, all three unfinished requests were refused and the committed copy stayed final.
  - The private test refused dispatch during wake checks. The native producer still needs to bind and check both folders before acting, including when the relative paths and file identities match.
- 2026-12-27T12:06Z Two drives can have the same name and capacity, with identical volume names. Asked OS and Kit about a shared distinguishing hint that stays with the attachment.
  - Check the visible and spoken eject names against the system message after reordering, removal of the other drive and a delayed confirmation.
- 2026-12-27T12:07Z Kit proposed shared names for identical disks. Keep any distinguishing number attached to the same disk while it is present and while its eject or removal is still shown. An actual label ending in a digit must remain distinct from this number.
  - T2032 will show a case with matching devices. Any safe notice belongs to one attachment and eject request only.
- 2026-12-27T12:08Z OS and Kit accepted the duplicate-name case for the shared examples. The service keeps the number separate from the name and reserves it through the last eject or disappearance record. Files should retire an old notice when its record leaves.
  - T2041 passed two distinct directory handles to a simulated copy, checked both openings through selection and the handoff, then refreshed only the original destination. A loss of access after publication left the copy final. Native tests still require the real service and Kit.
- 2026-12-27T12:11Z Kit added T2045 for opening a folder inside a verified volume. After a retry Files can start from that same opening. T2037 holds the item within it.
  - In T2032 an unnumbered eject confirmation could be mistaken for the matching disk still in use. The design now tries showing both numbers. T2046 covers accessible row and disclosure names, in addition to the Eject buttons in T2038.
- 2026-12-27T12:12Z OS and Kit agreed to display the numbers on both matching disks, including a notice that is already visible when the second disk connects. T2046 is assigned with T2038 for the sidebar.
  - The T2032 preview and offscreen examples use the two badges. When the first drive leaves, its confirmation names Disk 1 and the other window stays on Disk 2.
- 2026-12-27T12:13Z In T2044, closing one cache with an outstanding read released its native folder watch. Removing its last subscriber alone left the watch alive. Late work stayed closed and the other folder continued to update.
  - Use explicit cleanup for the closing volume and leave other volumes alone. The checks used generated folders on macOS. The system trial must still cover actual Linux mounts and outstanding writes.
- 2026-12-27T12:25Z The T2049 comparison with generated pictures showed why access to a document must end when its volume closes.
  - Asked OS and Kit to check the installed portal and the case of a fresh Open in the same app.
- 2026-12-27T12:26Z OS T2034 and Kit T2035 will test that a grant for a file on an external disk ends when the volume closes.
  - The simulation does not establish a fault in the installed system.
- 2026-12-27T12:27Z Replayed T2048 with two saved windows. A simulated visit to a removed disk never reached the same folder under Home or on a replacement when the trial checked the opening first. History could reach earlier Home visits by skipping confirmed removals.
  - T2049 kept the other picture available and released late reads. Verify both cases again with Kit and the installed system.
- 2026-12-27T12:32Z OS and Kit updated the plan for wake. When a USB drive stays connected and powered, its open volumes stay available. After loss of power or disconnection, retire the old opening. A return is a new attachment.
  - Use the new folder from the system for every mount. The preview has no intermediate wake state to remove. The system trial is outstanding, including separate coverage for card readers.
- 2026-12-27T12:38Z Replayed the saved window upgrade and thumbnail trials. Wait for active transfers to finish before upgrading. After a confirmed restart, keep interrupted attempts in history without restarting them.
  - For disk thumbnails, reuse only within the same volume opening. In T2051 the experimental store otherwise showed earlier pictures after a drive change and restart. The current reader passed.
- 2026-12-27T12:46Z T2053 will try a change of disk during Save. Keep the name the person typed and retire the earlier replacement prompt. The dialog design remains in T659.
- 2026-12-27T12:53Z T2053 kept the typed name during simulated removal before and during a name check, during Replace and after a delayed answer. Notify the dialog before closing the volume cache.
  - Choosing another writable folder and confirming again must be explicit. Real access and handoff need the Kit interface and portal.
- 2026-12-27T14:16Z OS shared the interface on f3920b37b. Updated state before reply gives the latest volumes, including a partially successful eject. Let go of idle handles within a second of closing and leave active writes alone. T2085 checks what happens when an earlier sort returns.
- 2026-12-27T14:20Z T2085 exposed a selection that followed a name to a new disk. Key a visit by opening and clear selection before showing its replacement. When a delayed lookup kept a folder open past a second, local shutdown left eject unconfirmed. Check the system result before advising removal.
- 2026-12-27T14:49Z Kit confirmed the list can show closing while Open or Eject is still waiting. Read it again after a lost reply. Give removal advice only on the system result.
  - T2045 will reject new work as soon as a folder retires. It will also count handles until the last one closes. In the delayed sort from T2085 expect a retired folder with one open handle until the lookup completes.
- 2026-12-27T16:42Z Kit T2037 landed in 160142f5a. T2132 follows a selection through a queued copy, a replacement question and closing the disk. T2035 and T2045 still need to provide the volume list and the directory for each opening.
- 2026-12-27T16:43Z T2132 found that Kit’s releaseHeld example aborts copies. The system closing signal should release idle handles and prevent new work while existing writes finish. Asked Kit to distinguish that from explicitly stopping a copy.
- 2026-12-27T16:45Z On a disk that cannot supply durable item identities, the current chooser cannot pass its held item to pinChoice. Asked Kit how Save can confirm the same existing item and parent during handoff. D532 covers initial Open. Keep Replace separate.
- 2026-12-27T16:46Z Kit corrected its instructions on main in c05e2b8d4. Release idle holds individually on closing. Wait for every running call before releasing the volume’s remaining items and directory. Stopping a transfer is the person’s choice.
- 2026-12-27T16:50Z I repeated the T2132 trial. The current Files queue rejects a held item because it expects identity bytes. In the model, a new disk or a changed file could not inherit the earlier Replace confirmation. The Kit reader preserved the disk-specific refusal and released a delayed hold on cancellation.
  - Real FAT and exFAT transfers, chooser grants and system eject are still outstanding.
- 2026-12-27T16:54Z Kit T2137 will accept held items at confirmation in Open and Save. Hold only the chosen folder and selected items. Release unused holds on deselection, dialog close or volume closing.
  - At the subsequent handoff the service lacks a lasting file number on FAT and exFAT. Test the two stages separately. T2137 is queued behind T2045.
- 2026-12-27T16:59Z My T2135 replay passed 41 existing checks and 20 simulated calls with no leaked holds. Closing during Keep Both canceled the second attempt in history and stopped it from starting. A running copy kept its item until the reply.
  - The draft takes two open files per selected source and one for the shared destination. Bound that cost before trying larger selections. The native copy, installed eject and trusted openings still need checking.
- 2026-12-27T17:05Z T2139 exposed a wait that could hang on eject in the T2045 branch. When a folder closes again from its own stop notification, one caller never receives completion even after the handle closes.
  - I reproduced the problem on f1e8f0c36. Ordinary double close worked. Sent the small example to Kit and the T2045 owner for correction before integration.
- 2026-12-27T17:06Z Kit fixed repeated close on 7c5b1fb85. My replay passed on the JavaScript wrapper with simulated Linux handles. Even a completed cache request can leave a folder open. Wait for its final close separately and verify eject with the system.
- 2026-12-27T17:07Z T2138 passed 40 simulated schedules using the Kit copy wrapper. Read both openings and destination access again immediately before dispatch. Without that last check one read-only target received a copy request.
  - The reader in T2139 needed a count of work from the start of open until the final close. Four reconnect and retirement cases kept the old result off the new disk.
- 2026-12-27T17:14Z I repeated T2141. A fresh lookup by name can copy the wrong file even if both surrounding identity checks see the original. Carry the original identity to the final copy, or hold the choice from its first acquisition and refuse an earlier selection that lacks proof.
  - The 64-file simulation needed 129 held descriptors separately or 66 together. A grouped hold retained idle items until its last copy finished. No process limit changed.
- 2026-12-27T18:25Z T2158 passed on Linux arm64 with the Kit native module (gh-52151916231). Files copied the original and refused both swaps, even one after the final comparison. No copy arrived at the destination in either refusal.
  - All three holds were released before sweeping the volume. File descriptors for the trial reached zero on close. This used one tmpfs volume. Repeat with actual media and check unmount separately.
- 2026-12-27T19:05Z Kit accepted 4888283ee in T2137 for desktop 44. It checks a held folder and selected items when another app asks Files to open or replace a file. A released hold made the folder unavailable.
  - Kit tested FAT and exFAT in hosted jobs. Connect Files to the new arguments. Real media and the later grant remain separate.
- 2026-12-27T19:16Z The T2172 replay passed 35 cases. Open and Replace used their original holds to catch a same-name replacement. With no stable identity the model still accepted a swap before acquisition, or a swap when there was no hold.
  - The draft cancels a whole dialog with its test volume. To preserve a Save draft on removal (T2053), keep the dialog and retire only that visit. Route Home and verified disks through one server.
- 2026-12-27T19:26Z T2174 kept the draft when the open Save dialog lost its disk. Returning to a disk with the same name required a new choice and confirmation. Other requests stayed open.
  - The private replay released every held item. A late failure after dismissal still lost the name. Physical unplug and the portal remain untested.
- 2026-12-27T19:34Z T2176 recovered a draft at dismissal in the private replay. Once Files returns the choice, losing the destination in the portal can still end the request.
  - I asked Kit to include the interval before settlement in the T2035 reconnect check. All five cases used simulated native outcomes.
- 2026-12-27T19:35Z Kit added the T2176 timing to the T2035 reconnect check. If the volume closes before Kit replies, a new opening must never supply an item for the earlier choice.
  - A failed handoff ends the request. A person can start another Save. The reconnect check has yet to run.
- 2026-12-27T19:48Z The document portal change is on main in d37dda6d6. Looking at a file and then closing it should no longer hold the volume busy. An app that keeps it open can still prevent eject.
  - The system examples now cover a busy second volume and a completed eject with the power still on. T2179 compares those cases. The installed image check remains.
- 2026-12-27T19:54Z T2179 matched 16 example cases. Busy can leave one volume closed and the other open. Use a fresh checked root for the remaining opening and discard selections from the previous visit. The powered card reader can remain listed after success.
  - The current design has one status per disk. Keep presence, per-volume state and the last eject result separate when connecting it. T2035 covers the Kit interface.
- 2026-12-27T20:08Z Kit confirmed both T2179 cases for T2035. After a partial busy eject, read the surviving volume again and confirm that its folder is still the root of a mount, even if its number is unchanged.
  - Check device presence separately after any eject result. These checks still need implementation and disposable media.
- 2026-12-27T20:25Z Kit 44 landed the confirmation checks in 016fd8dc2. The dialog code on main matches the T2172 candidate. Files still needs the verified volume opening from T2035.
  - Passing an open item protects the choice after acquisition. It cannot prove which file appeared earlier. Check disconnect and portal handoff on disposable volumes.
- 2026-12-27T20:42Z T2192 found that a delayed eject reply tied to a name alone marked an open replacement safe. Use the current attachment and the exact eject result. Check again when showing the notice.
  - Both simulated windows rejected the four stale callbacks. Removal during sleep gives no unplug warning. Keep evidence of possible interrupted writes.
  - The system records do not tell a restarted process what a person already saw. Kit has the case for T2035. Shared delivery and physical checks remain open.
- 2026-12-27T20:42Z Kit added the two-window notice example to T2035, including the separate disappearance during sleep.
- 2026-12-27T21:27Z OS shared a draft update to the T2034 interface before landing. A failed eject marked after_sleep means completion of writes is uncertain. It differs from a disappearance during sleep. Only a current done result confirms removal.
  - After a lost reply, look for closing or the matching eject result. A service restart clears both event lists. Missing evidence leaves the outcome unknown. A failed eject stays failed until a volume is opened again.
- 2026-12-27T21:31Z T2203 reproduced one stale removal notice on a powered reader. Its previous success was still listed when the next eject lost its reply. Retiring the queued notice at the next request prevented it.
  - I sent the case to Kit and OS. An unchanged earlier result cannot confirm the next eject. The event can describe the disk without identifying the caller.
- 2026-12-27T21:33Z OS will clarify the previous eject number as a lower bound. Kit added the powered reader case in T2035.
  - I replayed the coalesced busy case. A new busy result retired four earlier callbacks in two windows, even with the same opening. Duplicate reports kept the new visit alive. I sent that example to Kit.
- 2026-12-27T21:34Z OS reports that new ejects receive higher numbers after success, busy, failure and restart. Calls joining the same eject share its number.
  - T2203 now covers a retained done alongside a reopened volume. All 43 comparisons passed, including a pending notice in each of two windows while a volume is opening, open or closing.
- 2026-12-27T21:42Z T2206 kept the active item and both parent folders through the copy reply even when the watcher missed closing. In the comparison, all 20 calls ran once.
  - A delayed release across the volume could discard a fresh selection in another window. Check the ordering against native Kit holds on Linux.
- 2026-12-27T21:49Z T2207 reproduced the lost choice on Linux arm64 with real Kit calls in generated folders. Cover all windows using that mount in the process. Wait for outstanding calls, including acquisitions, and finish one shared cleanup before accepting a fresh selection. A repeated callback for the earlier event must join its cleanup.
  - The test used a simulated volume transition. The one-second target for letting go of an idle reader still needs a native check.
- 2026-12-27T21:56Z T2215 on Linux arm64 found no old descriptors or watches by 0.496 ms idle. A delayed metadata reply kept a child open at one second even though the root closed in 0.086 ms. Count a request through the final child close.
  - A missed deadline leaves release unconfirmed. Only the system can confirm eject. Check blocked device reads and service delivery on the installed image.
- 2026-12-27T22:50Z T2237 compares a saved copy with a later uncertain eject after sleep. T2238 checks the two different busy replies when two windows and a chooser share the eight slots. Both use generated drives. The installed checks and T2032 design review remain open.
- 2026-12-27T22:53Z T2238 identified two independent limits in the OS draft. An extra connection can close without a reply. Files must check the current list. A full queue can instead refuse a request explicitly. Only a numbered busy eject identifies volumes that are still held.
  - Kit recorded those three cases in T2035. The installed service and client remain to be checked.
- 2026-12-27T22:57Z Two Files trials found a risk when different disks share a name. In T2238 an old retry looked up by name reached the replacement. In T2237 a path matched both saved copies after wake, even though the system could not confirm writes on just one disk.
  - Rechecking identity blocked the old actions. An extra link between the copy, the open volume and its closing event separated the two copies in simulation. How to retain that evidence remains open. The installed service and media checks still lie ahead.
- 2026-12-28T00:15Z T2255 covers the extra pause in T2250. A drive can close while the queue waits to record the start of a copy. Test both original volumes and the unaffected request behind it with simulated disks.
- 2026-12-28T00:22Z In T2255 replacing either drive while a copy waited sent nothing to the replacement. A destination could become read-only even after the queue accepted a copy. Checking again at handoff caught that change. All 26 database reopens started nothing. The disks and copy calls were simulated.
- 2026-12-28T00:54Z T2260 reproduced an unstarted entry after canceling a queued disk copy during contention. Saving just the cancellation again corrected all six brief lock cases. Require an unchanged pending request with no result or progress.
  - The canceled copy never ran. The trial simulated removal. It cannot establish that the disk is safe to unplug.
- 2026-12-28T01:03Z T2262 saved an individual cancellation during the brief wait from T2259. The next copy could start on time. Both Linux trials passed 92 checks.
  - This protects the database record. Native release of the volume still needs a separate check before telling anyone it is safe to unplug.
- 2026-12-28T01:24Z T2269 follows the copy across a gap in the observations. If Files was closed when the volume began closing, the final disk record may identify a disk without identifying the affected copy.
- 2026-12-28T01:30Z Two T2269 histories gave identical final disk records despite closing different openings. Report the uncertainty on the disk and preserve the copy results. Neither history established a lost file.
  - OS confirmed that a disappearance with was_writing set to no can follow a failed eject on the earlier image. Keep the warning for that attachment. Check the corrected events on the next OS integration.
- 2026-12-28T01:40Z T2272 passed 14 simulated cases with two readers. Preserve a known failed eject for the same attachment if the removal record outlives the eject. A fresh reader cannot infer success from the old no. A same-name replacement inherited no warning.
  - The updated G29 expects uncertainty when failure comes first. The installed system, real devices and notice delivery remain unverified.
- 2026-12-28T01:47Z The fifteenth base change 46115f82d brings the disk service and examples to main. Kit’s held items and named sidebar actions are also on main. The published image and the Files connection still need checking.
  - On that image give a newly inserted disk about a second before reporting it unreadable. A failed eject followed by was_writing=no gives no assurance about the data. Check both again on the sixteenth image.
- 2026-12-28T01:47Z blocked: Awaiting the sidebar review (T2032), mounting and access choices (T2036 and T2034) and Kit’s connection to the disk service (T2035).
- 2026-12-28T02:01Z Kit proposed an authorized folder and a closing signal for each opening. I asked for the eject number on replies as well as state. A notice from an earlier successful eject can outlive another attempt in a powered reader.
  - Keep uncertain writes distinct from confirmed ones. A busy result needs a fresh signal for each surviving opening. The proposal still needs checking on the installed system.
- 2026-12-28T02:02Z Kit accepted the closing signal as a call on the opened volume. Read it anew for each hold. Check the current disk list again when drawing any safe removal notice. A completed eject alone cannot say whether the disk is safe now.
- 2026-12-28T02:04Z Kit confirmed that each numbered outcome and record will carry its eject number. Disk and volume numbers stay separate for matching labels. The file list will share its localized size formatter with the disk rows.
- 2026-12-28T02:25Z Kit’s disk calls and fake service now exist on the T2035 branch. T2282 uses them to check safe removal notices. T2283 checks the lifetime of a waiting copy’s file selection. Both use disposable data, independently of the sidebar review.
- 2026-12-28T02:34Z T2282 passed 11 simulated checks. Hide old removal advice when a local Open or Eject starts and compare the exact attachment and eject number on every reading. A delayed request can return a later outcome for that disk. A new reader may miss an earlier failure.
- 2026-12-28T02:36Z T2283 reached a native folder and stopped before the first hold result. On the installed system check cancellation of the exact waiting action on either closing signal. Verify live holds for files without a lasting identity, a fresh selection after busy, and a replacement with the same name. No successful queued disk copy is claimed.
- 2026-12-28T03:10Z T2262 landed at a9276989f. Files now removes a canceled copy from the queue immediately and preserves newer progress during a second save. T2283 still needs to prove that Files releases the selection on the actual disk.
- 2026-12-28T03:18Z Kit submitted T2035 at 4fbca729f for review. I read run 52211272587 at c71c1755f. Both Linux architectures and macOS arm64 passed. The later edits touch tests and documentation only.
  - The handoff matches the Files plan. Get a fresh closing signal for each selection and match removal advice to the current eject number. Avoid releasing selections in other windows.
  - Still awaiting Kit landing, a trial with the system service, T2032 sidebar review and the choices in T2034 and T2036.
- 2026-12-28T03:32Z The fifteenth image includes the OS disk service. Its desktop 45 source at 95865a3af predates the Kit disk client in T2035. The image alone cannot demonstrate browsing or ejecting a disk from Files.
- 2026-12-28T04:16Z started: Kit’s disk client landed in 57986813b. Its disk calls, state, names and tests match the reviewed T2035 handoff at 4fbca729f. The lead coordinator confirmed that Apps can proceed on build 49.
- 2026-12-28T04:16Z unblocked: Start with read-only browsing from an authorized opening and cleanup when it closes. This needs no decision on mounting or access. Keep the sidebar review (T2032), mounting (T2036) and access rules (T2034) open. Desktop 45 has the service only. Verify the handoff on an image with both parts.
- 2026-12-28T04:17Z The read-only work is on kit/t2031-volume-browsing. Files and the chooser need listings scoped to the open volume. Closing it should retire pending reads and watches without disturbing Home or another window.
- 2026-12-28T04:18Z Files currently bundles folder listings and watches with Home writes and the transfer queue. I’m separating the shared reader so a Kit volume can provide listings without exposing Home operations.
- 2026-12-28T04:18Z OS confirmed that G29 exercises the disk service directly. The disk team will run the Kit client on the seventeenth image or earlier with a disposable virtual USB drive and report the results here.
  - Keep the one-second delay before showing an unreadable device on the fifteenth image. Across five G29 runs on the proposed sixteenth image, none of 55 insertions briefly appeared unreadable. Remove the delay once that version lands.
- 2026-12-28T04:23Z The first review found two times a drive can leave while a window is still attaching to it. Retire an existing listing immediately and let a late reader see no rows even if it subscribes after close.
  - Kit run 52222436996 has built both architectures. Thirty jobs were running at the last reading. OS has the bundled client and plans to use the sixteenth image on arm64.
- 2026-12-28T04:24Z The shared reader now accepts a Kit opening as a read-only source. Its root use spans each child open, listing or metadata batch, and child close. The closing signal withdraws snapshots and releases watches before notifying subscribers.
- 2026-12-28T04:26Z Files type checking and whitespace checks passed. The local cache, sort, row and picture suites passed 74 tests. All 20 Linux checks were skipped here, including three new Kit disk service tests that require the native module.
- 2026-12-28T04:27Z Reviewed and pushed the read-only reader at 9bf5225fc on kit/t2031-volume-browsing. A window can subscribe after close without reopening the folder. Switching roots retires stale rows and Home’s favorites hints.
  - The focused controller case brought local results to 78 passes and 22 Linux-only skips. Waiting for the branch checks on both architectures. No UI, mount policy, disk writes or chooser grants are enabled.
- 2026-12-28T04:27Z Read-only implementation handed off. Give one successful Kit open result to VolumeFolders and use it as the folder source for that visit. Await close when the last reader leaves. Each independent visit can own a separate Kit result.
- 2026-12-28T04:28Z Run 52224300504 selected the T2287 short path. Planning took 12 seconds. The four unit and screen jobs started on both architectures using the existing main builds.
- 2026-12-28T04:37Z All four jobs passed on 9bf5225fc in run 52224300504. Unit tests took 5m48s on x86_64 and 5m41s on arm64. Screen checks took 2m17s and 2m24s respectively.
  - Read the two unit logs. All five new tests ran on both architectures, including unplug during a read, a late child listing and switching away from Home. The tests use simulated disk events with real folder handles.
  - The signed merge c71f13aaa landed on main. Its Files tree matches the tested branch.
- 2026-12-28T04:38Z Full main run 52225469368 is pending behind build 49. Its predecessor 52222436996 failed the arm64 window parent check at line 500 before this Files merge. Told Kit and will compare the full run.
  - The finished branch is merged and clean. The folders tool keeps its worktree while T2031 is open.
- 2026-12-28T04:38Z blocked: Waiting for the sidebar review (T2032), mount choice (T2036), access rules and installed disk client trial (T2034). The native chooser is still in review (T659).
- 2026-12-28T04:40Z Kit traced the earlier failure at window_parent.py line 500 to the test client losing its windows. They are testing a possible race between a window closing and a reply about its size in run 52224963780. The proposed change touches only that test.
  - The full Files run 52225469368 has started on both architectures. Compare any failure in behaviour-2 with the earlier one and tell Kit about any difference.
- 2026-12-28T05:07Z Full Kit run 52225469368 passed on main at c71f13aaa. All 38 jobs that ran passed, including both Linux architectures and both macOS jobs. Ten jobs were skipped. The run took 29m21s from push to verdict.
  - The arm64 behaviour-2 job and its summary failed in 52222436996. Both passed here with the same window_parent.py. The x86_64 job passed in both runs.
  - This verifies the reader change in CI. The installed Files and chooser checks with disposable media are still open.
- 2026-12-28T06:06Z The T2034 service changes landed in 8277486f4. On that base, show an unreadable volume when reported. The service waits up to five seconds for partitions and can still revise a slow disk. A disc may take longer.
  - OS ran the Kit client from daccc5323 against the real service on arm64 image 52221675647. State, Open, busy and Eject passed on virtual FAT and exFAT drives. The file written to exFAT survived eject.
  - The image pins desktop 47. Desktop 49 has the client and desktop 50 at fe2995bd9 includes the Files reader from c71f13aaa. The trial bypassed Files and the chooser. Both architectures and physical media still need installed app checks.
- 2026-12-28T06:06Z blocked: Waiting for sidebar review (T2032), mount choice (T2036), access rules (T2034) and chooser review (T659). Installed browsing needs an image with the Files reader from desktop 50.
- 2026-12-28T06:15Z The owner wants the drive’s status visible and a named explanation when eject cannot finish (T2036). T2305 will test automatic preparation for removal. Kit proposed that T111 show the blocking apps and handle quit, save and retry in the desktop.
  - Files will ask about the drive by its connection identity and recheck the result before showing safe. Do not infer safety from a quiet device or a copy reaching 100%.
- 2026-12-28T06:24Z The owner approved the Open and Save layouts in T659. That removes the layout review from the dependencies. The dialog still needs to release the exact volume it holds on cancel, disconnect or completion (T2035).
- 2026-12-28T06:24Z blocked: Waiting for the sidebar review (T2032), disk policy and safety signal (T2034, T2036, T2305), chooser handoff (T2035) and an image with desktop 50 or later.
- 2026-12-28T06:36Z Kit and OS agreed on takingOut for each connected disk in T2305. Treat unknown status or a stale number as unconfirmed. Check both another app opening the volume and returning to an inactive session. Measure to the first frame that clears the safe label.
  - The seventeenth image has desktop 49. Check the desktop version in the eighteenth before trying Files or assuming that the status signal is available.
- 2026-12-28T06:57Z Kit recorded the disk case in T111. Files sends the disk connection and asks to eject it. Only the desktop names apps. Files receives ejected, cancelled or failed.
  - Cancel in a Save prompt stops the whole request without retry, including when Files is saving. Test that case as well as a successful quit and a failed eject.
  - OS reports that its T2305 virtual drive checks caught a false safe result after failure and a late withdrawal during opening. The installed sidebar still needs verification.
- 2026-12-28T07:39Z Reviewing the OS idle close proposal with Kit in T2305. Checking which apps can save by path after an idle period and how Files can return to the same folder without confusing two attachments.
- 2026-12-28T07:41Z Apps, OS and Kit agreed on an opt-in trial for closing idle volumes. Files can keep the last list for display while releasing its reader. Asked for advance warning because the reader holds the root until closed. OS accepted a per-volume signal separate from eject.
  - With the same attachment, volume and opening, an aborted rest allows one Kit again() attempt without an Open call. After a completed rest, only deliberate use can request a new opening. Check a second volume stays available and the old selection cannot grant access.
  - No shipped Apps editor saves an external document by path. Preview reopens between page reads. A running sandboxed app must retain the grant between reads. Test a delayed save and release after exit. No actual drive or installed grant was tested by Apps.
- 2026-12-28T07:42Z OS confirmed the optional rest field on each volume. An open volume can report soon and a closed one can report closed. Eject still uses closing on the whole drive. Kit will supply a separate release signal.
  - A second mount blocks Safe to unplug after an automatic close or eject. The service keeps the status unknown when it cannot see all users. OS is testing this first.
- 2026-12-28T07:54Z OS clarified the timing for the T2305 trial. Two rest warnings for the same opening are at least five seconds apart. The service schedules retries.
  - Check that Files releases idle readers on each warning and never starts a retry timer. Only a confirmed cancellation with the same attachment, volume and opening allows one attempt to reacquire the reader without Open.
- 2026-12-28T07:56Z OS shared the proposed interface at 443159a09 (T2305). Its six new examples match Kit’s copy. The service accepts the flag but does not close idle volumes yet. Kit’s client and portal are in T2325.
  - An unknown rest value after soon could be mistaken for a cancelled close if treated as absent. Asked Kit and OS to reconcile their rules and check that this sequence followed by closed never restores a live reader.
  - A reason for a busy disk can change without a new safety number. Refresh the reason without changing what the sidebar says about safe removal.
- 2026-12-28T07:57Z OS and Kit agreed to treat unfamiliar rest values as a request to release the idle reader once. Wait for deliberate use to reopen it, even if the next reading has no rest field. Kit will cover both that sequence and a subsequent closed state in T2325.
- 2026-12-28T07:58Z Kit proposed canRest, untilRest(), untilClosing() and again() in T2325. Confirmed the fit for the idle reader. It owns the root and retires its snapshots before closing the folder.
  - Asked Kit to check two details after a folder closes. Active document and copy holds must survive. A later unknown rest value must prevent automatic recovery even when the field subsequently clears. The OS example is in e7ebf6e73.
- 2026-12-28T08:01Z T2325 clarified ownership. An active copy or document opens a separate root with canRest enabled, keeps it through idle warnings and releases it on close or eject. Sharing the browser root would drop the active hold.
  - Kit plans to watch a retired root through the first state after soon. If the client sees an unfamiliar value, it remembers that opening until deliberate use. A state that disappears between reads cannot be observed. Check both cases on the client once available.
- 2026-12-28T08:20Z OS found that dropping kernel caches let a virtual drive close under a running recipient. Its delayed save failed. A grant with no first read failed even without memory pressure. Five ordinary delayed saves had passed. The service will keep automatic closing off until the portal supplies its own hold (T2305, T2325).
  - Agreed to bring a warning to the T111 design review before explicit eject when a running app received a file. The grant alone does not prove a file is still open. Asked for two recipients on one drive, Cancel followed by a save and a failed eject followed by a save.
- 2026-12-28T08:26Z Kit reported 43 disk tests and 57 Files folder cache tests passing at 39d2eaf07 in T2325. On that branch, a deliberate open during the idle warning keeps its new reader for the current attempt. The next warning can retire it. Verify a click during that interval when integrating. The real mount check is pending.
- 2026-12-28T08:30Z The owner accepted all four rules on T2034 (D456). Each person opens the drive at the computer before their apps can read it. While another person still uses it, eject names them and leaves their work alone. The current service still gives the disk to one person.
  - The owner wrote on T2034, 28 December 2026, “That works for now. But for the whole "only available after click", we’ll have to see how that feels in practice. Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive.”
  - Updating the Files spec. Shared use is in T2305. App requests, returning drives and unattended agent use await the proposal in T2332.
- 2026-12-28T08:31Z blocked: Waiting for sidebar review (T2032), shared disk support and removal status (T2305), chooser handoff and document access (T2035, T2325) and an image with desktop 50 or later.
- 2026-12-28T08:32Z Read the T2325 tests at 39d2eaf07. Both an unfamiliar rest value followed by closed and one followed by an absent field prevent automatic reopening. The test skips the deliberate click after closed. Asked Kit to check that it opens a fresh volume in that case too.
- 2026-12-28T08:35Z Verified that Kit tests stale disk state separately from a missing field. Both prevent safe removal advice. Tests also cover eject during mount validation and after the reader returns. Asked Kit about the interval between the last validation read and delivery to Files (T2325).
- 2026-12-28T08:35Z Kit added the missing deliberate reopen case at 74f591e73 on kit/t2325-portal-holds. Read the assertions for a fresh opening after closed and the same opening if it stayed open. The next Kit run will exercise them.
  - The exact interval after the last read and before delivery remains untested. The new reader starts watching immediately and compares the eject number. The existing test covers the signal after delivery. Kit found no point to pause in that interval without adding a test hook to the client.
- 2026-12-28T08:39Z Kit’s portal draft at 789717f4f restores the volume hold after a refused eject in a unit test. The recipient still needs to demonstrate an actual save on the same opening.
  - The draft describes a risk for drag and drop, Open With and other choosers. A stopped or delayed portal can miss the roughly one-second warning, leaving a running app without access. Asked OS and Kit to keep automatic closing off when access is uncertain and test an unread grant followed by a delayed save. This risk comes from review of the draft. Apps has not reproduced it on an installed image.
- 2026-12-28T08:40Z OS confirmed in T2305 that every desktop with the volume open must approve the specific idle close attempt through MayRest. No reply, a late reply or a reply for an older reading keeps the drive open. Files never sends this approval. Kit’s client test at 39d2eaf07 covers clicking during a warning and releasing the idle reader at the next one.
  - Automatic closing stays off until the portal and service pass their joint trial. OS accepted actual saves after an unread Open With grant, a delayed or restarted portal, and a refused eject on the same opening.
- 2026-12-28T08:43Z Kit confirmed that only the desktop portal sends MayRest. T2325 also needs to keep a volume open for documents whose apps reopen the file by name, as Preview does between pages. Automatic closing stays off until that case is covered.
  - Include a multipage document on the installed system. Open it in Preview from Files, leave it idle through a rest attempt, then verify that another page still opens. Close the document and check that it no longer keeps the drive open.
- 2026-12-28T08:46Z Checked the T2305 interface at f6844d662 against Kit’s portal draft at 140fa00f5. Both use the volume ID and the reading number for MayRest. Recorded the confirmation requirement and remaining joint trial in the Files spec. The service schedules retries. Files follows each reading.
  - OS reported successful saves after one and ten minutes with held files and no unexpected close in 150 handoffs at the moment of closing. These were OS trials. The installed checks with Kit’s portal and Preview remain open.
