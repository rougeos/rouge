---
id: T1722
title: Apps: an update that starts when nobody is there gets time before the computer sleeps
status: done
owner: t1448-open-builds
area: os
created: 2026-12-26
updated: 2026-12-27T02:44Z
parent: T1642
---

## Goal

An app update that begins because nobody uses the computer can finish.

Since T1642 the service updates an open app when the login service says that nobody is there. The computer goes to sleep two minutes after that (D430), so a larger update is cut in the middle, and an app that is open all day, such as a browser, may wait a long time for its update.

To find out first: how long real updates take, and what a sleep in the middle does to one. A likely form: while such an update runs and the charger is connected, the service asks the login service to wait with the sleep, for a few minutes at most; on battery it does not.

## Done when

- [x] Measured: how often an update started at that moment is finished before the sleep, with three apps of different size
- [x] An update cut by a sleep goes on or starts again by itself after the wake
- [x] On the charger the sleep waits for a running update, with an end; on battery it does not

## Log

- 2026-12-26T19:37Z assigned: t1448-open-builds
- 2026-12-26T19:46Z started
- 2026-12-26T19:46Z Facts, update download sizes read from Flathub (x86_64, latest build): Firefox about 100 MB, LibreOffice 13 MB, Calculator 0.1 MB (whole: 133, 335, 2 MB). At 10 / 50 / 300 Mbit/s Firefox takes about 80 / 16 / 3 s. Sizes are real, times are computed.
- 2026-12-26T19:46Z A pull cut in a local test failed and did not go on; the service then throws away what it had. A waited update is tried once, so it comes again only with the next daily round. A real sleep was not tried.
- 2026-12-26T20:10Z Built and committed, not pushed yet (waits for T1765's run): an idle hold in its own unit for own update jobs, on mains, five minutes, once an absence, none after an unfollowed wake; a cut job waits and runs again. Unit tests 117 pass; three deliberate breaks each turned one red. Image test not run.
- 2026-12-26T20:11Z Built and read by the coordinator: accepted with four small changes (fcf7ece64). An image run follows once the one of T1765 has ended.
  - An update that the service began itself holds the sleep on the charger, for five minutes at most, and never after a wake that nobody follows (D430). One that a sleep or a missing network cut runs again later.
- 2026-12-26T21:21Z Pushed 4f4347874 to base/apps-origin; image and accounts run under way.
- 2026-12-26T22:02Z Run of 4f4347874: F14 passed with the new hold check; the only failure is SV11 (known). Not tried: a real sleep, a real charger or battery, and how often an update finishes before sleep on a real computer.
- 2026-12-27T00:21Z On `main` with the seventh joint branch, its full run green (52017867956). Left are the three measurements, on a computer that really sleeps.
- 2026-12-27T02:11Z First trial on the test PC, on the ordinary line: three open apps in an older build (2, 65 and 133 MB), nobody at the computer. All three were updated before the computer went to sleep, and it slept as it should.
  - A second trial runs on a line slowed to 4 Mbit/s.
- 2026-12-27T02:44Z checked: Measured: how often an update started at that moment is finished before the sleep, with three apps of different size
- 2026-12-27T02:44Z checked: An update cut by a sleep goes on or starts again by itself after the wake
- 2026-12-27T02:44Z checked: On the charger the sleep waits for a running update, with an end; on battery it does not
- 2026-12-27T02:44Z Tried on the test PC with three open apps of different size, four times.
  - On its ordinary line all three were updated before the computer slept.
  - On a slow line, with somebody there before: the sleep waited until the third update was done, then came two minutes later.
  - On a slow line straight after a start, with nobody seen yet: the sleep does not wait, as designed. The download went on by itself after the wake, and all three were finished.
  - On battery: by the unit tests only. The test PC has none.
- 2026-12-27T02:44Z done

## Result

An update of open apps that starts when nobody is there gets its time: on the charger the computer sleeps after it, five minutes later at most. One that a sleep cuts goes on by itself after the wake. Tried on the test PC; the rule for battery is proven by unit tests, not on a laptop yet.
