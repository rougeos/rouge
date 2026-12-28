---
id: T2344
title: Networks: only an administrator forgets one, the Wi-Fi switch is each account's, and each network sees another address
status: queued
owner: t-network-service
area: os
created: 2026-12-28
updated: 2026-12-28T09:48Z
parent: T197
---

## Goal

The network service keeps the owner's rules for a computer's networks (D462).

The owner on 2026-12-28, answering T898: "A. Only administrators. B. We could remember per account. C. Yes. D. Yes."

- Only an administrator makes the computer forget a saved network. Everybody else gets an answer of its own, so that the menu and Settings can say why.
- Whether Wi-Fi is on is remembered for each account. The choice of the person at the screen counts. An account that never touched the switch has it on. With nobody signed in it is as the last person left it.
- Each network sees a different hardware address of the computer, always the same one for the same network.

The fourth rule, that only the person at the screen changes networks, is built.

## Done when

- [ ] A person who is no administrator cannot forget a network by any call, and an administrator can; who is one is asked anew at each call
- [ ] Two people with different choices each find Wi-Fi as they left it, after a sign-out, a switch and a restart, and a removed account leaves nothing behind
- [ ] Two networks see two addresses, neither of them the card's own, and one network sees the same one again after a restart
- [ ] Kit and Apps have the changed words of the interface before they are on main, with an example of each
