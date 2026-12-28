---
id: T1928
title: Agents: the service that offers an app's actions to an agent
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T10:05Z
parent: T1613
---

## Goal

The system's part of how agents use apps: one service for each person that holds the tools an agent sees, the permissions, the log and the stop (spec 38 and D437).

It comes after the framework's declaration, which is what it offers to agents. Until the question, the mark and the stop exist (piece 5), it is in test images only, with its permissions in a file.

## Done when

- [ ] In a test image an agent in a closed environment finds what two of our apps declare, runs an action and reads an answer; an app that was not allowed gives nothing
- [ ] Nothing but the environment's own socket leads to it, no app can call another through it, and it has read limits for memory, calls and message sizes
- [ ] Both outside readings are done before it merges
- [ ] Tried: which apps of the most used ones open a second window in a running copy, and which pass on the token of the start that opened it

## Log

- 2026-12-27T10:02Z Kit's page on the agent's own desktop (T1927) is read for the base's side. The service fits its place: started by the compositor, from the image's folder only.
  - A start is made only where it can end in a window of the agent's own: while the person has the app open, only if the app's desktop file names an action for a new window.
  - A file dialog is not the agent's to use (proposed): choosing a file is itself a permission. It waits for the person.
  - A window's tree is found by its sandbox's instance, and between two that look alike by changing the size of the agent's.
  - Asked with this task: the one question on the bus that Firefox, Chromium and Electron need to show their controls is closed today, and opening it is the owner's ruling.
  - An app that only an agent has open counts as in use for memory, updates and a restart.
- 2026-12-27T10:05Z Kit's page is final for both outside readings (kit/t1927-agents-desktop 72870f45a, sections 6 and 8). Its two questions go to the owner now. This task's design is written after the answers, and read together with those sections.
