---
id: T3187
title: Setup: a second Return goes on after the one city found is chosen
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T07:13Z
blocked: Waiting for image 48, which carries desktop 98: a look on an installed image
parent: T3089
---

## Goal

In the setup's time zone page, a person types a city and presses Return. With one city found, it is chosen and Continue is drawn as the default button. A second Return then does nothing.

Seen on an installed image (the build of 53219419430, x86_64), 2 of 2.

Read in the code: the search field is given an action for Return at all times (`onSubmit` in apps/onboarding/src/zonePicker.tsx), so it takes the key also when there is nothing left to choose, and the default button never hears it. The setup's own walk presses the second Return only from the list of results, where it works.

The same is looked at in Privacy's search for a place.

## Done when

- [x] With one city found, the first Return in the search field chooses it and the second presses Continue
- [x] With no city or several found and none chosen, Return in the field still goes nowhere
- [x] The setup's walk presses both with real keys, on both processors, and fails without the change

## Log

- 2027-01-02T02:52Z started
- 2027-01-02T02:53Z Fix pushed (0adc679fb3): the zone search takes Return only while it has one city to choose. Mac: types, 91 unit tests, plan and import tests pass; the new unit test fails without the change. Walk with and without the change running on hosted arm64 (gh-53238511202) and x86_64 (gh-53238520636).
- 2027-01-02T03:15Z Green on both processors with the change: setup-walk 61 PASS, 0 FAIL, 0 UNJUDGED (arm64 gh-53238511202, x86_64 gh-53238520636). The same jobs then put back the old zonePicker.tsx: 59 PASS, 2 FAIL on each, zone-search.one-second on sway and on our compositor. Privacy has not the same fault: its place field takes no action for Return. Head 0adc679fb3 on kit/t3187-setup-second-return, ready to read.
- 2027-01-02T03:15Z checked: With one city found, the first Return in the search field chooses it and the second presses Continue
- 2027-01-02T03:15Z checked: With no city or several found and none chosen, Return in the field still goes nowhere
- 2027-01-02T03:15Z checked: The setup's walk presses both with real keys, on both processors, and fails without the change
- 2027-01-02T03:16Z Read by the coordinator: yes, 0adc679fb3 goes into desktop 98. With one city found the first Return chooses it, also when held, and the second goes on; with none or several found Return goes nowhere. 61 of 61 on each processor (gh-53238511202, gh-53238520636), and the new case fails without the change.
  - With the search empty and a time zone already set, Return now presses Continue. That stays: Continue is drawn as the default button then.
  - Privacy’s search for a place does not have the fault.
  - Left: a look at it on an installed image.
- 2027-01-02T03:22Z Joined on kit/apps-98 (37db061eef).
- 2027-01-02T05:02Z blocked: Waiting for desktop 98 to land (it is in kit/apps-98), then a look on an installed image with it.
- 2027-01-02T05:02Z assigned: apps-coordinator
- 2027-01-02T07:13Z On main with desktop 98 (3674a48aae).
- 2027-01-02T07:13Z blocked: Waiting for image 48, which carries desktop 98: a look on an installed image
