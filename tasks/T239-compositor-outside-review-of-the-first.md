---
id: T239
title: Compositor: outside review of the first stage before it enters an image
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-19
updated: 2026-12-19T03:21Z
---

## Goal

Before our compositor (desktop/compositor/, T236) enters an image: a review by two outside harnesses, one reading for correctness and one for security, as the working rules ask for anything that every local process can reach. The compositor is the boundary between apps: what one client can learn about or do to another, what a hostile client can do to the compositor (requests out of order, huge sizes, floods, a client that never reads), the control socket, the session's side (environment, notify socket, files in the runtime folder). The material is sent with the project's names replaced and nothing but the crate's sources. Findings that are real become fixes on a branch, each with a check where one can hold it.

## Done when

- [ ] Both reviews run and read by the coordinator; each finding judged real or not, with the reason.
- [ ] The real ones fixed and on main, with checks.

## Log

- 2026-12-19T03:21Z Started: the crate's sources (2,878 lines) copied to a neutral scratch folder with the project's names replaced and a self-contained brief; two outside harnesses reading it, one for correctness and one for security, each with its input closed. Their output is read by the coordinator when they end (a wait of 40 minutes at most).
- 2026-12-19T03:21Z started
