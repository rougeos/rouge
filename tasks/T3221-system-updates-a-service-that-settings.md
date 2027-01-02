---
id: T3221
title: System updates: a service that Settings can ask
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:54Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Settings shows the system's version and its updates, as the owner approved on 2027-01-02 (T372, T3217, Maintenance).

The updater (rouge-update) knows all of it already: what runs, what waits for the restart, what is kept to go back to, and what was set aside. It speaks to the administrator's terminal alone. An ordinary program has nobody to ask.

What is missing is a small service between the two, as there is one for power, disks and networks. Restarting is there already (com.rougeos.Leave).

Still the owner's to choose: whether the system fetches updates by itself, and who may change it. The update channel is an open question too (Q36). The service can come first without either.

## Choice

System updates: two things for you to choose.

(1) Should the computer fetch system updates by itself? The Maintenance page that you approved has a switch for it. Today nothing is fetched by itself. I would say yes, on from the start: only on a line that is not metered, and only on mains or with at least 40% battery. It never restarts the computer by itself. An administrator can turn it off.

(2) Who may go back to the version before? It changes the system for everybody on the computer, and it brings back what the newer version had repaired. I would say an administrator only. Others see the button grayed, as with the update channel.

Already decided on 2026-12-11: everybody who is signed in may install updates, and an administrator changes the channel.

1. Both as recommended
2. Fetch by itself; everybody may go back
3. Fetch only when asked; an administrator goes back
4. Fetch only when asked; everybody may go back

## Done when

- [ ] An ordinary program reads the running version, the one that waits for a restart, the one kept, and whether there is a newer one, and is told when that changes
- [ ] It can have an update looked for and fetched, and follow how far it is; it can go back to the version kept
- [ ] Who may do which is the owner's word, written down and checked for each
- [ ] Both outside readings are done, and the calls are tried on an installed image

## Log

- 2027-01-02T09:54Z Who may do what is decided for the most part since 2026-12-11 (D112): anybody who is signed in installs updates, and an administrator changes the channel. Left for the owner: whether updates are fetched without asking, and who may go back to the version before. A design is being written.
- 2027-01-02T09:54Z started
- 2027-01-02T09:58Z Design written (a small service over the updater, five pieces); two questions for the owner. With the coordinator to read.
- 2027-01-02T09:58Z The design is read and accepted. The service can only set off five fixed jobs of the updater, and shows what it does, also when it was started from a terminal. The first piece, which shows the version and whether there is a newer one, is being built.
- 2027-01-02T09:58Z asked: System updates: two things for you to choose. (1) Should the computer fetch system updates by itself? The Maintenance page that you approved has a switch for it. Today nothing is fetched by itself. I would say yes, on from the start: only on a line that is not metered, and only on mains or with at least 40% battery. It never restarts the computer by itself. An administrator can turn it off. (2) Who may go back to the version before? It changes the system for everybody on the computer, and it brings back what the newer version had repaired. I would say an administrator only. Others see the button grayed, as with the update channel. Already decided on 2026-12-11: everybody who is signed in may install updates, and an administrator changes the channel. (1: Both as recommended; 2: Fetch by itself; everybody may go back; 3: Fetch only when asked; an administrator goes back; 4: Fetch only when asked; everybody may go back)
- 2027-01-02T10:01Z started
- 2027-01-02T10:01Z Piece 1 (version, and is there an update) begun on base/updates-service
- 2027-01-02T10:54Z Piece 1 written on base/updates-service: updater tests and service tests pass and each was seen to fail with its cause taken out; element build running, image rows written and not run
