---
id: T931
title: Store — Check the inventory and installed access on a development image
status: queued
owner: Store delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:09Z
parent: T913
---

## Goal

OS T807 has real service answers from its image tests. Prepare a read-only check using the same List and Access calls the Store uses. Avoid Look and Refresh, which can use the network.

Keep the check under two minutes. Report counts, agreement and error kinds only, without names or paths. Leave the image and account unchanged.

The OS coordinator owns the physical machine and runs the command once the service is in the development image. T928 checks Refresh separately using saved inputs.

## Done when

- [ ] Exercise the production Store controller with the public Kit reader, including no installed app and at least one. Compare the read-only answers to the OS test records. Only List and Access may run.
- [ ] Give OS one bounded command to run under the signed-in test account. Check its JSON result on the development image and distinguish a missing service or empty inventory from a failed lookup.
