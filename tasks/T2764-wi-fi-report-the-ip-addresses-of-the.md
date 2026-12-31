---
id: T2764
title: Wi-Fi — Report the IP addresses of the current connection to Settings
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
parent: T2757
---

## Goal

On the Air, Settings can confirm that Wi-Fi joined a network but cannot show the computer’s IP address on that network. Joined carries no IP address. A saved profile’s hardware address is a different value.

## Done when

- [x] Tell Kit and Apps how Settings can read the current Wi-Fi addresses through the network service, including changes while still connected.
- [ ] Check a connection and a disconnect. A cable, VPN or previous Wi-Fi connection must not supply the address.

## Log

- 2026-12-30T07:28Z started
- 2026-12-30T07:28Z Read the service. The addresses will come from NetworkManager, the only source the service has, as one new list in Joined. Building next.
- 2026-12-30T09:06Z Built and committed on base/wifi-addresses: Joined says the Wi-Fi port's addresses. Unit tests and a trial on a virtual machine are running.
- 2026-12-30T09:16Z Read by the coordinator, nothing found against it. It goes into image 32 once its trial in a virtual machine is green. Settings' half is Kit's and needs this one first.
- 2026-12-30T10:02Z Unit tests and the virtual machine trial pass on base/wifi-addresses. NetworkManager also lists deprecated and still unchecked IPv6 addresses; the interface says so.
- 2026-12-30T10:02Z Taken into image 32. In a virtual machine with the real network software all eleven address checks pass; without the change seven of them fail.
  - An IPv6 address that is no longer used for new connections, or is still being checked, can be in the list too: the source does not say which.
- 2026-12-30T14:54Z In image 32, whose full run goes since 14:56Z (52774644614).
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T20:26Z Image 32's red NW4, G35 and NC8 rows were faults of the tests; fixes are ready for image 33, tried on hosted runners (NW4 once, G35 and NC8 five times each, all passed).
- 2026-12-31T04:34Z checked: Tell Kit and Apps how Settings can read the current Wi-Fi addresses through the network service, including changes while still connected.
