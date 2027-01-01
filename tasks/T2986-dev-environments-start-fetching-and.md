---
id: T2986
title: Dev environments: start fetching and preparing an environment as soon as it is created
status: queued
owner: t2986-early-fetch
area: os
created: 2027-01-01
updated: 2027-01-01T02:34Z
parent: T2867
---

## Goal

Start downloading the base image and preparing a dev environment immediately when it is created (both when turning on Developer Mode auto-creates the first environment and when a person creates an environment in Settings), instead of waiting until Terminal or an app first opens a session.

Owner, 2026-12-31:

"Could we start building the env as soon as it's created?"

Details:
- Reuse the existing background Fetch(environment) machinery (os/services/environments/src/env/image.rs) and List setup-state reporting (fetching / ready / failed) so Terminal (T2872) and Settings seamlessly attach to an in-progress preparation.
- Check metered-network handling cleanly (for example, start automatically on unmetered connections; on metered connections, defer until first use or explicit Fetch/Retry, matching our metered-network rules).
- Update specs/43-dev-environments.md (replacing the "nothing runs until used" line for initial image preparation) and os/services/environments/README.md.

## Done when

- [ ] Trigger background Fetch/preparation automatically on environment Create and on first-environment creation when Developer Mode turns on (respecting metered-network policy)
- [ ] Verify Terminal (T2872) attaches cleanly to an already-fetching environment and opens the shell as soon as preparation finishes
- [ ] Update specs/43-dev-environments.md and os/services/environments/README.md

## Log

- 2027-01-01T02:34Z assigned: t2986-early-fetch
- 2027-01-01T02:34Z Coordinator: how it will behave.
  - The download starts when the environment is made: by Settings, or by turning on Developer Mode.
  - On a metered connection it waits for the person's first use, and says that this is why.
  - With no network at that moment it is tried again at the next sign-in or the next time somebody looks, never in a loop.
  - A download that the person stopped is not started again by itself.
