---
id: T1499
title: CI: the image checks move out of base.yml
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-29T03:28Z
parent: T1389
---

## Goal

The shell of the step "Lint and measure" becomes os/tools/lint-images, so that a new image check is no edit of base.yml and can be run by hand against a loaded image.

When: on a day with no other branch editing base.yml.

## Done when

- [ ] The step calls the tool and holds no check of its own; the shell moved unchanged.
- [ ] A run with the lint word gives the same out/image-*.txt and out/lint-*.txt as the run before it, apart from hashes and sizes.
- [ ] A planted fault in a scratch commit fails the step.
- [ ] os/README.md says where a new image check goes.

## Log

- 2026-12-29T03:28Z started
- 2026-12-29T03:28Z Branch base/lint-images from the twenty-third joint branch. The step takes only the architecture from the workflow, and PRODUCTS and NVIDIA_IMAGE from earlier steps; one test list (machine-secret's) names base.yml for a line that moves.
