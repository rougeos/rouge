---
id: T388
title: First app under apps/ and the path to signed distribution
status: done
owner: app delivery research agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:27Z
parent: T118
---

## Goal

Trace what the template, workspace, workflows and image support today. Identify the smallest next steps for a real app under apps/ and for delivery of most apps as separate signed Flatpaks in our registry.

## Done when

- [x] Identify the current build and delivery gaps from source and existing tasks.
- [x] Report a handoff by area with evidence and the choices still open.

## Log

- 2026-12-22T03:22Z started
- 2026-12-22T03:22Z T244 stage 1 provides a localized template and a checked Linux build in kit/apps.
  - Root apps are rejected by create.mjs and missed by kit.yml. Stage 2 waits for Kit and OS pin coordination.
- 2026-12-22T03:22Z Found two extra blockers for the root move.
  - The generated test/check.py walks only ancestors to find Kit. The image’s os/files/kit-launcher/node-modules.mjs rejects workspace globs.
  - The dev play set pins its app bundles to the native module commit. T245 is queued and T288 tested a read-only stand-in.
- 2026-12-22T03:22Z checked: Identify the current build and delivery gaps from source and existing tasks.
- 2026-12-22T03:23Z Reported the handoff to the apps coordinator from local source and task records. No builds or external checks.
  - Apps can supply one pilot and its storage needs. Kit can prove creation, focused preview, build and behavior under apps/ during T244 stage 2.
  - The focused preview currently scans only Kit. The kit workflow needs root app and lock paths in both its trigger and change classification.
  - OS can align the offline workspace and image pins, then prove one signed per-user install with T245. Framework form, registry format and trust remain open.
  - D191 supersedes the installer-only wording for core Flatpaks. T288 still needs a version selection rule and a Store permission trial.
- 2026-12-22T03:23Z checked: Report a handoff by area with evidence and the choices still open.
- 2026-12-22T03:23Z Checked the generator, template test, preview, workflow and image workspace resolver against the handoff. Passing the concrete dependencies to Kit on T244 and OS on T245.
- 2026-12-22T03:27Z done

## Result

The handoff is recorded in specs/apps-plan.md on main in 528313cf. The coordinator checked the generator, focused preview, CI paths and offline workspace resolver.

Kit is preparing the workspace change in T244. The OS team is comparing distribution options in T245. The first app can use the development image's framework in the meantime. This was a source review, with no build or install.
