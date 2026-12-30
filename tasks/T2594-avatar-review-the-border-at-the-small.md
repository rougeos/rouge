---
id: T2594
title: Avatar — Review the border at the small size used in setup
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T06:52Z
parent: T497
preview: canvas kit/t2594-photos: Sizes, on a screen; Sizes, on a wallpaper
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
- 2026-12-30T03:59Z agent, iteration 2: photos of people in all four borders, at the real sizes, in setup and on sign-in (switch the photo at the top there)
  - look in dark, where the line separates a dark photo from the screen; on a white page a white line does nothing for a pale photo
  - your turn: I still lean to C. Is C right for photos too, or shall I try a faint dark line for photos in light mode?
- 2026-12-30T04:02Z agent, iteration 3: D is new: C in dark, and in light a faint dark line, so a pale photo keeps its edge on white (on sign-in it is C)
  - compare C and D in light, on the near-white and light gray photos
  - your turn: C or D? I lean to D.
- 2026-12-30T04:06Z owner: Can we do D but with the brightness of A?
- 2026-12-30T04:18Z agent, iteration 4: E is D with A's brightness: today's white in dark and on sign-in, the same faint dark line as D in light (A, B and C are gone)
  - your turn: is E it?
- 2026-12-30T04:26Z owner: Go for E. Ship it.
- 2026-12-30T04:36Z agent: E it is. It goes into the real avatar next, for setup, sign-in and the lock screen, with photos as well as initials.

## Done when

- [x] Compare the standard Avatar border at 56 pt and at sign-in sizes on light and dark surfaces. Report what makes the border look small with pictures.
- [x] Show the owner any proposed change in the shared control and send the result to Apps. Keep the setup preview moving independently.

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
- 2026-12-30T03:59Z Iteration 2 built on kit/t2594-photos (642815e4e2): six CC0 portraits from Wikimedia Commons (Unsplash uploads from before June 2017) in today, A, B and C, at 96, 56, 32 and 24, in setup and on sign-in.
  - The photos are not committed: kit/apps/canvas/dev/avatar-photos fetches them into the worktree's build/ and checks each sha256.
  - Pictures read off-screen in light and dark at scales 1, 1.5 and 2.
- 2026-12-30T03:59Z preview: canvas kit/t2594-photos: The border on photos; Photos in setup and on sign-in; The border, today and three ways
- 2026-12-30T04:02Z Iteration 3 on kit/t2594-photos (77951bef5f): D added to all three entries, C in dark and in light C's widths in black at a tenth; on sign-in it is C.
  - Five columns fit the preview's window: 32 and 24 are stacked in the photo grid, and the setup screens wrap three and two.
- 2026-12-30T04:17Z Owner, 2026-12-30T04:06Z, in the thread: "Can we do D but with the brightness of A?"
- 2026-12-30T04:18Z Iteration 4 on kit/t2594-photos (b5bb23b930): Today, D and E in all three entries, E last; A, B and C removed.
- 2026-12-30T04:36Z The owner, 2026-12-30T04:26Z, in the thread: "Go for E. Ship it."
  - The design is right. What is left is the build: the values into the shared avatar, a photo as its picture with initials while it loads or fails, checks, the workflow run and the landing.
  - It is among the first pieces of the next Kit session, for the 79th build.
- 2026-12-30T04:57Z The approved border and the picture source are built on kit/t2594-photos, with the 79th's branch merged in.
  - Lock and sign-in pass that they stand on a wallpaper; setup needs no change. Four new checks, each seen failing without the change.
  - No account has a stored picture yet, so only initials appear for real people.
  - Read off-screen in light, dark and on the wallpaper. Workflow run started.
- 2026-12-30T04:57Z preview: canvas kit/t2594-photos: Sizes, on a screen; Sizes, on a wallpaper
- 2026-12-30T05:51Z Workflow on 0f0d762475 passed: kit run 52682941726 (arm64, x86_64 and macOS, no FAIL lines; some checks not judged, none about the avatar) and desktop run 52682941675 (arm64).
  - Ready for the coordinator to land in the 79th. Apps still to be told.
- 2026-12-30T05:57Z Joined to the 79th build (d120de9764). The coordinator looked at the pictures: right in light and on a wallpaper, at each size. No account stores a picture yet, so people see initials.
- 2026-12-30T06:52Z checked: Compare the standard Avatar border at 56 pt and at sign-in sizes on light and dark surfaces. Report what makes the border look small with pictures.
- 2026-12-30T06:52Z checked: Show the owner any proposed change in the shared control and send the result to Apps. Keep the setup preview moving independently.
- 2026-12-30T06:52Z done
