---
id: T2565
title: Licensing (D477): switch first-party apps/ to GPL-3.0-only
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T16:28Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) sets first-party apps under `apps/` to `GPL-3.0-only` (while `kit/` stays `MIT OR Apache-2.0` and external GPL code stays strictly separate so individual apps can still be relicensed later for cross-platform app stores).

Once Kit lands the shared `settings-notices.toml` / `notices.py` D477 scaffolding:

- Update `apps/` license files and manifests (`package.json`, `apps/app-store/catalog-reader/Cargo.toml`, and `apps/LICENSE` if needed) to `GPL-3.0-only`.
- Keep external GPL code out of Rouge-authored app files.
- Verify `kit/tests/ci/notices.py` stays green.

## Done when

- [x] apps/ carries GPL-3.0-only license metadata across apps/LICENSE, package.json files, and apps/app-store/catalog-reader/Cargo.toml
- [x] settings-notices.toml and license notice checks pass

## Log

- 2026-12-29T08:51Z assigned: apps-coordinator
- 2026-12-29T08:51Z started: Checking the app manifests against the scope of D477. The metadata change follows Kit’s shared license and notice checks in T2563.
- 2026-12-29T08:52Z Found five app package manifests and five matching workspace entries in the root npm lockfile, all marked MIT. The catalog reader also declares MIT. The Files README and the Files entry in Software’s preview repeat the old license. There is no apps/LICENSE yet.
  - Keep the third-party dependency entries and icon notices unchanged. I asked Kit to coordinate the shared lockfile and notice list before the Apps change.
- 2026-12-29T08:52Z blocked: Kit must land T2563 after desktop 70. Then update the Apps license and manifests, the five workspace lockfile entries, the Files README and preview metadata, and run the notice checks.
- 2026-12-29T08:57Z Lead confirmed that Kit will move the system helper, desktop apps and tools in T2570 before the license checks change in T2563. The only direct path I found in apps is a comment in the catalog reader’s Cargo manifest. Update it with the license.
- 2026-12-29T12:04Z Reviewed the proposed T2570 move at 38efcaea2a. It already corrects the catalog reader’s Cargo comment. No other tracked file under apps changes. Keep the licensing work blocked on T2563 and use the new root lockfile when it lands.
  - After a checkout takes the move, run npm ci once at its root. The Tasks launcher moves to tools/tasks/dev/open-mac. Board commands stay at tools/task.
- 2026-12-29T15:24Z unblocked: T2563 reached main in desktop 73 at 038043d043. Checking the first-party manifests, preview source, lockfile entries and notices against the new boundary.
- 2026-12-29T15:25Z Kit agreed to split the temporary manifest exceptions from the folders that the framework must not import. Kit will review the signed commit before the push. This branch needs the full Kit workflow because the shared lockfile changes.
- 2026-12-29T15:26Z The preview has two MIT entries. Files is the system app being switched. Sample is a Flatpak example with its own declaration. The MIT entries in the catalog reader’s README describe dependencies.
- 2026-12-29T15:26Z Updated the five npm manifests and matching lock entries, the catalog reader’s Cargo manifest, the Files README and the Files entry in Software’s preview to GPL-3.0-only.
  - Compared parsed manifests and the full lockfile with the starting revision. Only the requested licenses changed. The README link resolves and the preview keeps Sample under MIT. The scoped diff passed the whitespace check.
- 2026-12-29T15:27Z The six first-party manifests now use GPL-3.0-only. Compared the parsed root lock with the original. Only the five matching workspace licenses change. The preview changes Files alone. Sample, dependency declarations and icon notices are unchanged.
  - The license text matches the root file byte for byte. The file-only check passed with 51 notice entries, 61 license and notice files and 45 locks. The old manifest count dropped from 38 to 32. Isolated checks rejected both old app manifests and five ways of linking Kit to Apps. The permitted interface import still passed.
- 2026-12-29T15:28Z checked: apps/ carries GPL-3.0-only license metadata across apps/LICENSE, package.json files, and apps/app-store/catalog-reader/Cargo.toml
- 2026-12-29T15:28Z blocked: Signed 25e44cc440 is with Kit for the agreed lockfile and license check review before push. The full package notice check will run on the branch.
- 2026-12-29T15:29Z blocked: Kit is reviewing a084cf005b before the first push. The Mac task added four licenses to the same list in 93a805f6f1. Kept those four and added the Apps text. Verified no other difference in the reviewed files. All 61 notices and license files and 45 locks are named. The full package check is in the Kit workflow.
- 2026-12-29T15:30Z A fresh npm ci from the root installed the 83 packages without changing the checkout. Software type checking and all 269 tests passed. The full notice check, which reads Cargo packages, runs on the hosted branch.
- 2026-12-29T15:32Z Kit reviewed and accepted the change. Its installer branch now carries the Apps patch as ac5eafab39. Verified the pushed combined revision bcd5e0fb94 against a084cf005b. The Apps tree, root lockfile and notice list match exactly. The shared check also enforces the Mac switch. Kit is running and landing them together.
- 2026-12-29T15:32Z blocked: Waiting for Kit’s combined installer and license branch to pass and reach main. Read the full notice result for the combined revision and compare it to the landing. No separate Apps push.
- 2026-12-29T15:32Z Kit republished the same combined tree as 3d263f9930 on kit/small-73 for run 52553288601. Verified that the signed Apps commit d7d4aa5475 has the identical tree to a084cf005b. The combined file-only check passed. The remaining exception list covers OS and web.
- 2026-12-29T15:32Z blocked: Waiting for Kit run 52553288601 on 3d263f9930 and the landing on main. Verify the full notice stage in the Rust unit jobs and the resulting licenses. Kit owns this run and the push.
- 2026-12-29T16:27Z Run 52553288601 completed with 37 successful jobs and 12 skipped. I read the notices stage in both Rust unit logs. Jobs 162604632664 on arm64 and 162622209407 on x86_64 each passed in ten seconds, with no failed or unjudged notice checks.
  - The inventory covered 50 entries, 61 notice and license files, 45 locks and 1,022 packages. The remaining temporary manifest exceptions are outside Apps. A trial merge with main at a44aca70dd preserved the reviewed Apps, lockfile, notice list and license check exactly.
- 2026-12-29T16:27Z checked: settings-notices.toml and license notice checks pass
- 2026-12-29T16:27Z blocked: Both architectures passed the full notice checks. Waiting for Kit to land kit/small-73 from 3d263f9930, then compare the files on main before closing.
- 2026-12-29T16:28Z unblocked: Kit landed the Apps change as 49fe53ea75 on main. Compared the Apps tree, root lockfile, notice list and license checks at c921faf3da with the tested revision 3d263f9930. They match exactly.
- 2026-12-29T16:28Z done

## Result

All five app packages and the catalog reader now declare GPL-3.0-only. The Apps license matches the root text. The Files preview and five workspace entries agree, and the third-party example retains MIT.

Both architectures passed the full notice checks in run 52553288601. On main I rechecked the manifests, the full lockfile, all notice paths and the five prohibited imports from Kit into Apps.
