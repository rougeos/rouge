---
id: T2264
title: Onboarding — Connect the shared appearance package to the setup draft
status: done
owner: apps-setup-import
area: apps
created: 2026-12-28
updated: 2026-12-28T01:15Z
parent: T497
---

## Goal

Kit shipped the shared lock screen appearance package in T2218. Reconcile the T2244 private Onboarding draft with the landed exports while the owner considers the setup preview.

Prepare the smallest reusable change for the real package. Keep preview sources and design choices untouched.

## Done when

- [x] Compare the public names, types, package entries and installation inputs with the T2244 draft. Use only a private copy.
- [x] Show which imports can switch now and which still depend on a demonstration. Leave a reproducible patch or a concrete request to Kit. No design verification.

## Log

- 2026-12-28T01:10Z started
- 2026-12-28T01:12Z The shared appearance package has the same Git tree in the trial and in the landed revision. The workspace lock has changed. I am checking whether the draft patch still applies and preserves those new entries.
- 2026-12-28T01:13Z Read the public declarations and both package resolvers. The six shared components and LockBarItem type are exported. Five remaining relative imports serve the demonstration. The replay is prepared and waiting for memory pressure to return to normal.
- 2026-12-28T01:13Z checked: Compare the public names, types, package entries and installation inputs with the T2244 draft. Use only a private copy.
- 2026-12-28T01:14Z At normal pressure, the private T2244 patch applied unchanged to the setup sample over 1df86d3c0. Both workspace tools accepted all 38 packages. Seven Kit entries and the JSX runtime resolved, and the source scan found all 46 direct Kit names.
  - Leaving out the app link failed the workspace check. Leaving out its appearance dependency passed that check but failed the import comparison.
- 2026-12-28T01:14Z The standard setup can use the public package today. Example networks, keyboard layouts, swatches and the landing scene remain demonstration inputs. A shared soft bar would only be needed if that variant is chosen.
  - Left a private patch, replay and results for review. No app, installation or design check ran.
- 2026-12-28T01:14Z checked: Show which imports can switch now and which still depend on a demonstration. Leave a reproducible patch or a concrete request to Kit. No design verification.
- 2026-12-28T01:15Z I compared both patches and ran the private adaptation again. The patches match byte for byte and the setup sample resolved all seven Kit packages and the JSX runtime. No private appearance imports remain.
  - I repeated both omission checks. This covered the package sources and links. The T497 visual review is unchanged.
- 2026-12-28T01:15Z done

## Result

The private setup patch applies unchanged to the landed Kit package. All seven Kit package entries and 46 named imports resolved. Five example imports remain. No installation or visual verification ran.
