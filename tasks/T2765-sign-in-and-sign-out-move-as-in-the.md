---
id: T2765
title: Sign-in and sign-out move as in the approved prototype
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "signin/signout animation isn't completely there yet vs prototype."

The moves for locking, waking and unlocking were built in T2220. The one from the sign-in screen into the desktop was left for later there, and so was never built.

## Done when

- [ ] Signing in goes from the sign-in screen into the real desktop with the prototype's move, with no cut, no dark or empty moment and no jump of the background, the clock or the picture
- [ ] Signing out goes back the same way
- [ ] Each difference from the prototype that is left is listed with its reason, and pictures at the same moments stand side by side
- [ ] With Reduce Motion they fade
- [ ] The owner has tried it on the M1 laptop

## Log

- 2026-12-30T07:30Z The comparison comes first: each moment of signing in, signing out, locking and unlocking, in the prototype and on the desktop. Building starts after the coordinator has read it.
- 2026-12-30T09:11Z started
- 2026-12-30T09:11Z Taken over: the branch had no change; the earlier agent left pictures of the prototype's sign-in held at four moments. The comparison and a proposal go to the coordinator; nothing is built.
- 2026-12-30T09:11Z Compared, moment by moment. Locking and unlocking are close to the prototype. Signing in and signing out have no move at all: one screen is cut to the other.
  - Signing in is being built now; the desktop's side is enough for it.
  - Signing out needs a change in the base first (T1941): today the sign-in screen starts only after the session has ended.
- 2026-12-30T09:12Z Correction: the base's half of signing out is T2770, not T1941.
- 2026-12-30T09:12Z Agreed with the base's coordinator for signing out (T2770, image 34): the session locks first, with the move; the sign-in screen gets ready behind and comes over the locked session; then the session ends. No picture passes from one person's session to the sign-in screen.
- 2026-12-30T09:15Z Building the sign-in move as accepted: the flakes' time from the machine's clock, the sign-in screen settling, and the person's desktop opening by the lock's own move. Sign-out is not in this piece.
- 2026-12-30T09:44Z Built on the branch: the shared time of the flakes, the settled sign-in picture, and the desktop arriving by the lock's opening. Compositor unit tests and the headless steps are green; the hand-over check and the faults are running as hosted jobs.
- 2026-12-30T11:00Z Sign-in move built on kit/t2765-sign-in-move (e0eac6eed6), not landed.
  - Targeted hosted jobs green: compositor unit tests and headless steps, the app parts arrival, lock, sign-in, lock-moves.
  - Not run: the whole workflows, x86_64, anything on a real machine or graphics card.
- 2026-12-30T11:04Z Sign-in's half read by the coordinator at e0eac6eed6, with its pictures: right, and in Build 81.
  - The desktop arrives from the sign-in screen's last picture by the same move as an unlock. Coming to the front waits for it 0.3 s at the most; with no picture it opens as today.
  - To be seen on the laptop: whether the first sign-in after a start is in time for it. The compositor's log says how long it waited.
  - Left: signing out.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T22:25Z The check of the desktop's arrival was red once in the 82nd build's run, on arm64: the first picture of the move differed from the sign-in screen's last by 5% of its points. In 14 earlier runs it was 0, one of them with the same code of the product. The cause is being looked for; the job is repeated beside it.
- 2026-12-30T22:26Z Red first picture: sources say the picture is the frame composed last, and the move runs by the clock from `front`. The check is being repeated with a record of how far the move was at each picture.
- 2026-12-30T22:45Z Reproduced: 84 repeats of the arrival check on hosted arm64, 7 red, all with busy processors (0/28 quiet, 2/28 with 4 busy loops, 5/28 with 8; runs 52852896258 to 52852946238). In each red one the first picture was asked for at once and answered about 1 s later, when the move was over. The check reads the latest frame, not the first. Repairing the check.
- 2026-12-30T23:22Z The red arrival check was the check's fault, not the desktop's: the picture is of the frame drawn last when the compositor answers, and on a busy runner that was a later one of the move.
  - Repaired on kit/t2765-arrival-check (daea66d6cb): the first picture is taken with the move held at its start and the lock program standing still. 84 repeats on arm64 with no red (runs 52857124689 to 52857167441; 7 of 84 before). Red with a wrong picture (runs 52857175459, 52860415817).
  - Seen on the way, on software rendering only: the compositor answers nothing for 0.4 to 1.2 s early in the move. Not looked at on a real computer.
- 2026-12-30T23:23Z The repaired arrival check is read and accepted for the 83rd build (kit/t2765-arrival-check, daea66d6cb): 0 red in 84 repeats, quiet and with busy processors, where 7 in 84 were red before; three faults put in are each red.
  - The desktop was never at fault: the check took its first picture late on a busy machine.
  - To watch on the laptop: whether the sign-in picture holds and then jumps. With software drawing the first moments of the move are slow; on a real graphics card this is not known.
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686): the parts of the move that this build has. Left: the owner on the M1 laptop
