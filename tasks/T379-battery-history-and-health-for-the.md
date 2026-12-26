---
id: T379
title: Battery history and health for the Settings app: what the OS records and how an app reads it
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-25T08:55Z
---

## Goal

A wish of the owner's for the Settings app, relayed by the desktop coordinator on 2026-12-22 (an agent's message, the words as relayed): 'on laptops, it would be cool to have a battery graph with usage over time, and maybe battery health for supported hardware', and 'that might be an OS thing too'.

The desktop side draws the screen over invented data first and then sends the list of fields it needs.

What the OS part has to answer then: who records the battery's level over time on our image, at what interval and for how long (ten days asked), whether the record survives a restart, whether energy can be attributed to an app (apps are units and Flatpaks, so by cgroup), and through which interface an app with no privilege reads it.

Read on the lab PC's image the same day: UPower is in the image and its service is running. That machine is a desktop with no battery, so whether its history is kept, for how long, and whether it survives a restart is not read yet.

## Done when

- [x] The fields the Settings screen needs are received from the desktop side
- [x] A short report: what records battery history and health on our image, what is missing, and the options with their cost

## Log

- 2026-12-22T17:53Z checked: The fields the Settings screen needs are received from the desktop side
- 2026-12-22T17:53Z Coordinator: the field list is received (apps coordinator, from the desktop's T372 prototype: presence, level, charging state, time to empty and to full, full against design capacity and cycles where the hardware gives them; for the study, level and charging samples across sleep and restarts for 10 days, by hour for 24 hours and by day for 10 days, app energy shares as estimates, charge limits as a separate capability). Read on the lab PC the same hour (main's dev image, no battery there):
  - UPower 1.91.5 runs; as the signed-in account, with no privilege, the system bus answers: the device list, OnBattery, and every property of a device (Percentage, State, TimeToEmpty, TimeToFull, EnergyFull, EnergyFullDesign, Capacity, ChargeCycles, IsPresent, Temperature), with PropertiesChanged for changes. So every live field has a source today.
  - It also offers GetHistory and GetStatistics, and charge thresholds (ChargeThresholdSupported, EnableChargeThreshold, under its polkit action).
  - The finding: its history folder, /var/lib/upower, is on the image's temporary /var (spec 04: only named state persists). So on our image today the history is lost at every restart. Ten days of history needs either that folder kept on the machine's area, or a recorder of ours.
  - Not read: how long UPower keeps history and at what interval (its source), any of it on a machine with a battery, app energy by cgroup
- 2026-12-23T11:08Z Coordinator: the owner, 2026-12-23, on the review of Omarchy (T607, point 4): 'Yes, let's have a comprehensive battery/power panel in settings.'
  - So two things join this task: what the last sleep used, and a charge limit.
  - The charge limit has a source already where the hardware offers it (UPower's thresholds, seen in the image). What a sleep used needs the level read before and after each sleep: no record of it exists yet.
- 2026-12-25T08:20Z started
- 2026-12-25T08:20Z Report agent: reading started (UPower 1.91.5 source, kernel accounting, how the image starts UPower).
- 2026-12-25T08:23Z Report written, from sources only (nothing run).
  - Keeping UPower's folder on the machine area gives live values, health, history and a charge limit that survives a restart; UPower keeps 7 days, not 10.
  - It does not record sleeps: what a sleep used needs D166's mark extended with time and level.
  - No honest per-app energy exists; processor-time share is the honest figure.
  - test_power is not set in either kernel; a VM check needs it built as a test-only module.
  - Four questions for the owner are with the coordinator.
- 2026-12-25T08:23Z checked: A short report: what records battery history and health on our image, what is missing, and the options with their cost
- 2026-12-25T08:26Z The report is accepted (OS coordinator, 2026-12-25).
  - Keeping the folder of the program that is there already gives the page seven days of history, battery health and a charge limit that stays. T1537 builds that.
  - What a sleep used goes with the mark before each sleep (T090).
  - There is no honest figure for energy per app. A share of processor time is possible, if the page wants a list.
- 2026-12-25T08:55Z done

## Result

The report is read and accepted. UPower, which the image already has, records what the battery screen needs: level, health and seven days of history. Keeping it over a restart, with the charge limit, is T1537. There is no honest energy figure per app; a share of processor time is what can be shown.
