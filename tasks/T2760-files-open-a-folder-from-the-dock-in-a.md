---
id: T2760
title: Files — Open a folder from the dock in a new window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T07:26Z
blocked: Waiting for the dedicated request from Kit. The lead confirmed that only Open Folder from the dock should open a new window.
parent: T1709
---

## Goal

Follow Open Folder from the dock to Files. A person working in an existing window should keep their place when they open a folder from the dock.

## Done when

- [ ] Identify the request and agree with Kit how to distinguish it from ordinary launches and other folder requests.
- [ ] Check the first window, a second one with the original selection intact, and an unavailable folder. Check launching Files normally still works.

## Log

- 2026-12-30T07:25Z started
- 2026-12-30T07:25Z Mac reported that Open Folder in the dock should open a new window on the Air. Kit’s open request supplies only paths. There is no way for Files to tell the dock from other requesters on that path.
- 2026-12-30T07:25Z blocked: Kit is checking how the dock can request a new folder window. Today an open request contains only paths. Keep other callers’ behavior until the scope is settled.
- 2026-12-30T07:26Z Lead coordinator, December 29, 2026
  - “confirmed — keep it scoped to Dock "Open folder" opening a new Files window (via a dedicated new-window action/flag from the dock), without changing unrelated external folder requests.”
- 2026-12-30T07:26Z blocked: Waiting for the dedicated request from Kit. The lead confirmed that only Open Folder from the dock should open a new window.
