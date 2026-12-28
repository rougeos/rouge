---
id: D462
title: Only an administrator forgets a saved network, and each account keeps its own Wi-Fi switch
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D465]
refines: [D35, D112]
specs:
  - specs/04-state-model.md
---

# D462: Four rules for a computer's networks

Only an administrator can make the computer forget a saved Wi-Fi network. Whether Wi-Fi is on is remembered for each account. Every Wi-Fi network sees a different hardware address of the computer. Networks are changed only by the person whose session is on the screen.

**Status:** decided on 2026-12-28 by the owner, answering task T898. The last rule is built. The first three are being built (T2344).

## Context

Saved networks belong to the whole computer ([D35](D035-share-wifi-bluetooth.md)), and any signed-in person may add one ([D112](D112-administration.md)). That left four small things open.

## The owner's answer

> A. Only administrators. B. We could remember per account. C. Yes. D. Yes.

## The four rules

**a) Forgetting a network: administrators only.** It is then gone for everybody. The coordinator had recommended anybody who uses the computer, since anybody may add one. With the owner's rule a child cannot throw out the home network. *Changed later the same day by [D465](D465-who-saved-a-network-may-forget-it.md): whoever saved a network may forget it too.*

**b) Wi-Fi on or off: for each account.** The question was whether it stays off after a restart, also for the next person. The owner's answer is another way: each person finds it as they left it.

**c) A different address for each network.** Every network card has a fixed number, by which shops and airports can recognize a computer from place to place. Each network gets a made-up number instead, always the same one for the same network, as on phones.

**d) Only the person at the screen changes networks,** administrator or not. Somebody signed in in the background, or connected from another computer, cannot switch the network under the person who sits there.

## Details that are the coordinator's

- An account that never touched the switch has Wi-Fi on.
- While nobody is signed in, Wi-Fi is as the last person left it.
- With several people signed in, the choice of the one at the screen counts.
- The made-up address is for Wi-Fi. On a cable the computer does not know which network it is before it joins, and offices often go by the card's own number.
- Anybody at the screen can still leave a network, and can set whether the computer joins it by itself. Neither takes it away.

## What it costs

- A person who is no administrator and saved a network by mistake needs one to remove it. *Not any more, since [D465](D465-who-saved-a-network-may-forget-it.md).*
- When somebody who switched Wi-Fi off comes to the screen, the downloads of the others stop too, as there is one radio.
- A router that lets in only the devices on its list needs the new number once.

## Links

- [specs/04-state-model.md](../specs/04-state-model.md), section 3
- [D411](D411-networkmanager-now-our-own-later.md), the service that keeps these rules
