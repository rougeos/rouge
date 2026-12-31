---
id: T2355
title: Dev environments: our service answers the name that apps ask for host commands
status: done
owner: t2355-host-commands
area: os
created: 2026-12-28
updated: 2026-12-29T00:02Z
parent: T826
---

## Goal

The name that apps use to run commands on the computer belongs to a service of ours, and nothing runs on the computer through it (D457).

## Done when

- [x] Our service owns the name and answers what starting an app needs
- [x] Flatpak's own helper for it is not in the image, and every build checks who owns the name
- [x] Every test with apps stays green

## Log

- 2026-12-28T12:46Z assigned: t826-dev-env
- 2026-12-28T12:46Z started
- 2026-12-28T12:50Z Begun: who asks Flatpak's helper for a session was read (only the start of an app). The half page is unfinished; memory per person is still to be measured.
- 2026-12-28T12:58Z Taken over. Now: what an app sees of the computer's certificates, checked on main's TEST image in a VM, and memory and start time; then the page.
- 2026-12-28T13:09Z assigned: t2355-host-commands
- 2026-12-28T13:23Z Waiting over 20 minutes for the one heavy slot of the Mac to make the test VM's disk; several jobs are queued before it.
- 2026-12-28T14:32Z The page before any code is written and goes to the coordinator. Seen on main's image: apps need the certificate socket Flatpak's helper gives; without it GnuTLS and NSS refuse an added certificate. No code yet.
- 2026-12-28T15:03Z Code written on base/t2355 (9240a735d, not pushed): it compiles, unit tests and source checks pass. Still to do: F32 in the image, counting an app's connections, timing the certificate socket, the page's fallback lines.
- 2026-12-28T15:04Z Coordinator approved 9240a735d. Now: F32, the every-image check, the units in a VM, connection counts and start time.
- 2026-12-28T15:14Z F32 and the every-image check are written (base/t2355, not pushed). Waiting for room to start a test VM: the two other machines on the Mac fill the 4 GB it allows.
- 2026-12-28T15:17Z Measured: a certificate connection takes about 25 ms with a hardened unit each, against 1-2 ms with a p11-kit server, over the bound set for an app's start. Waiting for the coordinator's choice before going on.
- 2026-12-28T15:26Z Certificate socket: now p11-kit's own server in one hardened user unit behind our socket, in place of a unit for each connection. In trial units: a client that held a connection kept working over a kill, a restart and a stop; a handshake takes about 1 ms. Local commits only; not yet built into an image or run in a VM.
- 2026-12-28T15:29Z The service's second half is read: upstream's own certificate server in one locked unit. Next is its first run on an image.
- 2026-12-28T15:31Z Merged the nineteenth's main form, and the certificate server now sees nothing of the person's folders (tried in a trial unit: a client still lists the trust store). Branch pushed at b0687eb30 for an image and accounts run, which is F32's first; not yet read.
- 2026-12-28T16:20Z In a virtual machine, with our files laid over a TEST image: the image test of this piece (F32) passes, and each part was seen failing with its repair taken out or against Flatpak's helper. A warm app start costs about 2 ms more than with the helper; the first start of a session about 17 to 34 ms more. A headless Chromium and a headless LibreOffice each hold one certificate connection. Two faults of the test itself are repaired locally, not yet pushed.
- 2026-12-28T17:13Z The image run's accounts rows were red from one fault of this piece's own test: after signing the test person out and in, it did not start their session again, and ten later checks had none. The repair is pushed without an image build; the accounts tests run again on the same image (run 52345068590).
- 2026-12-28T17:47Z The test of the service is repaired and green; one more run on a new image is due.
- 2026-12-28T18:42Z Merged the twenty-first with tonight's test repairs and pushed for a new image run with the accounts tests (52360623661).
- 2026-12-28T18:42Z The image run has begun: 52360623661, on the state that lands tonight with this piece on top. 41 source checks pass.
- 2026-12-28T20:05Z checked: Our service owns the name and answers what starting an app needs
- 2026-12-28T20:05Z checked: Flatpak's own helper for it is not in the image, and every build checks who owns the name
- 2026-12-28T20:05Z Image and accounts run 52360623661 on d629854fd: all green. F32 passes on x86_64: our service owns the name, a running app follows the zone and resolver and keeps the computer's certificates over a kill and a stop, host commands are refused and none ran, without the certificate server or the service an app still starts, and after a new sign-in no old helper runs. Its neighbours F14, F30 and F31 pass, as do all 235 accounts rows. Every image in the run passes the check on who owns the name. The third item stays open: the integrity tests, some of which start apps, were not asked for in this run. SV-after is green because the merge brought the repair that stops Bluetooth before BlueZ in that test.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T22:03Z Finished on its branch and part of the twenty-second joint version, whose final run is under way (base run 52393649404).
- 2026-12-28T23:43Z In the twenty-second joint branch, whose second full run is going (52404729987). It is on main when that lands.
- 2026-12-29T00:02Z checked: Every test with apps stays green
- 2026-12-29T00:02Z done

## Result

On main (463cddb27f, full run 52404729987). Our service answers the name that apps ask for host commands, and runs none yet. The links between apps and environments are T2356.
