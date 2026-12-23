---
id: T497
title: Onboarding — Resume setup from the answers already saved
status: in-progress
owner: apps-t497
area: apps
created: 2026-12-22
updated: 2026-12-23T14:33Z
parent: T118
preview: canvas kit/t497-app: Choose apps
---

## Goal

Follow D501 and T461. Coordinate with OS and Kit on which answers can be collected before and after sign-in (Q502).

## Thread

- 2026-12-23T12:14Z agent, iteration 1: Choose Calendar and Mail for a sample account, then pick calendars and mailboxes.
  - Try Back and Cancel with a partial selection, or Skip to see the saved choices.
  - The preview uses generated data and resets when reopened. The standalone sample saves locally. Neither changes accounts or settings.
  - your turn: does the flow feel right, or what would you change?
- 2026-12-23T14:23Z owner: Is this supposed to be the OS onboarding or a single app's setup wizard? If it's the OS onboarding, I'm going to need something more comprehensive, and probably re-use the Sand background from the lock screen, in gold color.
- 2026-12-23T14:23Z agent, state: seen
- 2026-12-23T14:24Z agent, state: This is for OS onboarding. The first preview only demonstrated resuming one account setup step. I’ll show the full first-run experience starting at Welcome, try the lock screen’s Sand background in gold, and keep optional account setup later in the flow. I’m checking where sign-in belongs with OS and Kit.

## Done when

- [x] A restart preserves a partial answer, distinguishes a deliberate skip and derives the next applicable question without a step counter.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:58Z assigned: apps-t497
- 2026-12-23T11:59Z started: Reading the restart contract and setup boundaries. The prototype will use generated inputs and isolated SQLite.
- 2026-12-23T12:00Z Using the Calendar example from spec 10. A saved selection can be unfinished, and Back must reopen the previous answer even before it changes.
  - The local branch kit/t497-app starts at f0c1236a6. Sign-in and account creation stay outside this example (Q502).
- 2026-12-23T12:03Z Created apps/onboarding with the Kit template. Only the two generated Onboarding workspace entries remain in the root lockfile.
  - The sample will ask which apps to include. Calendar and Mail each have a conditional picker so changing one choice can preserve the other.
- 2026-12-23T12:04Z The live query now derives active questions from the chosen apps and the first unfinished answer. SQLite keeps an edit separate until confirmation or cancellation.
  - Back opens a saved draft immediately. Removing an app clears only its dependent response in the same transaction.
- 2026-12-23T12:06Z Built the app screens and six canvas entries. The focused TypeScript check passed under the shared Apps lock.
  - The root lockfile diff is limited to two new entries and the canvas source matches main. No preview registration or visual verification.
- 2026-12-23T12:07Z Sent six offscreen canvas entries to Apps for review before registration.
  - The first snapshot required a named count in the localized summary. After that fix all six entries rendered in both appearances with the existing module. No owner window opened.
- 2026-12-23T12:08Z Reopened the isolated sample through the data layer in fresh Node processes. A partial calendar selection and an untouched Back edit both returned. Cancel recovered the earlier selection.
  - Skipping calendars reopened Mail with the draft intact. Removing Calendar preserved Mail and adding Calendar back asked only that question.
  - A stale action and a read-only write left the draft intact. An empty edit survived and Cancel restored the confirmed choices. No window or UI verification involved.
- 2026-12-23T12:08Z checked: A restart preserves a partial answer, distinguishes a deliberate skip and derives the next applicable question without a step counter.
- 2026-12-23T12:10Z Documented the standalone database location, disposable canvas fixtures and open sign-in boundary. The save-error fixture now clears its simulated failure on the next attempt.
  - The app-only type check and staged diff check passed. No Kit source changes.
- 2026-12-23T12:10Z Local commit e359b6f80 on kit/t497-app contains the sample, six canvas fixtures and its workspace entries. No push or CI.
  - Q502 is still open. The Apps coordinator has the request for OS and Kit to agree on ownership before sign-in and reuse of shared settings.
- 2026-12-23T12:10Z blocked: Waiting for Apps review of the offscreen design before preview registration.
- 2026-12-23T12:14Z unblocked: Apps reviewed the design and cleared registration once the canvas host matches main.
- 2026-12-23T12:14Z The preview host already had the T674 zoom fix. Applied main’s 235667e48 loader update for this preview and compared the host, loader and Kit launch packages to main.
  - The module keys match. A compatible local native module and socket paths fit. The entry title is unique. No launch or download.
- 2026-12-23T12:14Z preview: canvas kit/t497-app: Choose apps
- 2026-12-23T12:16Z Repeated the restart cases through the controller without a window. A competing SQLite lock and an interrupted dependent deletion both kept the previous answers. Retry worked.
  - Found a gap with a second connection. When it increased the schema version after launch, an old controller could still open an edit. Adding a version check under the write lock.
- 2026-12-23T12:17Z Rechecking the version under the SQLite write lock now refuses a newer schema at open and at save. Ending a process during an uncommitted sample upgrade left the original schema and draft intact.
  - Reported a Kit gap on macOS. Another process committed a change with its connection open. The watcher saw it only when that writer closed. The app refused stale writes throughout.
- 2026-12-23T12:17Z Local commit a47ab5763 adds the version check to the existing write path. The app type check and diff checks passed. The preview loader from main remains staged for the local design round only.
  - Iteration 1 is with the owner. The standalone sample has no account integration. Visual and clean-install checks still await signoff.
- 2026-12-23T14:24Z Owner, 2026-12-23
  - “Is this supposed to be the OS onboarding or a single app's setup wizard? If it's the OS onboarding, I'm going to need something more comprehensive, and probably re-use the Sand background from the lock screen, in gold color.”
- 2026-12-23T14:27Z The first drawing opened directly on Calendar and Mail. Rework it as a full OS welcome and setup sequence with gold Sand, a separate offline path and later personal choices. T864 asks about the proposed handoff. OS T863 confirms the boundary is still open.
- 2026-12-23T14:28Z Staging a separate Welcome and first-run trial with the shared gold Sand background. Preserving the existing Choose apps and restart examples. All machine and personal steps are proposed samples while T864 is open.
- 2026-12-23T14:29Z Rendered Welcome and network choices offscreen in both appearances at 1080 × 680. The draft imports a single still GoldBackground from the existing lock screen. A full-size offline choice is selected initially. Sent these two drawings for critique before building the other steps.
- 2026-12-23T14:33Z Added the staged computer and personal setup flow. Preset names keep typing and passwords out of the trial. Back keeps earlier selections. The one-time example asks for confirmation before simulated sign-in. Accessibility can enlarge instructions and increase contrast. Drawing the full sequence at two stage sizes.
