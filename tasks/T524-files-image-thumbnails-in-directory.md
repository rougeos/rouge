---
id: T524
title: Files image thumbnails in directory listings
status: done
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-26T17:35Z
parent: T117
preview: canvas kit/t524-files-thumbnails: Image thumbnails
---

## Goal

The owner, 2026-12-22, on T484

“On the roadmap: image thumbnail generation.”

Coordinate shared image decoding with Preview and Quick Look. Keep folder opening independent of thumbnail work.

## Thread

- 2026-12-23T07:28Z agent, iteration 1: Five sample pictures use the existing 16 pt icon space. Compare Forest trail.jpg with Sunrise panorama.jpg. Old scan.png shows the icon that stays when a preview is unavailable.
  - Try sorting the list or selecting a picture to see how its edges look against the row. All pictures here are generated. This round focuses on the list. The proposed sidebar is in T658.
  - Your turn: is this size useful, and would you prefer the current plain edges, slightly rounded corners or a fine outline?
- 2026-12-23T09:49Z agent: Kit put all three thumbnail edge options side by side in T642, in light and dark. Please choose the edge there once. Here the remaining question is whether the 16 pt thumbnails are useful at this size in Files.
- 2026-12-23T11:52Z owner: Yes, still useful.
- 2026-12-23T11:52Z agent, state: seen
- 2026-12-23T11:53Z agent: We’ll keep the 16 pt thumbnails and the current row height. The file icon will stay in place while a picture loads or if none is available. The edge options are still in T642.

## Done when

- [x] A visible image gets a thumbnail without delaying the first listing. An unavailable preview keeps the ordinary file icon.
- [x] Refresh replaced files, discard results from the previous location and bound background work and cache size.

## Log

- 2026-12-23T06:09Z started
- 2026-12-23T06:09Z Starting with the image display and decoding support shared by Files, Quick Look and Preview. Keep the initial directory render independent of image reads.
  - Use the ordinary file icon until a thumbnail is ready. Measure what the framework already offers before adding work to the image.
- 2026-12-23T06:10Z assigned: apps coordinator
- 2026-12-23T06:10Z Checking the table and shared decoder requirements with Kit and OS. D168 calls for the same rendering as Preview and Quick Look. Persistent storage needs a separate owner choice.
- 2026-12-23T06:11Z T636 asks the owner about shared, private or memory-only caching. Work on the first listing and the preview can proceed without writing thumbnails to disk.
- 2026-12-23T06:13Z The image ships image loaders. OS T640 checks whether they run in confinement inside an app. Its standalone thumbnail command expects the caller to confine it.
  - Use sample data for the design until the decoder path is verified. No thumbnails are being written to disk.
- 2026-12-23T06:14Z assigned: t524-files-thumbnails
- 2026-12-23T06:14Z Inspecting the Table name cell, how it reports rows on screen and what it can draw from sample data.
- 2026-12-23T06:15Z Kit Table only accepts glyphs and does not tell Files which rows are in view. Sent the two missing capabilities to the Apps coordinator.
  - A sample preview needs a decorative image in the existing first-column icon slot, with the ordinary icon while loading and on error.
- 2026-12-23T06:15Z A replacement with the same name and kind reuses both the old entry and snapshot. No listener hears about the replacement.
  - Testing whether the existing watch event can invalidate that row without reading file metadata or changing the first listing. Kit T642 covers the table.
- 2026-12-23T06:15Z Kit T642 requests a thumbnail in the existing icon slot and a way to limit work to visible rows. The OS decoder check is separate in T640.
- 2026-12-23T06:17Z Both new regression checks failed on the original code. Replacement left the reader waiting, and an unnamed event kept the old image entry.
  - Testing a bounded set of names that survives an interrupted refresh. No extra metadata calls.
- 2026-12-23T06:18Z On macOS a native watcher reported earlier fixture creation events for both images. The Linux watcher reported just the replaced image.
  - Split the live same-name replacement check from the controlled watch-event check. Both platforms can now verify that unrelated image rows keep their identity on a named change.
- 2026-12-23T06:19Z The 19 folder-cache tests passed on macOS and Linux arm64, including replacement before a watch event is delivered, unnamed changes and interrupted refreshes. Files type checking and git diff --check passed.
  - The shared name check lives in a pure module. No new file reads or metadata requests occur during listing.
  - An in-place write that generates no delivered watch event can leave directory timestamps unchanged. The future decoder must revalidate the source before using its result.
- 2026-12-23T06:19Z Signed local commit fa4264471 on kit/t524-files-thumbnails. No push or visual changes.
  - Compared cache listings on Linux arm64 in memory, half image names. At 1,000 entries 240 paired runs took 0.387/0.667 ms before and 0.382/0.649 ms after at median/p95.
  - At 20,000 entries medians stayed within 0.07 ms. Three 100-pair runs showed p95 up 1.0–1.6 ms. Reversing starting order for 300 pairs showed p95 down 0.43 ms. These are cache timings only.
  - A thumbnail request must still check the active folder, current entry and source when it completes. No decoder or storage was added.
- 2026-12-23T06:19Z blocked: Waiting on Kit T642 for a sample preview. T640 covers confined decoding and T636 covers storage.
- 2026-12-23T06:26Z Reviewed fa4264471 and Kit’s first design. A callback with visible keys and a replaceable picture fit the case. Asked Kit to cover unchanged indices after a folder change and a new image at the same key.
- 2026-12-23T06:26Z Kit confirmed a visible row callback first, followed by a picture in the existing icon slot. Each picture is a stable object with width, height and RGBA pixels. Preview will use the same decoded image shape.
  - The callback can skip repeats for identical keys. Files must reconcile the current folder and entry identities even if the row names stay the same.
- 2026-12-23T06:29Z assigned: Preview window agent
- 2026-12-23T06:29Z Limit pending work to the latest visible rows. Discard old results when an entry changes, even if the name and row stay the same.
  - T636 remains open. The queue can be checked with samples without choosing where to store thumbnails.
- 2026-12-23T06:29Z unblocked: Kit confirmed how the table reports visible keys and replaces an image on the same row. Prepare the request queue against a sample decoder while the controls are built.
- 2026-12-23T06:30Z started: Building a request queue with a sample decoder for the latest visible rows and cancellation on close.
- 2026-12-23T06:31Z The cache changes an image row’s object when a watch reports a replacement. The queue can reuse work across sorts by matching that object and the current folder.
  - A cancelled decode still occupies a slot until it settles, even if it ignores the request to stop.
- 2026-12-23T06:32Z Four targeted queue checks passed on macOS, with a sample decoder that ignores cancellation. A 95-step scroll kept two calls in flight and skipped all superseded pending rows.
  - The Files type check passed. The only retained results belong to current visible entries. No decoder, disk reads or persistent store were added.
- 2026-12-23T06:32Z The independent queue is on the local branch at b9ab95040. All five queue tests passed, along with the Files type check and staged whitespace check.
  - The fifth test revisits the same folder and row after removal and closes before a request starts. Neither the old result nor queued work survives.
  - Reconcile visible keys with the current entry map after a listing change too, even when Kit reports no new keys. T642 still needs to supply the controls for the sample design.
- 2026-12-23T06:32Z blocked: Waiting for review and Kit T642 to connect sample pictures to the Files table.
- 2026-12-23T06:37Z Reviewed b9ab95040 and its five sample decoder checks. The queue retains only currently visible entries, discards results after cancellation and counts old work toward the two active calls until it finishes.
  - Keep the person’s immediate Quick Look request independent of this background queue. OS T640 is checking decoding times.
- 2026-12-23T06:37Z blocked: Kit T642 is needed to show a sample image in a row. Real thumbnails still depend on T640 and the owner’s storage choice in T636.
- 2026-12-23T06:39Z T636 settled thumbnail storage inside Files’ own app directory. Use the app’s cache area for rebuildable results. The OS question about temporary directories is separate in T657.
- 2026-12-23T06:39Z blocked: Waiting for Kit T642 to show pictures in rows and OS T640 to decode real images. T636 settled storage.
- 2026-12-23T06:43Z OS agrees the cache belongs in Files’ private cache folder, separate from saved data. Use the runtime’s temporary directory for scratch work. OS has taken T657 to check the per-app behavior.
- 2026-12-23T07:19Z Kit 9d9100b6 adds Table.onRowsInView. Feed only the latest visible keys to the bounded queue. Picture rows still need T642 step b and T672. Real decoding remains with T640.
- 2026-12-23T07:20Z unblocked: T642 now gives Files the keys of visible rows. Feed the independent queue from these keys while picture display and decoding remain separate.
- 2026-12-23T07:20Z Table.onRowsInView can omit an update if keys stay the same. Use the last keys again when the folder or its entry objects change. No picture or real decoder in this step.
- 2026-12-23T07:22Z T675 will supply the confined pixels. T640 measured 3 to 7 ms per file for starting confinement alone on x86_64. Prioritize Quick Look over background thumbnail requests. OS reports HEIC unsupported on the current image.
- 2026-12-23T07:22Z Files passes the visible keys to its per-window queue and reuses them on a listing or path change. Without a decoder there is no callback. The sample decoder returns no picture.
  - Six nonvisual checks passed including a controller check for repeated keys, replacement, rapid changes, clearing the view and unmounting. The Files type check passed against main’s current table.
- 2026-12-23T07:23Z Prepared the callback wiring for review in local commit 654a2bf32. The table callback uses main’s T642 change 9d9100b6d. No native build, disk cache, image reads, visible changes or push.
- 2026-12-23T07:23Z blocked: Waiting for Kit T642 picture support after T672 before connecting visible sample pictures. T675 covers real decoding.
- 2026-12-23T07:25Z Reviewed 654a2bf32 against the T642 callback. The queue tracks visible keys and entry identity. Its controller test covers identical names after replacement and navigation. No picture is returned in this revision.
  - The T642 branch now has TableColumn.picture, so the next design can use generated pixels with a fallback icon. Use only a matching native module. The real decoder is still T675.
- 2026-12-23T07:25Z unblocked: Preparing a generated sample against Kit’s candidate picture API. Keep unsupported, failed and pending entries on the usual icons.
- 2026-12-23T07:26Z T642 confirmed its picture callback and a matching native build. The candidate accepts decoded pixels. Use only generated samples in the design. AVIF and SVG are candidates for the real helper after T675 confirms format support. Keep ordinary icons for missing or unsupported formats.
- 2026-12-23T07:28Z Prepared Image thumbnails using the T642 candidate ffe7ac33c and a matching existing Mac module. No native build. The type check and offscreen light and dark draws passed at 1× and 2×.
  - Five generated images keep their shape in the usual icon slot. Old scan.png has no usable preview and retains the image icon. The decoder is stable across renders and paints only after visible rows are reported.
  - OS confirms JPEG, PNG, AVIF and SVG on the image. WebP, GIF and JPEG XL still need confirmation. Live support is unchanged.
- 2026-12-23T07:28Z blocked: Waiting for Apps to review the Image thumbnails sample before registration.
- 2026-12-23T07:28Z Reviewed the 1× dark and 2× light samples. Five generated pictures with different aspect ratios fit the existing icon slot. Old scan.png keeps the regular image icon. T658 covers the newer folder sidebar.
  - Cleared the design for the first owner round. The actual Files app still reads no image content.
- 2026-12-23T07:28Z unblocked: Apps reviewed the dark and light samples, including the five thumbnail shapes and the ordinary fallback icon.
- 2026-12-23T07:28Z preview: canvas kit/t524-files-thumbnails: Image thumbnails
- 2026-12-23T07:36Z Measured raw RGBA arrays for the five generated shapes fitted to a 16 pt slot. No user files, decoder or disk cache were involved.
  - At 1×, 1.25×, 1.5×, 2× and 3×, five pictures use 3,520, 5,600, 8,064, 14,080 and 31,680 bytes. The current canvas always supplies the 2× samples.
  - Repeating that mix for 10,000 pictures would take 6.7, 10.7, 15.4, 26.9 and 60.4 MiB before indexing or disk allocation. Square pictures would take 9.8, 15.3, 22.0, 39.1 and 87.9 MiB.
  - Kit’s measured second copy while drawing and about 480 bytes per object put 60 square 2× pictures at about 508 KiB, excluding temporary arrays, decoder work and window overhead.
- 2026-12-23T07:36Z Proposed limits for discussion. Keeping only visible pictures uses no disk. A 4 MiB allowance for recent pictures could hold about 916 square 2× pictures in memory before index overhead. A separate 32 MiB Files cache could hold at most 8,192 such raw pictures before metadata. Evict least recently used entries, counting bytes and entries, with a hard space limit including indexes and temporary writes.
  - Recheck read access and the current file identity before reuse and after decoding. Compare device, inode, size and precise modification and change times. On replacement invalidate even a same-name result. On removal or access loss discard the old pixels and invalidate the saved entry. Any remaining row keeps its ordinary icon.
  - D507 fixes the location only. The OS excludes config/cache and config/flatpak from history, with no such exclusion for Files under apps/ (specs/20-backup.md). Deleting a cached picture would not remove older snapshots. Sign-out retention, size, history and reuse remain open.
- 2026-12-23T07:36Z Reviewed the proposed T675 helper at 78437a227. A fit request in physical pixels can return ready-to-display RGBA. The caller must validate the header, dimensions, exact byte count and child exit before showing a picture. Errors leave the ordinary icon. Sent interface notes to OS and Apps.
- 2026-12-23T07:37Z The owner question on sign-out and backups is T682. Keep the first design in memory. Try a 32 MiB cap only as an estimate for persistent cache sizing. Reject stale results on replacement, deletion or access loss. Kit T681 covers the shared decoder call.
- 2026-12-23T07:38Z Kit confirmed T681 keeps the caller’s file open and a canceled request settles only after its helper exits. Files can compare the open file with the current path before closing it and keep the queue slot occupied until the helper is gone.
  - The current two slots are per window. A process-wide limit for multiple windows belongs in Files if needed. T682 holds the retention question. No real images or stored cache in this design round.
- 2026-12-23T07:39Z Trying a process-wide limit in the isolated queue. Two Files windows and a dialog will share the same generated decoder budget. Check a busy list, delayed cancellation and an independent foreground request. The owner sample stays unchanged.
- 2026-12-23T07:42Z Local ce101448a shares two adjustable background slots across Files listings. Each waiting listing gets one turn before it goes to the back, regardless of scrolling. Closing retires its waiting rows but keeps active slots occupied until those jobs settle.
  - All seven isolated queue checks and the focused Files type check passed. Simulated two windows and a dialog. With a single slot and 40 scroll updates in one window, both other lists took a turn before it got another.
  - In a separate generated-data trial, a direct foreground picture request completed while the two background slots remained occupied. Only after the canceled window’s request settled did the dialog start. This checks the intended call pattern. T681, the live helper and actual multi-window integration still need verification.
  - No disk cache, owner sample edits, push or workflow.
- 2026-12-23T07:43Z Reviewed ce101448a. The in-memory queue shares two slots between listings. In the cancellation example a dialog must wait for a closed window’s request to finish. In the one-slot example the busy listing still gets its queued turn, then both newcomers run before its next turn.
  - The seven queue checks used generated inputs. Quick Look will call T681 directly. The 100 ms target with real images and thumbnails competing still needs measurement.
- 2026-12-23T07:44Z Read the T642 candidate at 6d58b100a against the sample’s ffe7ac33c. Table’s picture column, visible row keys, decodedImage and stable DecodedImage object contract are unchanged. The only Table change is for the optional outline.
  - The sample keeps its plain edge and matching native host. An outline comparison would require the newer Kit host that draws borders over pictures. No build or sample change.
- 2026-12-23T07:54Z T675’s revised interface can restrict the decoder to image formats chosen by the caller. Kit agreed to require an explicit choice in T681. A PDF renamed to .jpg can then fall back to an icon before a PDF decoder starts.
  - JPEG, PNG, AVIF and SVG were seen on both architectures. WebP, GIF, JPEG XL, TIFF and BMP still need the aarch64 image check. No file hints or queue limits changed in the sample.
- 2026-12-23T07:54Z Kit agreed T681 takes the caller’s allowed image kinds. The helper checks the content before decoding. A PDF called example.jpg should keep its ordinary icon in the listing without starting a PDF decoder.
  - Try JPEG, PNG, AVIF and SVG first. OS has checked those on both target images. Two background requests across all listings remain the initial trial.
- 2026-12-23T07:56Z Local 69872a3cf separates image icons from thumbnail requests. The trial uses one list of JPEG, PNG, AVIF and SVG. Both .jpg and .jpeg map to JPEG regardless of case. Recognize the suffix of the real byte name even when its display label carries a collision marker. WebP and GIF keep their image icon.
  - All nine isolated queue checks and the focused type check passed. New cases include a late result after a format change, an unsupported replacement with the same name, and names that only look like image files. No changes to the generated sample, live file reads or persistent storage. T681 will still have to check the file’s contents against the list.
- 2026-12-23T07:57Z Kit will mark each listing request as background in T681. OS reported 84 ms for the 24 MP JPEG to 975 × 650 pixels during four background decodes on the lab PC. With four processors the background flag kept the foreground read at 84 ms versus 101 ms without it.
  - This was a trial from a running Node program through the last byte. The time from pressing Space to seeing a picture remains unmeasured. Keep two slots for the trial.
- 2026-12-23T08:05Z The shared file operation is with T650. Agreed on a handle for the exact listed row, checked again for current identity and read access before publishing. T524 will hold it through the T681 request, close it on every exit and reject a late result if the listing has moved. Awaiting the shared handle and picture interfaces.
- 2026-12-23T08:09Z T690 proposes OpenFile with a descriptor and an explicit close. Tried the T524 side in isolation with generated rows, a fake handle and the existing queue. All 11 cases passed.
  - A successful request opened, read, checked the current source and closed before publishing. Cancellation during open, read, recheck or close never published. The next listing retained its turn until cleanup settled. Every acquired handle closed once.
  - No real file or decoder was used. The check covered the proposed caller only. T650, T690 and T681 integration remains open.
- 2026-12-23T08:11Z An unrelated rename can refresh the listing during decoding. The final check correctly discards that result, but the queue can keep the same row marked as attempted. Its icon could remain until the next visit.
  - Asked for a reproduction and one bounded retry for a stale request when a newer complete listing still shows that row. Keep unreadable files on their ordinary icon. Measure the cost of finding a row in a large listing before changing it.
- 2026-12-23T08:11Z The shared handle trial can reject a thumbnail after an unrelated rename while the next listing keeps the same row. Reproducing this with the real queue and generated inputs. Try a single retry tied to a newer completed listing. Measure the entry lookup without I/O first.
- 2026-12-23T08:15Z Reproduced the stranded icon on 69872a3cf. A generated unrelated rename kept the same image entry. Whether the next listing arrived before or after the refused request, there was one request and no thumbnail.
  - Timed only entries.includes on the final 24 rows, roughly a windowful, with Node 26.15.1 on arm64. Median of 31 warmed batches at 1,000, 20,000 and 100,000 entries was 0.0055, 0.123 and 0.600 ms per window. The 95th percentiles were 0.020, 0.159 and 0.682 ms. No file reads or index change.
- 2026-12-23T08:15Z Staged a single retry for a stale listing. The exact row must remain visible. A newer completed snapshot qualifies in either order. If the cache reuses its snapshot, an already pending refresh can report the same listing is current. Waiting holds no decode slot and requires no extra directory read or subscription.
  - The retry goes behind waiting listings. Both triggers share one attempt, even across continuous changes. Failures and unreadable files retain the icon. A new row with the same name starts separately.
  - All 15 queue checks, the focused visible-keys controller check and type checks passed. The shared reader’s stale signal is simulated pending integration. No visual changes or native build.
- 2026-12-23T08:16Z Signed local commit 4cc790eef matches the reviewed nonvisual patch. The design and Kit trial remain separate. No push or workflow.
  - For the T690 binding, close the file in finally and return the stale result without awaiting sameListing. The queue releases the slot while the existing refresh settles and retries only a still-visible request. Never force a new listing to retry.
- 2026-12-23T08:17Z Reviewed local commit 4cc790eef and the six new cases. The queue retries a stale result once after a refresh when the exact row is still visible. It releases the decoder slot while waiting and yields to other listings. No retry on denied access.
  - The signal from the reader was simulated. Keep the current row lookup. Checking 24 late rows among 20,000 took a median 0.123 ms without disk access.
- 2026-12-23T08:35Z Kit T690 now has a concrete file interface on 92e649429. Stage the shared reader with those types and the real thumbnail queue in isolation. Use generated inputs, keep the decoder simulated and leave the live design unchanged.
  - Check cancellation and replacement as the folder listing changes. Quick Look should be able to use the same source without waiting for a thumbnail slot.
- 2026-12-23T08:36Z Isolated checkout based on 4cc790eef. The candidate at 92e649429 names its five bigint fields FileFacts. It returns an OpenFile with fd and close. Wiring the typed operation by injection so the tests can use disposable regular files without Kit’s native module.
- 2026-12-23T08:40Z Reviewed the isolated change for a directory rename that reaches disk before Files receives the watch event. The reader now returns a stale result when the same directory has changed. In the generated case the queue discards the old picture, waits for the actual refresh and retries the same visible row once.
  - The trial uses Kit’s proposed types with stand-ins for opening and decoding. It does not establish live integration.
- 2026-12-23T08:40Z Isolated handle trial on the T690 types. The focused type check and all 46 local checks passed, including 12 new reader cases, 15 queue and 19 folder-cache checks. The new cases use generated files and real folder reads and refresh notifications. The watch timing, T690 open operation and T681 decoder are stand-ins.
  - A late event exposed a gap. A rename on disk before the event changes the directory timestamps. Treating it as unavailable failed the new case. Returning staleListing for the same directory left the ordinary icon until the event arrived. The same visible row then retried once, with no forced folder read. A different directory identity still refuses the request.
  - Each acquired handle closed once. The foreground caller opened a separate handle while the thumbnail slot was occupied. Covered replacement, an in-place write, canceled opening, decoder failure, lost access and closing during revalidation. No live design edits, native build or workflow.
- 2026-12-23T08:43Z Exercised the actual folder-cache notifications with three disposable folders and ten changes, controlling event names and timing. No staged patch changes. Named JPEG replacement, an in-place JPEG write and an unnamed event each refreshed the image row once. An unrelated text rename notified once but kept its image row. The same name in another folder had a different row identity.
  - Gap for Quick Look. A named PDF replacement and in-place write produced no notification. An unnamed event in a mixed folder refreshed the image alone. In a PDF-only folder it gave no notification. The cache invalidates image rows only. For PDF support also invalidate previewable document rows without adding them to the thumbnail queue. No implementation change pending review.
  - A completely missed event gave no refresh for either type. The next ordinary warm read kept the cached entries. The ten cases made no per-entry stat or lstat calls, with three initial listings and eight delivered-event listings. Real watch delivery and undetected changes on shares remain unknown.
- 2026-12-23T08:44Z Approved a separate nonvisual trial for PDF row invalidation. First reproduce the missing notification at 4cc790eef. Limit the change to the folder cache. The image icon and thumbnail decoder lists must stay unchanged.
- 2026-12-23T08:45Z Both new notification cases failed on 4cc790eef. A named PDF replacement in a PDF-only or mixed folder gave zero notifications. The separate staged change refreshes PDF row identities on named or ambiguous events and does not alter image icons or thumbnail scheduling.
  - The focused type check and all 37 folder and queue checks passed. A burst of duplicate events produced one notification. Unnamed events refreshed PDFs and pictures, leaving unrelated items, folders and links intact. No per-entry stat or lstat calls or PDF thumbnail requests.
  - The case and byte checks use exact synthetic keys including a collision with a literal display name. No Linux file with an undecodable name was opened. A completely missed event is still undetectable. This does not decide PDF rendering.
- 2026-12-23T08:45Z Reviewed the PDF row change and local results. Both new cache cases failed before the change. All 37 checks passed afterwards, with zero skips. The staged change refreshes a PDF row after a named or unnamed event and leaves icon choice and image thumbnail requests alone. It adds no per-file metadata reads.
  - Keep the change local pending integration with the shared reader. This covers cache behavior with controlled events. Rendering PDFs remains a separate question.
- 2026-12-23T08:47Z Signed 9b77cc44b locally on kit/t524-pdf-rows after typechecking. Its four paths match the reviewed PDF row patch. The owner preview and T690 reader trial remain separate. No push or workflow.
  - Checking the two changes with T635 in a separate checkout.
- 2026-12-23T08:48Z Confirmed the signature is present on local 9b77cc44b. Its four paths and stable patch ID match the reviewed diff. The T635 branch already records directory identity. The integration check should keep one identity per folder for both the mutation and preview checks.
- 2026-12-23T08:49Z Combined the nonvisual PDF row, thumbnail queue and shared reader changes on T635 at 3f9f9dc01 in an isolated checkout. Kept T635’s directory identity, rename argument and invalidation method. The optional file opener is argument three.
  - Focused typechecking against Kit 92e649429 and whitespace passed. On macOS 50 checks passed, none failed. Nine Linux-only checks were skipped, comprising three creation, three injected rename and three native rename cases.
  - A separate check showed a parent event renewed only the image and PDF rows. Replacing the entire folder with equal names renewed every row. The old PDF failed revalidation before and after the event and the replacement passed.
  - The reader used a stand-in opener and decoder. The combined diff is staged only. No native module, live preview changes or workflow.
- 2026-12-23T08:50Z Local arm64 Linux passed all 56 non-native checks in 6.64 seconds on the combined checkout, including the six Linux-only creation and injected rename checks from T635. Zero failures. The three actual Kit rename cases were skipped for Kit’s run.
  - Used the shared lock, existing Node 24.22.3 and a private Linux tmpfs under build. The staged patch is unchanged.
- 2026-12-23T08:50Z Reviewed the combined cache and source checks on 3f9f9dc01. One directory identity now covers the preview and rename paths in staging. Linux arm64 passed all 56 non-native cases, including the six Linux-only creation and injected rename cases. Three cases require the native Kit module and were skipped.
  - The separate folder replacement check rejected the old PDF before and after watch delivery. The Kit workflow covers T635 on its own. The combined local trial still uses stand-ins for opening and decoding.
- 2026-12-23T09:10Z Checking T650’s one-shot Quick Look opener separately from thumbnail retries. Using generated files, the combined T635 reader and Kit T102 at fe73340d3 to trace late events, replacement and dismissal.
- 2026-12-23T09:11Z Reproduced the unreadable result in all three one-shot opens. The selected image was unchanged. An unrelated rename preceded the notification, a listing finished during open, or an in-flight refresh kept the same snapshot.
  - Trying one retry within the original open. No new folder scan or change to Kit.
- 2026-12-23T09:15Z A one-shot wait passed the 12 initial cases but cost two seconds on a missed watch event. The revised Quick Look trial does not wait or rescan. It compares the selected file once more only when opening across a refresh or changed parent timestamp. Thumbnail revalidation remains strict.
  - Local arm64 Linux passed 74 non-native cases, including 18 for Quick Look. Three native rename cases were skipped. The trial used Kit T102’s controller from fe73340d3 with stand-ins for React and Kit’s file opener. The PDF case tests identity only.
  - In 101 warm requests per case on private tmpfs the median and 95th percentile to handoff were 0.073 and 0.168 ms normally, 0.370 and 1.037 ms during a pending refresh, and 0.391 and 0.515 ms with the rename event absent. This excludes decode and drawing.
  - An unseen replacement before the first open is indistinguishable from the current source. There are no file facts at listing time. The first pinned open gives the baseline. A later named notification supplies a fresh id.
- 2026-12-23T09:18Z The first opener stand-in used the fixture root directly. A focused Linux rerun now opens through the supplied directory descriptor and changes the parent or file between opens. It has waited about two minutes for the shared test lock.
  - The same patch typechecks against Kit’s signal-taking QuickLookItem.open at 880076193.
- 2026-12-23T09:20Z The focused arm64 Linux rerun started after just over three minutes waiting. All 10 cases passed in 487 ms. The stand-in opened each entry through the supplied parent descriptor.
  - Without watch delivery, replacing the parent between opens stopped the second file open. Replacing the file under the same name closed both handles and returned no picture. A replacement before the first open remains indistinguishable until an event supplies a new id.
  - The reviewed patch is byte-identical. This exercised generated inputs with the injected opener. Native Kit opening and actual decoding remain separate.
- 2026-12-23T09:42Z T635 landed at 2eda27a39. Its folder cache and related test and name files match the input to the isolated reader trial. The six-file nonvisual patch passes an apply check on that main revision. It remains separate and no UI is enabled.
- 2026-12-23T09:49Z Confirmed Kit T642 on main at 4715f1182. The picture, visible row callback and decoded image interfaces fit the existing sample. The table change from the candidate affects the optional outline. The registered sample keeps its plain edges pending feedback.
- 2026-12-23T09:49Z Kit’s table picture support landed on main at 4715f1182. T642 now has the side-by-side comparison for the edge choice. Keep that choice in Kit and the size review in Files.
  - The picture callback must only look up existing images. The visible rows drive the queue. Use the fallback icon if the decoded pixels are rejected.
- 2026-12-23T09:50Z Trying the landed decodedImage implementation and the existing pixel binding with generated RGBA only. Checking row replacement, refusal, scrolling and release behavior without rendering.
- 2026-12-23T09:52Z In isolation, the staged reader and queue handed generated RGBA to decodedImage from 4715f1182. Used the existing T642 sample module. Its pixel binding and core pixel source match that landing. All 18 nonvisual checks and focused typechecking passed.
  - The trial calls decodedImage only after source revalidation. An aborted, late or changed source made no copy. A replacement got a fresh object. Short data, fractional size, and dimensions over 8192 or 128 MiB left the picture undefined for the normal icon.
- 2026-12-23T09:52Z Simulated 400 scroll steps of 24 rows, making 9,600 pictures at 32 × 32 pixels through the native binding. Dropped references left 24 objects after forced collection, then zero after close. The largest sample at 40-step intervals was 2,088 still reachable through weak references before collection. No leak was evident.
  - Releasing a shared image turns it into an empty reference for another consumer. Prefer dropping thumbnail references. This is a queue measurement with a stand-in file source, no renderer or native memory census.
  - The actual picture callback body over 100,000 rows returned 24 ready pictures. Across 31 measured passes it started no open, check, copy, close or update. Median 0.76 ms, 95th percentile 2.39 ms. This excludes the surrounding table work.
- 2026-12-23T09:52Z Reviewed the pixel handoff and the 18 passing cases. Dropping a table reference must leave an image usable by Quick Look. Do not release a shared thumbnail on scroll.
  - The 400-page trial used generated data and the actual pixel binding. After forced collection only the final 24 objects remained, then none after close. These counts do not measure the renderer’s memory or the peak before collection.
- 2026-12-23T09:52Z Kit T102 at f2f2b5fe9 accepts a queued DecodedImage as the item thumbnail. A generated item held the same image id after scrolling and after queue close. Collection left 24 visible thumbnails plus that one, then just that one after close, then zero when the item was dropped.
  - The caller must retain the selected item’s thumbnail while it is needed. Releasing on row removal would invalidate it. No panel or table was drawn.
- 2026-12-23T10:09Z Kit proposed a maximum of two picture requests in Preview. Asked whether that also covers Files. If so, test the existing one-slot thumbnail queue with the remaining slot reserved for Quick Look.
- 2026-12-23T10:09Z Kit clarified in #4816 that Preview and Files have separate budgets. Keep Files’ two background slots across all listings. Quick Look remains independent. Always mark thumbnail work as background.
- 2026-12-23T10:24Z During the list integration, use the exact file key for icon classification. T718 found a label ending in a collision marker can hide the suffix. Retain the existing icon types and check a literal label beside its byte-name counterpart.
- 2026-12-23T11:14Z The owner chose to keep thumbnails in the Files cache across sign-outs, excluded from file history and backups (T682). T758 will measure a 32 MiB trial including overhead and check that an old result is discarded when access or the source changes. T756 and T757 cover platform support.
- 2026-12-23T11:32Z Updated only canvas panning for T674 on the registered worktree. Typecheck passed at local 81ba6ae47. The image sample is unchanged.
- 2026-12-23T11:42Z T758 kept both lookalike Linux names separate through restart. Against simulated 5 ms decodes, the 60-image warm median fell from 382 to 193 ms. With zero delay, uncached was 125 ms versus 183 ms warm. The first thumbnail was slower with the cache. A batch of 16 writes stalled for up to 190 ms. Keep storage work off the foreground thread.
  - The 30 MiB database trial used up to 31,973,376 allocated bytes. A larger file went over the 32 MiB test allowance. Keep the budget open until real helper measurements. T768 asks Kit for pixels from a single decode. The OS exclusions in T756 and app directories in T757 remain prerequisites for live storage.
- 2026-12-23T11:53Z The owner on 2026-12-23, on the 16 pt size in the Files list, “Yes, still useful.”
  - Keep the current icon slot and the original row height. The edge choice remains with Kit T642. Proceed with connecting visible rows in Files independently of that choice.
- 2026-12-23T11:54Z Preparing the Files table connection in isolation with T767 and the proposed T762 display scale hook. The live session shares its folder cache with the listing, so the table can use the same source and exact entries. Keeping the existing row height, icon fallback and Kit edge behavior. No change to the registered preview or visual verification.
- 2026-12-23T11:55Z Pausing staging before changes to the Files table to prepare the columns design for T775 and T776. T767 and the registered thumbnail sample remain separate.
- 2026-12-23T12:02Z Resuming the independent browser table patch with the new controller from T767. Mac checks and worktree creation are paused while memory pressure is high. Staging source only in the existing build folder.
- 2026-12-23T12:04Z Prepared an isolated five-file patch on T767. The current Files table reports visible keys to the queue. Its first column looks up ready pictures only, using the ordinary icon when missing. The 16 pt slot requests whole pixels rounded up at T762’s display scale. The canvas reader is inert and the active design branches are untouched.
  - Replacing the whole React package with T762 initially obscured other Kit candidate APIs. Applying only its scale change on the combined candidate preserved the other APIs. Focused typechecking passed in the shared Mac slot. No live reader launch, visual checks, disk cache or edge choice.
- 2026-12-23T12:16Z Reviewed the proposed browser connection to T767. The current design uses 16 pt list thumbnails and the focused selection accent. T642 compares icon and picture sizes and how the outline fits the image.
  - In T775 the large icons need a fresh visible row report when switching from the list. Retire the previous keys before any new background reads.
- 2026-12-23T12:16Z blocked: Waiting on the T642 edge and size comparison and T767 integration. T775 already shows sample thumbnails in the three views.
- 2026-12-23T12:44Z T711 landed in 5d5dad814, with a bounded in-memory queue and the common picture reader. This does not enable the table preview. T767 and the appearance round continue separately.
- 2026-12-23T13:20Z blocked: T767 is on main at d472bfa40. The shared picture source is available. The icon, thumbnail and selection edge still await T642 for the visible table.
- 2026-12-23T13:40Z T675 is now in the TEST and dev image definitions on main. Continue using the shared Kit picture reader. The TEST and dev results cannot establish availability in a product image.
- 2026-12-23T14:14Z OS confirmed T756 part 1 in 4a40ef4fd. The separate cache and temporary folders are available to Flatpaks. Files ships in the image, so keep its real thumbnails in memory until part 2 and Kit T757. A temporary file for atomic replacement must be beside its destination.
- 2026-12-23T14:27Z T854 checked the small image sample. Keep the compact row and readable fallback. Check the very thin panorama and selection edge with real images when T642 supplies the control.
- 2026-12-23T17:25Z T934 measured 60 thumbnails of a generated 12 MP JPEG with the actual decoder. With T768 the first visit took 1.4 to 2.5 seconds and a repeat in a fresh process took 46 to 74 ms. Temporary storage and simulated native bindings limit these figures.
  - The 2× grid used 36 times the pixels per row of the 2× list. T938 will compare retention options. No persistent cache enabled.
- 2026-12-23T20:47Z T1030 tested 2,000 entries with 20 on screen and a separate Quick Look selection. Three natural runs accepted 36,420 thumbnails and 192 foreground images. Live pixel samples peaked at 21.584 MiB before drawing.
  - Leave a published thumbnail available to Quick Look after its row scrolls away. The controlled trial measured native image handles with generated pixels. Integrated renderer and GPU retention are still unknown.
- 2026-12-24T08:21Z The app folder mapping in T756 and T757 has landed. T1336 checks the two launch environments against it with generated accounts. T939 still controls retention. Real thumbnail storage remains in memory.
- 2026-12-24T08:28Z In T1336 I replayed 32 generated visits using Kit’s current folder mapping. The trial used each app’s cache alone, stayed in memory if it could not use that cache and discarded a hit after a concurrent replacement. T939 still covers retention and size. No persistent writes in the app.
- 2026-12-24T12:01Z In T1425 the arm64 image read a generated JPEG and PNG as thumbnails while Quick Look held the original picture. At 2× the two grid images arrived in 10 to 16 ms and the rapid return to List in 7.5 to 8.4 ms. The selected column picture used inferred bounds. The window and persistent cache are separate.
- 2026-12-24T12:18Z I checked T1433 across all 132 processes. The 32 MiB trial included the index. Both approaches retained 31 column pictures after rereading both lists. The priority matters when returning straight to Columns or Large Icons. See T939 and spec 16.
- 2026-12-26T11:53Z Kit's part (T642) is on main at da943d46f, so the icon, the thumbnail and the selection's edge no longer wait.
  - The interfaces are those of 4715f1182: picture on the column, onRowsInView on the table, decodedImage. The picture's corner and thin line, and the accent selection while the table has the focus, come by themselves.
- 2026-12-26T14:19Z started: Kit T642 and T767 are on main. Connect the existing queue to the visible rows at 16 points and check replacement, fallback and invalidation.
- 2026-12-26T14:20Z unblocked: The table can display the thumbnail beside each visible name. Preserve the original comparison while integrating on the current Kit version.
- 2026-12-26T14:24Z started: Reviewing the real Files listing, visible row updates and display scale on current main. The earlier preview stays separate.
- 2026-12-26T14:26Z The table already reports visible keys and Kit supplies the display scale and image outline. The browser adapter exposes get, subscribe and preload only. Forward the existing thumbnail method from the same folder cache and share the visible-row queue with the other readers.
  - Use 16 points rounded up at the display scale. Keep the approved Kit row default, original file icon and in-memory queue with two shared slots.
- 2026-12-26T14:29Z The browser List now calls the shared per-view thumbnail hook. A single bound readThumbnail method gives it the listing’s cache. The canvas with only made-up rows has no cache and starts no reads. The first run passed strict types and 39 table, picture and shared reader checks, with eight platform skips. Adding a controlled browser trial for replacement, resize and retirement.
- 2026-12-26T14:31Z The controlled browser trial used actual Files rows, a SQLite window and generated files. Before Kit reported a visible range the listing already held the 24 pt rows and file icons with zero thumbnail opens. At 1×, 1.51× and 2× it asked for 16, 25 and 32 pixels respectively.
  - Replacing a file, visiting another folder with the same name, scrolling it away and unmounting each retired the old picture. Two held reads blocked a third start until a slot returned. The trial used a controlled decoder. Running the related Files suites.
- 2026-12-26T14:32Z checked: A visible image gets a thumbnail without delaying the first listing. An unavailable preview keeps the ordinary file icon.
- 2026-12-26T14:32Z checked: Refresh replaced files, discard results from the previous location and bound background work and cache size.
- 2026-12-26T14:32Z Strict Files types passed. Across ten targeted Mac suites 247 cases passed, 45 platform cases skipped, none failed. The range test enters through startFiles. The generated browser case uses the real folder cache with a controlled watch, file opener and decoder. Scrolling retired the published row without releasing a picture still held elsewhere. Unpublished late pictures were released exactly once.
  - Only the current visible requests and two shared background reads are retained by the listing queue. Collection of published native pixels and end-to-end latency with the Linux helper remain separate from this headless check.
- 2026-12-26T14:33Z Signed and verified local fd9b59acb on kit/t524-visible from f5d5c31fe. The previous preview and local edits are intact. The current launcher gained one cache method only. Sent the focused replay and patch for review. No push or workflow. Coordinator review and both Linux architectures remain.
- 2026-12-26T14:39Z Reviewed fd9b59acb against Kit T642, 24 point rows and the transfer and navigation changes. The table reuses the existing image queue. T658 will update the website sample separately.
  - Combining the controller checks in an isolated checkout. Its initial export omitted the theme needed by the component compiler. Repeating with Kit’s design files included.
- 2026-12-26T14:42Z Combined the List thumbnails, Back and Forward selection, and saved transfer progress with the window placement changes. Strict Files types passed. Across 16 suites on macOS, 409 checks passed, 90 skipped and none failed.
  - This used a controlled decoder. Linux checks and a measurement with the real thumbnail reader remain open.
- 2026-12-26T15:11Z Signed d80d6c263 on kit/t1682-apps, based on 022b60835. The 15 Files paths match the staged tree. Hosted arm64 trial 51966114572 is checking compilation, unit suites, Files windows and responsiveness. Check by 15:29 UTC.
- 2026-12-26T15:20Z T1703 replay passed against the real image helper at 1× and 2×. The first correct thumbnail arrived in 80–83 ms from mount, after the listing at 46–53 ms. The 28 images matched across the two runs and both closed with no helper or matching descriptor left.
  - This used generated files, supplied visible rows and no display. Verify the installed window separately.
- 2026-12-26T15:20Z Hosted arm64 trial 51966114572 on d80d6c263 passed after 48 seconds of preparation and 451 seconds of checks. Clippy, types, Rust suites, 923 app checks including all 11 additions, 65 Files window checks and answering.two passed. Two app cases skipped with the helper present.
  - Each of the three racing opens showed all 22 right rows immediately. Whole run 51967195718 started on that commit for arm64 and x86_64. Check both by 16:15 UTC.
- 2026-12-26T15:30Z Applied the 15 Files paths to Kit 4d1679ffb in a separate checkout and checked their contents against d80d6c263. Strict types and 596 Files cases passed locally, including all 11 new checks. Another 96 skipped. Run 51967195718 checks the earlier Kit base on Linux.
- 2026-12-26T15:47Z At d80d6c263 run 51967195718 passed all 65 Files window checks and answering.two on arm64. All three racing opens showed the correct 22 rows. A Kit menu case missed the second click of five after Enter. It stopped the x86_64 app jobs before they started.
  - Reported the separate menu failure to Kit and restarted failed jobs at 15:44 UTC. Check the arm64 result by 16:07 UTC and both architectures by 16:39 UTC.
- 2026-12-26T16:23Z At d80d6c263 the x86_64 unit job passed all 923 app checks including 692 for Files. The two cases needing an absent decoder skipped. All 1,195 snapshots passed, then the log upload timed out.
  - Full run 51974696766 at 51b1cafe4 on kit/t1720-joint covers Kit build 29 with T1682, T524, T1052, T1710 and T1720. Check arm64 by 16:56 UTC and x86_64 by 17:18 UTC.
- 2026-12-26T16:27Z At d80d6c263 the final x86_64 result matched arm64. All 65 Files window cases and answering.two passed. Each of three racing opens showed all 22 intended rows with no stale or empty frame. The only failed job was the x86_64 picture log upload. GitHub reported success for 51967195718 overall.
  - The ordinary installed window with the new thumbnail controller still needs a separate check.
- 2026-12-26T16:45Z The combined arm64 unit job 160698979367 passed the Files cases including thumbnail delivery. One Files case for a missing decoder skipped because the helper is present. The 71 Files window cases passed in 160698979448. The x86_64 run and installed check remain separate.
- 2026-12-26T17:08Z The x86_64 Files results on 51b1cafe4 match arm64. I read the 700 passing unit cases and one missing-helper skip in 160707890235 and all 71 window cases in 160707890337. Kit fixed the debug warning separately. The last two x86_64 jobs are still running.
- 2026-12-26T17:09Z Run 51974696766 also missed a click after Return in the separate Kit menu test on x86_64. Both architectures are checking the same Files sources on the repaired Kit in 51980320205 at a3b50701b. Check by 17:44 UTC.
- 2026-12-26T17:28Z I read both unit logs for a3b50701b in run 51980320205. Each architecture passed 700 Files cases, including all 32 targeted checks. One missing-helper case skipped on each because the helper was installed. Both picture jobs passed 1,331 checks. The window results are pending.
- 2026-12-26T17:35Z Merged a3b50701b into main in 657851192. The Apps trees match. Run 51980320205 succeeded. The same 71 Files window cases passed on both architectures. All three racing opens on each showed the correct 22 rows. The separate Kit menu retry passed on both.
- 2026-12-26T17:35Z done

## Result

On main in 657851192. Visible List images use the 16 point icon slot. Files shows the listing first and keeps a file icon if decoding fails. The current cache is in memory. T1735 covers reuse after sign-out and T1736 checks the installed window.
