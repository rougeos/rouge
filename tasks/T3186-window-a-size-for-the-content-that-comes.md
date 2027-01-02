---
id: T3186
title: Window: a size for the content that comes late is still taken, once
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T02:50Z
parent: T3150
---

## Goal

A PDF in Preview can open at the standard window size, not at its page's, when the computer is very busy.

A window waits 150 ms for its content's size from its first commit, then opens at the default size and keeps it. A PDF's page size comes from the picture helper, which under heavy load answered about 90 to 360 ms after the first commit.

Measured on hosted runners with 32 busy loops on 4 processors: 10 of 10 starts of a PDF opened at 920 x 620 (53233408279, 53233406445). With 12 busy loops it was 3 of 40, on x86_64 only. At rest every size was right.

Pictures are repaired in Preview itself (T3150, desktop 97): a PNG or JPEG says its size in its first bytes. A PDF does not.

The smallest example: `<Window isLoading initialContentSize={size}>` where `size` (600 x 400) arrives 300 ms after the first commit. Today the window stays at its default size.

Proposed: the window takes a late size once, while the person has not touched it. The other way is a longer wait with a limit, which makes every slow start later. Neither is built. It blocks nothing.

## Done when

- [ ] A window whose initialContentSize arrives after it was first shown takes that size once, if the person has not moved, resized or maximized it
- [ ] A PDF opens at its page's size in Preview with every processor busy, on both architectures
