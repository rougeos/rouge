---
id: T851
title: Store — Show one Install action and distinguish staged updates
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T15:43Z
parent: T508
---

## Goal

Apply D410 to the T508 catalog design. Keep a single clear Install action on the app’s own page. The system checks the signed Store. A first launch still asks for permissions. Store removal always keeps data.

Show when an update is installed while the earlier version is still running. Keep the current preview available during the design round. Use generated data until the OS service and Kit support the actions.

## Done when

- [x] Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- [ ] Check one activation per request, reconcile a lost reply and confirm the installed behavior from main with T807 and Kit.

## Log

- 2026-12-23T14:15Z started: Applying D410 to the Store design. Keeping the current preview available while preparing the full catalog in scratch.
- 2026-12-23T14:18Z OS proposal for T516 stage B uses a job that outlives the window. A Watch result replaces the whole jobs list. Use the service’s restart flag for the next-start message, allowing several active versions. Store removal always keeps data.
- 2026-12-23T14:27Z The simulated queue survives page navigation in this window. Press Install on the product page to wait, download, install or cancel. Library and Updates show available updates and an installed version waiting for the next launch. A refused install, removal with retained data and the featured product drew in light and dark. No live jobs or service.
- 2026-12-23T14:34Z The design is in 9f16f65c1 on kit/t508-app. Install appears on product pages only. Waiting, download, cancellation, refusal, retained data and next-launch update states are simulated in the sample window.
  - No installation, permission grant or persistent change takes place. Lost replies, service lifetime, activation checks and real behavior remain for integration after review.
- 2026-12-23T14:45Z checked: Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- 2026-12-23T14:45Z blocked: Awaiting the Store design round on T508 and the installation service in T807. The sample exercises no live install.
- 2026-12-23T15:38Z unblocked
- 2026-12-23T15:38Z Resuming the independent job model with controlled replies from the stage B proposal. The registered Store design and its owner turn are unchanged. No transport, install, data removal, permissions or live account.
- 2026-12-23T15:39Z Requested clarification from OS about job identity across restarts, explicit retries during the retention period and changes between Look and Install. If an interrupted reply cannot be matched, the Store must not issue a second request automatically.
- 2026-12-23T15:39Z The design uses the same sample state for Cancel and Remove. The service instead separates Cancel(job) from Remove(id, installation), and its job can outlive the window.
  - Sent the open contract points to Apps. Install names no offered commit. Watch has no request token or resulting commit. An unchanged List and absent job after a lost reply cannot establish refusal.
- 2026-12-23T15:41Z OS clarified stage B while this trial was underway. Install must pass the commit from Look. Changed requires a new Look and activation. Update takes the latest build, with an installation guard when available.
  - Job IDs never recur, including across service restarts. Repeating a finished call creates a new job. The trial will reconcile Watch and List before allowing an explicit retry.
- 2026-12-23T15:41Z OS confirmed jobs keep unique IDs across restarts. A repeated call joins active work but creates a new job after it ends. Install requires the commit from Look. If it changed, refresh the app page before a fresh choice. Pass the current installation when requesting an update or removal. These are service plans, not live capabilities.
- 2026-12-23T15:43Z Eight controlled cases and the model typecheck passed. Duplicate presses and an old action after a page change made no second request. Whole Watch replacement removed expired jobs and rejected old observers.
  - A Cancel that raced installation left the job installing until completion. The update case followed the service restart flag through multiple open builds, unknown and finally false. Remove passed the installation ID only and had no erase path.
