---
id: T1320
title: Apps — Check the pending Store, Settings and Files changes together
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T07:48Z
parent: T118
---

## Goal

The three apps now use the same app jobs service. T1272 compared earlier versions. Assemble the reviewed changes in the proposed landing order and check for conflicts with the latest shared tree before the next hosted check.

Account for the changed spelling of grouped updates, the two independent additions of the Settings dependency and the first Watch fix. Preserve the separate installed runs and design reviews.

## Done when

- [ ] Verify exact patch order, dependencies and the combined app code against the signed work. Record any integration corrections and hand the order to Kit.
- [ ] Compare the shared Kit tree to the reviewed Apps changes and read the applicable checks on both Linux targets. Keep the actual service and lifetime trials separate.

## Log

- 2026-12-24T07:44Z started
- 2026-12-24T07:44Z The Apps tree in 6dd6c9db3 matches the joint build. Comparing the pending four Files changes, eight Store changes and the Settings switch against that revision. Kit T1254 still needs OS T516.
- 2026-12-24T07:45Z The pending group is seven Store changes now, eight with T1318. The first twelve app patches and the Kit package patch apply cleanly to 6dd6c9db3. All changed app files match their signed tips. T1261 at 84ce318b5 and the rebased 4701f685c supply identical files. Use only one.
- 2026-12-24T07:47Z Settings at 0042bafce and Store at 7f2f63d35 have been reviewed and sent to Kit. Both Settings additions use the same dependency patch. Replaying the combined group on the latest main application code in isolation.
- 2026-12-24T07:48Z The combined replay now includes 7f2f63d35 and 0042bafce. All 16 app and dependency paths match signed sources. Strict types, six controller checks, three manifests, 98 Store and 47 Settings checks passed on the first pass. Files and the modeled grouping change are next.
