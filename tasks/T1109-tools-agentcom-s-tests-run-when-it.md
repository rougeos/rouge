---
id: T1109
title: Tools: agentcom's tests run when it changes
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T23:33Z
---

## Goal

The 16 tests of tools/agentcom run by themselves when it changes. Today no workflow runs them (found by the framework's side on 2026-12-23).

A short job on a hosted Linux runner, only when a file of tools/agentcom changes.

## Done when

- [x] A change of tools/agentcom starts its tests, and nothing else starts them

## Log

- 2026-12-23T23:33Z checked: A change of tools/agentcom starts its tests, and nothing else starts them
- 2026-12-23T23:33Z On main: .github/workflows/tools.yml. Half a minute on a hosted Linux runner (run 51464272325), only when a file of the tool or the workflow changes.
- 2026-12-23T23:33Z done
