---
id: T3171
title: Software: toolbar refresh button should fetch updated remote catalogs
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T01:05Z
parent: T508
---

## Goal

Clicking the refresh icon in Software's toolbar (currently labeled Reload in apps/app-store/src/appStore.tsx:443) only calls live.store.reload (appsService.list), which re-reads the already-cached local appstream.xml.gz without ever calling com.rougeos.Apps.Refresh.

The owner, 2027-01-01: "I don't see bleed in my list of apps in the Software app. But it's on Flatport and compatible with arm. I clicked refresh so it should update the remote right?"

Because rouge-apps only auto-refreshes a remote catalog when it is missing or older than 24 hours (os/services/apps/src/refresh.rs:13), newly published apps (such as build.bleed.Bleed, published 4 hours after the machine's morning cache) never appear for up to 24 hours even when the user explicitly clicks Refresh. useStoreRefresh already implements appsService.refresh, but no UI element calls it.

Wire the Software toolbar refresh action (and Refresh command / Cmd+R) so clicking it calls com.rougeos.Apps.Refresh for all enabled sources (then reloads the catalog cleanly on completion), while showing clear in-progress/error feedback and keeping existing offline/stale-catalog safeguards.

## Done when

- [ ] Software's toolbar refresh button (and Refresh command) calls com.rougeos.Apps.Refresh for enabled sources and reloads the updated catalog
- [ ] Verified with tests and on a live remote update that a newly published app appears after clicking Refresh without waiting 24 hours

## Log

- 2027-01-02T01:02Z started
- 2027-01-02T01:04Z Stopped at the lead’s word before anything was built. The owner, as relayed by the lead, 2027-01-02T01:03Z: “No need to wire the button. That’s not how it should work anyway. The user shouldn’t have to do any of this.”
  - Waits for the new direction: the catalogs are kept fresh by themselves, and the button goes.
  - Found: the service fetches only when the list is asked for and the one it has is older than 24 hours.
- 2027-01-02T01:05Z Owner 2027-01-01: "No need to wire the button. That's not how it should work anyway. The user shouldn't have to do any of this." and "The store need a big rethink anyway. But I have more important things to get to first." Standing down UI button work; keep queued until the broader Software rethink (where catalogs stay fresh automatically in the background without a manual reload button).
- 2027-01-02T01:05Z Parked for the rethink of Software. The owner, as relayed by the lead, 2027-01-02T01:05Z: “The store need a big rethink anyway. But I have more important things to get to first.”
  - For then: no button; the lists are kept fresh by themselves. The coordinator’s proposal: show the list on disk at once, check each source behind it when Software opens or comes back to the front, and once an hour while it is open; not on a metered line. To be measured first: what a check of an unchanged source costs.
