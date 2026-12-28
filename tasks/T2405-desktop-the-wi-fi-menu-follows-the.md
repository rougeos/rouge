---
id: T2405
title: Desktop: the Wi-Fi menu follows the network service's new rules
status: done
owner: t1897-show
area: kit
created: 2026-12-28
updated: 2026-12-28T16:00Z
parent: T1897
---

## Goal

The network service gets new rules with the base's next image (T2344). The Wi-Fi menu has to follow them:

- Saved networks can change while the menu is open, by a new password too. The service gives a number that goes up with each change; the menu reads the list again and draws every row from it.
- It gives 300 networks at most.
- A join can end without a known result in one more case. The menu shows what the service's state says and sends nothing again.
- Wi-Fi can go on or off without a press, as the service starts.
- A network that another person saved can be forgotten by an administrator alone (D465). The menu has no sentence for that yet.

## Done when

- [x] A join whose end is not known shows what the service says and is not sent again
- [x] The place of a network's sign-in page is read by the name that the service writes
- [x] Wi-Fi that goes on or off by itself shows in the menu and the tile without a press
- [x] Each has a line in the check that was seen to fail

## Log

- 2026-12-28T14:43Z started
- 2026-12-28T14:43Z Begun: branch kit/t2405-network-rules from origin/kit/joint-63.
- 2026-12-28T14:44Z Kit coordinator: smaller than written. Nothing in the desktop lists saved networks or forgets one yet, so those two items come with Settings' Network page (T372).
  - What stays: Wi-Fi that goes on or off by itself shows, an unknown end of a join sends nothing again, and the place of a network's sign-in page is read by the name that the service writes.
- 2026-12-28T14:45Z Pushed kit/t2405-network-rules: two node checks (Wi-Fi off and on unasked; a join of unknown end is not sent again), each seen red; signInPage read from sign_in_open with its test, seen red.
  - ListSaved and Forget are left out, and the notAdministrator sentence with them: nothing in the desktop lists or forgets saved networks. They come with Settings' Network page (agreed with the coordinator).
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z checked: A join whose end is not known shows what the service says and is not sent again
- 2026-12-28T16:00Z checked: The place of a network's sign-in page is read by the name that the service writes
- 2026-12-28T16:00Z checked: Wi-Fi that goes on or off by itself shows in the menu and the tile without a press
- 2026-12-28T16:00Z checked: Each has a line in the check that was seen to fail
- 2026-12-28T16:00Z done

## Result

On main with the 63rd build. Wi-Fi that goes on or off by itself shows in the menu and the tile; a join whose end is not known is not sent again; a sign-in page's place is read by the service's name for it. The list of saved networks comes with Settings' Network page (T372).
