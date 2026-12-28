---
id: T2216
title: Prepare the workspace entries for Cosmos and Onboarding
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T22:02Z
parent: T118
---

## Goal

T2112 found that the image resolver rejects both preview folders when added to the workspace without a manifest. Kit T2114 now detects that omission early. Prepare the minimal package and lock changes for each app in a private copy.

Use the dependencies of the current sample sources, including both Cosmos branches. Leave the preview branches unchanged and keep all visual decisions open. This is packaging preparation only.

## Done when

- [x] Leave a small patch for each app that applies independently and together. Identify the source revisions, dependencies and any remaining work for a runnable browser or setup app.
- [x] Compare the fast workspace check and the image resolver in isolated manifest fixtures before and after the changes. No dependency installation, preview verification or image build.

## Log

- 2026-12-27T21:57Z started: Comparing the two Cosmos samples and Onboarding with main to prepare independent manifest and lock patches. The workspace check and image resolver will run only on isolated manifest copies.
- 2026-12-27T21:58Z Both Cosmos branches and Onboarding import the same six Kit packages. Files and Preview also use React from the root. I will keep that convention in the two patches.
  - Onboarding uses six direct imports from Kit prototypes and four from the private lock-look draft. Those four files are absent on main at 4d931f63b. T1945 covers the shared controls.
- 2026-12-27T21:59Z All 17 private comparisons behaved as expected. Both tools counted 35 workspaces on main, 36 with either app and 37 with both. Both Cosmos revisions worked with the same patch. Applying the two patches in either order produced identical locks.
  - Both tools rejected missing manifests. Removing either app’s lock entry or link failed only the fast check. The image resolver links names from package.json and does not read the root lock.
- 2026-12-27T21:59Z checked: Compare the fast workspace check and the image resolver in isolated manifest fixtures before and after the changes. No dependency installation, preview verification or image build.
- 2026-12-27T22:00Z The private patches and replay are in build/t2216. Each adds one private manifest and two root lock entries. Applying the patches separately in either order matched applying them together.
  - The drafts cover sample imports only. Cosmos still needs a live web view and profile state. Setup needs shared exports and live account creation. Both need launch and delivery work. No installation, preview check or build ran.
- 2026-12-27T22:00Z checked: Leave a small patch for each app that applies independently and together. Identify the source revisions, dependencies and any remaining work for a runnable browser or setup app.
- 2026-12-27T22:01Z The coordinator’s local replay deferred at the memory warning. The two saved runs and patch diffs are available for review. I will retry under the normal pressure guard.
- 2026-12-27T22:02Z I compared the dependencies against the sample sources, then repeated the 17 cases under the Apps lock when pressure returned to normal. The replay matched the saved results byte for byte. Both patch orders produced the same combined lock.
  - Four private Onboarding imports still require the shared controls in Kit T1945. Neither sample has a launch entry.
- 2026-12-27T22:02Z done

## Result

The two draft patches resolve independently and together. All 17 comparisons matched the expected results. Both versions of Cosmos need the same workspace entries. Onboarding still needs shared Kit exports. The patches remain private until integration.
