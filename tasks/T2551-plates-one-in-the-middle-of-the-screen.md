---
id: T2551
title: Plates: one in the middle of the screen can stand on half a point and lose its tint
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
parent: T2540
---

## Goal

The card of an app's first start is put in the middle of the screen. With an odd height it begins on half a point (y 270.5 on a screen of 1200 by 800 at scale 1).

The compositor does not paint the wallpaper's tint behind it then. It is blurred and can be read, but it looks a little different from the other plates.

Found while the card was made movable (T2540). The repair is at the cause: either the plate stands on whole pixels, or the compositor paints the tint of one that does not.

## Done when

- [x] The first-start question has the wallpaper's tint on every screen size, seen by a check that is red today
- [x] Any other plate of the desktop that is put in the middle is looked at for the same

## Log

- 2026-12-29T06:12Z assigned: t2551-half-point
- 2026-12-29T06:12Z started
- 2026-12-29T06:16Z Cause: not the compositor. A centered plate lies between whole points, so the framework told no fill and painted it itself, untinted (material.rs, fill_of). Fix: in a shell surface such a plate is told rounded; windows unchanged. Commit dcf36eff59; hosted jobs gh-52462915370 gh-52462929210 running.
- 2026-12-29T06:59Z In the 70th joint branch.
- 2026-12-29T06:59Z assigned: kit-coordinator
- 2026-12-29T07:02Z Verified, arm64 and x86_64.
  - Jobs gh-52462915370 and gh-52462929210: between passes at scale 1, 1.5, 2; with the fault put back it is red 3 of 3. Their other 5 FAIL lines were parts that stopped for want of the probe-client example and the system helper in my job script.
  - Jobs gh-52466646084 and gh-52466661307 reran those parts with both built: 177 pass, 0 fail.
  - Unjudged: some onblack checks (too few frames on a loaded machine).
  - Ready for the coordinator: kit/t2551-half-point at dcf36eff59.
- 2026-12-29T07:02Z checked: Any other plate of the desktop that is put in the middle is looked at for the same
- 2026-12-29T07:02Z The cause was ours, not the compositor's: a plate that lies between whole points was painted by the framework itself, without the wallpaper's tint. It is told rounded now, so the compositor paints it.
  - The check is red without the repair at three sizes of screen, and green with it on both processors.
  - The switcher's row was centered the same way and is mended too.
  - Left: the plate's border and shadow can lie up to half a point beside its background.
- 2026-12-29T09:52Z checked: The first-start question has the wallpaper's tint on every screen size, seen by a check that is red today
- 2026-12-29T09:52Z done

## Result

On main with the 70th build (321a7949e8). The first question has the wallpaper's tint on every screen size; the check is red without the repair.
