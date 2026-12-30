---
id: T1499
title: CI: the image checks move out of base.yml
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-29T20:31Z
parent: T1389
---

## Goal

The shell of the step "Lint and measure" becomes os/tools/lint-images, so that a new image check is no edit of base.yml and can be run by hand against a loaded image.

When: on a day with no other branch editing base.yml.

## Done when

- [ ] The step calls the tool and holds no check of its own; the shell moved unchanged.
- [ ] A run with the lint word gives the same out/image-*.txt and out/lint-*.txt as the run before it, apart from hashes and sizes.
- [x] A planted fault in a scratch commit fails the step.
- [ ] os/README.md says where a new image check goes.

## Log

- 2026-12-29T03:28Z started
- 2026-12-29T03:28Z Branch base/lint-images from the twenty-third joint branch. The step takes only the architecture from the workflow, and PRODUCTS and NVIDIA_IMAGE from earlier steps; one test list (machine-secret's) names base.yml for a line that moves.
- 2026-12-29T04:17Z Moved, local only (not pushed): 243 lines of shell, two differ (the architecture is an argument; PRODUCTS is required). check-sources on the Mac: 38 passed, 4 need Linux. A second local branch, base/lint-images-red, makes the panic-restart check fail on purpose. Left: a lint run of each, and one row of os/README.md's test table that still says the checks are shell in the workflow.
- 2026-12-29T04:21Z Accepted by the coordinator. Test table row of os/README.md put right. Heads: base/lint-images bcfbad293e, base/lint-images-red d698892510 (its head names the x86_64 lint; waits for the coordinator's push). The green side has no run of its own: the branch goes into the twenty-fourth joint branch, and compare.sh then runs its reports against the twenty-third's.
- 2026-12-29T04:22Z Both branches are read: base/lint-images bcfbad293e (the move) goes with the twenty-fourth, whose full run lints both images; its reports are then compared with the twenty-third's. base/lint-images-red d698892510 (a planted fault) is pushed once the twenty-third is on main.
- 2026-12-29T08:48Z The image checks run from a program of their own since the twenty-fourth image. Their reports on x86_64 say the same as before it, apart from what the image itself gained. Left: the same comparison on aarch64 from main's run, and a run in which a planted fault turns the lint red.
- 2026-12-29T18:55Z Trial prepared: the scratch branch is brought up to main and now installs the TEST image's install command without its run bit.
- 2026-12-29T18:56Z Trial pushed with the lint word alone (c4c5a50d17, base/lint-images-red); the run's lint step is expected to stop at the install command.
- 2026-12-29T19:50Z The trial's run 52590972145 was still building the images at 19:50Z, so its lint step has not run; the line that fails it is still to be read.
- 2026-12-29T20:31Z checked: A planted fault in a scratch commit fails the step.
- 2026-12-29T20:31Z A planted fault (the install command without its run bit) made the step fail with that one line, and nothing else failed (run 52590972145).
