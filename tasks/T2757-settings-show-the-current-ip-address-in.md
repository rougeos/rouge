---
id: T2757
title: Settings — Show the current IP address in Wi-Fi
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-31T07:05Z
blocked: If you need this computer’s IP address on the Wi-Fi network you joined, is it easy to find in Settings? Try leaving and rejoining the sample network.
waiting: the owner
parent: T498
preview: canvas kit/t2757-wifi-address: Apps/Settings/Wi-Fi addresses; Apps/Settings/Wi-Fi without an address; Apps/Settings/Wi-Fi disconnected
---

## Goal

Someone who joins Wi-Fi on the Air needs to be able to find the computer’s address in Settings. Check which addresses the system already reports for the connected network.

## Thread

- 2026-12-30T07:35Z agent, iteration 1: Are the IP addresses easy to find here?
  - They appear just below the network you joined. Try Leave, then Join to see the addresses disappear and come back. The preview uses a sample network and leaves your connection alone.

## Done when

- [ ] Review the connected and disconnected Wi-Fi page with the owner.
- [ ] On an installed system, compare the displayed addresses with the Wi-Fi interface. Check reconnect, changing networks and loss of the connection.

## Log

- 2026-12-30T07:25Z started
- 2026-12-30T07:25Z Mac reported that a person connected to Wi-Fi on the Air could not find their IP address in Settings. JoinedNetwork supplies the name, security, signal strength and saved network identifier. The address in a saved profile is the hardware address.
- 2026-12-30T07:26Z blocked: Waiting for live Wi-Fi addresses from the network service in T2764 and the corresponding Kit reader. The Air report concerns the joined Wi-Fi network.
- 2026-12-30T07:29Z OS plans to supply up to eight current addresses under joined in T2764. IPv4 comes before IPv6. If the list is empty, the service is older or Wi-Fi disconnects, show no address. Follow changes while connected. Do not record addresses in logs.
- 2026-12-30T07:31Z unblocked: Kit’s address reader is ready on kit/t2764-addresses at fc5bdffeb8. Prepare the Wi-Fi preview with sample addresses and no real network.
- 2026-12-30T07:32Z The preview uses the address reader from fc5bdffeb8 on the desktop 79 canvas. Compare a connected network, an empty address list and disconnect with sample data.
- 2026-12-30T07:35Z preview: canvas kit/t2757-wifi-address: Apps/Settings/Wi-Fi addresses; Apps/Settings/Wi-Fi without an address; Apps/Settings/Wi-Fi disconnected
- 2026-12-30T07:35Z I checked the Wi-Fi page at 37818449df. Both addresses fit below the connected network. The addresses disappear when disconnected or when the list is empty. The Settings type check passed and all three examples rendered in light and dark at 1× and 2×.
  - This preview uses the Settings page with sample data. The installed check still needs T2764.
- 2026-12-30T07:35Z blocked: Waiting for the owner to review the Wi-Fi address rows. Check real changes on the Air after T2764 and the Kit reader ship.
- 2026-12-30T09:20Z I compared the OS branch at 9b54e8f0bc, the reader in desktop 81 at 85be6e41e4 and the preview at 37818449df. They agree on the current Wi-Fi address list. An older service or an empty list gives no rows. The service can report a change once per second while connected.
  - OS plans the service for image 32 once the VM trial passes. The sample preview still needs review, and the Air still needs a live check after reconnecting and switching networks.
- 2026-12-30T10:03Z OS confirmed the service in the image 32 candidate. The list can contain an IPv6 address while the network is still checking it or after it was deprecated. The current preview shows the values without claiming each one works. Keep addresses out of logs. The real Air check still needs the shipped service and reader.
- 2026-12-31T07:05Z blocked: If you need this computer’s IP address on the Wi-Fi network you joined, is it easy to find in Settings? Try leaving and rejoining the sample network.
