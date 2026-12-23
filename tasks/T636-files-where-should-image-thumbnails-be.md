---
id: T636
title: Files — Where should image thumbnails be kept?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:11Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] Record the owner’s choice for storage and sharing in the Files design.
- [ ] Send the cache scope to the thumbnail and Quick Look implementers.

## Log

- 2026-12-23T06:11Z started
- 2026-12-23T06:11Z asked: Should Files reuse image thumbnails after sign-out, and should Quick Look share them? I recommend a bounded cache per user in ~/config/cache, shared through a preview service. Each request still needs access to its source. Files and Quick Look could reuse work across sessions. This follows the proposed backup exclusion. Cached previews can outlive the source until invalidated. Memory only avoids that disk copy and costs more decoding after restart. (1: Shared per-user disk cache under ~/config/cache; 2: Files-only disk cache under ~/config/cache; 3: Memory only, rebuild after restart)
