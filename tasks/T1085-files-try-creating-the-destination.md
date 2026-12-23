---
id: T1085
title: Files — Try creating the destination folder during Save
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:33Z
parent: T659
---

## Goal

A person saving an attachment may need a new folder before choosing the final name. Try using the existing Files folder creation operation from the Save controller in a disposable trial.

Keep the draft and filter, enter only the intended folder and verify where confirmation goes. This trial uses generated files. It leaves the design and desktop route unchanged.

## Done when

- [ ] Show what happens when a person creates a folder while Save has a draft and an existing picture selected. Check the new listing and the precise destination the caller would receive.
- [ ] Check name conflicts, changing folders, caller cancellation and late replies. Keep existing entries intact. No automatic deletion or grant from creating a folder.
- [ ] Report a repeatable trial and the smallest integration step for T659. Keep the current preview, permissions and production tree unchanged.

## Log

- 2026-12-23T22:31Z started
- 2026-12-23T22:32Z createFolder opens the listed parent, uses mkdir without replacement and refreshes the parent before returning. The refreshed listing can invalidate the Save snapshot even in a successful operation. Comparing a direct update with a request-local operation that can survive its own refresh and retire on a new visit.
- 2026-12-23T22:33Z Reproduced the stale initiating snapshot after a successful mkdir. A request-local trial preserved the name and filter while entering twelve empty children and a byte-named parent’s child. A second Save saw the new listing and retained its selection, but an unchanged draft stopped reaching pinChoice after that refresh. Checking this separately from a real replacement.
