---
id: T3221
title: System updates: a service that Settings can ask
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T09:25Z
---

## Goal

Settings shows the system's version and its updates, as the owner approved on 2027-01-02 (T372, T3217, Maintenance).

The updater (rouge-update) knows all of it already: what runs, what waits for the restart, what is kept to go back to, and what was set aside. It speaks to the administrator's terminal alone. An ordinary program has nobody to ask.

What is missing is a small service between the two, as there is one for power, disks and networks. Restarting is there already (com.rougeos.Leave).

Still the owner's to choose: whether the system fetches updates by itself, and who may change it. The update channel is an open question too (Q36). The service can come first without either.

## Done when

- [ ] An ordinary program reads the running version, the one that waits for a restart, the one kept, and whether there is a newer one, and is told when that changes
- [ ] It can have an update looked for and fetched, and follow how far it is; it can go back to the version kept
- [ ] Who may do which is the owner's word, written down and checked for each
- [ ] Both outside readings are done, and the calls are tried on an installed image
