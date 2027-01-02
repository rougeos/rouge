---
id: T3225
title: Battery: its history, what the last sleeps used, and the charge limit can be read by Settings
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:58Z
---

## Goal

The Battery page of the approved Settings design (T372) shows a history, what the last sleeps used, and a charge limit. The system has all three. The library does not offer them to an app yet.

Asked by the apps' coordinator on 2027-01-02, who builds the page after Appearance, Language & Time and Other Users. No hurry before that.

- The level's history: seven days, kept by the system's battery service
- What the last sleeps used: written by our own sleep service
- The charge limit: only on computers that have one; elsewhere the library says that there is none

The chart stays in the app, from the prototype's bar chart. It goes into the library when a second app needs one.

## Done when

- [ ] An app in Settings' place reads the level's history, the last sleeps' use, and the charge limit, each with an honest answer where the computer has none
- [ ] The charge limit can be turned on and off where the computer supports it, and a refusal is told
- [ ] The testing fake has all three, and the checks pass on both processors

## Log

- 2027-01-02T09:29Z Apps reaches the Battery page on 2027-01-03. Nothing waits for this: without it the page is built with what is there, and the history comes after.
- 2027-01-02T10:00Z started
- 2027-01-02T10:00Z started
- 2027-01-02T10:16Z Read the sleep record: 0644 in a 0755 folder, so any program reads it and Settings needs no base change. UPower's history and charge limit are open to any account and to the active session.
  - Built on kit/t3225-battery: power.history, power.sleeps, power.chargeLimit, fakes, README, change entry. Package tests pass on the Mac; each new case seen to fail once. Rust not compiled yet: hosted runners next.
- 2027-01-02T10:43Z Helper and power.py pass on hosted arm64 and x86_64 runners (gh-53285163359, gh-53285173117, at c166f5a58f); check-sources 55 passed, 0 failed. Now: faults put in the helper, to see the Rust cases fail.
- 2027-01-02T10:58Z Faults put in the helper failed the Rust and power.py cases (gh-53286230830, gh-53286971919). kit run with x86_64 started by hand on ed8e0f1d0d; waiting for it.
