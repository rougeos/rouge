---
id: T1057
title: Files — Try the shared PDF reader inside the Quick Look selection path
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:27Z
parent: T650
---

## Goal

T1010 measured the reader separately. The current panel stops before opening a PDF. Try one page through the existing Quick Look path in an isolated copy. Use the same public reader as Preview.

This is a feasibility check for Q163. Leave the design round, file type choices and any public Kit changes open.

## Done when

- [ ] Compare the existing path with the trial using generated documents and images. Record what opens and how long it takes to hand over the first page.
- [ ] Follow a rapid selection change, same-name replacement, closing, an unreadable page and an unsupported file. Check that no old result appears under a new name and resources are released.
- [ ] Identify any missing public interface and the smallest next step. Record repeatable evidence and what remains unmeasured in a window.

## Log

- 2026-12-23T21:27Z started: Checking the existing T1010 inputs and reader. The rehearsal stays under build/t1057 with generated files, no network and no visible preview.
