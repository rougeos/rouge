---
id: T1777
title: Store — Keep the reviewed source through the end of an installation
status: done
owner: Store jobs agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:35Z
parent: T1766
---

## Goal

T1768 checked the source when a person pressed Install. OS T1773 confirms that the service installs the exact build, but a source can change while the job runs. Updates then follow its name.

Trace the Store’s handling of that job through a new List in two windows. Establish when the source differs, when it is unchanged and when the Store cannot yet tell. Preserve the service’s actual result. Use generated replies and keep T508 unchanged.

## Done when

- [x] Check a changed source with the same build before and after Done, an unchanged source, a lost or late List and an unrelated source changing. Count all writes. Do not repeat Install or remove an app automatically.
- [x] Reproduce any gap in the existing controllers. Provide a small private correction and a repeatable check. Record where a future installed check and the T1600 service change are required.

## Log

- 2026-12-26T20:30Z started
- 2026-12-26T20:31Z The shared Install request stores the ID, source name and commit. It drops the source mark at the press. Checking the effect on two selected pages when the source changes before Done. The first replay deferred at elevated memory pressure.
- 2026-12-26T20:31Z Reproduced on two generated pages with the same app and exact build. Both saw Done. When the source changed during Install, the retired page skipped its local reread. After a later replacement neither page could compare to the mark from the press. Two same-turn presses sent one Install.
- 2026-12-26T20:33Z Eight generated two-window checks now pass in a private copy. A List ahead of Watch initially let an older reply restore confidence in the old source. Keeping the newer observation by read order leaves both windows unknown until Watch catches up. They then report changed while preserving Done.
- 2026-12-26T20:34Z I repeated the ten focused cases and added two controls. A catalog change under the same source stayed verified. A changed source with the old catalog reported changed in both windows and started exactly one shared Refresh. The initial assertion expected no refresh, so I corrected it to require one in this case (T1767).
  - After removal, reinstalling the same build with a different installation ID did not inherit the original confirmation. All 12 checks passed. Each simultaneous press produced one Install and no extra app changes.
- 2026-12-26T20:34Z On current main the Kit reader exposed neither supplied source mark. The private T1768 path failed nine of ten focused checks before the change. With the private patch all ten passed, plus 166 Store tests, strict types and two controller structure checks.
  - Every two-window case sent one Install for the exact commit and no other writes. Done remained distinct from verified, changed or unknown source status.
  - The trial covers the selected app in the shared Store session. Verify with the installed service after integration. OS T1600 is still needed to hold updates pending review.
- 2026-12-26T20:34Z checked: Check a changed source with the same build before and after Done, an unchanged source, a lost or late List and an unrelated source changing. Count all writes. Do not repeat Install or remove an app automatically.
- 2026-12-26T20:34Z checked: Reproduce any gap in the existing controllers. Provide a small private correction and a repeatable check. Record where a future installed check and the T1600 service change are required.
- 2026-12-26T20:35Z I repeated the main baseline, the nine expected failures on the earlier private version and the full corrected suite. Strict types, 166 existing tests and all ten focused checks passed, alongside the two extra controls. The mark lasts for a shared session. A reinstall before the first observation cannot be ruled out.
- 2026-12-26T20:35Z done

## Result

The existing request lost the source mark. The private Store change keeps it through the job, checks the current source in both windows and preserves the original result. Changing the catalog alone did not imply a new source.

Verify against the installed service after T1766 integration. A new Store session still needs its own evidence. OS T1600 covers holding updates for review.
