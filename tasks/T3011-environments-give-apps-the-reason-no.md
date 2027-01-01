---
id: T3011
title: Environments: give apps the reason no_network during a download
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T13:10Z
parent: T2872
---

## Goal

From the image after 39 the environments service says, while an image is fetching and nothing has come for 15 seconds, the reason no_network (T3010). It goes away when bytes come again. The download goes on by itself.

Kit’s setupOf in kit/packages/system/src/environments.ts leaves out a reason during fetching. That is safe for today’s apps, and it means that Terminal and Settings cannot show it.

Asked for: fetching carries an optional isOffline, set as isMetered is for waiting. waitForSetup tells onSetup when it comes and goes, and does not end. Kit’s stand-in service can set it.

It blocks the last state of T2987. Nothing waits for it in desktop 90.

## Done when

- [x] EnvironmentSetup of kind fetching has an optional isOffline, true only for the reason no_network, and any other reason is passed over
- [x] waitForSetup tells it in both directions and goes on waiting
- [x] The stand-in service can set it, and a change entry names it

## Log

- 2027-01-01T07:59Z Kit builds it on kit/t3010-reader, on top of kit/apps-90. The field is isWaitingForNetwork, not isOffline as the goal has it; Apps uses Kit’s name. It lands after desktop 90.
- 2027-01-01T08:01Z started
- 2027-01-01T08:01Z On kit/t3010-reader de19f6167e, on top of kit/apps-90 0936f92142; it lands after desktop 90. The field is isWaitingForNetwork.
  - The package's tests are green on the Mac (708 passed, none failed; the Linux ones run now as a hosted job), the new one is red without the reader's line, and Terminal and Settings typecheck with it.
- 2027-01-01T08:01Z checked: EnvironmentSetup of kind fetching has an optional isOffline, true only for the reason no_network, and any other reason is passed over
- 2027-01-01T08:01Z checked: waitForSetup tells it in both directions and goes on waiting
- 2027-01-01T08:01Z checked: The stand-in service can set it, and a change entry names it
- 2027-01-01T08:06Z Linux (arm64), the whole package: 777 passed, none failed, 2 skipped (gh-53110377687). What is left is the landing, after desktop 90.
- 2027-01-01T13:10Z done

## Result

A download that waits for the network says so to apps. On main with desktop 91 (761176395b).
