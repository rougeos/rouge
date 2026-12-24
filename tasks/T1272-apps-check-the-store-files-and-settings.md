---
id: T1272
title: Apps — Check the Store, Files and Settings together on the new app service
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:13Z
parent: T118
---

## Goal

Rehearse the next shared build with the accepted Kit packages and Apps changes. The three readers need to agree about the same jobs, account installations and incomplete system inventory. Include the public Update All naming change Kit requested.

Use a private combined tree with generated replies only. Leave Kit’s worktree, installed apps and the previews unchanged.

## Done when

- [x] Record exact inputs and check how the pending changes fit together. Test the Store inventory and jobs, Files selection and service guard, Settings switch, and the shared types against one combined revision. Record checks requiring Linux separately.
- [ ] Exercise a shared generated installation with two branches, an unknown image, a lost reply and a service reconnect. Confirm the public group name and that no consumer turns a missing fact into permission to act. Report any conflicts before the shared run.

## Log

- 2026-12-24T06:09Z started
- 2026-12-24T06:10Z Verified T1268 review patch SHA256 2bbff915c6d60bba6004791c0c3b415935cd4636907735f062d6d1dd35a1e0a9. Checking package and app patches in order on an isolated archive of kc-h 3cc4395d2. The T1254 public group kind still needs the approved spelling change for this trial.
- 2026-12-24T06:11Z All six Apps patches applied cleanly, including signed T1268 06d2a5e6b, identical to the supplied patch. The Kit delta preserved the newer exports. Combined typecheck, controller structure and scoped app tests passed.
  - Two integration controls failed as expected. The old kc-h interface fails the Kit contract at List.apps.place. It passes on the T516 interface from 9b99af1b5. Modeling updateAll on that interface exposes the old test assumption at Watch.jobs.kind. Sent both dependencies for coordination.
- 2026-12-24T06:13Z One fake Kit socket served all three mounted controllers. Files and Store retained both branch IDs while a missing image reading stopped new actions. A controlled recipient rechecked and rejected a new branch installation and a loss of coverage.
  - The Store showed the public updateAll group separately from the failed item. A lost SetUpdates caused one fresh Watch. After disconnect, Store reconnected and Settings rechecked. Lost Cancel stayed unknown until the observed job completed. The trace sent SetUpdates, Install and Cancel once each.
- 2026-12-24T06:13Z checked: Record exact inputs and check how the pending changes fit together. Test the Store inventory and jobs, Files selection and service guard, Settings switch, and the shared types against one combined revision. Record checks requiring Linux separately.
