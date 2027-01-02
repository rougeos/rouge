---
id: T3073
title: Flatport: every account's source names its collection
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T23:25Z
parent: T2890
---

## Goal

Flatport's repository has a name of its own now, org.flatport.Stable, which each app and its list carry. A source that knows this name takes only what was published for it.

The published description of the source has the name. The one in our image does not, and our script and our service, which write and check the source in every account, do not know it yet.

Flatpak may treat the signature of the list otherwise once a source has such a name. Both signatures, the apps' and the list's, stay required.

## Done when

- [ ] A new account and one from before both have the name after an update, and install and update from Flatport
- [ ] An app or a list without the name is refused, shown by a test
- [ ] The signature of the list is still required, shown by a test

## Log

- 2027-01-01T15:59Z The Flatport side tried it with Flatpak 1.18.1: a source added with the name keeps both signatures required, the apps' and the list's. Our service's check can stay as it is; to be shown again with our own Flatpak.
- 2027-01-01T18:00Z assigned: agent-collection
- 2027-01-01T18:01Z started
- 2027-01-01T18:12Z The change is committed on base/flatport-collection, not pushed: the source in every account names the collection, an account from before gets it at sign-in, and a build not published under it is refused (the apps service says BadSignature).
  - Tried with our patched Flatpak: service tests pass (230 and 3); the new ones are red without the change. The image rows (F30) have not run: a run with the accounts word is needed.
  - One point about the second Done-when item is with the coordinator.
- 2027-01-01T18:13Z Written, read and pushed (c064ae49c2); its run on an image goes (53178771929). Every account gets the name at its first sign-in after the update, and an app that was not published under it is refused. The list of apps is held by its signature, as before. Before it lands, the Flatpak side checks that every build in the live repository carries the name. Planned for image 43.
- 2027-01-01T18:18Z The Flatpak side looked at the live repository: all 506 builds and lists carry the name, so no app is shut out by the change. Publishing there now stops when one lacks it.
  - Review points repaired: a name written in another way stops the image's build, and a server's error keeps its own reason. The service's tests pass (230 and 3). The run on an image goes on with the commit before.
- 2027-01-01T18:30Z In image 43's full run with desktop 93: a539ce1503, run 53180804205.
- 2027-01-01T19:14Z The image run is green: 16 jobs, the apps' sources among them. Two small repairs after it were checked by the service's own tests, and image 43's full run has them.
- 2027-01-01T20:56Z On main with image 43 (f5bb38cc0f). To be looked at on both machines once the image is released.
- 2027-01-01T22:32Z Image 43 is released and has it. It is looked at on the M1 Air once that runs image 43; the test PC is the owner's for now.
- 2027-01-01T23:25Z assigned: os-coordinator
