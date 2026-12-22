---
id: T528
title: The namespace our apps' ids live under
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T15:44Z
---

## Goal

Every app of ours has an id in reverse-domain form, and the prototypes use ids under io.rouge (the Files app, Messages, the Tasks app).

That id is becoming load-bearing in three places at once: it is the app's name on the session bus (T486), the key of its permission ceiling, and the base system wants to reserve the whole namespace so that no app from another source can run under one of our ids (the OS coordinator's T527).

A namespace is a claim on a domain name: it should be one the project holds. No decision records which it is; io.rouge was a placeholder nobody chose.

Once ids are in installed apps, in saved permissions and in people's data folders, changing the namespace is a migration. So it is asked now, before the first app ships.

## Choice

Which namespace do our apps' ids live under?

The prototypes use io.rouge (for instance the Files app is io.rouge.Files). Nobody chose it: it was a placeholder.

It should be the reverse of a domain name the project holds, since the base system is about to reserve the whole namespace for our own apps, and the id is also each app's bus name and the key of its permissions.

Changing it after the first app ships means migrating installed apps, saved permissions and data folders.

1. io.rouge: the project holds that domain, keep it
2. Another namespace (I'll say which)
3. Not decided yet: keep io.rouge as a placeholder and ask again before the first release

## Answer

- 2026-12-22T15:42Z wrote: For now: com.rougeos

## Done when

- [ ] The owner names the namespace; recorded as a decision with its reason
- [ ] The apps', the base system's and the framework's coordinators told; the prototypes' ids moved if it is not io.rouge

## Log

- 2026-12-22T15:18Z asked: Which namespace do our apps' ids live under? The prototypes use io.rouge (for instance the Files app is io.rouge.Files). Nobody chose it: it was a placeholder. It should be the reverse of a domain name the project holds, since the base system is about to reserve the whole namespace for our own apps, and the id is also each app's bus name and the key of its permissions. Changing it after the first app ships means migrating installed apps, saved permissions and data folders. (1: io.rouge: the project holds that domain, keep it; 2: Another namespace (I'll say which); 3: Not decided yet: keep io.rouge as a placeholder and ask again before the first release)
- 2026-12-22T15:42Z answered: For now: com.rougeos
- 2026-12-22T15:44Z The owner answered, 2026-12-22T15:42Z: "For now: com.rougeos". Recorded as D227. The OS and apps coordinators are told; the framework's move from the placeholder is T533, after T486 lands; asked again before the first release.
