---
id: T2914
title: Settings — Change which apps other devices on this network can reach
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-02T11:25Z
blocked: Waiting for the owner’s decision in T2909 on finding devices, being found and accepting connections. Then match the desktop question in T2910 and show the Settings example.
parent: T2334
---

## Goal

Let people control which apps other devices can find and connect to from Settings → App Permissions. A phone should be able to find the music app after permission is granted and the system supports discovery.

The owner reported that the music app on the Air did not appear on another device (T2909). Kit is preparing the first question in T2910. The owner approved the per-app switch and the one-sentence public Wi-Fi warning in T498.

Use the existing permissions page beside Microphone. Follow the answer to T2909 for both directions of access, including the proposal in T2820. The current proposal includes apps that have never asked.

## Done when

- [ ] Show the proposed control with sample data. Match the wording agreed in T2910 and preserve the warning about public Wi-Fi. Confirm the design in the thread.
- [ ] Follow the decision in T2909 on which choices to offer. Check an app that has never asked, a refusal, a lost reply, a reinstall and an older system. Save only the intended choice for the current installation. Keep microphone and identity choices intact.
- [ ] Check both Linux processors and the installed Settings page. With T2909 and T2910, check that another device can find and connect to the allowed app, and that revoking permission takes effect.

## Log

- 2026-12-31T09:37Z started
- 2026-12-31T09:37Z The current page groups apps by permission. The approved T498 sample shows one app at a time. Add the saved choices beside Microphone now. The page for a single app still depends on T372.
  - Kit will share the T2910 wording. The preview uses sample data and leaves real permissions alone.
- 2026-12-31T09:38Z OS and Kit confirmed how the current service distinguishes a refusal from a question that has never been asked. The list includes a saved yes or no. Closing the question counts as no. Until the first question exists, the group can be empty.
  - The owner will decide in T2909 whether an app that has never been asked gets a row. The existing T498 design for one app shows that case as off. No permission or interface changed.
- 2026-12-31T09:38Z blocked: Waiting for the owner’s decision in T2909 on finding devices, being found and accepting connections. Then match the desktop question in T2910 and show the Settings example.
- 2026-12-31T09:43Z reworded the goal; it was:
  - Let someone who answered the desktop question change their mind in Settings → App Permissions. A phone should be able to find and connect to the music app after permission is granted and the system supports discovery.
  - The owner reported that the music app on the Air did not appear on another device (T2909). Kit is preparing the first question in T2910. The owner approved the per-app switch and the one-sentence public Wi-Fi warning in T498.
  - Use the existing permissions page beside Microphone. Keep the separate proposal about apps finding other devices in T2820.
- 2026-12-31T09:43Z reworded item 2 of 'Done when'; it was: Show saved choices for current installations. Save only the chosen app’s incoming permission. Verify a refusal, a lost reply, a reinstall and an older system, without changing microphone or identity choices.
- 2026-12-31T09:43Z OS combined the two questions in T2909 and withdrew the separate one in T2820. Each option in T2909 includes a Settings switch before an app has asked. An app that starts listening later without announcing itself may never trigger a question.
  - Check how a person reaches that switch with no saved answers. The owner has yet to choose which permissions and prompts to use.
- 2027-01-02T11:14Z The owner answered T2909 (D587): an app asks for the local network at its first start, and once more in a dialog of its own after a no. After that only Settings changes it.
  - The system keeps two permissions, one for reaching devices and one for devices reaching the app. The first dialog asks for both in one line.
  - For Settings: one row or two is ours to propose to the owner. The lean is one row, in the words of the dialog, that opens to the two when an app uses both. It is drawn when the system's design and the form of its calls are here. Nothing is built before that.
- 2027-01-02T11:25Z The system's draft for D587 is read: two words, one for reaching devices and one for being reached, each saved by itself. That is enough for one row or two in Settings.
  - Next: when the owner has answered the two open points of T2909, both forms are drawn and the owner chooses. The page also says that apps which run commands on the computer are not held by these switches.
