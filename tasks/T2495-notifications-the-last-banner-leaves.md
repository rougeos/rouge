---
id: T2495
title: Notifications: the last banner leaves with its whole card
status: in-progress
owner: t1118-zoom
area: kit
created: 2026-12-28
updated: 2026-12-29T00:01Z
parent: T203
---

## Goal

When the last banner on the screen leaves, only the top strip of its card is seen to fade and blur out. The rest is gone at once.

Its surface takes the height of its empty content, 24 points, in the moment the exit begins. While another banner stays, this does not happen.

The owner asked for that exit's blur on 2026-12-26 (T203). Found on 2026-12-28 in pictures of `main`, while the blur behind a banner was drawn (T2491).

## Done when

- [ ] The last banner leaves with its whole card fading and blurring out, as it does while another one stays
- [ ] A check that reads the pictures of the exit is red without the repair
- [ ] Nothing takes a press where the card was, from the moment it leaves

## Log

- 2026-12-29T00:01Z The cause: a banner on its way out takes no place in the list, and the surface is as high as its list. So it got shorter at once and cut the card; with another banner left, its edge cut the lower part of what moves up.
  - The surface now keeps its height until the way out is over (0.3 s), in bannerList.tsx. Branch kit/t2495-last-banner, on kit/joint-68.
  - Two new lines in the notices check: the card's foot is seen as long as its head is, and a double press where a banner leaves reaches the title bar under it. Runs, three times with and three times without the repair: gh-52413260869 (arm64), gh-52413282369 (x86_64).
- 2026-12-29T00:01Z started
