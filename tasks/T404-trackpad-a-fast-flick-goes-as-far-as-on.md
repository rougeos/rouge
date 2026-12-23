---
id: T404
title: Trackpad: a fast flick goes as far as on macOS (growth with speed, and the glide it launches)
status: done
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T12:57Z
---

## Goal

A fast flick on the trackpad goes as far as it does on macOS.

The owner, on the laptop running a trial compositor, 2026-12-21 (relayed by the Mac hardware's coordinator), on the setting that damps slow strokes and leaves fast ones flat:

"Scrolling slow feels good. Scrolling with fast flicks feels WAY slower than macOS. We must be missing something. Work together with the kit agent to understand."

What is known:
- the laptop's pad, as the compositor receives it, gives the same distance per millimeter at every finger speed, up to the fastest flicks measured;
- our mapping can only damp slow strokes: its factor rises with speed toward a ceiling and never goes above it;
- our apps compute the glide after the fingers lift themselves, on every system, from the speed of the last movement they were sent. On macOS that movement arrives already multiplied at high speed by the system, so both the stroke and the glide it launches are larger there.

So the likely missing piece is growth above one at high finger speed, which the glide then multiplies. To be shown by measurement, not assumed: the speed window at the start of a short flick, and what the last movements before the lift are mapped to, may also cost distance.

Clean room, as the owner set it for the trackpad work: values come from behavior seen from outside (what our own app receives on each system for the owner's own strokes), never from another system's tables.

## Done when

- [x] Measured: for the owner's fast flicks, what our app receives and how far the list travels in all (stroke and glide), on the laptop with our compositor and on macOS; and where the difference comes from (speed growth, the glide's launch speed, the speed window).
- [x] The compositor's mapping can grow above one with speed, with its parameters changeable on a running session; unit checks; slow strokes keep the feel the owner called good.
- [x] Tried by the owner on the laptop; their words recorded; the defaults set from what they settle on.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T03:46Z started
- 2026-12-22T03:48Z The owner's words on preset G (a curve that keeps rising with finger speed: about half of flat when slow, 2.5 times at the fastest flicks), relayed by the Mac coordinator, 2026-12-22T03:48Z: "Yeah that's better." So growth with speed is the missing piece, as read. H (a stronger rise) is next, to compare flick distance against slow precision.
- 2026-12-22T03:48Z The owner, 2026-12-21, relayed by the Mac coordinator, after the trials of single presets:
  - "But also, you should be able to demonstrate that without needing my help."
  - So the curve is no longer found by asking the owner to flick each candidate. It is fitted and shown by measurement: the strokes already recorded on the laptop's pad (slow, medium and fast, 9 to 690 mm/s) are replayed with their real timings through the compositor's mapping into a real app of ours, the total travel (stroke and glide) is read from the app, and it is compared with the travel of the owner's own strokes recorded on macOS. The owner is asked again once, with a curve already shown to match for slow strokes and for flicks.
- 2026-12-22T03:49Z Plan changed by the coordinator, from the owner's word ("you should be able to demonstrate that without needing my help"): no more single presets for the owner. A replay rig comes first.
  - The laptop's recorded strokes are replayed with their real timing through the compositor's mapping into our scrolling, and compared with the owner's own strokes on macOS, replayed through the same scrolling. Then a curve is fitted class by class, and the owner gets one command to try with the table.
- 2026-12-22T03:57Z First numbers, from an offline model of our apps' scrolling (the renderer's launch and glide written out).
  - The model was checked against what our app drew on macOS: drawn glide over modelled glide has a median of 0.95 to 1.05, on four recent recordings (111 strokes).
  - On Linux, our apps time each scroll movement by when they read it, not by when it happened; on macOS they use the event's own timestamp. An app busy drawing reads a flick's movements together, and the glide's launch falls: in the model, with 16 ms frames the laptop's fast flicks go about half as far, and with 25 to 33 ms frames some lose the glide entirely. Put to the coordinator: the fix would be in the renderer's Wayland path.
  - The compositor's 40 ms speed window does not start low (a first movement is taken over one report); it lags as a flick speeds up, which costs 3 to 11% under G.
  - E costs flicks almost nothing at the lift (launch 0.98 of flat). So E felt slow because it is flat at speed.
  - The owner's macOS flicks of 20 to 60 ms of movement: total median 670 points, p90 3200, p95 about 5000. The laptop's recorded flicks reach about p80 at flat and p95 and above under G.
- 2026-12-22T03:58Z The finding, in plain words: on Linux, our apps time each scroll movement by the moment they read it, not by the moment it happened. When an app is busy drawing, a flick's movements are read together, the glide's starting speed is computed from the wrong times, and a flick goes about half as far, or does not glide at all. On macOS the event's own time is used, so this does not happen there.
  - The coordinator's ruling: this is part of T404 and comes before the curve, because a curve fitted on top of it would be fitted to noise.
  - First a check that replays a flick with its real event times, delivered in one burst; the glide must not drop. It fails today.
  - Then a patch to the renderer, proposed on this branch; the coordinator moves it to the fork.
  - A reading of how our apps receive movements on the laptop is to come passively, from the owner's ordinary use; nothing is asked of the owner.
  - Checked meanwhile:
  - The compositor sends the input library's own time on every axis event, the stop at the lift included, not its clock at dispatch.
  - That time is in milliseconds. In the model, this moves a flick's launch speed by 1 to 3% (sd), 9% at worst on the shortest flicks (four movements). That is small next to the fault, so the finer timestamps protocol is not needed for now.
- 2026-12-22T03:58Z From the trackpad agent's offline model of our own scrolling (checked against what our app drew on macOS: within 5% on 111 strokes), before the rig:
  - A second cause, and not the curve: on Linux our apps time each scroll movement by when the app reads it, where on macOS they take the event's own time. The glide's launch is a speed computed from those times, so when an app is busy drawing, a flick's movements are read together and the launch falls. In the model, the laptop's recorded flicks lose up to half their travel at 16 ms frames, and some lose the whole glide at 25 to 33 ms frames, depending on where the frames fall: a flick that 'sometimes does not go'.
  - Ruled by the coordinator: in this task, and before the curve. A check that fails today (a flick delivered in one burst keeps its glide), then a small patch for our renderer fork, handed to the coordinator.
  - The speed window does not start low; it lags up to 40 ms as a flick speeds up, 3 to 11% of a flick's total. Minor.
  - The setting that damps slow strokes costs flicks almost nothing at the launch: it felt slow because it is flat at speed.
  - The macOS reference is weak in one way, to be said with the result: the owner's recordings are on short lists, so the class's median mixes nudges; the fit is to a band (p75 to p90), and the owner's one trial is the judge.
- 2026-12-22T04:06Z Rig, first part (commit fc224b39, pushed without a run): the check flick (kit's behaviour, shard 2) and its long-list test app.
  - It replays made-up flicks under our compositor, each movement with its own time. Each flick is sent three ways: as an idle app reads it, as an app drawing a frame every 25 ms reads it, and all at once after the lift. The late readings must travel within 10% of the first.
  - The renderer patch is proposed beside it, under kit/patches/rune/proposed/: Wayland scrolls take the compositor's time for each event.
  - Running on the remote machine at the pin and with the patch: run 20261222-040554-e6bf.
- 2026-12-22T04:08Z The trackpad agent's proposal for the curve, approved in form by the coordinator: today's damping of slow strokes, times a growth term that rises with the square of finger speed toward a ceiling (two new named parameters, settable on a running session; a ceiling of 1 is today's curve exactly).
  - From the model with event times right: against the owner's macOS strokes of the same duration, flat and the slow-damping preset put a flick at the middle of the reference; G puts it 20 to 30% beyond the reference's top; a ceiling of about 2 puts it inside the band.
  - So the curve offered will be gentler than G: once flicks keep their glide when an app is busy, G would go further than what the owner called better.
  - Constraint added by the coordinator: the ordinary deliberate scroll (a stroke of a fifth to a third of a second) must stay within about 15% of what the owner called good under the slow-damping preset; the growth is to start later if needed, and if no value does both, that is reported, not chosen around.
  - Known weak points, to be given with the result: the macOS recordings are on short lists; the shortest flicks rest on few reference strokes; the laptop's real frame times are not known yet.
- 2026-12-22T04:10Z Curve B approved by the coordinator, with the form gain, v_half, top, v_grow (top 1 is today's curve exactly), and the default unchanged until the owner has tried it.
  - The first value to offer: top 2.5, v_grow 5000. In the model, flicks reach the middle of macOS's p75 to p90 band, and the ordinary scroll moves 9% from E.
  - Building it on kit/t404-flick; checking on the build machine.
  - Waiting: the rig's run on the remote machine (20261222-040554-e6bf) is queued behind two other agents' runs since 04:06Z.
- 2026-12-22T04:14Z The rig's first reading, at the pin (remote run 20261222-040554-e6bf), under our compositor with a real app: the fault is real, and it shows even when the movements are sent at their own pace.
  - The same flick's travel changes with when the app reads it. Read a frame late (25 ms), it goes 1.2 to 2.3 times as far; read all at once after the lift, 0.8 to 0.97 times. The check fails on frames for all three strokes, and on burst for the medium one.
  - Sent at their own pace, the shortest flick travelled 972 points, where the model of our scrolling, with the movements' own times, gives 2099. A flick of six movements: 1352 against 1650. The app reads late even then, because it is drawing its own scroll.
  - The patched run is going (20261222-041435-51a3; the first one stopped at a missing tool on the machine).
- 2026-12-22T04:19Z The first form of the renderer patch (remote run 20261222-041435-51a3) was not good enough. A flick sent at its own pace now travels about as the model says (the shortest: 1904 points against 2099). But read late, it went 0.76 to 1.9 times as far.
  - The cause: it estimated the compositor's clock from the shortest delay seen so far. While that minimum is still being learned, the last movements of a flick get squeezed together, and the launch weighs them most.
  - The patch now takes the compositor's time as the monotonic clock, which is what compositors use (the input library's clock), and gives no time when the stamp is not on that clock (ahead of it, or more than a second behind).
  - Run again: 20261222-041913-dd9d.
- 2026-12-22T04:30Z Correction to the two entries above on the patched runs (041435-51a3 and 041913-dd9d): the patch was not applied in them. On the remote machine it was applied inside the slot's own repository, which applies nothing and reports no error.
  - Those runs were the pin, built again. So their differences from the first run (a flick of 972 points, then 1904, 1906 and 1616) are the variation of the same unpatched app from one run to the next.
  - That variation is the fault itself: the travel depends on when the app reads the events.
  - Run again with the patch applied and checked: 20261222-043036-71a4.
- 2026-12-22T04:39Z The renderer patch is proven in the rig. Remote run 20261222-043419-f1b9, with the patch applied and checked.
  - Each stroke travels the same whether the app reads it at once, a frame late or all after the lift: the shortest flick 2098.9, 2099.0 and 2098.9 points; the six-movement flick 1650.0, 1650.1 and 1650.1; the medium stroke 679.3, 679.2 and 679.2.
  - That is exactly what the offline model of our physics gives (2099, 1650, 679), so the model behind the curve's table now holds on Linux too, not only against the macOS recordings.
  - The check now also holds each stroke to that travel (within 3%). At the pin it fails, with travels that change from run to run.
  - The patch, its note and its row in the table of what proves each patch are on the branch (3d22852d, 0614164a). The patch is with the coordinator to read.
  - Kit run 50973738100 is going; flick should fail in shard 2 at the pin, and nothing else.
- 2026-12-22T04:46Z The fork carries the patch: commit d86d455f on its patched branch, tag pin-2026-12-22c, read and accepted by the coordinator.
  - The pin moved to it on kit/t404-flick (47a715c5): the thirteen renderer lines of kit/Cargo.toml and kit/Cargo.lock, checked consistent with cargo metadata --locked in the build machine.
  - The patch's note moved from proposed to carried, with what the release speed is computed over and why whole milliseconds are small next to the fault; the file left proposed/.
  - The full kit run is 50974799820. The desktop run on the curve, 50970282736 (59e6bbf5), is green, and nothing under desktop/ changed since.
  - The laptop's strokes through the patched app under each curve match the model to 0.3 points or better (remote run 20261222-044010-08aa).
- 2026-12-22T04:47Z The curve to try, for the owner's one trial once the laptop's image holds the pin with the patch (the coordinator sends it).
  - The command: set_scrolling with gain 1, v_half 130, top 2.5, v_grow 5000. The compositor's default stays today's curve (top 1) until the owner has tried it.
  - The laptop's 17 recorded strokes at their own times, through our compositor's mapping and the patched app (remote run 20261222-044010-08aa), matched the offline model within 1% on all six curves tried.
  - Points, the middle stroke of each kind. The macOS column is the owner's macOS strokes of the same length (typical / long / longest tenth); then E, the new curve, and G.
  - A nudge: macOS 250 / 370 / 660; E 165; new 167; G 140.
  - An ordinary scroll: macOS 175 / 285 / 420; E 395; new 432; G 612.
  - A brisk one: macOS 460 / 950 / 1680; E 415; new 485; G 771.
  - A flick: macOS 900 / 3850 / 4950; E 1660; new 3255; G 4872.
  - The new curve keeps ordinary scrolls within 10% of E. It sends a flick to the middle of the long end of the owner's macOS flicks (p75 to p90).
  - After the fix, G would go further than what the owner called better.
  - Weaknesses: strokes matched by duration, not finger travel; the macOS lists were short, so their median mixes in flicks that hit the end; few strokes of each kind (6, 3, 3, 5).
  - A step down, named only if the owner says flicks go too far: top 2, v_grow 4000 (a flick about 2950).
- 2026-12-22T04:54Z The pin moved again on kit/t404-flick, by the coordinator's ruling, to save a second move: de03c1af (tag pin-2026-12-22d) carries T404's commit and T410's floating-configure fix on top.
  - Head ea3e109e; its tree was checked to be d86d455f plus T410's patch exactly.
  - Full kit run 50976026007.
  - At d86d455f on the remote, the flick part passes all twelve checks (2098.8, 1650.1 and 679.2 points, each reading within 0.1 of the others).
- 2026-12-22T04:56Z The step down, measured as the coordinator asked: top 2, v_grow 4000 (gain 1, v_half 130), the laptop's 17 strokes through the rig (remote run 20261222-045251-448a; within 0.6% of the model on every stroke).
  - A nudge 167; an ordinary scroll 432; a brisk one 484; a flick 2949.
  - Beside the curve to try (167, 432, 485, 3255): the same on everything but a flick, which goes 9% less far.
  - To be named only if the owner says flicks go too far.
- 2026-12-22T05:21Z The fix is on main at 8af969d2, landed on kit run 50976026007 (ea3e109e), read by the coordinator: green on arm64, x86_64 and macOS. The renderer pin is de03c1af on the fork (tag pin-2026-12-22d), which also holds T410's fix.
  - A scroll on Linux is now timed by the compositor's time for it, so a flick glides the same however late the app reads it: the same flick that travelled 972 to 4747 points at the old pin travels 2099 three times out of three.
  - The compositor's mapping can grow with the fingers' speed; its default is unchanged until the owner has tried it.
  - What is left: the image takes this pin (pushed to the image branch now), the laptop gets that image, then one message to the owner with the curve to try and its table.
- 2026-12-22T05:21Z The landing run on the branch, kit 50976026007 (ea3e109e), is green but did not judge the flick part: no compositor is built on a branch unless the painter changes.
  - The coordinator landed it on main as 8af969d2, with the renderer pin at de03c1af.
  - The flick part is judged first in main's kit run 50980107498, where a missing compositor is a failure. I read it there.
- 2026-12-22T05:22Z A correction to the entry above, by the coordinator: the branch run it landed on (50976026007) did not judge the flick check. Its log says the part was skipped for want of a compositor, which the kit workflow builds on a branch only when the painter changes. The coordinator read the jobs green and not that line; unjudged is not a pass.
  - Everything else in the run was judged, the pin move included, on arm64, x86_64 and macOS.
  - The flick check's proof so far is the remote machine: all 12 checks pass at the fork commit with the fix, twice, and fail at the old pin.
  - Main's own kit run on 8af969d2 (50980107498) judges it, since on main a missing compositor is a failure. The image's second pin is not merged before that run has passed it.
  - To fix: a branch that adds or changes a part that needs our compositor must not be able to go green with that part unjudged.
- 2026-12-22T05:57Z Main's kit run 50980107498 (8af969d2, the pin at de03c1af) judged the flick part on arm64: all 12 checks passed. 2098.8 / 2098.8 / 2099.0, 1650.1 / 1650.0 / 1650.1 and 679.2 / 679.3 / 679.2 points, paced, a frame late and in one burst.
- 2026-12-22T05:58Z Main's kit run on 8af969d2 (50980107498) judged the flick check, and it passed: the coordinator read the twelve flick lines in the arm64 shard's log (three flicks; each its expected travel, and the same travel whether read at once, a frame late, or all after the lift). The OS coordinator is told the second pin may merge when its image run is green.
  - In the same run the x86_64 shard behaviour-1 failed on one check of the canvas's prototypes, a click declined right after another. The same tree passed it forty minutes earlier and passes it on arm64; read as a race in the check, followed in T440.
- 2026-12-22T07:06Z assigned: coordinator
- 2026-12-22T07:06Z blocked: the laptop's image holding a desktop pin with the scroll-time fix; then the owner's trial of the curve
- 2026-12-22T07:06Z blocked: the laptop's image holding a desktop pin with the scroll-time fix; then the owner's trial of the curve
- 2026-12-22T08:57Z The laptop has the curve to try (Mac coordinator, 2026-12-22T08:56Z): it runs the desktop pin with the scroll-time fix, and gain 1, v_half 130, top 2.5, v_grow 5000 was applied live over the default. The coordinator tells the owner what to try.
- 2026-12-22T09:08Z The owner, 2026-12-22, on the laptop with the curve gain 1, v_half 130, top 2.5, v_grow 5000 applied (relayed by the Mac coordinator): 'Fast scrolling: yes better.'
  - So that curve becomes the compositor's default. It goes to the scroll agent after the macOS regression (T457): the default's values, its unit check, the README, one desktop run.
  - Checked items 1 and 2: the measurement and the mapping are on main since 8af969d2.
- 2026-12-22T09:08Z checked: Measured: for the owner's fast flicks, what our app receives and how far the list travels in all (stroke and glide), on the laptop with our compositor and on macOS; and where the difference comes from (speed growth, the glide's launch speed, the speed window).
- 2026-12-22T09:08Z checked: The compositor's mapping can grow above one with speed, with its parameters changeable on a running session; unit checks; slow strokes keep the feel the owner called good.
- 2026-12-22T09:08Z unblocked: The owner tried the curve on the laptop and called it better; the default follows.
- 2026-12-22T12:04Z The curve as the compositor's default, on branch kit/t404-curve-default (46a75583), at the kit coordinator's word after T457: gain 1, v_half 130, top 2.5, v_grow 5000.
  - Unit check the_default_is_t404s_curve: 12 of 12 scroll tests pass on the build machine.
  - The headless scrolling step now checks the default as f(N): 60 units at 750 a second arrive as 52.81 points, 20 at 250 as 13.20, 400 at 5000 as 682.23, and a wheel's click is untouched. Then it sets linear explicitly for the older checks. PASS on both renderers.
  - The scroll-points check sets linear itself (it checks that the app adds nothing). The flick check's expected travels move with the default, on purpose; new numbers come from this branch's kit run.
- 2026-12-22T12:20Z The default's first kit run (51052829267): only the flick check moved, as designed: paced travels 4,569.8, 3,178.1 and 842.9 pt against the linear 2,099, 1,650 and 679. Its frames and burst comparisons still pass.
  - Scroll-points PASS at 1x and 2x with linear set. Desktop run 51052829619 green.
  - The new numbers are in flick.py (b46bd1c3); the next run judges them.
- 2026-12-22T12:40Z The default's second kit run (51055919986 on b46bd1c3): every arm64 job green with the new expected travels.
  - Main merged with T449 (d9978041): the hold's checks beside the new default. On the build machine: 95 of 95 unit tests, and the headless scrolling and holds steps 0 failed on both renderers.
  - Kit and desktop runs on d9978041 started; the hold check will run under the new default for the first time.
- 2026-12-22T12:56Z The default on one head, d9978041: kit run 51059962281 green on every arm64 job; desktop run 51059962276 green on all four parts.
  - Flick, paced travels 4,569.9, 3,178.1 and 842.9 pt, PASS against the new numbers.
  - Hold under the new default, 6 of 6 PASS: the glide at 8,154 pt/s stopped 183 pt after the hold was sent (at most 355).
  - Scroll-points PASS at 1x and 2x.
  - Ready for the kit coordinator.
- 2026-12-22T12:57Z checked: Tried by the owner on the laptop; their words recorded; the defaults set from what they settle on.
- 2026-12-22T12:57Z checked: Checked by the coordinator and on main.
- 2026-12-22T12:57Z done

## Result

The trackpad's scroll curve the owner tried on the laptop is the compositor's default, on main as a713353a.

The owner, 2026-12-22, on the laptop with the curve applied live (relayed by the Mac hardware's coordinator): "Fast scrolling: yes better."

The curve: slow strokes are damped and fast ones grow toward 2.5 times (gain 1, half of it at 130 units a second, half of the growth at 5000). Linear, the default before, is still one command away on a running session.

Read by the coordinator in kit run 51059962281 and desktop run 51059962276 on d9978041:
  - a fast flick now travels 3,178 pt where linear gave 1,650; a short hard one 4,570 against 2,099; a medium one 843 against 679;
  - the hold gesture stops a glide under the new default (183 pt after it was sent, bound 355);
  - a mouse wheel's click is untouched;
  - the desktop's four parts with 0 failed, 95 unit tests.

Not verified: the owner's words are about fast scrolling; nobody has said the slow end feels right. It is a default now, not a settled value: a change is one line and one command to try.
