---
id: T1422
title: Preview — Package the viewer against the extension in the test image
status: in-progress
owner: Preview image agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:48Z
parent: T103
---

## Goal

T1417 used the older example extension in its generated metadata. T1419 has the viewer and decoders but uses the guest’s own tools. Prepare a repeatable package using the extension branch and interface from the actual image build.

Keep it private to the trial. Do not register Preview as a default, add an OS element or change the user’s session.

## Done when

- [ ] Verify the actual framework branch and interface from the build or image. Use the matching Kit package command on the T1417 app, for both target labels. Compare the declarations, modes and payloads to the first trial and identify any difference.
- [ ] Give OS and Kit a reproducible handoff with exact input and output revisions, including what is needed to launch the package. Keep a packaging check distinct from a stock runtime or installed launch.

## Log

- 2026-12-24T11:44Z Read app_repo_ref from both image jobs in 51564225700 at 0f501fc3e. The workflow prints the checked-out refs.txt. Each Kit extension uses 076c9059fbde-26.08. The arm64 commit begins 3ff4d292b641 and x86_64 begins da9b76acaa19.
  - Use the framework.json that delivery/framework.bst provides to package apps. The shorter file the guest test creates for itself has different fields.
- 2026-12-24T11:47Z started
- 2026-12-24T11:48Z Both image-job records name 076c9059fbde-26.08. I will reconstruct the seven fields from the image build recipe and use the pinned Kit CLI for both architecture labels.
  - One compatibility limit needs separate checking. T1417 uses isRestorable, which the older image Kit Window does not declare. Both versions say interface 1.0. I will compare the original app dependencies with a separate build using the older Kit sources throughout.
