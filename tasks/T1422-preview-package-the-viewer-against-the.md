---
id: T1422
title: Preview — Package the viewer against the extension in the test image
status: queued
owner: Preview image agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:43Z
parent: T103
---

## Goal

T1417 used the older example extension in its generated metadata. T1419 has the viewer and decoders but uses the guest’s own tools. Prepare a repeatable package using the extension branch and interface from the actual image build.

Keep it private to the trial. Do not register Preview as a default, add an OS element or change the user’s session.

## Done when

- [ ] Verify the actual framework branch and interface from the build or image. Use the matching Kit package command on the T1417 app, for both target labels. Compare the declarations, modes and payloads to the first trial and identify any difference.
- [ ] Give OS and Kit a reproducible handoff with exact input and output revisions, including what is needed to launch the package. Keep a packaging check distinct from a stock runtime or installed launch.
