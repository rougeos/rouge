---
id: T235
title: Lab tools: a changed host key was taken for a dead machine and the power was cut
status: done
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T07:52Z
---

## Goal

The lab's update tool never cuts power to a machine that is running: a changed SSH host key is told apart from a machine that does not answer

## Done when

- [x] lab/update.sh and lab/ssh.sh tell 'host key changed' from 'no SSH', say which, and never power-cycle for the first;
  - the expected change (the first start of a dev image, before its key is on the disk) is handled without a person
- [x] Rehearsed in QEMU as the tool's header describes, with the result in the task's log

## Log

- 2026-12-19T02:25Z started
- 2026-12-19T02:31Z Design: lab/ssh.sh probe classifies one connection by ssh's exit status 255 and its own whole message lines (host-key-changed / key-refused / no-ssh). update.sh: a changed host key returns at once, nothing typed, never a power cut;
  - power is cut only when no SSH server answered at all.
  - Before the restart, update.sh adds the lab key to the ESP (install-key now keeps keys already there) and asks the machine, over the checked connection, whether its host key survives a restart (dev door + keys-given at this start + /run key equal to the machine area's).
  - If not, the first connection after the restart (or after a power cut) may record the new key, once: forget, record, print it next to the machine's own 'rouge-dev: SSH host key' line, refuse if the two differ, keep a KVM picture.
  - Any other change refuses and stops (exit 3).
  - Not chosen: pre-pinning the next key by writing it into the machine area from outside (ties the lab tool to the image's internals; does not cover a fallback to an old-kind image). Commit c0041ff2.
- 2026-12-19T03:12Z Rehearsal in QEMU on the Mac (aarch64, HVF, swtpm; os/tools/mac-vm with its own folder; LAB_HOST/LAB_SSH_PORT/LAB_TYPE on the serial console/LAB_POWER_CYCLE killing and restarting QEMU),
  - image A = TEST image of base run 50328970116 (the old kind: no dev door, host keys made in /etc at every start), target = TEST/dev image of run 50425448809 served from a local registry, both sealed with one throwaway key set (deleted after).
  - First try (c0041ff2) reproduced the lab fault exactly: probe said no-ssh where ssh had said 'Host key verification failed.', because ssh ends its own messages with CR LF; fixed in 9ac7e389.
  - Second try: the new check refused, because the recorded fingerprint was read from the wrong field (the key type); fixed in 3c8afdaa.
  - Third try, from the same clean disk: install-key on A, 'the host key will change', restart, the new host key recorded once (SHA256:PHa+S7sP...) and equal to the machine's own 'rouge-dev: SSH host key' line, back after 20 s, unpinned, running the dev image;
  - exit 0, nothing typed, no power cut. Then on the dev image: the check says 'kept', and after a restart SSH answered with the same host key.
  - A forged host key at the update's start (a real other ED25519 key recorded for the machine): exit 3 in 1 s, 'THE MACHINE'S SSH HOST KEY CHANGED', nothing typed, nothing sent, no power cut.
  - Not rehearsed end to end: a host key that changes across a restart that was to keep it (needs a second target image; same branch of host_key_changed, refuses with exit 3), and a failed update falling back to an old-kind image (the one recorded change then happens on the fallback).
  - Test F (hang, noroot: power cut, then the kept host key) runs against these tools in updates run 50436170705 (dispatched on base/lab-tools against base run 50425448809).
- 2026-12-19T03:31Z Updates run 50436170705 (dispatched on base/lab-tools at 3c8afdaa against base run 50425448809): success;
  - updates F (x86_64) passed, both hang and noroot (each: UPDATE FAILED, machine back on A, nothing typed on A, with the power cut for the hang), MS passed.
  - Branch pushed: base/lab-tools, three [skip ci] commits on origin/main (c0041ff2, 9ac7e389, 3c8afdaa); lab tools only, os/tests/updates.py unchanged.
- 2026-12-19T03:32Z Coordinator: read the diff (the probe's three cases from ssh's own exit status and whole message lines; the power is cut only when no SSH server answers; the one expected change is recorded once and compared with the machine's own line).
  - Merged to main. On the lab desktop: probe printed ok; with another key recorded for the machine in a scratch copy of the list it printed host-key-changed and sent nothing.
  - The update itself is run with the next lab image
- 2026-12-19T03:32Z checked: lab/update.sh and lab/ssh.sh tell 'host key changed' from 'no SSH', say which, and never power-cycle for the first;
  - the expected change (the first start of a dev image, before its key is on the disk) is handled without a person
- 2026-12-19T03:32Z checked: Rehearsed in QEMU as the tool's header describes, with the result in the task's log
- 2026-12-19T03:32Z done
- 2026-12-19T07:52Z First real use, 2026-12-19 07:50 UTC: lab/update.sh took the lab desktop to main's image in 43 s (restart 35 s), said the host key is kept in the machine area, and the key was the same after the restart;
  - nothing was typed and no power cut
