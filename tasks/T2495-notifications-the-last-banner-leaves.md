---
id: T2495
title: Notifications: the last banner leaves with its whole card
status: done
owner: t1118-zoom
area: kit
created: 2026-12-28
updated: 2026-12-29T03:19Z
parent: T203
---

## Goal

When the last banner on the screen leaves, only the top strip of its card is seen to fade and blur out. The rest is gone at once.

Its surface takes the height of its empty content, 24 points, in the moment the exit begins. While another banner stays, this does not happen.

The owner asked for that exit's blur on 2026-12-26 (T203). Found on 2026-12-28 in pictures of `main`, while the blur behind a banner was drawn (T2491).

## Done when

- [x] The last banner leaves with its whole card fading and blurring out, as it does while another one stays
- [x] A check that reads the pictures of the exit is red without the repair
- [x] Nothing takes a press where the card was, from the moment it leaves

## Log

- 2026-12-29T00:01Z The cause: a banner on its way out takes no place in the list, and the surface is as high as its list. So it got shorter at once and cut the card; with another banner left, its edge cut the lower part of what moves up.
  - The surface now keeps its height until the way out is over (0.3 s), in bannerList.tsx. Branch kit/t2495-last-banner, on kit/joint-68.
  - Two new lines in the notices check: the card's foot is seen as long as its head is, and a double press where a banner leaves reaches the title bar under it. Runs, three times with and three times without the repair: gh-52413260869 (arm64), gh-52413282369 (x86_64).
- 2026-12-29T00:01Z started
- 2026-12-29T00:29Z First runs (gh-52413260869 arm64, gh-52413282369 x86_64): without the repair the card's foot is never seen on the way out, 6 of 6. With it the foot is seen on arm64, weaker than the head, and next to not at all on x86_64. So the repair is not whole yet.
  - Pictures of the exit on both processors are being taken: gh-52417203477, gh-52417216955.
- 2026-12-29T00:34Z The pictures of the exit (gh-52417203477, arm64): with the repair the whole card fades and blurs out, without it only the top strip.
  - The check had read the wrong moment: the battery's banner had only just left, and the disk's was still moving up through the places it reads. It waits for rest now, and reads that the surface gets shorter once one has left. Runs: gh-52417888415, gh-52417903884.
- 2026-12-29T01:08Z The check was still at fault, not the repair: it read the card's place while the card was still moving up, 6 points too low, so its last line was past the card's edge. Seen in the pictures the check itself takes (gh-52421523854): the whole card fades and blurs out. It now reads the place at rest; both processors run again.
- 2026-12-29T01:25Z The check holds on both processors, three times each: with the repair 52 of 52 (first and last line of the card fade together, 95 and 89, 61 and 54, and so on), without it the last line is gone from the first picture, 6 of 6 red (gh-52422651745 arm64, gh-52422680790 x86_64).
  - Two of its lines, the shorter surface and the press beside a leaving card, were not seen to fail yet: a fault for each runs.
- 2026-12-29T01:32Z checked: The last banner leaves with its whole card fading and blurring out, as it does while another one stays
- 2026-12-29T01:32Z checked: A check that reads the pictures of the exit is red without the repair
- 2026-12-29T01:32Z checked: Nothing takes a press where the card was, from the moment it leaves
- 2026-12-29T01:32Z Done, word given for the 68th: kit/t2495-last-banner 53c97a676f.
  - Every new line of the check was seen to fail: the whole card (6 of 6 red without the repair), the shorter surface and the press where a card leaves (a fault for each, gh-52424949505, arm64).
- 2026-12-29T01:47Z blocked: Done; waits for the landing of the desktop's 68th build alone.
- 2026-12-29T03:19Z done

## Result

The last banner leaves with its whole card.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
