---
id: T2312
title: Our own apps are updated between releases: the rule for our ids also accepts what our key signed
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T06:41Z
parent: T515
---

## Goal

Our own apps are updated between two releases of the system, into the person's account (D191, D410, the owner). The store is one of them.

The rule that keeps our app ids for our own apps (T527) is built in its first half: such an app starts, and is installed, only from the image. A newer copy from our own signed source is refused too.

This task builds the second half: a copy of one of our apps that our key signed may be installed into an account, and starts from there.

Until it is on main, our apps change with the system's updates only.

What has to know our signature:

- the check at a start, in our Flatpak;
- the service that installs apps, which also checks who calls it once the store itself may come from an account;
- the step at sign-in that removes a copy older than the image's (T515).

A copy in an account lies where the person's own programs can write. So the check has to be of what is there at the start, and not only of what was downloaded.

It waits for T527 on main, for the image's own installation (T515, second stage), and for where our source is served from and signed (T245).

## Done when

- [ ] A page of one screen: what is checked, when, and what it costs at a start, accepted by the coordinator before anything is built
- [ ] An app of ours in a newer version, signed with a test key, is installed into an account and runs; the image's older copy runs again once it is removed
- [ ] The same app signed by another key, unsigned, or changed after its install does not start, and the image's copy starts in its place
- [ ] The store itself is updated this way, and the service still accepts it
- [ ] Both outside readers have read it before it lands
- [ ] Spec 03 and os/docs/apps.md say it, and Apps is told
