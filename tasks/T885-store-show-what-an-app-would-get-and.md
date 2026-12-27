---
id: T885
title: Store — Show what an app would get and what the installed copy can use
status: done
owner: t885-store-access
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T508
---

## Goal

Keep the access of the offered build separate from the current installation, even during an update. Use the shared Kit reader from T817 for the OS T807 replies.

Make unavailable information clear. An app can have access from the system or the account even when none of its own requests are granted. Leave design feedback with T508.

## Done when

- [x] Exercise the T782 examples and the fourth case where the app requests only a right the image already grants. Preserve unknown kinds and conditions, partial access, a known empty answer and unavailable rules.
- [x] Check the source and commit when changing apps or receiving an update. Exercise delayed replies and keep unrelated details visible when permissions are unavailable. Verify with T817 on both Linux targets.

## Log

- 2026-12-23T15:24Z started: Comparing T817 and the OS draft with the existing Store trial. Generated replies only, separate from the preview.
- 2026-12-23T15:26Z T817 at eb1e3f5ec supplies the typed Look and Access methods. The shared reader preserves asked rights, partial grants, conditions and the reason for unavailable rules. The T508 trial predates these fields.
  - Using that Kit revision only under build. The proposed Store workspace and its link applied to the separate T880 lock in a scratch copy.
- 2026-12-23T15:28Z The Store hook now treats Look and Access as independent reads. A change of app, source, build or installed location retires only affected reads. A missing permission field keeps the other app details.
  - Six generated checks passed through the workspace script. The first run warned about asynchronous test updates and an absent scratch TypeScript configuration. After fixing both, only the existing React test renderer deprecation warning remains. Strict types and the 26-package lock check passed.
  - The system index, permission reader and typed call source match eb1e3f5ec byte for byte. Tests used Kit’s readers with generated fields and a controlled delivery queue. There were no service calls.
- 2026-12-23T15:28Z checked: Exercise the T782 examples and the fourth case where the app requests only a right the image already grants. Preserve unknown kinds and conditions, partial access, a known empty answer and unavailable rules.
- 2026-12-23T15:29Z In separate scratch copies, generated checks failed when I omitted the late-reply guard, treated the source of a right as the request flag, or skipped the commit comparison. The reviewed diff is unchanged.
- 2026-12-23T15:29Z blocked: Waiting for Apps review before the local signature. Shared checks still need T817’s permission exports on both Linux targets.
- 2026-12-23T15:29Z unblocked
- 2026-12-23T15:29Z Signed local bcd2e707d on kit/t885-store-access. The four files match the reviewed patch. The preview is unchanged. No pushes or workflow runs.
  - After a catalogue refresh or account grant change, the caller must call reload even if the ID, source and commit still match. Integrate T817 at eb1e3f5ec or its equivalent before or together with this change.
- 2026-12-23T15:29Z blocked: Waiting for the T817 permission exports and the shared Linux checks on arm64 and x86_64.
- 2026-12-23T15:30Z Reviewed bcd2e707d and checked that the lock keeps the T880 workspace and the Store. Published for the shared Linux check with T817 at eb1e3f5ec. The registered design still uses generated entries.
- 2026-12-23T15:32Z Kit accepted bcd2e707d for the next joint run. Its T817 dependency now merges cleanly at 47802e2d8. The only change in the reader exports brings in the running app source from main.
- 2026-12-23T15:34Z Run 51369992705 includes bcd2e707d and the same Kit system sources as 47802e2d8. Compared the reader source directly because the permission changes were applied separately in the joint tree.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T15:41Z OS T807 has added the source’s default branch when given, and a required branch in both offered and installed access. Preparing the matching replies separately from the current joint run.
- 2026-12-23T15:42Z Checking the required branch in both generated replies against the queued 5dfa68d00 reader and revised T817 at ad2c7b2fd. The original run stays untouched.
- 2026-12-23T15:43Z Both generated replies now include a branch in the isolated trial. The listing offers beta and the installed answer uses stable. Six checks and strict types passed against both 5dfa68d00 and ad2c7b2fd. Updating the listing alone failed four checks in the installed access reader.
  - One extra scratch check passed for a branch change at the same source and commit. Reload kept the selected source and current installation separate and rejected delayed replies. Call reload when the catalogue changes. Kit is taking both fixture lines. No change to the queued branch or its run.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:01Z Read the two changed replies on 1fb2b3752. Installed uses stable and the listing offers beta. The prior arm64 run passed six cases without the newly required fields.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:45Z T782 verified the permission calculation for four installed applications on the lab image. Each matched its pre-install answer in 0.11 to 0.20 seconds. The Store will read Look and Access through the service. Wait for T527 before presenting refusal of names under the app’s own ID. The current system can misreport them.
- 2026-12-23T16:54Z blocked: On main in f5142e2e2. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Check the source and commit when changing apps or receiving an update. Exercise delayed replies and keep unrelated details visible when permissions are unavailable. Verify with T817 on both Linux targets.
- 2026-12-23T17:23Z done

## Result

The Store controller at f5142e2e2 keeps listing and installed permissions separate and rejects stale answers.

Six tests passed on each Linux target with controlled replies. T931 checks the live inventory and installed permissions.
