---
id: T479
title: Touchpad, stage 2: the glide and the scroll distance tried on real GTK, Qt, Chromium and Firefox windows
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-22
updated: 2026-12-23T06:37Z
---

## Goal

Stage 2 of the touchpad pipeline (the design is desktop/compositor/docs/proposals/touchpad.md, section 7.4; D222): a test only, before anything is built on it.

The design's riskiest part is the compositor's own glide for apps of other toolkits: it is sent as more finger movement, and the protocol's stop is held back until the glide ends. Whether GTK, Qt, Chromium and Firefox take that without adding a glide of their own is read from their code so far, and not tried.

The owner, 2026-12-22, added to it: "we need solutions for the scroll distance differing per toolkit." The design measured that the same movement scrolls a Qt list 1 point, a GTK 4 list 2.5 and a browser up to 12, and had leaned to accepting it. That lean is gone.

## Choice

Scrolling in apps of other toolkits (GTK, Qt, Firefox, Chromium) on our desktop: two points, each with my lean. Both were tried and measured on our compositor; nothing is built yet.

(1) The glide. After a flick, our compositor would glide for these apps as it does for ours: the glide is sent to the app as more finger movement. Tried: all four toolkits follow it and none adds a glide of its own, on one condition: when a touch catches the glide at speed, the app is told of the stop 300 ms after the last movement (at 200 ms Chromium still glided on by itself in 3 of 8 tries). The cost: in those apps the scroll bar fades and the edge returns 300 ms later than they would. My lean: yes, for every toolkit.

(2) The distance. For the same finger movement, where our apps move 1: a GTK 4 app moves 2.5, Firefox 4, a Qt Widgets app 6, Chromium 12. My lean: the compositor corrects it, dividing what it sends by the app's toolkit's factor. The toolkit is known from the libraries the app's process has loaded, with no list of apps. Tried: 100 points of finger moved 100 points of content in GTK 4, Qt Widgets, Firefox and Chromium. It reaches every app with nothing changed in the app.

What the correction leaves: Qt Widgets and GTK 3 have no single factor, so they are close and not exact; an app that mixes toolkits (a Qt app with a web view) gets one factor; an unknown toolkit gets none; it is not yet tried on an app inside a Flatpak sandbox. What it costs: a table of about five numbers, checked again at each toolkit's release.

The other ways, measured: only Firefox and Chromium have a setting for it, and a setting reaches only the browser we ship; GTK 4 has none; a patch to GTK or Qt would miss Flatpak apps. For our own browser its own settings are the cleaner way, on top of the correction.

The write-up with every table: desktop/compositor/docs/toolkits.md on the branch kit/t479-toolkits (on main once its run is read).

1. Yes to both leans: our glide for every toolkit, and the compositor corrects the distance
2. Yes, with changes (I'll say which)
3. The glide only; leave each toolkit's own distance for now
4. Not yet: I have questions

Lean: 1

## Answer

- 2026-12-23T05:55Z wrote: 1. I don't understand the problem: can't we send a different kind of event, like a scroll with no momentum or something? Or maybe a scroll immediately followed by a stop, so that the app doesn't add momentum? 2. I'm not sure how the linux community has accepted to end up in this mess... but I guess that's also our opportunity to do the work and fix it. So yes, let's have presets by framework. Are there frameworks that we can give a variable too that set the multiplier rather than us having to do it on our end? You said Chromium has a setting, can it be set through env variable?

## Done when

- [x] Real GTK 4, Qt 6, Chromium and Firefox windows run under our headless compositor in a check, each showing a long list or page whose scroll position the check can read.
- [x] For each toolkit: fed a glide as finger deltas with the stop held back as section 7.4 says (both axes' stops in one frame, three frames of value 0, a quiet gap), does it add a glide of its own, start a new scroll, or behave; the result as a table, with what each rule of 7.4 turned out to be needed for.
- [x] For each toolkit: the points its content moves for the same finger movement, measured; and the solutions for making them agree, each tried where it can be: a correction by the compositor for each client by its toolkit (how the toolkit is known without a list of app names), the high-resolution scroll values, a setting the toolkit itself reads, a patch we would carry. For each: what it fixes, what it breaks, what it costs to keep.
- [ ] A recommendation to the owner for the glide (does the lean hold, toolkit by toolkit) and for the distance (which solution), as a question in their inbox, before stage 3 starts.
- [ ] Read by the coordinator; the check kept in the desktop workflow if it is cheap enough, with its measured time; on main.

## Log

- 2026-12-22T13:31Z started
- 2026-12-22T13:31Z Started. How the three limits are met (accepted by the kit coordinator):
  - The toolkits come from Fedora 44's own prebuilt packages, unpacked without root on the remote build machine's kit container, as the compositor's libraries are there now: GTK 4 with PyGObject, Qt 6 with PyQt6, Firefox, and Chromium (Fedora's binary package, never built by us). Nothing on the Mac.
  - Clean room: the toolkits' public code is read only to understand what they do with the protocol; nothing of it is copied.
  - Sizes and times are measured and sent to the coordinator before anything goes near the desktop workflow.
  - Each version is recorded, with where the Flatpak runtimes' versions could differ. Electron is treated as Chromium unless found to differ.
- 2026-12-22T13:41Z First pieces on kit/t479-toolkits (bf2b0c02), no run yet:
  - The compositor's test input gets test_axis: one axis frame sent as given, past the feel, so a finger frame of value 0 can be sent without being a stop, and stops can go alone or together.
  - desktop/compositor/test/toolkits/: fetch.sh (Fedora's packages, unpacked without root), a GTK 4, a Qt Widgets and a Qt Quick window and a page for the browsers, each reporting its own scroll position, and the driver toolkits.py with the cases of section 7.4 and each rule taken away in turn.
  - The packages' download, measured on the remote machine: GTK 4 19 MB, PyQt6 and Qt Quick 105 MB, Firefox 232 MB, Chromium 214 MB (about 570 MB in all, under a minute).
- 2026-12-22T14:08Z Measured on the remote machine, headless at scale 1, through the new test_axis. Versions: GTK 4.22.5, Qt 6.11.3 (PyQt6 6.11.0), Firefox 162.0, Chromium 159.0.8154.107, all Fedora 44's.
  - Content points per protocol point: GTK 4 2.5; Qt Widgets 6 (a scroll area); Qt Quick 1, but it drops a stroke's first three frames; Firefox 4; Chromium 12.
  - Their own glide after a stop at the lift (360 points sent): GTK 4 1,860 points; Qt none; Firefox about 6,000; Chromium 1,330.
  - Our glide sent as finger frames, its stop held back as in section 7.4: no toolkit adds a glide when the glide ends slowly. Each rule taken away changes nothing then.
  - When a touch catches our glide at speed (about 1,400 points a second), the quiet gap before the stop is what matters. GTK 4 with no gap glides 800 points on its own, 96 after 100 ms, none after 200 ms. Firefox glides 2,800 with no gap, none from 100 ms. Chromium glides 1,330 in 1 of 3 tries at 200 ms, and in none of 3 at 300 or 400 ms. Qt never glides.
  - The three zero frames help no toolkit. They do not stop Chromium's glide, in this build.
  - A correction by toolkit (what is sent divided by its factor) brings 100 points sent to 100 points moved in GTK 4, Qt Widgets, Firefox and Chromium, within 0.2%. Qt Widgets keeps the fractions.
  - Each toolkit is known from its pid by the libraries its process maps (libgtk-4, libQt6Widgets or libQt6Quick, libxul, the Chromium binary). The two browsers also map GTK 3, so the browser wins.
- 2026-12-22T14:38Z Findings written to desktop/compositor/docs/toolkits.md on kit/t479-toolkits (6f3d4d4f), and the recommendation sent to the coordinator to put to the owner.
  - Glide: the lean holds for GTK 4, Qt, Firefox and Chromium, with the quiet gap before the held-back stop at 300 ms. At 200 ms Chromium still glided in 3 of 8 tries; at 300 or 400 ms in none of 9.
  - The single-frame stops and the three zero frames were needed by no toolkit.
  - Distance: a correction by the compositor per toolkit, the toolkit known from the libraries its process maps, recommended. The toolkits' own settings exist only for Firefox (a multiplier of 25 gives exactly our distance) and Chromium (12 becomes 2.5). The high-resolution value fixes nothing. A patch misses Flatpak apps.
  - Size and time for a workflow check: 456 MB downloaded, 1.4 GB unpacked, about 75 s for five toolkits and three cases, plus the download.
- 2026-12-22T14:38Z checked: Real GTK 4, Qt 6, Chromium and Firefox windows run under our headless compositor in a check, each showing a long list or page whose scroll position the check can read.
- 2026-12-22T14:38Z checked: For each toolkit: fed a glide as finger deltas with the stop held back as section 7.4 says (both axes' stops in one frame, three frames of value 0, a quiet gap), does it add a glide of its own, start a new scroll, or behave; the result as a table, with what each rule of 7.4 turned out to be needed for.
- 2026-12-22T14:38Z checked: For each toolkit: the points its content moves for the same finger movement, measured; and the solutions for making them agree, each tried where it can be: a correction by the compositor for each client by its toolkit (how the toolkit is known without a list of app names), the high-resolution scroll values, a setting the toolkit itself reads, a patch we would carry. For each: what it fixes, what it breaks, what it costs to keep.
- 2026-12-22T14:39Z The agent's results, read by the coordinator in its write-up (desktop/compositor/docs/toolkits.md on kit/t479-toolkits, 6f3d4d4f): the distance table, the caught-glide table and the solutions tried.
  - The glide: GTK 4, Qt, Firefox and Chromium all follow our glide sent as finger movement, and none adds its own after a glide that slows to its end. When a touch catches our glide at speed, one rule matters: a quiet gap before the stop. GTK 4 needs more than 150 ms, Firefox 100 ms, Chromium more than 200 ms (it glided in 3 of 8 tries at 200 ms, in none of 9 at 300 or 400 ms). The design's other two rules were needed by nobody. So 300 ms, not the design's 200.
  - The distance, for the same finger movement, ours being 1: GTK 4 2.5; Qt Widgets 6 (5.1 by rows for a list); Qt Quick 1; Firefox 4; Chromium 12. A correction in the compositor by toolkit, the toolkit known from the libraries the client's process maps, brought GTK 4, Qt Widgets, Firefox and Chromium to 100 points for 100 sent, within 0.2%.
  - Not tried: a client busy during the glide, GTK 3, libadwaita's swipes, Electron, anything inside a Flatpak sandbox.
  - The check is not put in the desktop workflow now (456 MB of packages to fetch, about two minutes): it is a check run by hand at a toolkit's release and when this path changes, said in the README with its sizes. The coordinator's call; it is revisited when stage 3 builds the glide.
- 2026-12-22T14:39Z asked: Scrolling in apps of other toolkits (GTK, Qt, Firefox, Chromium) on our desktop: two points, each with my lean. Both were tried and measured on our compositor; nothing is built yet. (1) The glide. After a flick, our compositor would glide for these apps as it does for ours: the glide is sent to the app as more finger movement. Tried: all four toolkits follow it and none adds a glide of its own, on one condition: when a touch catches the glide at speed, the app is told of the stop 300 ms after the last movement (at 200 ms Chromium still glided on by itself in 3 of 8 tries). The cost: in those apps the scroll bar fades and the edge returns 300 ms later than they would. My lean: yes, for every toolkit. (2) The distance. For the same finger movement, where our apps move 1: a GTK 4 app moves 2.5, Firefox 4, a Qt Widgets app 6, Chromium 12. My lean: the compositor corrects it, dividing what it sends by the app's toolkit's factor. The toolkit is known from the libraries the app's process has loaded, with no list of apps. Tried: 100 points of finger moved 100 points of content in GTK 4, Qt Widgets, Firefox and Chromium. It reaches every app with nothing changed in the app. What the correction leaves: Qt Widgets and GTK 3 have no single factor, so they are close and not exact; an app that mixes toolkits (a Qt app with a web view) gets one factor; an unknown toolkit gets none; it is not yet tried on an app inside a Flatpak sandbox. What it costs: a table of about five numbers, checked again at each toolkit's release. The other ways, measured: only Firefox and Chromium have a setting for it, and a setting reaches only the browser we ship; GTK 4 has none; a patch to GTK or Qt would miss Flatpak apps. For our own browser its own settings are the cleaner way, on top of the correction. The write-up with every table: desktop/compositor/docs/toolkits.md on the branch kit/t479-toolkits (on main once its run is read). (1: Yes to both leans: our glide for every toolkit, and the compositor corrects the distance; 2: Yes, with changes (I'll say which); 3: The glide only; leave each toolkit's own distance for now; 4: Not yet: I have questions)
- 2026-12-22T14:47Z Pushed for landing: kit/t479-toolkits at 3869946e, desktop run 51085653913.
  - test_axis is refused without the test input: headless-check's touchpad step, remote run 20261222-144300-e765, PASS.
  - The check stays one run by hand (the coordinator's call). The compositor's README says how, its size and time, and when to run it.
  - The write-up adds how a sandboxed app's toolkit would be known (from documentation, not tried; the worst case is a wrong factor for that one client) and what a client of no known toolkit gets (the plain values).
- 2026-12-22T15:21Z Desktop run 51085653913 on 3869946e is green on all four parts, nothing failed. test_axis is refused without the test input on both renderers. The branch is ready for the coordinator to land.
- 2026-12-22T15:22Z The stage's branch landed on main as 02beba63 (run 51085653913 read by the coordinator: the four parts green; the refusal of the test request without the test input seen on the gpu renderer in part 2, and reported on the cpu one in part 4). Landed with a run on main, since the window shadows change had touched the same check file minutes before. Stage 3 waits on the owner's answer.
- 2026-12-23T05:55Z answered: 1. I don't understand the problem: can't we send a different kind of event, like a scroll with no momentum or something? Or maybe a scroll immediately followed by a stop, so that the app doesn't add momentum? 2. I'm not sure how the linux community has accepted to end up in this mess... but I guess that's also our opportunity to do the work and fix it. So yes, let's have presets by framework. Are there frameworks that we can give a variable too that set the multiplier rather than us having to do it on our end? You said Chromium has a setting, can it be set through env variable?
- 2026-12-23T05:56Z The owner, 2026-12-23, answering the question, in their words: "1. I don't understand the problem: can't we send a different kind of event, like a scroll with no momentum or something? Or maybe a scroll immediately followed by a stop, so that the app doesn't add momentum? 2. I'm not sure how the linux community has accepted to end up in this mess... but I guess that's also our opportunity to do the work and fix it. So yes, let's have presets by framework. Are there frameworks that we can give a variable too that set the multiplier rather than us having to do it on our end? You said Chromium has a setting, can it be set through env variable?"
  - Settled by this: presets by framework for the distance (point 2). Open: point 1's two ideas and the question on a variable per framework; the agent answers each with what was tried and tries what was not.
- 2026-12-23T06:01Z Second round started for the owner's two questions of 2026-12-23. Main is merged into kit/t479-toolkits (56994060, [skip ci]).
  - The check gains GTK 3, holds and time-stamped events at a catch, other sources, and a look at the scroll bar and the edge effect.
  - One batched remote job is queued (20261223-060131-6a6f).
- 2026-12-23T06:37Z First job of the second round read (20261223-060131-6a6f). The owner's second idea works with one event added.
  - A stop at once, then 'two fingers rest on the pad': no glide of its own in GTK 4 (4 of 4), Firefox (4 of 4) and Chromium (8 of 8). GTK 3 still glides (2 of 2). Qt never does.
  - A stop at once alone, or after zero movements sent at once: GTK 4, GTK 3, Firefox and Chromium all glide.
  - Another source than the finger's cures Chromium only, and makes Firefox scroll by animated lines, 11.4 points a point.
  - A stop stamped 300 ms ahead cures GTK 4, GTK 3 and Firefox, not Chromium.
  - Firefox's policies file does not take the multiplier. GTK has no setting for it.
  - A second job repeats the winning variant (a quick tap, the fingers moving on, 8 tries) and tries the remaining settings, Electron included (20261223-063732-5aca, queued).
