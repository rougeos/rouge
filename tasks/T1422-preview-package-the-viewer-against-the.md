---
id: T1422
title: Preview — Package the viewer against the extension in the test image
status: done
owner: Preview image agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:52Z
parent: T103
---

## Goal

T1417 used the older example extension in its generated metadata. T1419 has the viewer and decoders but uses the guest’s own tools. Prepare a repeatable package using the extension branch and interface from the actual image build.

Keep it private to the trial. Do not register Preview as a default, add an OS element or change the user’s session.

## Done when

- [x] Verify the actual framework branch and interface from the build or image. Use the matching Kit package command on the T1417 app, for both target labels. Compare the declarations, modes and payloads to the first trial and identify any difference.
- [x] Give OS and Kit a reproducible handoff with exact input and output revisions, including what is needed to launch the package. Keep a packaging check distinct from a stock runtime or installed launch.

## Log

- 2026-12-24T11:44Z Read app_repo_ref from both image jobs in 51564225700 at 0f501fc3e. The workflow prints the checked-out refs.txt. Each Kit extension uses 076c9059fbde-26.08. The arm64 commit begins 3ff4d292b641 and x86_64 begins da9b76acaa19.
  - Use the framework.json that delivery/framework.bst provides to package apps. The shorter file the guest test creates for itself has different fields.
- 2026-12-24T11:47Z started
- 2026-12-24T11:48Z Both image-job records name 076c9059fbde-26.08. I will reconstruct the seven fields from the image build recipe and use the pinned Kit CLI for both architecture labels.
  - One compatibility limit needs separate checking. T1417 uses isRestorable, which the older image Kit Window does not declare. Both versions say interface 1.0. I will compare the original app dependencies with a separate build using the older Kit sources throughout.
- 2026-12-24T11:50Z I reconstructed framework.json using the seven-field printf template at 0f501fc3e and both recorded extension refs. It is not an extracted artifact. The 076c9059f CLI serves 1.0–1.0 and the bundle and package both require 1.0.
  - With the app and its JS dependencies at ef6a2a2bf, strict types passed. Two packages per architecture and two direct builds preserved the T1417 bundle ed61281241c9. The sole change among the 14 files per target was the extension version in metadata. All modes match.
- 2026-12-24T11:50Z With all Kit sources at 076c9059f, strict checking gives TS2322 at Preview line 309. That Window does not have isRestorable. The package command still writes a different bundle c0291bf945c0 and labels it 1.0. Keep this diagnostic separate.
  - The image core also lacks the restorable field. The interface number alone cannot establish the newer placement policy. This needs a Kit pin with T1367 support before an installed placement check.
- 2026-12-24T11:50Z checked: Verify the actual framework branch and interface from the build or image. Use the matching Kit package command on the T1417 app, for both target labels. Compare the declarations, modes and payloads to the first trial and identify any difference.
- 2026-12-24T11:52Z The offline handoff includes both target folders, prior and diagnostic manifests, source and runtime revisions, version and launcher requirements, and reproduction scripts. A fresh run using the root workspace dependencies matched all recorded inputs, package manifests and results.
  - OS needs one revision with the viewer and placement support, plus that extension’s build descriptor. No install, grant, launch, OS element, tracked source or default changed.
- 2026-12-24T11:52Z checked: Give OS and Kit a reproducible handoff with exact input and output revisions, including what is needed to launch the package. Keep a packaging check distinct from a stock runtime or installed launch.
- 2026-12-24T11:52Z blocked: Awaiting Apps coordinator review of the package comparison and the older Kit source mismatch.
- 2026-12-24T11:52Z unblocked
- 2026-12-24T11:52Z I checked the manifest and both sets of 14 files, including a byte comparison with T1417. I also checked the T426 change to the core interface. The published-number comparison is inactive before the first publication, so 1.0 cannot distinguish these two source revisions.
  - Sent OS, delivery and Kit the recipe, results and launch dependencies. For an installed trial, align the full app and Kit sources with a revision carrying T426 and T1367.
- 2026-12-24T11:52Z done

## Result

The two application bundles and modes stayed identical. Only the extension branch changed. Compiling every dependency at the image’s older Kit revision failed strict checking on isRestorable. No package was installed.
