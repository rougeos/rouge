---
id: T1119
title: Portal: a sandboxed app keeps the screen on through the portal's Inhibit
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-24T07:44Z
parent: T340
---

## Goal

A sandboxed app, or a browser, asks the desktop portal to keep the screen on (`Inhibit`, the flag "idle"), and the desktop treats it as it treats the compositor's own request.

The rule is the owner's (D241): "Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it."

- The portal's word reaches the compositor's own list, under the right app's id.
- It ends with the request, with the app's connection and with the app's last visible window.
- Sign-out and switching user belong to T858 and T859. Here they are answered as not held.
- A page comes first, then the code.

## Done when

- [x] A page of one or two screens in desktop/portal/docs, read by the kit coordinator before the code
- [x] The request holds only while a window of that app is seen, and ends with the request, the app's connection and its last visible window
- [x] The menu bar's list names the right app, and stopping it there holds for the portal's request too
- [x] The bounds: how many at once for one app, and a request that never closes
- [x] Sign-out and switching user are answered as not held, and the page says so
- [x] Measured: what browsers and a video player really send, the older screen saver name included
- [x] Both outside readers on the code before it lands

## Log

- 2026-12-24T00:04Z - Read: how the portal's front end passes an app's Inhibit on (1.22.1 of the image and 1.22.2), and how Firefox, Chromium, WebKit, GTK, SDL and VLC choose their way to ask.
  - Seen in Firefox's source: it tries the portal before the window's own request, so naming the portal moves Firefox to it.
  - Started a trial on a hosted runner (branch kit/t1119-trial, never to land): seven store apps in their sandboxes, with every way they ask written down. Run gh-51469476095.
- 2026-12-24T00:26Z - First measurement (run gh-51470213974, arm64, each app in its real sandbox, a stand-in in the place of our service).
  - Firefox 162 and Chromium 159 ask the portal: 'idle' for a video with sound, 'suspend' beside it for the sound. Two requests at once at the most, and both are ended at a pause, when another tab covers the video, and when the app is ended by force.
  - No app names its window. Firefox writes its own name there, the others nothing: so the request can only be tied to the app, not to one of its windows.
  - mpv asks with its window only. Haruna knows the older screen saver name alone. VLC does not start: its package is made for X11 only.
  - Two answers of this run do not count: Epiphany asked nothing because my clip was a loop, and Chromium made no request with its window because my seat had no keyboard. Both repaired; runs gh-51472940017 and gh-51472954666.
- 2026-12-24T00:56Z Two more jobs read (gh-51472940017 and gh-51472954666): the same apps with no portal for it, with one that refuses, and with the older name beside it
  - Correction: Epiphany's rows say nothing, in all four modes. Its video never played (its page says NotSupportedError). My earlier word that the looping clip was why is wrong. What it asks for is known from its source only.
  - Firefox: with no Inhibit in the portal it uses its window's own request. As soon as the portal has it, it uses the portal alone, also when the portal refuses. So the portal's half must do all that the window's request does today.
  - Chromium: asks through the portal and on its window at once. A refused request is never closed by it: eight stood open until it ended.
  - Showtime: the first play goes through the portal, after a pause through its window.
  - Haruna: only the older screen saver name. With nobody there it keeps nothing.
  - Firefox and Chromium ask the same with and without the older name: for them it is not needed.
- 2026-12-24T01:01Z The design page is written and pushed: desktop/portal/docs/screen-on.md on kit/t1119-portal-awake (4919c6b85), for the coordinator to read before any code
  - Its first screen has the essence, the rest is for the readers of the code.
  - Proposed: only 'idle' is held; 64 requests an app; the older screen saver name left out for now (of the players tried, Haruna alone needs it).
  - Two questions for the owner are in its section 10: may music hold off sleep, and the older name.
  - Not known: what Epiphany sends (its player did not take the trial's clip) and VLC (its package is for X11 only).
- 2026-12-24T01:01Z blocked: The coordinator reads the design page before any code is written
- 2026-12-24T01:22Z The design page (desktop/portal/docs/screen-on.md on kit/t1119-portal-awake) is read and accepted by the coordinator, with one addition: what happens when the compositor restarts while requests are open. The older bus name stays out for now, the coordinator's decision. The question on music and sleep waits until something puts the machine to sleep by itself.
- 2026-12-24T01:23Z started: The coordinator read the design page (4919c6b85): build it as written. The older name stays out. To add: what happens when the compositor restarts while requests are open. T761 comes first.
- 2026-12-24T01:42Z The first cut of the code is written, on kit/t1119-portal-awake (154e14c12)
  - The compositor: a small protocol of ours, rouge_awake_v1, by which the portal's service names the apps that ask. It counts while any window of that app is seen, with the same list and the same stop as before. Not offered to apps in a sandbox.
  - The service: takes a request at once, follows the app's own connection to the bus, and ends the request with it. An app that is gone before its request arrives is found gone.
  - When the compositor goes, the requests stay: the service connects again while an app asks, and says its list again. Its name is asked of the person's service manager each time, for the service may be older than the session.
  - The service builds, its clippy is clean and its unit tests pass (first cut). The checks of both parts run now, for the first time. Not yet ready for the outside readers.
- 2026-12-24T01:58Z The first cut is pushed (7845f6672, on joint-g0): the portal's service, the compositor's side, their checks
  - The service's own check: 53 of 53 without the front end. Its 16 faults, put in one at a time, are each caught.
  - Real Chromium from the store, behind the real front end, with our service and our compositor: every step holds (plays, paused, covered, stopped by the person, allowed again, killed).
  - Real Firefox failed 6 steps, a fault of ours. When an app uses a request's word again, the front end adds one of its own to the path, and our service refused such a path. Repaired, and being run again.
  - Order for the image: the compositor's pin moves before or with the service's. With the service alone Firefox is told "taken" and nothing keeps the screen on.
  - Still running: the full desktop run, and the compositor's faults.
- 2026-12-24T02:23Z The code is ready for the outside readers once the last run is read (3b4544bb4)
  - The full desktop run is green on the head before it (abacb8755, arm64): 5,322 checks pass, none fails. The last commit changes the portal's service alone. The same run goes on the final head now.
  - Real Firefox and Chromium from the store pass all 11 steps each, with our service and our compositor: a video plays, pauses, plays again; its window is covered and seen again; the person stops it and allows it; the page's own request; the app is killed.
  - Two faults of ours found on the way and repaired, each with a check that fails without it: a request whose word the app had used before was refused (Firefox, from its second on), and the end of a refused request could end the next one under the same path.
  - Each check was seen failing with its fault in: 18 for the service, 7 for the compositor.
  - Not checked: x86_64, a real screen, and the order of the two pins on an image.
- 2026-12-24T02:39Z Ready for the outside readers: 3b4544bb4 on kit/t1119-portal-awake
  - The full desktop run on that head, arm64: 5,323 checks pass, none fails, none unjudged. The log is read.
  - Waiting for: both readers, whom the coordinator starts.
- 2026-12-24T02:50Z Both outside readers are done; the coordinator's rulings are with the agent. Repairs under way before it lands.
- 2026-12-24T02:50Z Both outside readers are done; the repairs are under way
  - When they are made, the coordinator reads the whole difference, and one reader reads the service's part once more.
- 2026-12-24T03:02Z The repairs are written and pushed (fb5f71c0c); their first build and checks run on a hosted machine
  - Each of them has a check that is to fail with the old code; that is shown next.
  - Read in the front end's source, 1.22.1 and 1.22.2: a new request can never come before the end of an older one with the same path.
- 2026-12-24T03:12Z First results on the repairs (5f6e5ef82): both programs build without a warning, 55 and 299 unit tests, the service's check but for one line, the compositor's step in both renderers
  - The one line: a second copy of the service already ended by itself, before the repairs too. The bus library answers a taken name with an error. That change was taken back; its check stays.
  - Running now: the new checks on the old code, 41 faults put in one at a time, and the full run 51498175061.
- 2026-12-24T03:25Z The full run 51498175061 on 5f6e5ef82 passes: 5,352 checks, none failed, none unjudged (arm64; x86_64 is not run on a branch)
  - The service's new checks ran in it, with the real portal front end too, and the compositor's in both renderers.
  - On the service as it was before the repairs, 11 of the new checks fail, as they should.
  - Still running: 41 faults put in one at a time, real Firefox and Chromium in their sandboxes, and the time that the compositor's look takes.
- 2026-12-24T03:41Z 41 faults put in one at a time: 40 are caught by the check meant for each
  - The one that was missed showed a check that did not reach its case (a watch that the bus refused, asked for again while an older request is still open). The check is mended (f95fd8baf), the program is unchanged.
  - Real Firefox 162 and Chromium 159 in their sandboxes pass every step on the repaired service.
  - x86_64, for the first time: both programs build without a warning, 55 and 299 unit tests, the service's check and the compositor's step pass.
  - The compositor's look at who keeps the screen on takes 9.6 us a frame (median) with 40 windows and one app asking that has none of them, 0.1 us with nobody asking.
  - The full run 51502076531 on the new head is under way.
- 2026-12-24T03:51Z The full run 51502076531 on the head f95fd8baf passes: 5,353 checks, none failed, none unjudged
  - All 41 faults are caught now, the one that was missed too.
  - Repairs reported to the coordinator, who reads the whole difference and has two files read by one outside reader once more.
- 2026-12-24T04:16Z Both outside readers are done; two small repairs, at c28ee8c1b.
  - On a hosted arm64 runner (gh-51506371640): 57 unit tests, 84 checks of `awake.py` and 79 of `check.py` pass, clippy is clean.
  - Each repair has a unit test, and it fails with the old lines put back. Eleven deliberate breaks around them: all caught.
  - `awake.py` ran there without the real front end.
- 2026-12-24T04:19Z The coordinator has read c28ee8c1b whole and accepted it. It lands before T761.
  - The full run 51507553460, with T761 on top, is under way: its portal job runs the checks with the real front end.
- 2026-12-24T04:34Z The full run 51507553460 has this head in it, under T761: 5,615 pass, 0 fail, 0 unjudged.
  - Its portal job runs the real front end: 57 unit tests, `awake.py` 91, `check.py` 88 and `dialogs.py` 236, no failure.
- 2026-12-24T07:44Z checked: A page of one or two screens in desktop/portal/docs, read by the kit coordinator before the code
- 2026-12-24T07:44Z checked: The request holds only while a window of that app is seen, and ends with the request, the app's connection and its last visible window
- 2026-12-24T07:44Z checked: The menu bar's list names the right app, and stopping it there holds for the portal's request too
- 2026-12-24T07:44Z checked: The bounds: how many at once for one app, and a request that never closes
- 2026-12-24T07:44Z checked: Sign-out and switching user are answered as not held, and the page says so
- 2026-12-24T07:44Z checked: Measured: what browsers and a video player really send, the older screen saver name included
- 2026-12-24T07:44Z checked: Both outside readers on the code before it lands
- 2026-12-24T07:44Z done

## Result

On main in 2089fa39b: a sandboxed app that asks through the portal keeps the screen on while its window can be seen; the menu bar names it and can stop it. Both outside readers before it landed; kit run 51534947132 and desktop run 51534951840, read job by job. On an image, the compositor's pin goes before the service's or with it.
