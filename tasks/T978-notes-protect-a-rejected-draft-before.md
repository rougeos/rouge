---
id: T978
title: Notes — Protect a rejected draft before the next render
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-30T11:40Z
blocked: Waiting for Kit’s tested T791 revision for desktop 82. Import the entire Notes package and update its database calls and workspace dependencies before the two Linux checks.
parent: T496
---

## Goal

Prepare the nonvisual part of ordinary Close and Quit protection on the Notes work branch. Use the existing Kit unfinished work contract. Report a rejected edit immediately, before any React commit. Keep text, names and error details out of the public summary.

T977 is separate. Add no new storage, closing action, visual change or registration in a running preview. Let the later question design supply the interaction.

## Done when

- [x] Check a same-turn Quit, cancellation, failed recovery, two readers and a successful final Retry against the real controller with a controlled host. Use only a localized count. A clean editor does not register anything.
- [x] Keep the pending decision current and avoid repeated prompts. Closing a clean reader must not clear a different draft. Recheck the original Notes cases, including double recovery and dead handlers.
- [ ] Review the controller and keep window integration with T496. Verify both targets and the landing after design review.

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
