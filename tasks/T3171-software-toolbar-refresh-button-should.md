---
id: T3171
title: Software: toolbar refresh button should fetch updated remote catalogs
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T01:02Z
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
