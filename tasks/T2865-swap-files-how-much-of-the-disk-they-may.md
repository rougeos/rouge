---
id: T2865
title: Swap files: how much of the disk they may take
status: done
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T21:27Z
parent: T2785
priority: high
---

## Goal

Swap files on the main partition (T2785, D571) need a limit: how much of the disk they may take, how much is kept ready for them, and when they stop.

An installed computer has no room for them today, because people's encrypted folders take nearly the whole disk from the start. The account service can keep a small part free and take it back from the open folders by itself. Nobody has to ask it, and no program gets a new right.

The owner decided in D571 that nothing is set aside, so the part that is kept ready is the owner's to allow.

## Choice

How much disk space may Rouge use to keep more apps open?

When the memory of a computer is full, Rouge pauses the apps and asks you which ones to quit. If Rouge can move what idle apps hold in memory to the disk, as macOS does, more apps fit before that happens. You decided on 30 December that we build this. It is not in any image yet, and it needs a limit.

What it brings: we tried it with a temporary set-up on the test PC, held to 8 GB of memory. Without the disk 144 apps and web pages could be open. With its help 241 were open when the test ended. Each was tried once, and the lower limit of the second choice was not tried.

The example for all choices is a new laptop with 8 GB of memory and a 256 GB disk. It shows 214 GB free today.

- Nearly all of the space is only used while many apps are open. It comes back about ten minutes after they are closed, and at every restart.
- Your files come first: when little disk space is left free, Rouge uses no more of it, and asks you sooner to quit an app.
- The exception is 2 GB that the first two choices keep ready all the time, because memory can fill within seconds and making room can take longer. They are part of the limit. You had decided that nothing is set aside on the disk, so with one of these two choices you change that for this small part.

What it costs: less free space on a day with many apps, and more writing to the disk, which wears it a little. How much on an ordinary day is not measured yet.

On other computers the limit grows with the memory: with 16 GB of memory and a 512 GB disk, the first choice uses at most 32 GB and keeps 4 GB ready. It never uses more than a quarter of the whole disk.

1. At most 16 GB, twice the memory. 212 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free. (Recommended)
2. At most 8 GB, as much as the memory. 212 GB show as free, 206 GB on the fullest day. It stops when 10 GB are left free. Fewer apps stay open.
3. At most 16 GB, with nothing kept ready. 214 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free. If memory fills very fast, apps may be paused although the disk had room.

Lean: 1

## Answer

- 2027-01-01T21:26Z option 1: At most 16 GB, twice the memory. 212 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free. (Recommended); We will need to show some sort of low disk space warning when <10GB free that explains some of the consequences (through a notification probably+ a notice in the Storage page of the settings).

## Done when

- [x] The owner has said how much disk space swap may take, and whether a part of it is kept ready
- [x] The rule is in specs 26 and 32, with a decision record

## Log

- 2026-12-31T05:10Z asked: How much disk space may Rouge use to keep more apps open? When the memory of a computer is full, Rouge pauses the apps and asks you which ones to quit. If Rouge can move what idle apps hold in memory to the disk, as macOS does, more apps fit before that happens. You decided on 30 December that we build this. It is not in any image yet, and it needs a limit. What it brings: we tried it with a temporary set-up on the test PC, held to 8 GB of memory. Without the disk 144 apps and web pages could be open. With its help 241 were open when the test ended. Each was tried once, and the lower limit of the second choice was not tried. The example for all choices is a new laptop with 8 GB of memory and a 256 GB disk. It shows 214 GB free today. - Nearly all of the space is only used while many apps are open. It comes back about ten minutes after they are closed, and at every restart. - Your files come first: when little disk space is left free, Rouge uses no more of it, and asks you sooner to quit an app. - The exception is 2 GB that the first two choices keep ready all the time, because memory can fill within seconds and making room can take longer. They are part of the limit. You had decided that nothing is set aside on the disk, so with one of these two choices you change that for this small part. What it costs: less free space on a day with many apps, and more writing to the disk, which wears it a little. How much on an ordinary day is not measured yet. On other computers the limit grows with the memory: with 16 GB of memory and a 512 GB disk, the first choice uses at most 32 GB and keeps 4 GB ready. It never uses more than a quarter of the whole disk. (1: At most 16 GB, twice the memory. 212 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free. (Recommended); 2: At most 8 GB, as much as the memory. 212 GB show as free, 206 GB on the fullest day. It stops when 10 GB are left free. Fewer apps stay open.; 3: At most 16 GB, with nothing kept ready. 214 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free. If memory fills very fast, apps may be paused although the disk had room.)
- 2027-01-01T18:39Z priority: high
- 2027-01-01T21:26Z answered: option 1 (At most 16 GB, twice the memory. 212 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free. (Recommended)); We will need to show some sort of low disk space warning when <10GB free that explains some of the consequences (through a notification probably+ a notice in the Storage page of the settings).
- 2027-01-01T21:27Z checked: The owner has said how much disk space swap may take, and whether a part of it is kept ready
- 2027-01-01T21:27Z checked: The rule is in specs 26 and 32, with a decision record
- 2027-01-01T21:27Z done

## Result

Decided (D583): swap takes at most twice the memory and a quarter of the disk, a small part is kept ready, and it stops at 10 GB free. The warning the owner asks for is T3118. The work goes on in T2785.
