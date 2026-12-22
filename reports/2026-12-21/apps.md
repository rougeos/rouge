---
date: 2026-12-21
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-21

## In short

Apps took over its board from Kit. The first-party app plan now identifies a first useful version of each app and its dependencies.

The first build awaits the owner's choice. I recommend Files, then Notes. The day's work was design and source review. No new app is ready to run.

## Landed on main

- T387 and T388 mapped the existing designs and checked the generator, preview and packaging paths. Kit is moving the workspace to support apps at the repository root.
- T391 and T392 traced synchronous SQLite reads and writes in the reference app and compared them with Kit. Spec 10 describes how to check the first frame after a commit and preserve databases across upgrades.
- T398 and T405 produced proposals for independently updated Settings pages and account adapters. The review included OS and Kit. The two-way connection to a provider still needs a trial.
- T412 added checks for drafts, onboarding and window restoration. We reviewed sources and tracked the desktop work in T423 and T426. No restart or upgrade test ran.

## Decided

- Changes in a local transaction must reach all affected views in the next render (D70).
- Mail uses protocol adapters selected by account. Support multiple accounts per provider wherever possible. Our services use the signed-in system account (D500).
- Apps should recover the user's work and the desktop should bring back apps and windows after restarting (D501).

## Waiting on the owner

- T118 asks which app to build first.
- T398 asks how much freedom a provider should have to draw a Settings page. I recommend trying standard Kit controls.
- T405 asks how protocol adapters should ship. I recommend independently updated signed Flatpaks.

## Problems and bottlenecks

The Messages prototype keeps one draft across conversations. Changing conversations can carry the previous text into a different thread. The real app needs a separate draft per account and conversation, tested across a restart.

The compositor currently drives one display. T423 and T426 track the design for matching and restoring windows before we can test a two-display restart.

## Next

Start the chosen app with real data and check what survives reopening. Keep the first run independent of the registry and packaging trials.
