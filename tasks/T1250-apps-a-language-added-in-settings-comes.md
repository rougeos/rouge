---
id: T1250
title: Apps: a language added in Settings comes with every way to update
status: done
owner: t807-apps-service
area: os
created: 2026-12-24
updated: 2026-12-24T18:08Z
parent: T516
---

## Goal

A person adds a language in Settings. An app's own update then brings that language, but updating all apps does not, nor does the service's own round at night.

Both compare only the builds, so an app whose build is the newest makes no job, and the list says that there is no update. The app stays in the old language until its maker publishes something.

Found by T516's agent in a virtual machine on 2026-12-24, with Maps from Flathub.

## Done when

- [x] UpdateAll and the service's own round bring a language that was added, for an app and for its runtime, with no new build
- [x] List says that there is something to fetch for such an app
- [x] Test F14 shows both, and that a second round then does nothing

## Log

- 2026-12-24T05:40Z Two small things to put in with this, from Apps' reading of the interface: the row of a removal that was asked for again carries the source of the first one, and the interface's comment on when a job has a source says exactly when.
- 2026-12-24T08:05Z assigned: t807-apps-service
- 2026-12-24T08:08Z started
- 2026-12-24T08:08Z Started, on one branch with T1309: base/apps-own-source.
- 2026-12-24T08:40Z Built on the same branch, not pushed yet.
  - A translation without one of the person's languages now counts as something to fetch: for List (the app's own translation), for UpdateAll and for the service's own round (all of them, runtimes too).
  - A second round then does nothing, also for a language that a translation was never made in.
  - The two small things are in: a removal that is asked for again carries its source, and the interface says when a job has one.
  - The kept test (an app that does not say which framework it needs) is the branch's first commit.
- 2026-12-24T08:50Z Pushed as base/apps-own-source (348d064dd): the full run 51549260689 is on its way.
  - F14 has 66 checks now, and all of them pass in my VM with a silent name server.
- 2026-12-24T10:03Z Pushed with T1309 as 24dbf5196: updating all apps, the service's own round and List now see a language that was added, for an app and for its runtime.
  - An app's own translation is named too when it has more. When the languages cannot be read, List says not-known only for an app that has a translation, and updating goes on.
  - Full run 51561538174.
- 2026-12-24T18:08Z checked: UpdateAll and the service's own round bring a language that was added, for an app and for its runtime, with no new build
- 2026-12-24T18:08Z checked: List says that there is something to fetch for such an app
- 2026-12-24T18:08Z checked: Test F14 shows both, and that a second round then does nothing
- 2026-12-24T18:08Z done

## Result

On main. A language that was added comes with every way to update, for the app and its runtime, with no new build; the next round then does nothing (test F14, run 51561538174).
