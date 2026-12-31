---
id: T2940
title: Environments: the library gives apps the images and the apps that can be linked
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T11:37Z
parent: T2937
---

## Goal

Settings lets a person choose the Linux of a new development environment, and shows which one an existing environment has (T2726). The service gets the calls for it in T2937, for image 37.

The library that apps use does not pass these on yet. It also leaves out the image that the service already names for each environment.

It starts when the service's calls are final.

## Done when

- [ ] The list says which image each environment was made with
- [ ] Settings can read the images to choose from, with the default marked, and make an environment with one of them
- [ ] Settings can read which installed apps can be linked
- [ ] The fake service answers all of it, a service without these calls is told apart from an empty answer, and Apps is told
