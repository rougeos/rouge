---
id: T2591
title: Portal: its unit starts one command, so that its private network holds
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
---

## Goal

The desktop's portal runs with no network of its own again.

Seen in image 25's full run (test G22): the unit has an `ExecStartPre=` line since T109, which removes the list of held drives. A person's service manager makes the private network for the first command, and the second one cannot join it. systemd then starts the portal without it and only writes a warning.

The guide for services says so already (os/docs/service.md, "The per-user unit"): one command, no `ExecStartPre=`, with `PrivateNetwork=` or `PrivateIPC=`.

Wanted: the program removes or rewrites `holds.json` itself as it starts, and the line goes.

Until then the base takes the line out with a drop-in, `os/files/services/portal/50-rouge-one-command.conf`. It goes with the pin that brings the repaired unit.

## Log

- 2026-12-29T11:05Z assigned: t2591-portal-one-command
- 2026-12-29T11:08Z Committed 3962699af1 on kit/t2591-portal-one-command: the ExecStartPre= line is gone, the program removes holds.json before it takes its name, check.py holds our units to one command. Hosted jobs gh-52507585439 (arm64) and gh-52507601761 (x86_64) started.
- 2026-12-29T11:14Z Head 0d008627b1. Hosted jobs gh-52507585439 (arm64) and gh-52507601761 (x86_64) passed: unit tests, clippy, check.py 124 PASS 0 FAIL (without the front end), two awake steps 29 PASS 0 FAIL. Ready for the coordinator.
- 2026-12-29T11:15Z Read by the coordinator and taken for the 72nd build (kit/t2591-portal-one-command, 0d008627b1).
  - The portal clears its list of held drives itself as it starts, before it answers anything; a second copy leaves the first one's list alone.
  - On both processors 124 and 29 checks passed, and three faults put back were each seen red (gh-52507585439, gh-52507601761).
  - Left: the whole desktop run of the build, and the base's own test on an image.
- 2026-12-29T11:15Z assigned: kit-coordinator
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). Each unit of the portal has one command, and it clears its own list of held drives as it starts. The base's own test sees it in image 28.
