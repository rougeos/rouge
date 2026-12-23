---
id: T1050
title: Files — Start Open and an explicit default choice from one press
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T644
---

## Goal

T1044 found that a separate call from the view can write twice on a double press, or write after the chooser is gone. Use the same check inside the single-file controller for the chosen viewer and the explicit request to save that choice.

Use the public Kit T625 proposal. Start opening first and save the explicit preference independently, keeping each result. Keep the registered chooser and layout untouched. Real settings and installed launch checks remain in T644.

## Done when

- [x] Admit one current offered app for the current file and kind, including a sole handler and a missing old choice. Preserve the exact path. No stale callback, duplicate press, unreadable list or ordinary Open Once may write a preference.
- [x] Keep both outcomes in either order, even if one fails or is uncertain. Preserve explicit cancellation of Open and avoid retrying either request. Retire late results when the selection changes. Use a fresh reading to learn the default on reopening.
- [x] Review tests through the public Kit calls with controlled replies, types and controller structure. Check the agreed Kit writer and Files together on both Linux targets before landing.

## Log

- 2026-12-23T21:12Z started: Starting on 2307dd7cf. I will apply only the proposed public writer changes to a private test copy and exercise the real Files hook against controlled host replies.
- 2026-12-23T21:13Z Applied only the four public TypeScript changes from Kit 6a43907ff in scratch. This keeps the existing file dialog exports in the joint tree. useOpenItem currently has no mounted Files caller. The test supplies the real Kit calls over a controlled host.
- 2026-12-23T21:15Z The controller now takes its service from the app root. A single guard admits Set Default and Open, starts Open first and keeps the write result separately. Cancel applies only to a pending Open. Existing 31 tests, Files types and controller structure passed on the isolated Kit combination. Adding targeted regressions.
- 2026-12-23T21:16Z Kit T1051 covers simultaneous choices across processes before the shared writer lands. The caller still needs a fresh read after a timeout.
- 2026-12-23T21:16Z All 40 controlled Open tests passed on Linux arm64 with the public Kit writer. The additional cases cover both result orders, double presses, cancellation, a fresh lookup, stale callbacks and independent synchronous exceptions or delayed rejections.
  - Files typecheck and the controller and component checks on 37 sources passed. Running the broader scratch replay against the two changed files.
- 2026-12-23T21:16Z checked: Admit one current offered app for the current file and kind, including a sole handler and a missing old choice. Preserve the exact path. No stale callback, duplicate press, unreadable list or ordinary Open Once may write a preference.
- 2026-12-23T21:16Z checked: Keep both outcomes in either order, even if one fails or is uncertain. Preserve explicit cancellation of Open and avoid retrying either request. Retire late results when the selection changes. Use a fresh reading to learn the default on reopening.
- 2026-12-23T21:16Z The committed-test candidates and the independent 61-case T1044 replay both passed against the changed controller. The root supplies the Kit service. No view, preview, group Open or real preference changed.
  - The two-file diff is in build/t1050/review.patch for review. Native behavior and the visible chooser stay with T644. T929 remains open.
- 2026-12-23T21:17Z blocked: Waiting for Apps coordinator review before signing and joint verification with the Kit writer on both Linux architectures.
- 2026-12-23T21:17Z started: Apps approved the two-file diff. Verifying the staged change and signing locally on the review branch.
- 2026-12-23T21:17Z Reviewed the signed two-file change at 2b968e5b2. The patch matches the tested controller and tests at 0e5deacedd8d. All 40 Open tests and 61 replay cases passed with the proposed public writer on arm64. T1054 checks selection changes in the separate T1002 row action.
- 2026-12-23T21:17Z Signed 2b968e5b29231f932b43d118390c8a80f745191e on kit/t1050-files-default. Verified the SSH signature against the configured public key and the direct parent 2307dd7cf0e325a05bf378c2ae98ccc68efe9deb.
  - The staged and committed diff match the approved two-file patch byte for byte. Both source hashes match the tested copy. Clean worktree, no push or preview change.
- 2026-12-23T21:17Z blocked: Waiting for the joint Kit workflow with the writer on Linux arm64 and x86_64, then Apps coordinator landing.
- 2026-12-23T21:20Z unblocked: Kit T1051 at 14601f8bc changed the writer reply from a string to a record. Update the controlled host, carry didOthersChange on success and failure, and repeat the tests before joining the workflow.
- 2026-12-23T21:21Z Checking the new record replies in a separate copy on the signed Files branch. Preserving the T1054 work separately.
- 2026-12-23T21:22Z The controller already preserves the whole Kit result. Updated only the controlled hosts and assertions in openItem.test.mjs for 14601f8bc. Saved and failed retain both values of didOthersChange in either reply order. Cancel leaves that result intact. The next lookup reads again.
  - All 46 Open tests and 61 replay checks passed on isolated Linux arm64. Files types and structure on 37 sources passed. The one-file change is in build/t1050/t1051/review.patch. Native and cross-process checks remain with Kit.
- 2026-12-23T21:22Z blocked: Waiting for Apps review of the test update before signing and joining the two-architecture workflow.
- 2026-12-23T21:22Z started: Apps approved the test update. Checking the reviewed patch and signing on the local branch.
- 2026-12-23T21:22Z Signed f87519ac4bd249305f0c6197b16d76402bb8ae38 on kit/t1050-files-default after 2b968e5b2. Verified the parent, SSH signature, tested source hashes, exact reviewed test patch and clean worktree. No push.
- 2026-12-23T21:22Z blocked: Waiting for the joint Kit and Files workflow on both Linux architectures and coordinator landing.
- 2026-12-23T21:23Z Reviewed the signed test follow-up at f87519ac4 against the 46 passing Open tests and 61 replays. Applying both changes to the joint tree at 18a04cf11 reproduced the two tested files. Sent both commits to Kit for verification with T1051.
- 2026-12-23T21:33Z Kit confirmed both reviewed pairs for T1043 and T1050 after the writer in T1051. Waiting for the combined branch and the two Linux results.
- 2026-12-23T21:46Z The two Files paths in 64db3c63f match the reviewed pair at f87519ac4 after the T1051 writer. The completed combined checks are still needed.
- 2026-12-23T23:18Z On main in b855fb652. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Review tests through the public Kit calls with controlled replies, types and controller structure. Check the agreed Kit writer and Files together on both Linux targets before landing.
- 2026-12-23T23:18Z done

## Result

Files can request Open and an explicit default change from one press. The controller keeps each outcome separate and never writes a preference for Open Once. T644 covers the actual chooser.
