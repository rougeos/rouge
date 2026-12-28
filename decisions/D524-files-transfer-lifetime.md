---
id: D524
title: Keep unfinished transfers visible in Files
status: refined
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D529, D550]
refines: []
specs:
  - specs/16-files-app.md
---

# Keep unfinished transfers visible in Files

Files runs its own transfers and keeps them visible when the last browser window closes. When someone explicitly quits during a transfer, offer to finish before quitting or to stop safely.

**Decided on 2026-12-23 by the owner in T799.**

## Context

Files stays running after the last browser window closes. A transfer collapsed into that window would disappear even though it might need the person to make a choice, for example about a name conflict.

## Options and rationale

A separate service could continue a copy through a restart of Files. It would need its own access to the files and rules for cancellation and recovery. Keeping transfers in Files lets its existing windows share the work.

The owner chose to keep transfers in Files and explained why the window must come back.

> But we need the transfers to be visible somehwhere. So I think if the user collapsed the transfer into the standard window, and the last window gets closed, it restored the dedicated, unclosable transfer window.

## Consequences

Bring back collapsed transfers in a dedicated window before the last browser disappears. Keep that window available while it is the only way to see unfinished work. The original design also left separate visible transfers in place. On 27 December 2026 the owner chose one shared window in [D550](D550-files-transfer-window.md). Switching windows never repeats a transfer.

A crash can interrupt a copy. On reopening, report unfinished work without silently repeating it, replacing a file or deleting a source. [D529](D529-files-transfer-requests.md) refined recovery on 26 December 2026. The question of removing a source after a cross-volume move is separate. The explicit Quit choice belongs before teardown. A termination signal calls for a safe stop immediately.

## Relationship to earlier decisions

This resolves Q519 and supersedes no decision. It builds on [Files staying open](D225-an-app-may-outlive-its-last-window.md), [where the windows run](D236-the-desktops-parts-are-one-program.md) and [transfer speeds](D518-files-transfer-speeds.md). See [Copy and move progress](../specs/16-files-app.md#copy-and-move-progress).
