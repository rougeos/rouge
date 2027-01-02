---
id: T3136
title: Wi-Fi menu: show top status row when connected via a non-Wi-Fi mode
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:31Z
waiting: the owner
preview: canvas kit/t3136-network-row: Connected by cable; Cable and Wi-Fi; Connected by cable, no internet; Connected by cable, Wi-Fi off by a switch
---

## Goal

In the Wi-Fi / network menu bar dropdown (desktop/apps/shell-controls/src/wifiMenu.ts, shared by the menu bar item and Control Center tile), when the computer is connected through something other than Wi-Fi (e.g. Ethernet / wired cable today, or other non-Wi-Fi connection modes reported by the network service), show an extra first row at the top indicating the current connection mode (above the Wi-Fi toggle, separated cleanly).

Today wifiStatus.tsx shows the ethernetPort glyph when shown.kind === 'cable', but opening the dropdown starts straight at the 'Wi-Fi' switch with no row saying the computer is connected via Ethernet / cable.

The owner, 2027-01-01: "One thing on the Wifi menu dropdown: when conencted through something else than wifi, there should be an extra first row on top indicating the current connection mode."

## Thread

- 2027-01-01T23:28Z agent, iteration 1: connected by cable, the Wi-Fi menu now starts with an 'Ethernet' row, with the port glyph and a check, then a line and the Wi-Fi switch
  - the menu bar's menu is on the left, Control Center's on the right, in light and dark; it is a line that says what is so, so it takes no press
  - your turn: is the row and the word 'Ethernet' right, or what to change
- 2027-01-01T23:31Z agent, iteration 2: the Ethernet row now also shows when Wi-Fi is connected too, each with its check, and on a cable the menu now says when there is no internet or a switch holds Wi-Fi off
  - your turn: look at the four cable entries and say whether it is right, or what to change

## Done when

- [ ] When connected through a non-Wi-Fi mode (starting with wired/Ethernet cable; structured cleanly for any future non-Wi-Fi mode), the Wi-Fi menu dropdown displays an extra first status row at the top indicating the current connection mode above the Wi-Fi switch
- [ ] Localized cleanly, shown in wifi.canvas.tsx ('Connected by cable'), and verified by unit/canvas checks on both architectures

## Log

- 2027-01-01T23:22Z started
- 2027-01-01T23:24Z Built on kit/t3136-network-row: the Wi-Fi menu gets a first row, Ethernet with the port glyph and a check, over a separator, when the computer is connected by cable and Wi-Fi is not joined. It takes no press and a screen reader hears 'Ethernet, Connected'. Unit tests of shell-controls pass (53). Stills wait for main's native module of desktop 95, which is being built.
- 2027-01-01T23:28Z preview: canvas kit/t3136-network-row: Connected by cable
- 2027-01-01T23:28Z Iteration 1 posted; head ae4678846d on kit/t3136-network-row. Looked at off screen in light and dark: 'Connected by cable' and 'Joined', menu bar and Control Center. The canvas entry now keeps the two menus apart.
  - With a cable and Wi-Fi both joined, the menu shows no Ethernet row (the rule is unchanged), though spec 42 puts the cable first for traffic; the network state does not say which link carries it. Asked back to the coordinator.
  - No workflow run until the design is settled.
- 2027-01-01T23:31Z preview: canvas kit/t3136-network-row: Connected by cable; Cable and Wi-Fi; Connected by cable, no internet; Connected by cable, Wi-Fi off by a switch
- 2027-01-01T23:31Z Iteration 2 posted.
  - The coordinator decided: the Ethernet row shows whenever the cable is joined, also beside a joined network; the bar's glyph stays as it was.
  - Repaired: on a cable, a switch holding Wi-Fi off now disables the switch and says so (the tile too), and no internet or a sign-in is said under the Ethernet row.
  - shell-controls tests pass (57), shell-menubar (65), type check passes; stills looked at off screen. No workflow run yet.
