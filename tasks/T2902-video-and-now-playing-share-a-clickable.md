---
id: T2902
title: Video and Now Playing — Share a clickable playback bar
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T17:03Z
parent: T504
---

## Goal

The Video preview starts paused at 0:34 of 1:36. A click three quarters of the way along the bar should move it to 1:12 and keep it paused. The same click during playback should let it keep playing.

Owner in T504, 31 December 2026

Let's try a clickable progress bar rather than a slider.

ProgressBar only displays a value. Slider has a knob. Now Playing already handles a press on the line using onTrack and onAdjust in desktop/apps/shell-menubar/src/nowPlayingPosition.tsx. Can the two players use the same Kit control for that part? Video also needs keyboard focus. The design preview in T504 can proceed while we settle how to share the control for the installed app.

## Done when

- [ ] A Kit app can seek on a progress bar without a visible knob. The keyboard and assistive technology can still read and change the playback position.
- [ ] Tell Apps which Kit control to use in Video. Check both ends of the bar, cancellation and an unknown duration.

## Log

- 2026-12-31T08:05Z assigned: kit-coordinator
- 2026-12-31T08:05Z How it is shared: a control of its own in the library, PlaybackBar, a line without a knob. Not a mode of Slider, whose knob, ticks and steps do not fit, and not ProgressBar, which only shows.
  - It takes the position, the length (left out: not known), whether the player can go to a place, and one request on release. The line follows the pointer meanwhile, Escape gives it back, and what was asked stays shown until the player answers or a second has passed. That is what Now Playing does today, and its code moves there.
  - To a screen reader it is a slider named Position, with the time as its value. In an app the keyboard reaches it: arrows a few seconds, Home and End. In the menu bar it stays out of the keyboard's way.
  - A length that is not known: the line is empty and takes no press.
  - Now Playing then uses it, unchanged to the eye. For the 86th build or the one after; not urgent.
- 2026-12-31T08:35Z assigned: t2902-playback-bar
- 2026-12-31T08:39Z started
- 2026-12-31T08:39Z PlaybackBar is written and pushed on kit/t2902-playback-bar, with Now Playing using it. The bar advances itself when given a point in time and a rate, because only it knows when a place is held or asked for. It can draw the times, which follow the pointer. Checks and translations next, on hosted runners.
- 2026-12-31T09:01Z First hosted runs, both processors: Now Playing's own checks all pass, and the new bar's pointer, keyboard and screen reader checks pass. Fixed from them: the focus ring had to follow the library's one rule, and continuous corners changed the ends of the menu bar's line by a few pixels. Second runs started. The framework does not mirror layouts right to left yet, so that could not be checked.
- 2026-12-31T09:09Z T504, owner on 2026-12-31 at 09:07 UTC
  - “Looks good! Can we smoothly animate the progress bar as we play? File transfers already so that, so I believe it’\s a builtin feature no?”
- 2026-12-31T09:10Z The owner, through Apps (09:07Z): the click controls of Video are approved, and the fill is to move smoothly while a video plays, as on transfers. It goes into the shared bar, so the song line in the menu bar gets the same movement.
- 2026-12-31T09:11Z Correction to my transcription of the owner’s T504 request at 09:07 UTC on 2026-12-31.
  - “Looks good! Can we smoothly animate the progress bar as we play? File transfers already so that, so I believe it's a builtin feature no?”
- 2026-12-31T09:12Z The owner wants the fill to move smoothly while something plays (relayed by the coordinator, from Apps). Written: the bar moves the fill a screen pixel at a time through a shared value, with no render of the app per step, takes a small error up gently, and keeps once a second under Reduce Motion, as ProgressBar sets new shares at once there. Checks and cost measurements running.
- 2026-12-31T09:16Z The owner liked the movement in Video's preview and wants the bar to move immediately on Play (T504, 09:15Z, through Apps). Added to the shared bar: it moves from the moment the app says that it plays, before the player's next report; the total time as an option at the end of the line, with hours.
- 2026-12-31T09:18Z Added what the owner and Apps asked: the time after the line as the time left or the length, hours, labels that keep their width and give way in a narrow bar, movement from the moment of Play, and a fill that ends at the place from 0 on. The props: times is "left" or "total", position is a point in time and a rate. Checks running on both processors.
- 2026-12-31T10:30Z A unit test that counts renders found that the bar rendered at each step of its fill; fixed. The same count in the test app had read 0 because that build does not report renders, so it is gone. Every other taken-out behavior turned its check red on both processors. Running the final checks.
- 2026-12-31T10:46Z Final checks green on both processors: unit tests, types, pointer, keyboard, screen reader and movement checks, and the menu bar's six pictures unchanged. The form of the props is settled and Video can move to PlaybackBar. Ready for review on kit/t2902-playback-bar.
- 2026-12-31T10:48Z Read by the coordinator and accepted for the 86th build. Video can move to it.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T12:37Z In build 86's first whole run the check of playing on after a pause went red once (arm64): the fill stepped back by half a point.
  - The cause is in the bar. While it plays the fill stands on whole pixels; paused, it was drawn at the exact place between two. Playing on, it could go back by up to half a pixel.
  - Repaired: a paused fill stands on the pixel where it stopped. A new unit test pauses at ten places within one pixel; it is red without the repair and green with it.
  - Joined into build 86. Not yet run on Linux with the repair: the build's next whole run does that, pictures of the menu bar included.
- 2026-12-31T14:06Z A fault seen in three runs of branches on build 86, never on main: the example 'Playback bar' in the first-frame check, always the same 2390 pixels.
  - In a narrow bar (210 points and less with hours) the first frame shows both times squeezed around the line, and the next one leaves them out: the width is known only after the first layout. The check catches that frame only sometimes, but it is there each time.
  - Being repaired for build 86: the layout itself decides, in the same frame.
- 2026-12-31T14:06Z First-frame repair of PlaybackBar (kit/t2902-first-frame): started. Plan: let the layout decide which times show, in the first frame; see the fault red every time first.
- 2026-12-31T14:12Z First-frame repair pushed on kit/t2902-first-frame (cdac75f828): the layout leaves out a time that does not fit, with no measured width. Unit tests red before and green after; off-screen pictures of the canvas entry are byte for byte as before, light and dark. Linux red/green now on a hosted job (run 52979484415).
- 2026-12-31T15:06Z Red and green on Linux (hosted run 52986259607): the frame-by-frame check of narrow bars fails 5 of 5 times with the old component (two squeezed frames) and passes 5 of 5 with the new one. The first-frame entry check, run on this entry alone, passed 12 of 12 even with the old one, so it cannot show the fault by itself. Head 275d's successor pushed; a whole kit run with x86_64 started.
- 2026-12-31T15:09Z First-frame repair read whole by the coordinator, accepted and joined into build 86 (on the Mac; it is pushed when the build's present run has ended). The layout now decides which times a narrow bar shows. The menu bar's pictures are looked at in the build's last run.
- 2026-12-31T16:22Z Whole run 52987322341 (arm64 and x86_64) at 10a8c659a0 read job by job: all green but behaviour-1 (x86_64), one FAIL, long.surface.rest-top-and-leave (a long menu under a resting pointer; no playback bar in it, and seen red in earlier hosted runs). The first-frame check passed on both processors, the playback bar, Now Playing and menu bar checks too. Repeating the long-menus part on x86_64 (hosted run 52998240779).
- 2026-12-31T16:25Z The one red of its whole run, long.surface.rest-top-and-leave, is of a kind not seen before: the menu's picture still changed 0.8 to 1.3 s after the pointer had left the strip. The earlier reds of this check were the other half (it had not begun to scroll). Being read before build 86 lands; it is not about the playback bar.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: how it looks and presses for the owner in Now Playing.
- 2026-12-31T17:03Z long.surface.rest-top-and-leave, repeated six times on x86_64 (hosted run 52998240779): 0 red of 6. The red of run 52987322341 kept no pictures, so what differed is not known; the check now saves both and the box of the difference (6592ea45d6, not yet run). No repair made.
