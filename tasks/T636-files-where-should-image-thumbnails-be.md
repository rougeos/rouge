---
id: T636
title: Files — Where should image thumbnails be kept?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:41Z
parent: T524
---

## Goal

Choose whether thumbnails survive sign-out and whether Files and Quick Look can reuse them.

The cache can be rebuilt from the images. Keep it separate from documents and saved preferences.

## Choice

Should Files reuse image thumbnails after sign-out, and should Quick Look share them?

I recommend a bounded cache per user in ~/config/cache, shared through a preview service. Each request still needs access to its source. Files and Quick Look could reuse work across sessions.

This follows the proposed backup exclusion. Cached previews can outlive the source until invalidated. Memory only avoids that disk copy and costs more decoding after restart.

1. Shared per-user disk cache under ~/config/cache
2. Files-only disk cache under ~/config/cache
3. Memory only, rebuild after restart

Lean: 1

## Answer

- 2026-12-23T06:38Z wrote: Within the Files app own storage. One thing for the OS coordinator app model: tmp folders: can they be per-app, and have the system APIs for a new temp folder create in there? Ideally we wouldn't have apps using the systemwide /tmp.

## Done when

- [x] Record the owner’s choice for storage and sharing in the Files design.
- [x] Send the cache scope to the thumbnail and Quick Look implementers.

## Log

- 2026-12-23T06:11Z started
- 2026-12-23T06:11Z asked: Should Files reuse image thumbnails after sign-out, and should Quick Look share them? I recommend a bounded cache per user in ~/config/cache, shared through a preview service. Each request still needs access to its source. Files and Quick Look could reuse work across sessions. This follows the proposed backup exclusion. Cached previews can outlive the source until invalidated. Memory only avoids that disk copy and costs more decoding after restart. (1: Shared per-user disk cache under ~/config/cache; 2: Files-only disk cache under ~/config/cache; 3: Memory only, rebuild after restart)
- 2026-12-23T06:38Z answered: Within the Files app own storage. One thing for the OS coordinator app model: tmp folders: can they be per-app, and have the system APIs for a new temp folder create in there? Ideally we wouldn't have apps using the systemwide /tmp.
- 2026-12-23T06:39Z The owner, 2026-12-23 UTC
  - “Within the Files app own storage.”
  - Relayed to Kit, Quick Look and the Files and thumbnail agents. Sent the separate request for per-app temporary directories to the OS coordinator as T657.
- 2026-12-23T06:39Z checked: Send the cache scope to the thumbnail and Quick Look implementers.
- 2026-12-23T06:41Z checked: Record the owner’s choice for storage and sharing in the Files design.
- 2026-12-23T06:41Z D507 records the Files cache location. Its size, retention and reuse are still open. The backup proposal now distinguishes this cache from the general cache directory.
- 2026-12-23T06:41Z done

## Result

D507 landed on main in 10c9f1170. Files keeps thumbnails inside its own app storage. Kit and the Files and Quick Look implementers received the choice. T524 covers the cache work. OS T657 covers temporary directories.
