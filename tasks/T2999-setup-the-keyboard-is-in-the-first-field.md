---
id: T2999
title: Setup: the keyboard is in the first field of each panel
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T15:31Z
parent: T2944
---

## Goal

A person sets up a new computer with the keyboard alone, without having to look for the keyboard's place.

On image 38, on “Your first account”, the field Full name does not have the keyboard. One press of Tab takes you there. OS saw it in two runs, offline and with a cable, with real keys.

The field already asks for the keyboard as it appears, so the cause is not known yet.

## Done when

- [x] The cause is shown with the real program, in a check that fails before the repair.
- [x] After Continue on the privacy panel, by key and by press, typing goes into Full name. Going back and forward again gives the same.
- [ ] Each panel, from Welcome to the recovery key and the personal setup, starts with the keyboard in a place that makes sense, and no panel needs a pointer.
- [ ] The installed walk of OS checks it as a hard check.

## Log

- 2027-01-01T04:58Z started: Found by OS on image 38. Reproducing it with the real program first.
- 2027-01-01T05:02Z Read of the code points at one cause: the pressed Continue and the next panel's Continue carry the same testID, which Kit takes as the element's identity, so the focus is not counted as lost and the field's request is refused. A walk of the real program with real keys, without any repair, is running on hosted runners, both processors (runs 53091858488 and 53091870028).
- 2027-01-01T05:50Z Cause shown with the real program and real keys (sway, both processors): from the panel after Welcome on, the keyboard is at the bar's Accessibility button, because the pressed button goes away and the keyboard moves on; a field's shouldAutoFocus does not take it from there. On Privacy to account, typing does not reach Full name by Space, Return or pointer (runs 53093455853, 53095545555). Repair under test: each panel takes the keyboard for its first control as it comes (5b6e79a791).
- 2027-01-01T06:16Z Repair on kit/setup-focus: each panel of computer setup takes the keyboard for its first control as it comes. On both processors, under sway and under our compositor, typing goes into Full name after Continue by Space, Return and pointer, and again after Back (runs 53098340115, 53098349802: 33 checks passed, none failed; types and 87 tests passed). Not merged, not seen on an image.
- 2027-01-01T06:16Z checked: The cause is shown with the real program, in a check that fails before the repair.
- 2027-01-01T06:16Z checked: After Continue on the privacy panel, by key and by press, typing goes into Full name. Going back and forward again gives the same.
- 2027-01-01T06:17Z I read the repair and the two runs (53098340115, 53098349802: 33 checks each, none failed). The new test fails without the repair. It is joined into kit/apps-90 at 7c06c93ecd, for desktop 90. The cause in the library is T3002.
  - Left: OS's hard check on an image. Not tried: Try Again, Checking Account, a successful Wi-Fi join, and where the keyboard is after a failed save.
- 2027-01-01T06:42Z On image 38 the keyboard was at Accessibility in both of OS's walks, as we found. The repair comes with desktop 90.
- 2027-01-01T11:15Z Desktop 90 is on main (411d25c039), with this task's part in it. What is left is the look on an installed image, image 40.
- 2027-01-01T11:43Z Image 40 is on main (4699e2b22a) and holds this. The check on an installed system has started, on x86_64; arm64 follows.
- 2027-01-01T11:46Z i40-settings: walking computer setup by keyboard alone on installed image 40 (x86_64, run 53133892225), with and without a network. The image does not start the real setup by itself: the run starts it as OS's G52 does. The full run's own G52 on image 40 (53119802786) passed.
- 2027-01-01T12:47Z i40-settings, installed image 40, x86_64 (run 53135906803), setup by keyboard alone, with and without a network.
  - Setup is completed to a signed-in desktop; Welcome, Privacy (first switch), Your first account (Full name, also after going Back) and the recovery key (checkbox) have the keyboard without a press.
  - Fault: Choose a time zone starts with the keyboard on Back, not on the search field (3 Tabs to the list). The picker is drawn only once the zones are read, after the panel has taken the keyboard once (apps/onboarding setupPanel.tsx, setupZone.tsx).
  - Language and keyboard: the Language menu has the keyboard but draws no focus ring.
  - Not in the image, so not walked: the personal setup; setup also does not start by itself yet.
- 2027-01-01T13:29Z Seen on image 40, x86_64: Setup goes from the first panel to a signed-in desktop by keyboard alone, with and without a network. One panel is still wrong: on the time zone’s the search field does not get the keyboard, which stays on Back; three Tabs reach the cities. Likely the list of zones loads after the panel has placed the keyboard. Being repaired for desktop 92.
- 2027-01-01T13:36Z i38-settings: repair on kit/t2999-zone (a8a2feb44a): the panel gives the keyboard to the search field when the zones come later, unless the person moved it off the buttons (test failed before; 89 tests and types pass). Hosted: kit run 53145721363, and the real-program keyboard walk with late zones on x86_64 53145760925 and aarch64 53145772159. The Language menu's missing ring: to be settled from the walk's picture.
- 2027-01-01T13:46Z i38-settings: the Language menu's ring is the library's rule, nothing changed in Setup. Reached by Tab and Space it draws the ring; left from Welcome by Return alone, no key has moved the keyboard yet and no ring is drawn (pictures from run 53145760925, our compositor). The late-zones cases passed in it on both compositors; its one failure was my walk reusing a compositor, repaired (3f693e4770).
- 2027-01-01T14:03Z Setup itself was not part of the batch on the M1 Air.
- 2027-01-01T15:30Z i38-settings: kit/t2999-zone (3f693e4770) is green on both processors (same tree in run 53154298630; real-program keyboard walk 53147112783 and 53147117530). The only red is T3057.
- 2027-01-01T15:31Z Read and accepted for desktop 93: 3f693e4770, the time zone’s search field has the keyboard when the zones come late. Both processors are green but for T3057 (53154298630); the walk by keyboard too (53147112783, 53147117530).
