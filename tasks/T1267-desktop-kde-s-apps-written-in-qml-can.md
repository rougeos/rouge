---
id: T1267
title: Desktop: KDE's apps written in QML can scroll six times too far
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T20:02Z
---

## Goal

A program of KDE's written in QML can scroll too far on our desktop. Elisa, the one that was measured, moves 600 points for 100 of the finger, where a plain page of Qt Quick moves 100.

Found while KDE's apps of widgets were measured (T755; `desktop/compositor/docs/toolkits.md`, "KDE's apps"). Three such apps were looked at, and all three have `libKirigami` open. Whether that is the reason is not known.

First the cause and how many apps it touches, then a rule only if a mark tells these apps from a plain page of Qt Quick.

## Done when

- [x] The distance of at least four of KDE's QML apps is measured, by touchpad and by wheel, and the reason for the difference is known from public documentation and behavior.
- [x] Either a mark that tells them apart is built and checked, or the page says why there is none.

## Log

- 2026-12-24T06:36Z Qt's web pages go here too. Falkon's page moves 600 for 100 points today; sent a sixth it moves exactly 100. The library libQt6WebEngineCore tells such an app. Not tried yet: a flick in a web page with our glide, since the engine has one of its own. qutebrowser on Qt 5.15 has the same 600 for 100, and no Qt 5 app is known today.
- 2026-12-24T09:33Z Handed to a new agent. First the distance of at least four of KDE's QML apps and the reason; then a rule only if one library tells them apart and no measured app gets worse.
- 2026-12-24T09:34Z started
- 2026-12-24T09:34Z started on kit/t1267-kde-qml; measurements first
- 2026-12-24T09:37Z a hosted arm64 job measures our own QML pages with and without Kirigami, Falkon, Angelfish and KDE's QML apps (gh-51557150752)
- 2026-12-24T10:02Z measured (gh-51557859623, arm64): Koko, Marknote, Kongress, Elisa and Qt web pages move 6 for 1
  - the reason is Kirigami.WheelHandler, which KDE's desktop style's ScrollView uses: it takes the wheel's angle
  - libqqc2desktopstyleplugin is in all of them, and also in a plain ListView of such an app, which would then go 6 times too slow: not built, asked the coordinator
  - building the web engine's rule
- 2026-12-24T10:04Z built as the coordinator proposed (499f5603f on kit/t1267-kde-qml): the wheel's angle beside the distance for clients that map libqqc2desktopstyleplugin, a sixth for Qt's web engine
  - running: the measurement on the built program (gh-51561754732) and the compositor's checks on arm64 and x86_64
- 2026-12-24T10:21Z measured the built program (gh-51561754732): every KDE view moves about 100, bare lists stay 88, wheel as before; compositor checks green on both (51561763855)
  - one fault: a caught glide in a KDE view goes on by about 900 points (the view's own flick at the stop); trying endings (gh-51564497160)
- 2026-12-24T18:03Z endings tried (gh-51564497160): every stop after a cut glide sets a KDE view running about 800 to 850 points; with no stop it adds 0 to 34, and 6 small frames then a stop about 31
  - checking that a click and the next scroll still work with no stop (gh-51639945682)
- 2026-12-24T18:24Z the caught glide is repaired (50b49d60c): six frames of half a point, stamped 16 ms apart, go before a KDE view's stop (gh-51641236135: 0 points after a cut, 805 before)
  - running: figures on the built program, the faults put back, the compositor's checks on both architectures
- 2026-12-24T18:40Z built program measured (gh-51643286055): Koko, Marknote, Kongress, Elisa, Falkon, Angelfish 100 for 100 (600 before); faults put back are all seen red (gh-51643328375)
  - docs and README written; head 25ad6ea4d
  - running: the compositor's checks on both architectures (51643257043), the unit cases and clippy (gh-51645745922)
- 2026-12-24T19:05Z The checks of d16ddfe54 passed (run 51646302475, 4 of 4 parts on arm64 and x86_64).
  - Now cca21c63e: what goes before the stop is four pairs of half a point forward and back, after the coordinator's two points (measured in gh-51646434462). Its faults and clippy run in gh-51648045069, the built program in gh-51648056556.
- 2026-12-24T19:27Z cca21c63e is checked:
  - compositor checks, run 51650452628: 4 of 4 parts on arm64 and x86_64
  - gh-51648045069: 349 unit tests, the toolkits and glides checks (94 lines) and clippy clean; with no slow frames 3 fail, with one-way frames 10 fail, the lift of fingers at rest among them (44 points for 40)
  - gh-51648056556, as built: Koko, Marknote, Kongress, Elisa, Falkon and Angelfish move 100 for 100; a bare list 88 and nothing after the lift
- 2026-12-24T19:34Z Kit coordinator: taken into the thirteenth build at cca21c63e. Desktop run 51650452628 read on every job: green on both processor types.
- 2026-12-24T20:02Z checked: The distance of at least four of KDE's QML apps is measured, by touchpad and by wheel, and the reason for the difference is known from public documentation and behavior.
- 2026-12-24T20:02Z checked: Either a mark that tells them apart is built and checked, or the page says why there is none.
- 2026-12-24T20:02Z done

## Result

On main in ea58462a1: KDE's apps are told apart and scroll as far as the others; kit run 51653501697 on arm64 and macOS, and desktop run 51653505813 on both processor types, read job by job.
In the desktop run two lines of another check failed once on arm64: it looked at a file while that was being written (T426 repairs the check).
