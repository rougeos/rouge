---
id: T2653
title: Encrypted system area: the services' own limits fit into the limit above them
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
---

## Goal

Each service has a folder with a limit of its own in the encrypted system area. All of these folders together have a limit above them, 6 MB (`os/files/machine-area/rouge-machine-area`).

The single limits now add up to about 9.5 MB, since services were added one by one. The area itself holds 128 MB, so there is room to set them right.

Either the limit above follows from the single ones, or the build says when they no longer fit.

## Done when

- [x] The limit above is at least the sum of the single ones, or a page says why not
- [x] A check fails when a new service's limit no longer fits, seen red once

## Log

- 2026-12-29T23:25Z started
- 2026-12-29T23:42Z The services' limit now follows from what each service declares, plus 1 MiB, and a source check holds the fit. Tried in a virtual machine: an existing area got the new limit with its files unchanged. Committed on a local branch, awaiting review.
- 2026-12-29T23:45Z Read and accepted for image 31. The limit for all services together is computed from what each declares, and 8 MiB in place of 16 stay for the accounts' small records.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: The limit above is at least the sum of the single ones, or a page says why not
- 2026-12-30T14:39Z checked: A check fails when a new service's limit no longer fits, seen red once
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). The limit above the services follows from what each declares, and a check holds the fit.
