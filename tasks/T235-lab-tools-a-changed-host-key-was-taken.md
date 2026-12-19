---
id: T235
title: Lab tools: a changed host key was taken for a dead machine and the power was cut
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T02:31Z
---

## Goal

The lab's update tool never cuts power to a machine that is running: a changed SSH host key is told apart from a machine that does not answer

## Done when

- [ ] lab/update.sh and lab/ssh.sh tell 'host key changed' from 'no SSH', say which, and never power-cycle for the first; the expected change (the first start of a dev image, before its key is on the disk) is handled without a person
- [ ] Rehearsed in QEMU as the tool's header describes, with the result in the task's log

## Log

- 2026-12-19T02:25Z started
- 2026-12-19T02:31Z Design: lab/ssh.sh probe classifies one connection by ssh's exit status 255 and its own whole message lines (host-key-changed / key-refused / no-ssh). update.sh: a changed host key returns at once, nothing typed, never a power cut; power is cut only when no SSH server answered at all. Before the restart, update.sh adds the lab key to the ESP (install-key now keeps keys already there) and asks the machine, over the checked connection, whether its host key survives a restart (dev door + keys-given at this start + /run key equal to the machine area's). If not, the first connection after the restart (or after a power cut) may record the new key, once: forget, record, print it next to the machine's own 'rouge-dev: SSH host key' line, refuse if the two differ, keep a KVM picture. Any other change refuses and stops (exit 3). Not chosen: pre-pinning the next key by writing it into the machine area from outside (ties the lab tool to the image's internals; does not cover a fallback to an old-kind image). Commit c0041ff2.
