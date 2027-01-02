---
id: T3145
title: Notification Center: add standard list blur-fade enter and exit animations
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T00:06Z
waiting: the owner
preview: canvas kit/t3145-notice-motion: Notices come and go
---

## Goal

Add the standard list enter/exit blur-fade animations to notifications in the Notification Center (desktop/apps/shell-notices/src/noticeList.tsx & noticeGroup.tsx), matching our standard list/blur-fade motion (kit/docs/motion.md; note noticeBanner.tsx already uses motion='both' on NoticeCard while NoticeList/NoticeGroup currently has no enter/exit animation on individual items/groups).

The owner, 2027-01-01: "Notifications in the notification center don't seem to have enter/exit animations. They should use the standard ones we use for lists (for blurfade in)."

Ensure entering, clearing a single notification, clearing a group, and Clear All animate cleanly with the standard list blur-fade enter/exit + resize reflow (and still respect reduced-motion).

## Thread

- 2027-01-01T23:51Z agent, iteration 1: Notifications in the center now come and go with the standard blur fade, and the others slide to their new place.
  - Press New message, New notice, Clear the first one, Clear all of Chat's, Clear All, the 'more from Chat' button, and Close then Open the column (nothing should move as it opens). Clearing the newest of Chat's moves that group down, past other cards.
  - your turn: is this right, or what to change?
- 2027-01-02T00:05Z agent, iteration 2: Clearing Chat's newest now blurs it out where it is and brings the older one in at its place lower down, and opening a group no longer shows a button shrinking.
  - your turn: press 'Clear the first one' and '1 more from Chat', and say if this is right.
- 2027-01-02T00:06Z agent, iteration 3: A lower group that gets a new notice now fades out where it is and blurs in at the top; press 'New notice from Sketch, lower down', and your turn: is this right?

## Done when

- [ ] Notifications and groups in Notification Center (NoticeList / NoticeGroup) animate in and out using the standard list blur-fade enter/exit animation (kit/docs/motion.md), with smooth list reflow
- [ ] Reduced-motion suppresses the animations cleanly
- [ ] Verified in Canvas / motion checks on both architectures

## Log

- 2027-01-01T23:45Z started
- 2027-01-01T23:51Z preview: canvas kit/t3145-notice-motion: Notices come and go
- 2027-01-01T23:51Z Iteration 1 posted (branch kit/t3145-notice-motion, ea046b6d, local, not pushed).
  - Standard entrance/exit with blur and Resize; no entrance as the column opens; the keyboard goes to the next card as one leaves.
  - Checked by off-screen films and unit tests on the Mac. No workflow run until the owner says it is right.
- 2027-01-02T00:05Z Iteration 2 posted; branch kit/t3145-notice-motion pushed. Checked off screen: a leaving card takes no press and no Tab stop, a card that comes back while leaving ends drawn once, and the keyboard goes to the next card or out of the emptied list.
