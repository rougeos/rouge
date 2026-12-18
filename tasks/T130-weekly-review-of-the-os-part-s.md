---
id: T130
title: Weekly review of the OS part's organization: week of 2026-12-14
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T02:05Z
---

## Goal

The weekly review of how the OS part of the repository is organized (AGENTS.md, Coordinator responsibilities; owner, 2026-12-18: "the coordinator is responsible for repo organization and should schedule these tasks unprompted from time to time (at least once a week)"). First one for the OS part. An agent reads the whole of it (os/, lab/, the OS workflows under .github/workflows, the OS tools, the OS specs and decision records, reference/) and says what is out of place: code or files in the wrong folder, a thing done twice, files grown too large (the test suites, base.yml), names that disagree, tools and tests and docs without a rule for where they live, docs and specs that no longer match the code, leftovers of finished work (workflows for branches that no longer exist, old branch names in triggers). It ends in a ranked list and a plan in small stages, each of which changes no behaviour and can land between other work without breaking the branches in flight.

## Done when

- [ ] A ranked list of what is out of place, with a plan in small stages, read by the coordinator
- [ ] The stages worth doing are tasks, or done
