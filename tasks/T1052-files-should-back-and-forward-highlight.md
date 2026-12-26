---
id: T1052
title: Files — Should Back and Forward highlight a replacement?
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-26T17:35Z
parent: T117
---

## Goal

T1049 found that Back and Forward can highlight a completely different item at the old name, then remember it for the next launch. D517 covers reopening a saved window. Decide whether that rule also applies within a live browser window.

## Choice

You select Report.pdf, visit another folder and press Back. In the meantime a different item took its name. Should Files highlight it?

I recommend using the rule you chose for reopening a window. Keep the highlight after an edit in place. Clear it after a replacement or when Files cannot confirm the original. Some editors replace a document on save, so the highlight can disappear after a normal save.

Today even a folder named Report.pdf inherits the highlight. It can become the target of your next action. Nothing opens automatically.

In T1049 the check took about 16 ms for 12,000 selected items on a warm local disk. You could browse immediately while the highlights were pending.

1. Highlight only confirmed items, as when reopening Files.
2. Keep the highlight for the same name and kind, even after replacement.
3. Keep following the name alone on Back and Forward.

Lean: 1

## Answer

- 2026-12-26T10:15Z option 2: Keep the highlight for the same name and kind, even after replacement.

## Done when

- [x] Record what happens on returning to a folder after a replacement or an edit, including when an earlier selection could not be checked.
- [x] Keep unrelated navigation, search and sort available. Give the chosen behavior checks for large selections, a change of folder during a check and a later restart.

## Log

- 2026-12-23T21:14Z asked: You select Report.pdf, visit another folder and press Back. In the meantime a different item took its name. Should Files highlight it? I recommend using the rule you chose for reopening a window. Keep the highlight after an edit in place. Clear it after a replacement or when Files cannot confirm the original. Some editors replace a document on save, so the highlight can disappear after a normal save. Today even a folder named Report.pdf inherits the highlight. It can become the target of your next action. Nothing opens automatically. In T1049 the check took about 16 ms for 12,000 selected items on a warm local disk. You could browse immediately while the highlights were pending. (1: Highlight only confirmed items, as when reopening Files.; 2: Keep the highlight for the same name and kind, even after replacement.; 3: Keep following the name alone on Back and Forward.)
- 2026-12-26T10:15Z answered: option 2 (Keep the highlight for the same name and kind, even after replacement.)
- 2026-12-26T12:23Z D531 keeps the highlight within the window only if the exact name and kind still match. Reopening a saved window follows D517. Separate checks before acting still apply.
- 2026-12-26T12:23Z checked: Record what happens on returning to a folder after a replacement or an edit, including when an earlier selection could not be checked.
- 2026-12-26T14:02Z started: Tracing selected names through the current folder, Back and Forward, and saved-window reopening.
- 2026-12-26T14:09Z The current browser stores only names in history and filters highlights by name alone. I will compare the selected kinds against the complete listing with the shared exact-key index. A return can save a fresh visit, while a refresh must keep the earlier reopening evidence for retained names.
- 2026-12-26T14:15Z Controlled browser checks now prune changed kinds before a retained Open, keep same-kind replacements highlighted and preserve saved proof during partial pruning. A Back visit saves new evidence. A generated 12,003-name history case kept exact byte keys distinct, dropped missing and unknown kinds and allowed sort, search and navigation during a held read.
- 2026-12-26T14:18Z A warm Back can choose an item immediately before a newer listing reaches the first render. A generated mid-turn file-to-directory change reproduced the wrong highlight. Carrying the matched kinds through that render fixes the case.
  - The mounted Files Open command stays disabled after a selected directory becomes a file and then a directory again. A fresh selection enables it. All three focused cases pass. Holding further broad checks while Mac load is high.
- 2026-12-26T14:20Z checked: Keep unrelated navigation, search and sort available. Give the chosen behavior checks for large selections, a change of folder during a check and a later restart.
- 2026-12-26T14:20Z Signed the Files-only change 29f11782e. The final navigation and Open command cases passed 33 checks on macOS with three Linux skips. Strict types, controller structure and whitespace checks passed. The earlier wider run passed 268 with 27 skips.
  - The five-file patch applies to T1490 without a schema change. Reopening used real SQLite rows and generated opaque identities. Live Linux identities and the combined build remain for review.
- 2026-12-26T14:22Z Review of 29f11782e found a second write in the delayed Back and Forward case. Test refusal of that optional highlight after the path is saved. Preserve the open folder and leave its selection empty if the write fails.
- 2026-12-26T14:28Z Following up on a cold Back that writes its surviving highlights only after the path is already saved. Checking whether a refusal of that second write can interrupt the browser.
- 2026-12-26T14:29Z A generated SQLite trigger refused only the delayed selection write after Back had already saved its path. On 29f11782e the error reached FilesRoot. With a local guard, the same refusal leaves the browser on the saved path with no highlight, makes one attempt, and Forward still works after a second refresh. No user action error handling changed.
- 2026-12-26T14:29Z Signed the delayed highlight safeguard separately as 033b950f3. The focused navigation and Open checks passed 34 cases, with three platform skips. Strict Files types and both controller structure checks passed.
- 2026-12-26T14:39Z The refused write reproduced on 29f11782e. I reviewed 033b950f3, which limits the guard to that optional write. The previous folder change remains committed and a later refresh does not attempt that write again.
- 2026-12-26T14:42Z Combined the List thumbnails, Back and Forward selection, and saved transfer progress with the window placement changes. Strict Files types passed. Across 16 suites on macOS, 409 checks passed, 90 skipped and none failed.
  - This used a controlled decoder. Linux checks and a measurement with the real thumbnail reader remain open.
- 2026-12-26T15:11Z Signed d80d6c263 on kit/t1682-apps, based on 022b60835. The 15 Files paths match the staged tree. Hosted arm64 trial 51966114572 is checking compilation, unit suites, Files windows and responsiveness. Check by 15:29 UTC.
- 2026-12-26T15:20Z Hosted arm64 trial 51966114572 on d80d6c263 passed after 48 seconds of preparation and 451 seconds of checks. Clippy, types, Rust suites, 923 app checks including all 11 additions, 65 Files window checks and answering.two passed. Two app cases skipped with the helper present.
  - Each of the three racing opens showed all 22 right rows immediately. Whole run 51967195718 started on that commit for arm64 and x86_64. Check both by 16:15 UTC.
- 2026-12-26T15:30Z Applied the 15 Files paths to Kit 4d1679ffb in a separate checkout and checked their contents against d80d6c263. Strict types and 596 Files cases passed locally, including all 11 new checks. Another 96 skipped. Run 51967195718 checks the earlier Kit base on Linux.
- 2026-12-26T15:47Z At d80d6c263 run 51967195718 passed all 65 Files window checks and answering.two on arm64. All three racing opens showed the correct 22 rows. A Kit menu case missed the second click of five after Enter. It stopped the x86_64 app jobs before they started.
  - Reported the separate menu failure to Kit and restarted failed jobs at 15:44 UTC. Check the arm64 result by 16:07 UTC and both architectures by 16:39 UTC.
- 2026-12-26T16:12Z Investigating an intermittent early Back assertion in the mounted navigation suite. A controlled refresh on the Show integration returned Home before its selected Work folder was current. Repeating on d80d6c263 in isolation and inspecting adjacent history assertions.
- 2026-12-26T16:13Z In a repeat on the T1710 branch, one sidebar test read the selection immediately after Back while the current listing was absent. Holding that read reproduced an empty selection followed by the correct Work row when the listing arrived. Check the assertion against a fresh listing and keep the selection requirement.
- 2026-12-26T16:13Z Found six unguarded browser selection checks on return. Three cover Home in the shared history, sidebar and desktop tests. Three cover neighboring visits to Work and Home.
  - Other cases use a static or explicitly held listing, check paths alone, or exercise a chooser. I will wait for the mounted browser snapshot to match the cache and keep the expected selection as a separate assertion.
- 2026-12-26T16:15Z Prepared a test-only change on d80d6c263. It checks the new path immediately, waits for the mounted snapshot to match the current cache, and then checks the exact highlight. No selection predicate is used for waiting.
  - Holding the Home refresh through Back reproduced the earlier empty selection assertion. With the change, all six controlled returns restored their exact keys. An intervening deselection still failed the expected Work assertion once the listing was current.
  - Five runs of the navigation suite each passed 31 cases with three Linux-only skips. Handed the separate patch and replays to the coordinator. No application changes.
- 2026-12-26T16:16Z Investigating the separate failed-external-visit assertion in launches.test.mjs on the T1710 source over Kit 29. The synchronous rendering variant expected note immediately after Back. I will check that both departure and return know the row kind before recommending any change.
- 2026-12-26T16:16Z On Kit’s proposed build 29 at 424208fcb with b12cc365e, Files types passed, 597 cases passed, 96 skipped. One related assertion in the launch suite read an empty selection immediately after Back. Investigating that setup separately from the navigation suite.
- 2026-12-26T16:17Z The launch fixture discards its mounted snapshot. Both Back calls read selection immediately, once directly and once through whole-state equality. The other selection checks use direct writes, restore completion or chooser state.
  - Holding Home through each Back in both rendering modes reproduced an empty selection before any current listing. All four restores selected note when Home became current. Applying a test-only guard for the initial selection and both returns.
- 2026-12-26T16:19Z The test-only launch patch now carries useFolder’s mounted snapshot in the recording host. It checks Home immediately and requires a current listing before the first selection and both Back assertions. The selected keys and saved-state checks are unchanged.
  - Five independent launches.test runs on b12cc365e and Kit 424208fcb each passed 68 cases and skipped ten. With each Home read held, both original variants failed early and both patched variants passed. Deliberately withdrawing selection on either return still failed both variants at the original assertions.
- 2026-12-26T16:19Z The same launch patch applies directly to d80d6c263. An initial private export lacked Kit’s JSX configuration. Restoring the matching configuration from that revision gave 67 passes and ten Linux skips.
  - Handed the coordinator the standalone launch delta and replays separately from the earlier navigation change. No product change was needed.
- 2026-12-26T16:23Z Replayed the delayed listing cases and the deliberately missing selections. A current listing lets Back and Forward restore selection while the missing selections still fail the assertions. The combined Files run passed 604 checks with 96 skipped on the Mac.
  - Full run 51974696766 at 51b1cafe4 on kit/t1720-joint covers Kit build 29 with T1682, T524, T1052, T1710 and T1720. Check arm64 by 16:56 UTC and x86_64 by 17:18 UTC.
- 2026-12-26T16:27Z At d80d6c263 the final x86_64 result matched arm64. All 65 Files window cases and answering.two passed. Each of three racing opens showed all 22 intended rows with no stale or empty frame. The only failed job was the x86_64 picture log upload. GitHub reported success for 51967195718 overall.
- 2026-12-26T16:45Z The 71 Files window cases on arm64 passed at 51b1cafe4, including the held Back check and Show returning to its previous filtered visit. The x86_64 run remains pending.
- 2026-12-26T17:08Z The x86_64 Files results on 51b1cafe4 match arm64. I read the 700 passing unit cases and one missing-helper skip in 160707890235 and all 71 window cases in 160707890337. Kit fixed the debug warning separately. The last two x86_64 jobs are still running.
- 2026-12-26T17:09Z Run 51974696766 also missed a click after Return in the separate Kit menu test on x86_64. Both architectures are checking the same Files sources on the repaired Kit in 51980320205 at a3b50701b. Check by 17:44 UTC.
- 2026-12-26T17:28Z I read both unit logs for a3b50701b in run 51980320205. Each architecture passed 700 Files cases, including all 32 targeted checks. One missing-helper case skipped on each because the helper was installed. Both picture jobs passed 1,331 checks. The window results are pending.
- 2026-12-26T17:35Z Merged a3b50701b into main in 657851192. The Apps trees match. Run 51980320205 succeeded. The same 71 Files window cases passed on both architectures. All three racing opens on each showed the correct 22 rows. The separate Kit menu retry passed on both.
- 2026-12-26T17:35Z done

## Result

On main in 657851192. Back and Forward keep a highlight for the same exact name and kind. A subsequent action rechecks the item. Reopening a window still checks the saved identity.
