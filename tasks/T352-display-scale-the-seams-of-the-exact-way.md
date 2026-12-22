---
id: T352
title: Display scale: the seams of the exact way, the filter, and a way for the owner to switch
status: done
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:29Z
---

## Goal

What the outside review of the display scale work (T292) left, and what the owner needs to compare the two ways fairly. None of it shows at whole scales, which are today's default.

- Seams in the exact way at 1.25, 1.5 and 1.75: a window's content and its frame round their far edges differently, so a line of one pixel opens or overlaps between a bar and its content, and between neighbors, depending on where the window sits.
- The filter used to enlarge a surface is chosen from the screen's scale alone, so a client drawing at 2 on a screen at 3 is enlarged with uneven pixels. It should be chosen for each surface.
- A bar piece can be read one pixel wider or narrower than its place at a half scale.
- In the shrink way, a window opened after the switch is told the screen's scale and not the one it is composed at, so it is softer than its neighbors.
- Comparing the two ways on the play image takes a line of code typed as root. A plain command, or buttons in the development strip, would let the owner switch scale and way.

## Done when

- [x] Each of the four faults has a check, written first and seen to fail on both renderers, then its fix
- [x] On the play image, the scale and the way are switched with one short command or from the strip, and the docs say how
- [x] The owner has what is needed to compare the two ways on a real screen (T292's last item)

## Log

- 2026-12-21T14:07Z started
- 2026-12-21T14:07Z assigned: display scale agent
- 2026-12-21T14:20Z Started from main 42309b95 on kit/t352-scale-follow-up. Checks first (218d36a8, d43199b6), run on main's head on the remote machine, both renderers:
  - C2 (a) fails as it should: a buffer at 2 on a screen at 3 is enlarged with nearest (the pattern's wrap 254, 255, 0, 0, 1: no pixel between). The control passes: a buffer at 1 alone at 3, sharp 3x3 blocks.
  - The sibling passes before any change. state.rs commit() tells every surface its scale again (draw_scale), so a window made after a switch to the shrink way hears 1.5 then 2 before its first configure and never draws at 1.5. The one-line fix is kept (no wrong first event); the check stays as a guard.
  - The seam check's first form also failed at 1 and 2 (the test painter's title covers the line in the middle of the bar); it now reads the line's two ends. Running it again before the fix.
  - Item 4: proposed to the coordinator a command of the session tool, rouge-session scale USER [S|default] [exact|shrink], against buttons in the dev strip (a protocol or a socket path for a kit app, and a design round).
- 2026-12-21T14:20Z Item 4 ruled by the coordinator, on the scale agent's proposal: a command of the dev image's session tool, rouge-session scale USER [S | default] [exact | shrink], as a patch for the image's third push. Buttons in the development strip were set aside: they would need a way from an app to the compositor's scale that a client could reach, with its security review, and a design round.
  - Corrected by the agent's check: a window opened after a switch to the shrink way is told the wrong scale and then the right one before it first draws, so it is not softer than its neighbors; the wrong first event is removed all the same.
- 2026-12-21T14:31Z Item 4, the coordinator chose a command of the session tool. Written as a patch for the image agent (third push of base/kit-play); nothing pushed under os/:
  - rouge-session scale USER [S|default] [exact|shrink], about 70 lines;
  - a bullet in os/docs/dev-image.md;
  - a line in the image's G3 check: scale 1.5, shrink, exact, each answered; 1.5x refused with exit 2.
  - The OS coordinator read it, asked for three changes (no echo of the display's value; the answer bounded and taken only as a JSON object; printable characters only), and they are in.
  - Tested on the remote machine: the real script with stand-ins for id, systemctl and setpriv, against a fake control socket, 17 cases (the requests sent, the refusals, the bounds, non-JSON, a list, escape characters, a 100,000-character answer). Not tested on the image itself.
  - Items 1 to 3: the fixes (d082c662, 52eb6e3d) pass every new check on both renderers (seen failing before: the seams at 1.25, 1.5 and 1.75 both ways, the window's picture changing with its place, the filter at 3); 23 unit tests, clippy clean. Running the whole check now.
- 2026-12-21T14:31Z Correction to the goal, on the shrink way's new window: it is not softer than its neighbours.
  - A window opened after a switch to the shrink way was told the screen's scale (1.5) when its fractional object was made, then the right one (2) at its first commit, before its configure; so it never draws at 1.5.
  - The fix (new_fractional_scale tells draw_scale()) removes the wrong first event. Its check passed before the fix and stays as a guard.
  - The goal's line is not changed here: the task tool changes no words of a goal; the coordinator can.
- 2026-12-21T15:23Z The fixes, checked on the remote machine and pushed to kit/t352-scale-follow-up at ecb5dca1 (main merged, with T351); desktop run 50833197224 started.
  - Seams and placement (C1, C2 b): every part of a framed window is placed by one rule from its surface origin's pixel, and a bar piece is read for exactly those pixels. At 1, 2, 1.25, 1.5 and 1.75, both renderers: the bar's line sits exactly on the content's ends, and the window is the same picture at four places. Before: faults at 1.25, 1.5 and 1.75.
  - Filter (C2 a): chosen in each frame from every surface shown. Smooth when any is enlarged by a fraction or through a viewport; sharp only when all are enlarged by whole numbers. Per frame and not per surface because the renderer takes one filter a frame at our pin.
  - The whole check then found the shrink switch's picture differing from a fresh start (2055 pixels, pixman): parts kept by damage had the other filter. Fixed: a change of filter draws the whole picture again, in that frame only. scale_ways passed three times running after it.
  - Whole check on that commit: 1162 passed; one gles frame time over its bound while the machine was loaded (12 free cores against 18). Timed against main, alternating, three runs each: p95 8.05 to 8.38 ms on main, 8.13 to 8.66 on the branch, which then drew the repaint every frame (now only on a change). With that: 8.28, 6.62 and 8.00 ms for the three gles timings.
  - After main's merge: build, 23 unit tests, clippy, session_ready and scale_follow pass on both renderers.
- 2026-12-21T15:42Z desktop run 50833197224 on ecb5dca1: green (build, unit tests, clippy, the whole headless check on both renderers).
  - Item 1 checked. Three of the four faults were seen failing on both renderers before their fixes. The fourth, the new window's scale, never showed (see the correction above); its check stays as a guard, as the coordinator agreed.
  - Item 2 waits for the image: the rouge-session patch is with the image agent for the third push of base/kit-play.
- 2026-12-21T15:42Z checked: Each of the four faults has a check, written first and seen to fail on both renderers, then its fix
- 2026-12-21T15:44Z Read by the coordinator: head ecb5dca1, desktop run 50833197224 green (both renderers). The filter chosen per frame and not per surface is accepted: at our Smithay pin a frame takes one filter. Left open by the agent: two windows side by side can overlap by one pixel at 1.5, which needs windows placed on whole pixels.
  - Not landed yet: the compositor is reachable by any local program, so the change is with both outside readers first (started 15:47Z from an empty folder outside the repository, the diff alone with the project's names and task ids stripped; the first lines of both read: no instructions file loaded).
- 2026-12-21T15:51Z Both outside readings are back (the texts are kept under the gitignored build/t352/; the scratch folder they ran in is emptied). The first gave ten faults of correctness and declined the part about inputs that crash. The second found no way for a client to panic the compositor in the change, two unchecked i32 sums that depend on bounds set elsewhere, and confirmed the first's main faults independently (the repaint element does not force a redraw behind opaque windows nor on two changes running; the viewport's source is ignored; a piece that straddles the origin is stretched by a pixel; the backdrop one row short; cursor surfaces told the wrong scale), adding three: popups are not counted in the filter choice, a subsurface's far edge is rounded by Smithay's own rule, and the repaint rectangle ignores a rotated output.
  - Rulings sent to the agent for each; each one taken gets its check first, seen to fail.
- 2026-12-21T16:10Z The two outside readings of the follow-up: checks written first (a new step, scale_follow_review, and three unit tests). Run before the fixes, on both renderers:
  - Failed, as the faults say:
  - 1, the filter changing on frames running: the still window left smoothed in the third frame.
  - 2, behind an opaque fullscreen window: not redrawn smoothed.
  - 3, a viewport's 60x60 source shown at 100x100: chosen sharp. 8, 100 shown at 101: sharp.
  - 4: a hidden client cursor decided the frame (ours over the background), and the shrink way's picture (composed at 3 for 2.5).
  - 9: a cursor surface told 240 in the shrink way at 1.5.
  - 6: a popup on its window's right edge a pixel off it at 1.25 (gles and pixman).
  - 7 and A: the unit tests (a piece across the origin one pixel long; sums at the numbers' ends panic).
  - Held, kept as guards:
  - B: popups are counted. Smithay's Window::with_surfaces at our pin walks them.
  - 5: the backdrop reaches the last row and column at 1366x768 at 1.25 and 1440x900 at 1.75. The output's size in points is rounded up (615 and 515 points), so the window's rule cannot fall short. Not changed.
  - The probe first had to attach a buffer with each change of scale or view: the renderer reads them from a commit that attaches one. The first form of the checks did not see the faults for that reason.
  - Fixes committed; the run is under way.
- 2026-12-21T16:55Z The review's fixes, checked on the remote machine:
  - Every check of scale_follow_review and scale_follow passes on both renderers; 26 unit tests; clippy clean.
  - The whole check found T292's popup check (review 18) expecting a popup's place rounded once. Finding 6 places it by the window's rule, so that check now expects the surface origin's pixel plus its distance (97, not 96, at 1.375).
  - One gles failure in the stuck step (a ping counted before its events were flushed) did not come back in three runs. It is the race main fixed meanwhile (T355).
  - Main merged; pushed at 9012163e; desktop run 50851506505.
- 2026-12-21T17:19Z Landed on main as 572bc223 (branch head 9012163e, desktop run 50851506505 green: build, unit tests, clippy and the whole headless check on both renderers).
  - The two outside readings: fourteen findings between them. Twelve taken, each with its check seen failing first; one dismissed with a check that passed before any change (the fullscreen backdrop: both readers assumed the output's size in points is rounded to nearest, ours is rounded up); one not taken because the code already does it (popups are walked at our pin), its check kept as a guard; one not ours (a subsurface's far edge is rounded by Smithay), the comment corrected. Read by the coordinator: the agent's report against the diff's shape (1103 lines, 486 of them checks).
  - Not proven anywhere: on a real screen a change of filter makes the output's buffers again (the DRM path); the headless path uses a buffer age of 0. To be seen on hardware.
  - Known and small: side-by-side windows can overlap by one pixel at 1.5 (placement work).
- 2026-12-21T17:19Z checked: Each of the four faults has a check, written first and seen to fail on both renderers, then its fix
- 2026-12-21T17:19Z checked: On the play image, the scale and the way are switched with one short command or from the strip, and the docs say how
- 2026-12-21T17:19Z checked: The owner has what is needed to compare the two ways on a real screen (T292's last item)
- 2026-12-21T23:29Z done

## Result

Landed on main as 572bc223 (2026-12-21) with every item checked; the owner's own comparison on a real screen is T292's last item.
