---
id: T3013
title: Settings: the Back button of an environment's page takes no click
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T14:03Z
parent: T2726
---

## Goal

Found on image 38, installed. On an environment’s page the Back button does nothing when it is clicked, and dragging from it moves the window. Tab and Space work. The sidebar is the only way back for a pointer.

The page’s header is drawn over the window’s empty bar. The bar moves the window, and leaves out only the controls that are inside it. The desktop takes the press before Settings sees it.

Repair in Settings: its header is the part of the bar that a person sees, so it says itself that it moves the window. Then its own button is left out. Kit’s general repair is a task of its own.

## Done when

- [x] A click on Back goes back, in a real window of our desktop, on both processors; the check fails without the repair
- [x] Dragging the header beside the button still moves the window
- [x] Seen on an installed image

## Log

- 2027-01-01T08:44Z t3013-back: cause confirmed in shape.rs (holes are subtracted from the union of all movers, so a mover on the header leaves Back out). Settings' window checks run in sway, which has no window-shape protocol, so they cannot see it. A check on our compositor is committed on kit/settings-back without the repair, to be run red first.
- 2027-01-01T08:53Z t3013-back: red on arm64 (gh-53114838725): click on Back does nothing and a drag from it moves the window, at 900x600 and 720x480; title drags, search field and a dialog's button pass. Repair committed, not yet pushed.
- 2027-01-01T09:10Z t3013-back: red on x86_64 too (gh-53115760636). Repair pushed (57ff80bd50); green runs started on both processors.
- 2027-01-01T09:20Z checked: A click on Back goes back, in a real window of our desktop, on both processors; the check fails without the repair
- 2027-01-01T09:20Z checked: Dragging the header beside the button still moves the window
- 2027-01-01T09:20Z t3013-back: green at 57ff80bd50 on arm64 (gh-53117515578) and x86_64 (gh-53117520937): types, 159 Settings tests, Settings window check, header check. Stills of the page are byte-identical before and after.
  - Not changed: the top 8 points of the page's scroll area (36 to 44) still lie in the bar, so a control scrolled up into that strip would have its press taken. From bounds and code, not tried; Kit's T3014 covers it. Not seen on an installed image. Ready for review; not landed.
- 2027-01-01T09:20Z Read and accepted by the coordinator: kit/settings-back at 57ff80bd50, green on both processors (53117515578, 53117520937), red without the repair (53114838725, 53115760636).
  - Given to Kit for desktop 90. The part that puts the check in Kit's suite is outside apps/settings, so Kit decides whether it comes with 90 or after.
  - Open: seen on an installed image.
- 2027-01-01T09:21Z Kit has taken 57ff80bd50 whole, with the part that runs the check, into desktop 90's last tree. It lands with 90. Then it is looked at on an installed image.
- 2027-01-01T11:15Z Desktop 90 is on main (411d25c039), with this task's part in it. What is left is the look on an installed image, image 40.
- 2027-01-01T11:15Z On main with desktop 90 (411d25c039). What is left is to see it on an installed image, which is image 40.
- 2027-01-01T11:43Z Image 40 is on main (4699e2b22a) and holds this. The check on an installed system has started, on x86_64; arm64 follows.
- 2027-01-01T11:46Z i40-settings: looking at Back on installed image 40 (x86_64, run 53133960197).
- 2027-01-01T12:44Z To tidy with the next piece in Settings for desktop 92 (Command-F, T3055): movesWindow on the header is no longer needed, as a control over the bar now keeps its own press (T3014, Kit). Its check stays; it passed 24 of 24 without it, on both processors.
- 2027-01-01T12:47Z i40-settings, installed image 40, x86_64 (hosted run 53138229042): one press on Back goes back at the centre and at all four edges, after the window was moved, and from the page of an environment that is gone; a drag beside the button still moves the window. The environment page is the only page of Settings with Back.
- 2027-01-01T13:29Z Seen on image 40, x86_64: one press on Back works in the middle and at all four edges, also after the window has moved, and a drag beside it still moves the window. arm64 follows on the M1 Air.
- 2027-01-01T14:03Z Seen on the M1 Air with image 40: one press on Back goes back. With x86_64 it is seen on both processors.
- 2027-01-01T14:03Z checked: Seen on an installed image
- 2027-01-01T14:03Z done

## Result

Back on an environment's page in Settings takes one press anywhere on it. Seen on image 40 on both processors, on the M1 Air too; a drag beside it still moves the window.
