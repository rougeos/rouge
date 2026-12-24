---
id: T1267
title: Desktop: KDE's apps written in QML can scroll six times too far
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T10:04Z
---

## Goal

A program of KDE's written in QML can scroll too far on our desktop. Elisa, the one that was measured, moves 600 points for 100 of the finger, where a plain page of Qt Quick moves 100.

Found while KDE's apps of widgets were measured (T755; `desktop/compositor/docs/toolkits.md`, "KDE's apps"). Three such apps were looked at, and all three have `libKirigami` open. Whether that is the reason is not known.

First the cause and how many apps it touches, then a rule only if a mark tells these apps from a plain page of Qt Quick.

## Done when

- [ ] The distance of at least four of KDE's QML apps is measured, by touchpad and by wheel, and the reason for the difference is known from public documentation and behavior.
- [ ] Either a mark that tells them apart is built and checked, or the page says why there is none.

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
