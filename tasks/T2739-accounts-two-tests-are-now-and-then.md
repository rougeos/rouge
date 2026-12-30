---
id: T2739
title: Accounts: two tests are now and then refused a folder they just made
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T06:36Z
---

## Goal

Two tests of the account service failed once in the image's build on arm64, in run 52684046778, and passed in the other builds of the same code.

- a_header_of_another_shape_is_not_tried
- a_header_with_no_room_left_takes_the_new_slot_back

Both stop at the same place: a folder that the test has just made cannot be opened, "Permission denied". A failure like this stops a whole image's build, so it has to go before the next images.

## Done when

- [ ] The cause is shown: the failure is brought about at will, or in many repeats at a measured rate
- [ ] If the service itself can do it, the service is repaired; if only the tests can, the tests are
- [ ] The whole test program passes 100 times in a row as the image's build runs it

## Log

- 2026-12-30T06:36Z started
