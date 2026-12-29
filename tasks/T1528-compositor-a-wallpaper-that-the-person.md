---
id: T1528
title: Compositor: a wallpaper that the person chooses
status: in-progress
owner: t1528-wallpaper
area: kit
created: 2026-12-25
updated: 2026-12-28T21:36Z
---

## Goal

The desktop draws its wallpaper itself since T810: a gradient, with no program of its own. The person cannot choose a picture yet.

This is the second part of T810's design: the picture they choose goes through the painter and the picture helper, and the compositor shows the result as it shows the gradient today.

It waits for the setting that chooses it, which comes with the Settings app's design (T372).

## Done when

- [ ] The person chooses a picture in Settings, and the desktop shows it at once, sharp on every scale, filling the screen without stretching
- [ ] The blur behind windows and the wallpaper's tint read the chosen picture
- [ ] A picture that cannot be read, or that has gone, leaves the gradient and says so in the log; it never stops the desktop
- [ ] The picture is decoded outside the compositor, by the picture helper; what it costs in memory is measured

## Log

- 2026-12-28T15:44Z assigned: t1528-wallpaper
- 2026-12-28T15:44Z started
- 2026-12-28T15:49Z The plan is with the coordinator: the choice in a file of the desktop's settings, a copy of the picture made at the choice, the picture helper started by the compositor, and the decoded pixels kept for the next sign-in.
  - Two points wait for an answer; the rest goes on.
- 2026-12-28T15:50Z The coordinator approved the plan with one cut: the first step keeps no decoded pixels between sessions. The copy is decoded at the session's start, and that time is measured for usual photos beside the time to the opening's first frame.
- 2026-12-28T16:19Z First step written on kit/t1528-wallpaper: the choice (kit-system's new family), the copy, the picture through a pipe, tint, blur, the note and the documents.
  - The base's picture helper measured on a hosted arm64 runner (run gh-52334868384, without its outer sandbox, which that container cannot make; the documents give 5 ms for it), at 2560x1440 and at 4K: JPEG of 12 megapixels 124 and 172 ms, JPEG of 48 megapixels 251 and 301 ms (progressive 523 and 575), PNG of 24 megapixels 361 and 408 ms, AVIF of 24 megapixels 407 and 459 ms. HEIC it does not take.
  - The compositor's checks are being run; no fault put back yet.
- 2026-12-28T17:13Z The first step's checks are green on both renderers, before the last two small changes. 16 faults put back so far (9 in the system helper, 7 in the answer's reader), each caught by the line named beforehand; the compositor's 17 are running.
  - Two things the checks found and that are repaired: 30 MB of a 4K picture stayed in the compositor's memory after each choice, and the windows' tint stayed that of a main screen that had gone.
- 2026-12-28T17:42Z Kit coordinator: the first step is read and accepted in its shape. Both outside readings next; for the 65th build if they end in time.
- 2026-12-28T17:45Z Head 3617b8193, with main 642944739 merged. On the merged code (44c4c164d, run gh-52347051753): the wallpaper's steps on both renderers 242 pass, 573 unit tests, clippy. 34 faults put back, each caught by the line named beforehand (most before the merge).
  - The wide run on the merged head (gh-52346501376) is still going; before the merge it was green (gh-52342551954).
  - Not tried: the real picture helper started by the compositor, a graphics card, a sign-in in an image.
- 2026-12-28T17:47Z For OS, what the image's own check should ask (asked for by the kit coordinator; none of it has been run). In the test image, as the signed-in user, by the compositor's control socket:
  - The choice: a JPEG larger than the screen and turned by EXIF, in ~/user. Call: `kit-system wallpaper`, its input kept open, with `{"write":"wallpaper.settings","id":1,"value":{"picture":"<full path>"}}`. Seen: `"write":1,"result":"done"`; then `{"cmd":"wallpaper"}` has `shows` "picture", `failures` 0 and the screen's size in `pictures`; a screenshot has the photo upright and filling the screen.
  - The frame, on the test PC at 4K: with a window that draws all the time, choose a second photo, wait until `loads` is one more, and call `{"cmd":"frames"}` within a second (it keeps 64 passes). Seen: no pass in `whole` (the card's work included) longer than a refresh, 16,700 µs at 60 Hz; `late` rises no more than in as long without a change; `part_ms` of `{"cmd":"wallpaper"}` is under 2.
  - The next sign-in: `{"cmd":"wallpaper"}` has the picture again, and the log has no line "the desktop was shown N ms before its picture"; if it has, N is by how much the picture was late.
  - A failure: the one file in ~/config/desktop/wallpapers overwritten with bytes that are no picture, then a new sign-in. Seen: `shows` "gradient", one log line "the chosen picture is not shown", and the desktop goes on.
- 2026-12-28T17:50Z The wide run on the merged code is green (gh-52346501376, at bda68e996): the wallpaper's steps and 21 neighboring ones on both renderers 1791 pass, 0 fail, 0 unjudged; kit-system 752 pass; types; clippy; 573 unit tests.
  - After it came one small repair, checked by gh-52347051753, and one comment. Both outside readings are under way.
- 2026-12-28T17:55Z Both outside readings received, judged; one round of repairs, for the 65th build if it ends in time.
- 2026-12-28T18:03Z Both outside readings are in, and the coordinator chose eleven repairs from them. They are written and pushed; the first run of them is going, with no result yet.
- 2026-12-28T18:18Z First run of the repairs (gh-52353896822, at d56bb9673): the system helper with the playing song's picture 758 pass, 573 unit tests, clippy. The wallpaper's step had 2 red cases on each renderer, both faults of the new cases themselves: the pointer in the picture, and a copy exchanged too late. Corrected in d5f0790cb.
  - Going now on d5f0790cb: the wide run (gh-52356347972) and all 51 faults (gh-52356366499, gh-52356383120, gh-52356403149, gh-52356421696).
- 2026-12-28T19:10Z Final head for the 65th build: 63dc93463, with the eleven repairs after the outside readings.
  - Wide run gh-52356347972: 1805 pass, 0 fail, 0 unjudged on both renderers, 573 unit tests, types, clippy. The system helper at the final head, gh-52361791879: 758 pass, the playing song's picture with it.
  - 51 faults put back, 51 caught by the line named beforehand.
  - Not tried: the real picture helper behind the wallpaper, a graphics card, a sign-in in an image, and a session behind another one together with this.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The compositor shows a chosen picture. Left: the choice in Settings, with the apps.
- 2026-12-28T21:36Z The desktop's half is on main. The choice of a picture in Settings is the apps', and Files' menu item for it is T2444. Its author works on the lock's moves meanwhile (T2220).
