---
id: T756
title: App storage — Give each app data, cache and tmp and exclude rebuildable files
status: in-progress
owner: OS agent
area: os
created: 2026-12-23
updated: 2026-12-23T11:15Z
parent: T682
---

## Goal

In T682 on 2026-12-23 the owner chose separate data, cache and tmp folders under ~/apps/<id>/ for each app, with the appropriate environment. Cache and temporary files must stay out of built-in backups. The Files thumbnail cache survives sign-out and must also stay out of file history.

Apply this to image apps and Flatpaks. Coordinate with T657 on private temporary storage. Preserve existing durable data, app records and access boundaries. Agree the exact variables and their values with Kit, including what helpers inherit.

## Done when

- [ ] Document the mapping for fresh and existing accounts, including XDG data, cache, configuration and state, and how temporary APIs select the private folder. Distinguish the current image from the target.
- [ ] Check two app IDs and both delivery modes. Verify that a second launch can reuse the first cache, normal temporary cleanup still works, and a package cannot read a sibling app’s directories.
- [ ] Check that a history snapshot and a backup omit the rebuildable folders while retaining app records and durable data. Tell Apps when Files can write thumbnails and report any remaining dependency.

## Log

- 2026-12-23T11:15Z assigned: OS agent
- 2026-12-23T11:15Z started
