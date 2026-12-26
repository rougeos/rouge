---
id: T939
title: Files — How much of the thumbnail history should survive browsing?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:24Z
parent: T524
---

## Goal

Thumbnails stay in Files’ own cache across sign-outs. A visit to a folder of large icons can push out most of the small list images. Even after an original disappears, a thumbnail may take room in the cache until Files removes it.

Agree how long Files should keep unused images and what it should do when it notices that the original has gone. Files always checks that the original is still available and unchanged before displaying any cached picture.

## Choice

When Files learns that an original was deleted or that you lost access to it, should it also remove the cached thumbnail?

I recommend removing that small copy as soon as Files learns of the change. An unplugged drive or a temporary read error would leave the thumbnail in the cache. Files would still check the original before displaying it. This does not require scanning your folders.

For size, I suggest starting at 32 MiB per account, including the index. Large icons could use unused list space. In a small stress test this kept all 60 list thumbnails while giving up two large icons. A larger budget would remember more large icons. You can suggest a different limit here too.

1. Remove on confirmed deletion or loss of access. Keep temporarily unavailable items.
2. Also remove on temporary failures, even if the drive is simply unplugged.
3. Let the space limit evict old entries. Always recheck the original before display.

Lean: 1

## Answer

- 2026-12-26T09:38Z option 3: Let the space limit evict old entries. Always recheck the original before display.; We could just have a sort of LRU logic to evict. 32MB is not enough to be worried about that. We could even make it bigger. 100MB would still not be shocking.

## Done when

- [x] Record the owner’s choice for thumbnail retention. Preserve the location and backup rules in D507 and D513. Tell OS about any change to the app storage rules.

## Log

- 2026-12-23T17:29Z started: T934 and T938 measured cache reuse after a restart and after changing views. The owner’s existing storage and backup choices are unchanged.
- 2026-12-23T17:29Z asked: When Files learns that an original was deleted or that you lost access to it, should it also remove the cached thumbnail?
  - I recommend removing that small copy as soon as Files learns of the change. An unplugged drive or a temporary read error would leave the thumbnail in the cache.
  - Files would still check the original before displaying it. This does not require scanning your folders.
  - For size, I suggest starting at 32 MiB per account, including the index. Large icons could use unused list space.
  - In a small stress test this kept all 60 list thumbnails while giving up two large icons. A larger budget would remember more large icons. You can suggest a different limit here too.
  - (1: Remove on confirmed deletion or loss of access. Keep temporarily unavailable items.; 2: Also remove on temporary failures, even if the drive is simply unplugged.; 3: Let the space limit evict old entries. Always recheck the original before display.)
- 2026-12-23T17:31Z The stress test used a 2 MiB allowance for compressed images. The 32 MiB total is a proposed starting point, including the database index. Files does not yet write thumbnails to a permanent cache.
- 2026-12-24T12:18Z T1433 tried the full 32 MiB with 480 generated pictures. Protecting List alone kept the list but lost all 480 large icons after 240 selections in Columns. Rereading the full grid took 1,633 ms.
  - Discarding older Columns pictures first kept all 480 large icons and took 244 ms on return. An immediate revisit in Columns could only reuse 31 pictures instead of 170. This is a tradeoff within the same proposed limit. No policy change.
- 2026-12-26T09:38Z answered: option 3 (Let the space limit evict old entries. Always recheck the original before display.); We could just have a sort of LRU logic to evict. 32MB is not enough to be worried about that. We could even make it bigger. 100MB would still not be shocking.
- 2026-12-26T11:59Z I sent OS the owner’s retention choice and the distinction between the size examples and a final cap. Kit T642 is on main. Check that a returning viewer still revalidates the source before showing a cached image.
- 2026-12-26T12:23Z D533 records least-recently-used eviction by space, with a fresh check of the original on every display. OS confirmed in T939 follow-up that cache files have no system age limit and stay outside snapshots and backups. There is no change to the app directory rules.
- 2026-12-26T12:23Z checked: Record the owner’s choice for thumbnail retention. Preserve the location and backup rules in D507 and D513. Tell OS about any change to the app storage rules.
- 2026-12-26T12:24Z done

## Result

D533 landed in fe11280ab. Evict by least recent use and space. Recheck access, identity and freshness before displaying a stored image. Cache size remains open. OS confirmed the existing cache exclusions.
