---
id: T1250
title: Apps: a language added in Settings comes with every way to update
status: in-progress
owner: t807-apps-service
area: os
created: 2026-12-24
updated: 2026-12-24T08:08Z
parent: T516
---

## Goal

A person adds a language in Settings. An app's own update then brings that language, but updating all apps does not, nor does the service's own round at night.

Both compare only the builds, so an app whose build is the newest makes no job, and the list says that there is no update. The app stays in the old language until its maker publishes something.

Found by T516's agent in a virtual machine on 2026-12-24, with Maps from Flathub.

## Done when

- [ ] UpdateAll and the service's own round bring a language that was added, for an app and for its runtime, with no new build
- [ ] List says that there is something to fetch for such an app
- [ ] Test F14 shows both, and that a second round then does nothing

## Log

- 2026-12-24T05:40Z Two small things to put in with this, from Apps' reading of the interface: the row of a removal that was asked for again carries the source of the first one, and the interface's comment on when a job has a source says exactly when.
- 2026-12-24T08:05Z assigned: t807-apps-service
- 2026-12-24T08:08Z started
- 2026-12-24T08:08Z Started, on one branch with T1309: base/apps-own-source.
