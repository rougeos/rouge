---
id: T767
title: Files — Keep visible thumbnails and Quick Look in sync in each view
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:13Z
parent: T650
---

## Goal

Connect the T711 in-memory queue to the committed selection from T732. Each browser or dialog owns its visible rows and updates its own Quick Look item. Scroll and thumbnail arrival must leave the foreground read alone.

Use generated content with the combined Kit reader. Keep the live design samples and storage unchanged.

## Done when

- [x] Connect the actual visible queue and selected item in a nonvisual controller. Exercise the browser, Open and Save with two shared background slots. Show the same selection can receive a late thumbnail without reopening the file or losing its identity.
- [x] Verify scrolling, dismissal, a replacement at the same name, a closed request and a failed background read. No stale picture, duplicate open, loop or lost Save draft. Account for handle and picture ownership.
- [x] Review and land the nonvisual change after its dependencies and both Linux checks. Keep owner-facing verification in T650 and T524.

## Log

- 2026-12-23T11:41Z started: Reviewing T711 and T732 on 0c180092d and their shared controller lifecycle. The trial uses generated files only, with no visual or storage changes.
- 2026-12-23T11:43Z T711’s queue already gives each view independent rows and shares two slots. T732 already preserves the showing across a late thumbnail. Connecting the two in the existing controller, with the listing as a separate input because Table can omit unchanged visible keys after replacement.
  - Copied the T711 package setup for checking in isolation with T102 b68b1d7c6 and T726 1d50f40bd. No separate build or Linux slot.
- 2026-12-23T11:45Z First isolated typecheck and four controller tests passed. With two occupied background slots, cancelling Open held its slot until the delayed result was released. Save then ran, kept the draft through noRoom, and did not retry. The browser got a thumbnail after opening and kept its showing and thumbnail while scrolling.
  - Replacing the same name canceled the old request and made a new showing without another table report. The old result was released. Dismissing the panel let the table finish. Checking with Kit’s own nonvisual picture hook next.
- 2026-12-23T11:46Z An isolated probe using Kit’s actual T102 useQuickLookPicture and a generated file kept the same foreground result through late thumbnail and scroll. Normal mode made one foreground request. Strict Mode invoked the effect twice at mount, as in T732, with one canceled before opening. Neither mode added an open for the thumbnail. All three handles closed in each mode.
  - An initial probe froze its first snapshot and timed out once waiting for a background call. It passed on rerun and with controlled watcher delivery. The controller test uses a live listing and controls watcher events for deterministic replacement.
- 2026-12-23T11:48Z A same-turn scroll exposed a race in the first trial. While React had yet to commit the new visible keys, a late result could be accepted into the queue and miss immediate release. Reproduced with a delayed generated reader.
  - The table callback now retires work synchronously against the last committed listing, then replays the latest keys when the listing commits. The failing case now aborts and releases once. The existing selection test also uses the real FolderCache reader with the handoff delayed.
- 2026-12-23T11:49Z Local signed 8f8b018bb on kit/t767-files-pictures above 0c180092d. The two files match the tested copy. Typecheck passed. All four selection tests passed in eight consecutive runs. The broader Mac set passed 56 with three Linux byte-name checks skipped.
  - The final T102 hook trial confirmed no extra foreground request on scroll or arrival. The panel retains ownership after handoff. Late unpublished pictures release once. The original window and two generated requests remained independent and Save retained its draft. No new Kit requirement, live files, image launch, visual verification or workflow.
- 2026-12-23T11:49Z checked: Connect the actual visible queue and selected item in a nonvisual controller. Exercise the browser, Open and Save with two shared background slots. Show the same selection can receive a late thumbnail without reopening the file or losing its identity.
- 2026-12-23T11:49Z checked: Verify scrolling, dismissal, a replacement at the same name, a closed request and a failed background read. No stale picture, duplicate open, loop or lost Save draft. Account for handle and picture ownership.
- 2026-12-23T11:49Z Rechecked the newer Kit T681 timeout revision a5ce1c0ba in the isolated package copy. The reader’s public contract is unchanged. Typecheck and all 11 visible-picture and selection tests passed.
- 2026-12-23T11:50Z Reviewed 8f8b018bb and the scroll cancellation test. Asked for a mounted dialog to close and reopen on overlapping names before the next visibility report. Also checking what a size change followed by noRoom leaves on screen.
- 2026-12-23T11:50Z Reproduced both review cases on 8f8b018bb. A mounted hook opened the same filename in dialog B before it received any row report, reusing keys from the retired dialog. A resize from 32 to 48 pixels followed by noRoom left the previous picture in the rendered row. Adding focused tests for both.
- 2026-12-23T11:53Z Local signed 7fee972a2 fixes both review cases. A new dialog waits for its own visible rows, even when a delayed report from the last dialog arrives. The first child report still works before the controller commits. Changing width or height clears the old row picture immediately even when the new request returns noRoom.
  - All three added cases failed on 8f8b018bb and passed on this change. Seven controller cases passed eight consecutive runs. Typecheck and the Kit picture hook probe passed, with no extra foreground open after a thumbnail or scroll and all handles closed. The broader Mac check passed 59 with three skipped. No new Linux queue request or visual verification.
- 2026-12-23T12:06Z Reviewed the fix in 7fee972a2. The dialog owns its visible keys and the render checks the active picture settings before returning an image. Read three failing cases before the fix and three passes after it. The focused run passed 59 with three skips.
- 2026-12-23T12:06Z blocked: Needs both Linux checks with T711 and the Kit picture interfaces before landing.
- 2026-12-23T12:25Z blocked: The reviewed 7fee972a2 branch is with Kit for both Linux checks. Waiting on T711 and Kit’s picture interfaces.
- 2026-12-23T12:39Z Kit included 7fee972a2 in 51329096242 at 03dfe1068. Confirmed the Files source matches. Only T632 packaging, documentation and the reopen test differ. T789 joins the next workflow. Check by 12:57 UTC.
- 2026-12-23T12:42Z Read the 03dfe1068 arm64 job. Files passed 134 cases with one skip. The x86_64 build was still in progress at 12:40 UTC.
- 2026-12-23T12:55Z Rehearsed applying only the two Files changes to current main with the pending T709 and T730 work. The entire apps/files tree then matches 03dfe1068. Adding T789 next matches ac1406b53, including the T632 package changes.
- 2026-12-23T12:58Z At the 12:57 UTC deadline the six x86_64 jobs in 51329096242 were still running. Asked Kit once for the handoff. The follow-up run containing T789 has also started its x86_64 build. No rerun.
- 2026-12-23T12:59Z Kit confirmed it is watching 51329096242 through the last job. Two of the six x86_64 jobs had passed by 12:58 UTC. Waiting for its T102 commit before the Files merge.
- 2026-12-23T13:04Z Read 51329096242 on 03dfe1068 to completion. All 19 executed jobs passed and 7 were skipped. Both Linux architectures passed 134 Files checks with a single configuration skip each. Waiting for the shared Quick Look and selection interfaces on main.
- 2026-12-23T13:06Z blocked: Both Linux suites passed in 51329096242. The Files changes are reviewed. Waiting for Kit to land the T102 and T763 interfaces on main. The design round continues independently in T650.
- 2026-12-23T13:13Z checked: Review and land the nonvisual change after its dependencies and both Linux checks. Keep owner-facing verification in T650 and T524.
- 2026-12-23T13:13Z done

## Result

Landed d472bfa40 after Kit e62ff6e85 and 64e689b6d. The browser and dialogs share two background slots. Scrolling does not cause Quick Look to open the selected file again. The Files tree matches 03dfe1068 from workflow 51329096242. On each Linux target 134 Files checks passed with one configuration skip.

T524 and T650 still cover the visible controls.
