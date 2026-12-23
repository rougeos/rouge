---
id: T819
title: Files — Put back the exact item moved to Home Trash
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:07Z
parent: T721
---

## Goal

Connect the Files folder model to the reversible operations in T784. Keep discarded items with the same name distinct. An undo targets the move it came from. Refuse a changed parent or a reused name rather than replacing another item.

Start with the published Kit types and controlled results in an isolated worktree. Keep app removal, a choice of alternate destination, the UI, permanent deletion and portal access separate.

## Done when

- [x] Check exact byte names and repeated names, missing metadata, changed identities, conflicts, late results, close and reopen. Preserve the original on a refusal. Exercise the ordinary Files cache updates without relying on a watcher.
- [x] Exercise the real Kit call in a disposable generated Home on Linux once available. Check both architectures and leave image access and isolation to T783.

## Log

- 2026-12-23T12:46Z started: Reviewing the Kit T784 candidate and the current Files cache for a controlled handoff. Only generated files and records. No use of the real Trash.
- 2026-12-23T12:46Z Kit candidate 4953d0877 supplies moveToTrash, readTrashRecord, putBack and directory identities. Reviewing the original path base with Kit. Briefly resuming T818 for the new OS proposal.
- 2026-12-23T12:48Z Confirmed the comparison with Kit. Supply the open Trash handle and its Home key. Compare the original parent, item and path to the record under the exact name Kit returned. Pass the item identity to Put Back.
  - The generated layout uses the T724 folder directly under Home. Exclude that directory and descendants from ordinary moves. A like-named directory elsewhere is ordinary. T783 remains responsible for real provisioning.
- 2026-12-23T12:49Z OS confirmed the T724 layout. Focused strict types passed against Kit T784 from 4953d0877. The draft pins the listed parent, captures original identities before moving, validates the record and exact destination again on Put Back, and asks Kit alone to perform the non-replacing operation. Now checking cache refresh and stale results without watches.
- 2026-12-23T12:50Z Six focused checks passed with watches disabled. The generated second note used a different Trash key. Reopening the Files cache read that record, restored to the original name and left the other note untouched. Missing proof, a changed parent or item, conflicts, an unsafe record and the protected folder all refused.
  - The byte-name check exercises exact conversion in memory on the Mac. A real Linux listing, Kit’s native operation and image access are still outstanding.
- 2026-12-23T12:52Z Signed a41e7f91c4b37498e82f067616f59be4220397fc locally on kit/t819-home-trash over 0be5c4a86. Three Files paths only. No push. OS confirmed the protected root directly under Home and Kit confirmed the two original identity checks.
  - Focused TypeScript used the T784 exports at 4953d0877. Ten controlled Trash checks passed on the arm64 Mac. One raw filesystem check requires Linux. All eight related cache checks passed. Reopening after the identity query catches a switched parent. Closing before dispatch stops the operation. A late success remains committed and a rejected request is never replayed.
  - The current main merges cleanly. T785 at 42e5f34cb still has its two existing conflicts with main. Combine folderCache imports and reuse the pinned directory helper at integration. Native checks still need T784 and Linux.
- 2026-12-23T12:52Z checked: Check exact byte names and repeated names, missing metadata, changed identities, conflicts, late results, close and reopen. Preserve the original on a refusal. Exercise the ordinary Files cache updates without relying on a watcher.
- 2026-12-23T12:52Z blocked: Waiting for T784 native confirmation and Apps review before disposable Linux checks on both architectures. No application or image wiring.
- 2026-12-23T12:54Z Reviewed a41e7f91c and the generated checks. The move has no expected source identity in T784. A change after Files checks and before Kit reads can move a different item. Undo would then refuse it. Requested the Kit check. Keep the UI disconnected during the native trial.
- 2026-12-23T12:54Z unblocked: Preparing the native integration exercise independently with the public Kit calls on a disposable Home. Execution waits for a matching Kit module and a filesystem that provides identity.
- 2026-12-23T12:55Z Kit proposed the same identity check on Move as on Put Back and an otherItem refusal. The comparison and rename remain distinct filesystem operations. Try the changed source case with the published revision once Kit confirms.
- 2026-12-23T12:56Z Signed test-only follow-up 4a234807264fa6116f5998baf1257fd0ee288b5f. The native exercise uses the public calls with two notes from the same directory, a new cache, an occupied destination and a real payload replacement between reading the record and calling Kit. It also tries a raw parent and leaf alongside a literal escape.
  - A volume without identity must refuse without changing the source or writing a record. Hosted Linux CI alone may then try a second private memory-volume fixture. It cannot establish identity across a restart. No supporting volume leaves the check UNJUDGED.
  - Strict types and ten controlled checks passed locally. Both Linux checks were skipped. No native result yet. Kit is considering a fourth move argument to reject replacement before handoff.
- 2026-12-23T12:56Z blocked: Waiting for Kit T784 revision and native checks on both Linux architectures. No push or separate workflow.
- 2026-12-23T12:59Z Kit confirmed 9cc84d171 as the intended move interface. Files will test an item changed before handoff once the interface is available. The agent is handling the T650 reply first.
- 2026-12-23T13:04Z unblocked: Kit confirmed the fourth argument on 9cc84d171. Preparing the expected-item handoff and a controlled replacement before a move. The check and move remain separate.
- 2026-12-23T13:05Z Signed 38bf3cdf3c0f7eef94d85c4b5e943a9564b52b77 locally. Files supplies the captured item to moveToTrash as well as putBack. The controlled otherItem answer arrives once with no retry. Strict types passed against Kit 9cc84d171. Ten Mac checks passed and both Linux-only checks remain unrun.
  - The Linux integration now replaces a generated source just before Kit’s comparison and expects no new record. Kit checks the item and performs the move in separate system calls on both paths. An exchange after the check can still go unnoticed. Neither move replaces an existing destination.
- 2026-12-23T13:05Z blocked: Waiting on the matching T784 module and the shared Linux checks on both architectures.
- 2026-12-23T13:06Z Reviewed and pushed the Files-only branch at 38bf3cdf3 for inclusion with the matching Kit calls. It supplies the expected item in both directions. Controlled checks passed. Native checks must still run on both Linux architectures.
- 2026-12-23T13:18Z The combined Files branch dc5e50477 includes the same changes as 38bf3cdf3. It merges cleanly with the expected-item interface in Kit 6105c48f8. Offered the combined branch to Kit.
- 2026-12-23T13:24Z Kit is checking 6105c48f8 separately first. The planned joint check includes the sort fix at 6a20e117e with this Trash change.
- 2026-12-23T13:56Z Kit combined the matching revisions in run 51348775704 at 5f027db1a. Verified the commits in that run. Check the two Linux results by 15:03 UTC. This replaces the separate deadlines.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T15:07Z Read the native disposable Home checks in both Files logs of 51351437019. Each passed on its Files volume, including move and restore. Both Files suites passed 229 with one unrelated skip. The separate T625 test failed on x86_64. Its code stays out.
- 2026-12-23T15:07Z checked: Exercise the real Kit call in a disposable generated Home on Linux once available. Check both architectures and leave image access and isolation to T783.
- 2026-12-23T15:07Z unblocked: Kit eee2747e3 and Files ebdbe88b8 are on main.
- 2026-12-23T15:07Z done

## Result

Landed in ebdbe88b8. Move to Trash and Put Back verify the item and its parent. Both Linux targets exercised the native operation. The installed image still needs T783.
