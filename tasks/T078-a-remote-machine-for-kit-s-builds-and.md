---
id: T078
title: A remote machine for kit's builds and checks
status: in-progress
owner: infrastructure agent
area: kit
created: 2026-12-17
updated: 2026-12-17T21:28Z
---

## Goal

The owner has provided a second machine, reached with their remote tool, for remote builds (2026-12-17: not the full Linux build machine yet, but it should already help). Agents and the coordinator can run kit's builds and targeted checks there instead of on the owner's laptop, with one command, and a run there keeps going when the laptop sleeps.

## Done when

- [ ] A Linux environment on the remote machine that matches the workflow's container, with the toolchain inside it and nothing installed on the machine itself.
- [ ] One command runs a given branch's build or checks there and returns the output and exit status; a run survives the laptop sleeping and its result can be read afterwards.
- [ ] Measured: a cold and a warm build and one suite, against the laptop's build machine.
- [ ] Written down for agents (how to use it, its limits) with no machine names or paths in tracked files.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T21:28Z started
