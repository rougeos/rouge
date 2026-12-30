---
id: T978
title: Notes — Protect a rejected draft before the next render
status: done
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-30T23:24Z
parent: T496
---

## Goal

Prepare the nonvisual part of ordinary Close and Quit protection on the Notes work branch. Use the existing Kit unfinished work contract. Report a rejected edit immediately, before any React commit. Keep text, names and error details out of the public summary.

T977 is separate. Add no new storage, closing action, visual change or registration in a running preview. Let the later question design supply the interaction.

## Done when

- [x] Check a same-turn Quit, cancellation, failed recovery, two readers and a successful final Retry against the real controller with a controlled host. Use only a localized count. A clean editor does not register anything.
- [x] Keep the pending decision current and avoid repeated prompts. Closing a clean reader must not clear a different draft. Recheck the original Notes cases, including double recovery and dead handlers.
- [x] Review the controller and keep window integration with T496. Verify both targets and the landing after design review.

## Log

- 2026-12-23T18:56Z started
- 2026-12-23T18:56Z The T970 base predates Kit setUnfinishedWork. Planning an optional process-level callback compatible with today’s Kit function, exercised under a controlled host with the current Kit source in scratch. No handler or unanswered Quit will be installed by the preview or app.
- 2026-12-23T18:58Z The optional tracker passed all 15 controller checks on the original branch with a controlled host. Strict Notes types passed. Ran on macOS and through the shared Linux arm64 lock. Added a missed-notification case. An old work callback can repeat a failed clear without re-opening a question or changing the save.
  - Replaying against the actual Kit JS module from 9c2c9a3b8 separately. The pinned Notes base has no T858 export.
- 2026-12-23T18:59Z Strict types and nine controlled reopens also passed with the actual Kit TypeScript at 9c2c9a3b8. The branch predates T858 c72c5580c. The opt-in tracker accepts the existing host function and a required question setter. The app and canvas supply neither.
  - Close before commit and repeated Quit reused one decision until cancellation. The public count went 1, 2, 1, clear. Successful recovery sent no quit or window command. The later caller must keep a dirty editor mounted until resolved. System end and test child exit retained only already saved text.
  - Unsigned two-file patch 0fdedf324fc105df4782ab425ce76e9b57b2ad684f97642f748cb9b8c56e9882 sent for review. No edits to UI, schema, preview or Kit.
- 2026-12-23T18:59Z checked: Check a same-turn Quit, cancellation, failed recovery, two readers and a successful final Retry against the real controller with a controlled host. Use only a localized count. A clean editor does not register anything.
- 2026-12-23T18:59Z checked: Keep the pending decision current and avoid repeated prompts. Closing a clean reader must not clear a different draft. Recheck the original Notes cases, including double recovery and dead handlers.
- 2026-12-23T18:59Z blocked: Waiting for Apps review. Window integration, both-target verification and landing follow T496 design review.
- 2026-12-23T18:59Z Signed a071969910428671bc5d5c8908e8f9a8c2d54474 locally on kit/t978-notes-quit after Apps review. Confirmed the signature header, parent 6dd77e8ca and exact committed patch 0fdedf324fc105df4782ab425ce76e9b57b2ad684f97642f748cb9b8c56e9882. No push.
  - T496 must use one stable reporter, keep a dirty editor mounted, handle a missed registration and separately protect Close for a window that is not the last. The app and preview still have no active gate. Forced exit remains outside this protection.
- 2026-12-23T18:59Z blocked: Waiting for T496 design and window integration before verification on both Linux targets and landing.
- 2026-12-24T03:32Z T1202 checked a real capacity failure. The reporter received only the count on all nine failed updates. The latest edits survived, a stale Retry did nothing and one current Retry per draft saved it. Keep one stable reporter on the live window and preserve the editor while recovery is possible.
- 2026-12-24T05:28Z I reproduced T1248 in 26 cases. A registered draft can still be lost when a non-final Window unmounts its own editor. Keep the editor above the Window and remember the rejected token before notifying Kit.
  - Replace only the affected Window on Close and report the same token again. This retried one failed notification. A pending or accepted terminal Quit and a forced end need separate treatment.
- 2026-12-24T05:33Z In T1251 a Quit accepted by a separate thread during a delayed save could beat the draft registration. A false response means Quit was already accepted. A thrown exception leaves the status unknown.
  - The trial guarded the write first, at two extra host requests per saved edit. Check native costs before adopting that approach. Kit’s Linux work line can start a thread on each transition from idle.
- 2026-12-24T05:37Z With the native module in T1253, each of 96 spaced edits started a work thread outside the sandbox. The sandbox marker started none. Do not defer protection until after a failed edit to avoid this. Keep the shutdown decision synchronous and check the Linux reporting cost separately.
- 2026-12-24T05:40Z Kit T1257 is addressing the cost of each short save separately. Kit confirms that registration before each save can still protect the local Quit decision immediately.
- 2026-12-24T05:50Z Reviewed T1259 at 0749df4fa. Wire a stable reporter above each Window to the process-wide tracker. Forward saving, retained and clear and return the decision before every write. A refused registration must leave any previously rejected draft intact.
  - No registration is active in the current app. Temporary notification failure, a non-final Close and forced exit are separate cases. T1248 checks mounting. T977 covers recovery.
- 2026-12-24T05:51Z Kit T1257 keeps local Quit protection immediate. Asked Kit to distinguish sign-out: its proposed Linux warning starts after 250 ms of continuous work. The session closing allowance is at most 200 ms and can end earlier.
  - A failed save can leave a draft well beyond the original write. Do not assume a sign-out warning or durable recovery in that interval.
- 2026-12-24T05:52Z Kit has shortened the proposed delay to 100 ms plus the time the login service takes. Local Quit remains immediate. The guide will state the interval before sign-out can see an active draft.
  - An end of session can still interrupt work before that warning or if reporting fails. Forced recovery remains with T977.
- 2026-12-24T06:31Z Kit’s proposal can also delay a second entry for nearly a second after the first one closes (T1280, T1282). OS confirmed that session shutdown still asks the process to stop. T1283 checks what survives a refused write at that point.
- 2026-12-24T06:38Z The T1283 private trial recovered after a released lock or a disk with space again. The original ID, revision, selection and content had to match. Do not invoke ordinary Retry when closing. That can create a new note on conflict and tries to register work after shutdown begins.
- 2026-12-24T06:54Z T1289 at 0fdad63da adds one conditional write on session end. Ordinary Quit and Close do not do this. The current sample and app still install no tracker.
  - Share a tracker above the windows, forward all states and the same editor reference, keep the reader mounted through any question and retire a deliberate discard immediately. Do not change the library on a reader with a rejected edit. The private test covered several readers with a fixed library each.
- 2026-12-24T13:40Z The later Notes candidate 2d1d37c0d includes the original text check on manual Retry and on edits to a rejected draft. T1476 confirmed the ordinary peer case and T1477 adds the same-key replacement guard. Carry this source into window integration.
- 2026-12-28T02:43Z Keep the private retry change from T1477 at 2d1d37c0d with this implementation. Check both the revision and original text before replacing a rejected edit. Review the actual Notes window with T496 and run both Linux checks before landing.
- 2026-12-30T11:23Z unblocked: The T496 design round is complete. Integrating the reviewed draft handling with the approved Notes editor.
- 2026-12-30T11:23Z started: Bring the T1477 guard and T978 closing checks to the single editor. Use a separate integration branch. T791 still needs to reach the current framework.
- 2026-12-30T11:25Z The preview stores editor strings only in sample notes. T1477 checks both former fields on a rejected edit. I will check the whole stored editor string, including checkbox marks and final lines, and keep existing libraries untouched.
- 2026-12-30T11:28Z The app and all eight examples now use one DocumentEditor. The application alone registers unfinished work before editing or saving a copy. A blocked Close or Quit brings the window back with the same Retry or Save a Copy control. Next I will check those actions with generated documents and competing edits.
- 2026-12-30T11:29Z Strict Notes types and 26 controller cases passed locally. Real write locks, same-revision checkbox replacements on Retry and later typing, failed copies, simultaneous readers, and an abrupt restart across two libraries all passed. Adding refusal and preview boundary checks.
- 2026-12-30T11:31Z All 30 checks passed, including two that render the actual Notes components with a controlled host. Search found an unselected checklist beyond the excerpt. A refused Close kept the same editor through typing and Retry. Older and unmarked libraries retained all their text.
- 2026-12-30T11:34Z Kit’s Close Window and Quit roles both went through the Notes command registry. The same draft stayed editable after each request. One Retry saved the latest checklist, then Close was allowed. The 31 checks include opening through the system’s private data folder and rejecting a shared folder.
- 2026-12-30T11:36Z Signed b0143c6194 on kit/t496-notes-integrate from 3a58d3cc2c. Only apps/notes changed. The embedded signature integrity check passed. No push.
  - All 32 local checks, scoped types, component structure and whitespace passed. Close and Quit used the actual command registry with controlled window actions.
  - The new format uses version 3, an application ID and the full document. The controller checks the original value on every edit, including checkbox-only changes. There is no automatic conversion.
  - The Apps coordinator will review the candidate with the current Kit database API and workspace lock, then check both Linux targets. A forced exit can still lose a rejected draft.
- 2026-12-30T11:40Z Reviewed b0143c6194. The write checks the library, selected note, revision and full original document. On a conflict Save a Copy inserts a new note. Close and Quit bring the single editor forward with its rejected draft and send only a count to the desktop.
  - The candidate uses the old database interface. On the shared branch handle the newer database and no space results before showing the editor. Check the real window on both targets.
- 2026-12-30T11:40Z blocked: Waiting for Kit’s tested T791 revision for desktop 82. Import the entire Notes package and update its database calls and workspace dependencies before the two Linux checks.
- 2026-12-30T12:02Z unblocked: The workspace lock and LiveDb sources match between main and Kit’s editor candidate a5f92db45c. Prepare the package changes independently. Native verification still needs Kit’s checked T791 revision.
- 2026-12-30T12:03Z Staged the twelve Notes files from b0143c6194 on kit/t496-package at editor candidate a5f92db45c. Its lockfile matches the Files integration branch. Using that branch’s existing Yarn cache because the main checkout has none. The public preview remains on the approved branch.
- 2026-12-30T12:03Z started: Checking the approved Notes package against the workspace and versioned LiveDb API on kit/t496-package.
- 2026-12-30T12:04Z Kit now copies any database below newestVersion before opening it. Notes must first refuse incompatible prototypes to avoid replacing an earlier backup.
  - The crash test leaves a write-ahead log. Reading it through the version guard needs Kit’s SQLite helper. Checking local coverage without building a native module.
- 2026-12-30T12:05Z Notes now uses workspace dependencies for Kit and its CLI, with React 19.3.1 beside the test renderer. Offline Yarn added just the Notes entry to the lock.
  - The immutable cache and lock passed with no warnings. The workspace check found all 47 packages and 55 manifests with exact versions.
- 2026-12-30T12:05Z All 32 checks passed before changing open, including the controlled Close and Quit test. Strict Notes types passed.
  - There is no migration from the prototypes. Setting shapeVersion to 0 avoids making a backup for a library Notes cannot upgrade. Unsupported formats still fail validation. SQLite may update journal bookkeeping.
- 2026-12-30T12:07Z The guard returned the version result as expected. The original crash test could not read the leftover log without Kit’s native module.
  - All 34 Notes checks passed with a rollback journal for that local crash. CI still requires the native module. The newer library and its backup stayed byte for byte. The noRoom result was simulated.
  - Kit passed 26 of 27 component checks. The refused-value rule in style-rules.test.mjs flags Kit’s DocumentEditor on a5f92db45c. Reported to Apps for T791.
- 2026-12-30T12:07Z Strict Notes types and direct checks of the seven source files passed for component structure, controllers and localized JSX.
  - A controlled startup check reached separate messages for newer libraries, backup refusal and other failures. None installed a database or registered draft handling.
- 2026-12-30T12:08Z Signed cd968c5901 on kit/t496-package at a5f92db45c. Signature integrity, whitespace, the 12 Notes files and root lock verified. No push.
  - The final 34 local tests passed, including controlled Close, Quit and Retry. Notes types, component checks, exact workspace versions and immutable offline Yarn passed again.
  - The shared editor style check remains with Kit. Native crash recovery, bounce, translations, both installed Linux targets and landing remain for integration.
- 2026-12-30T12:09Z The workspace now includes Notes, so the current arm64 workflow puts its tests in the job that starts before the native module exists. The crash test needs Kit’s SQLite extension to read a write-ahead log. Moving Notes to the same test group as Files on the integration branch, subject to Kit review.
- 2026-12-30T12:10Z Reviewed cd968c5901, then ran all 34 cases with native write-ahead logging in 1.49 s. The SQLite extension came from macOS run 52698076433. I checked its module stamp against a98304b364 and compared the extension source byte for byte with the editor branch. This checks the database, not the editor renderer.
  - Signed 7d28a2974a on kit/t496-package for Kit review. The actual workflow selector now assigns all 38 packages once, with 32 before the build and six after it. Notes is in the latter six. The editor’s shared style check still fails.
- 2026-12-30T12:10Z blocked: Waiting for Kit’s tested editor and bounce changes in T791 and T2778 for desktop 82. Verify integrated Close, Quit and crash recovery on both Linux targets before landing.
- 2026-12-30T14:04Z unblocked: Prepare the Notes application opt-in and regression assertions against the T2778 interface. The final desktop 82 editor, integrated Close and Quit and both Linux targets remain separate checks.
- 2026-12-30T14:07Z started: Checking the Notes package at 7d28a2974a against the T2778 editor and List options. The approved layout and Retry bar stay in place.
- 2026-12-30T14:08Z The sidebar already passes shouldBounce to List. The editor on 7d28a2974a predates the new prop in 979c6ec5f9. I will check the app’s request separately from the Kit implementation.
- 2026-12-30T14:08Z The new regression check failed before the change. With the one-line note selected, DocumentEditor received no shouldBounce value. The same check covers a populated sidebar and search with no matches.
- 2026-12-30T14:09Z With shouldBounce on the editor, the focused check passed. All 34 Notes tests passed, including controlled Close, Quit and Retry and the two-library crash test.
  - The SQLite extension came from run 52763919540. I checked the module hash and matched the extension source to the package. All seven source files passed the structure and text checks.
  - The package’s older Kit types report only the missing editor prop. Checking those types with T2778 next.
- 2026-12-30T14:11Z The app window regression failed with the previous editor call and passed after enabling shouldBounce. The sidebar still requests it both with rows and with no matches.
  - Strict Notes types and all 34 tests also passed in an isolated copy using the editor and placeholder token from 979c6ec5f9 and List and EmptyContent from f0de9b5632.
  - The rendered editor, short list and empty results all received vertical bounce. This checks what the app sends. Native gestures and both Linux targets await desktop 82 and T791.
  - Two uncommitted Notes files on kit/t496-package at 7d28a2974a are ready for Apps review. Whitespace passed. No change to Retry, Kit or the preview.
- 2026-12-30T14:12Z blocked: Reviewed the app change and its failing and passing check. Kept the two-file patch separate from 7d28a2974a because that branch’s editor lacks the new option. Apply with the tested T791 editor for desktop 82, then check Close, Quit and crash recovery on both Linux targets.
- 2026-12-30T14:25Z T496 now has the arm64 gesture check for the Notes window with the shared editor and list changes. All six swipes returned to rest and preserved the note in 52768223959. Reuse that evidence for the requested scrolling behavior. The shipping editor and native Close and Quit checks remain open.
- 2026-12-30T15:29Z unblocked: Kit provided the tested arm64 editor head 208d2966ea for desktop 82. Check Notes with that editor and the SQLite extension now. The editor half of T2778 still needs joining before applying Notes’ scroll option.
- 2026-12-30T15:29Z I compared DocumentEditor on 208d2966ea with the earlier T2778 branch. List has the option. The editor has the new secondary placeholder color and lacks shouldBounce. Asked Kit for its joined head. Preserve the current color and the approved app preview.
- 2026-12-30T15:29Z assigned: apps-t978-editor
- 2026-12-30T15:30Z started: Confirmed the staged package matches 7d28a2974a on Kit editor 208d2966ea. Checking this exact combination, without the pending editor scroll option.
- 2026-12-30T15:31Z Node 26.15.1 and the Notes type check passed. Used main’s packages with the earlier Notes worktree’s matching Yarn cache for the offline immutable install.
  - The SQLite test script references an expired local cache entry. Kit’s newer T791 module from 52770560518 is present. Verifying its hashes and the extension source before checking crash recovery.
- 2026-12-30T15:32Z All 34 Notes tests passed with no skips in 1.07 s, including reopening two libraries after an abrupt process exit. The seven sources passed component, controller and translation checks. The workflow selector assigns 32 packages before the native build and six after it, including Notes, with no overlap.
  - The cached T791 module was scoped to its own branch. I used the unscoped SQLite extension from run 52698076433 as in the earlier package trial. The module stamp, digest and SQLite source match. Only the cache location and module hash changed in the test command.
- 2026-12-30T15:33Z The editor’s parent key pairs the library and note IDs. Notes stores the full document string and compares the original value and revision before updating. A rejected edit keeps that editor mounted. Cancel and a stale Retry preserve the latest draft. A successful Retry saves it without quitting.
  - The Close and Quit tests exercise the command registry with a controlled host. The crash test reopens real SQLite data. Native Linux windows, both targets and the pending editor scroll option remain open.
- 2026-12-30T15:34Z assigned: apps-coordinator
- 2026-12-30T15:34Z Reviewed the 34 passes and library recovery on 208d2966ea. Kit has since joined T2778 at cebc2bee0d. The only editor difference from the approved scroll trial is the current secondary placeholder color. Apply the two Notes files and repeat with the verified SQLite extension.
- 2026-12-30T15:35Z T978 and T496 are on kit/t978-notes-82 as f35d9f033f on cebc2bee0d. With shouldBounce enabled the seven source checks, Notes types and 34 tests passed with no skips. The bundle is 343 KiB with no build warnings. The verified SQLite extension came from 52698076433. The native Linux check builds the matching editor separately.
- 2026-12-30T15:36Z blocked: Waiting for both native Notes runs in T496 to check rejected drafts, Close, Quit, Retry and reopening on f35d9f033f. Desktop 82 still needs its full workflow.
- 2026-12-30T15:37Z Kit approved the workflow selector and lock entry and confirmed the editor interface. Requested inclusion in the full desktop 82 run if both Linux window checks pass in time. Otherwise integrate after 82.
- 2026-12-30T15:42Z The arm64 window trial passed the rejected-save path. The native log records two held requests, one clean Close and a clean Quit in the next process. Crash recovery passed with the real SQLite extension. Waiting for the x86_64 trial.
- 2026-12-30T15:44Z Verified both reports and all twelve window trees from the Linux trials. Each processor registered separate held Close and Quit requests, preserved the disk row, saved on Retry and reopened it. Kit received f35d9f033f for desktop 82.
- 2026-12-30T15:44Z blocked: Waiting for the full desktop 82 checks and landing of f35d9f033f with T791. Installed Notes checks stay in T496.
- 2026-12-30T15:45Z Kit confirmed the editor behavior at cebc2bee0d on both processors. The focused checks passed in 52781226229 and 52781245570. The wider scrollbar suite still had a horizontal check failure and a snapshot error on both that code and the earlier base.
- 2026-12-30T18:53Z Kit confirmed Notes for desktop 82. I verified that the local build branch at dfc6c7a9b1 contains f35d9f033f, the Notes tree is unchanged and the workflow includes Notes in the native-module group. Full checks, landing and the installed trial are still ahead.
- 2026-12-30T18:54Z Read and accepted by the framework's coordinator; joined into the branch of the desktop's 82nd build (7748660cf8). Its early full runs on both processors go now: 52817658088, 52817662387.
- 2026-12-30T19:14Z unblocked: The early desktop 82 run found the placeholder icon in the Notes package. Kit corrected the joined branch at 681194aa22. Carry that icon into the Notes branch and compare the complete app trees.
- 2026-12-30T19:14Z started: Comparing the icon with the Notes master and the app package in desktop 82.
- 2026-12-30T19:14Z Reproduced the T224 failure on f35d9f033f. With the Notes icon from 681194aa22, all 19 service file checks passed. The generated desktop entry names Notes and its installed SVG matches the design file byte for byte. The entire Notes folder matches desktop 82 at b182646f91.
- 2026-12-30T19:14Z blocked: The Notes branch at 69b9835020 matches the complete app in desktop 82 at b182646f91. Waiting for the full checks and landing with T791. The installed launcher check stays in T496.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
- 2026-12-30T23:24Z unblocked: The complete Notes package on main at 3fe5ae3bbe matches 69b9835020. Only the application icon differs from the two Linux trials.
- 2026-12-30T23:24Z I rechecked arm64 run 52782384825 and x86_64 run 52782407762. Both passed 34 tests. Close and Quit held the draft while the saved text stayed at revision 6. Retry saved revision 7 exactly once. A fresh process reopened it.
  - The Notes source and editor match the tree tested by Kit 52847237999 and desktop 52846192263. Both passed. The clean install and launcher check stays in T496.
- 2026-12-30T23:24Z checked: Review the controller and keep window integration with T496. Verify both targets and the landing after design review.
- 2026-12-30T23:24Z done

## Result

Notes protects the rejected draft on Close and Quit. Retry and reopening passed on both processors. Verified the landing on main.
