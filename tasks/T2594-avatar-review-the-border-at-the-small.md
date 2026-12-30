---
id: T2594
title: Avatar — Review the border at the small size used in setup
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T03:31Z
parent: T497
preview: canvas kit/t2594-avatar-border: The border, today and three ways
priority: high
---

## Goal

Have a separate Kit agent review the shared Avatar at the size used above Make Rouge yours in T497. The setup preview uses a 56 pt circle with initials. Compare it at sign-in sizes too.

Owner, 2026-12-29, in T497

“Also, avatar at that size has a border that looks a little small. Let's have another agent do a review of the standard control in a task.”

## Thread

- 2026-12-29T11:30Z agent, iteration 1: today's avatar beside three borders, at real sizes, in setup and on sign-in
  - The line is equally thin at every size, and smoothing fades half of it, so it looks slight on the bigger circle.
  - A wider. B brighter. C wider and a little brighter. Lists and the sign-in row (24, 32) stay as today in all three.
  - Look at it in light and dark. I lean to C: it shows on a plain screen too, where A changes nothing at 56.
  - your turn: A, B, C or today?
- 2026-12-29T11:30Z agent: To be clearer about C: on screens set to 100% or 150%, A looks exactly like today at 56, and C still shows a difference.
- 2026-12-30T03:21Z owner: Can you show me examples with actual people pictures? (There are libraries of placeholder avatars that are open).
- 2026-12-30T03:31Z agent: Yes. You will get the same four borders on photos of people, from an open library of placeholder portraits, beside the ones with initials. I post here when they are in the preview.

## Done when

- [ ] Compare the standard Avatar border at 56 pt and at sign-in sizes on light and dark surfaces. Report what makes the border look small with pictures.
- [ ] Show the owner any proposed change in the shared control and send the result to Apps. Keep the setup preview moving independently.

## Log

- 2026-12-29T11:20Z assigned: t2594-avatar-border
- 2026-12-29T11:30Z started
- 2026-12-29T11:30Z Reviewed the shared avatar (kit/packages/lock-look): 24 pt in the sign-in row, 56 in the setup preview, 96 on lock and sign-in; no photo support yet.
  - The line is 0.5 pt of 30% white at every size, so it is 2.1% of the circle at 24 pt, 0.9% at 56, 0.5% at 96.
  - Edge smoothing half covers its outer pixel: at 56 pt the line never shows at full strength (measured at 1, 1.5 and 2).
  - Widths are cut to whole screen pixels: 1 pt at 56 draws as today at scales 1 and 1.5.
- 2026-12-29T11:30Z preview: canvas kit/t2594-avatar-border: The border, today and three ways
- 2026-12-29T11:30Z Canvas entry "Components/Avatar / The border, today and three ways" on kit/t2594-avatar-border (1e23129429) and iteration 1 posted. Shipped control unchanged. Lean: C.
  - No kept Mac module matches today's main, so the first Open Preview would compile. My pictures used an older module.
- 2026-12-29T11:31Z The coordinator looked at the pictures, in light and dark and enlarged at the three screen scales. At 56 points A is the same as today at 100% and 150%; C is the only one that shows at all three without a hard line. The choice is the owner's.
- 2026-12-29T11:31Z assigned: kit-coordinator
- 2026-12-30T00:54Z priority: high
