---
id: T1272
title: Apps — Check the Store, Files and Settings together on the new app service
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:15Z
parent: T118
---

## Goal

Rehearse the next shared build with the accepted Kit packages and Apps changes. The three readers need to agree about the same jobs, account installations and incomplete system inventory. Include the public Update All naming change Kit requested.

Use a private combined tree with generated replies only. Leave Kit’s worktree, installed apps and the previews unchanged.

## Done when

- [x] Record exact inputs and check how the pending changes fit together. Test the Store inventory and jobs, Files selection and service guard, Settings switch, and the shared types against one combined revision. Record checks requiring Linux separately.
- [x] Exercise a shared generated installation with two branches, an unknown image, a lost reply and a service reconnect. Confirm the public group name and that no consumer turns a missing fact into permission to act. Report any conflicts before the shared run.

## Log

- 2026-12-24T06:09Z started
- 2026-12-24T06:10Z Verified T1268 review patch SHA256 2bbff915c6d60bba6004791c0c3b415935cd4636907735f062d6d1dd35a1e0a9. Checking package and app patches in order on an isolated archive of kc-h 3cc4395d2. The T1254 public group kind still needs the approved spelling change for this trial.
- 2026-12-24T06:11Z All six Apps patches applied cleanly, including signed T1268 06d2a5e6b, identical to the supplied patch. The Kit delta preserved the newer exports. Combined typecheck, controller structure and scoped app tests passed.
  - Two integration controls failed as expected. The old kc-h interface fails the Kit contract at List.apps.place. It passes on the T516 interface from 9b99af1b5. Modeling updateAll on that interface exposes the old test assumption at Watch.jobs.kind. Sent both dependencies for coordination.
- 2026-12-24T06:13Z One fake Kit socket served all three mounted controllers. Files and Store retained both branch IDs while a missing image reading stopped new actions. A controlled recipient rechecked and rejected a new branch installation and a loss of coverage.
  - The Store showed the public updateAll group separately from the failed item. A lost SetUpdates caused one fresh Watch. After disconnect, Store reconnected and Settings rechecked. Lost Cancel stayed unknown until the observed job completed. The trace sent SetUpdates, Install and Cancel once each.
- 2026-12-24T06:13Z checked: Record exact inputs and check how the pending changes fit together. Test the Store inventory and jobs, Files selection and service guard, Settings switch, and the shared types against one combined revision. Record checks requiring Linux separately.
- 2026-12-24T06:14Z Bounded replay at build/t1272/README.md passed combined strict types, five controller checks and 69 Store, 23 Files, 41 Settings, 18 generated Kit and one cross-app case. Both expected integration failures are captured separately.
  - Use the matching T516 interface and recorded answers, then verify the actual T1254 public mapping and interface test. Installed service, signed caller and hosted Linux runs remain open. No real changes to apps or settings.
- 2026-12-24T06:14Z checked: Exercise a shared generated installation with two branches, an unknown image, a lost reply and a service reconnect. Confirm the public group name and that no consumer turns a missing fact into permission to act. Report any conflicts before the shared run.
- 2026-12-24T06:15Z Replaced relative cleanup with a per-run temporary directory owned by the replay. Removed the verified generated copies and confirmed another complete run leaves no private trial tree behind.
- 2026-12-24T06:15Z Replayed the combined archive twice. The older List interface and the existing Watch enum comparison failed in isolation as expected. Kit has both dependencies. The proposed mapping kept the raw word on the wire.
  - In the combined case the socket received one each of Install, Cancel and SetUpdates. The three mounted readers agreed on the two branches. The Store kept the per-app failure apart from a completed group.
- 2026-12-24T06:15Z done

## Result

The six app changes through T1268 apply together. Passed 133 app checks, 18 generated Kit cases and one shared exercise, with types and controller structure.

The trial modeled the new public spelling. The hosted run still needs the real T1254 mapping and updated interface check with T516. No installed service was used.
