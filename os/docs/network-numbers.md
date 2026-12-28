# The numbers of route rules, route tables and marks

Tasks T2345, T1114 and T2143. The kernel has one list of route rules for the whole computer, and asks them from the lowest number up. Two programs of ours write into it: `rouge-network` for the links ([spec 42](../../specs/42-networks.md), section 2.2) and `rouge-tunnel` for a person's VPN ([D455](../../decisions/D455-a-vpn-carries-one-persons-whole-session.md)). This is the one place for their numbers. Whoever needs another one adds it here first.

**Status: agreed, and not in use yet.** Neither program writes a rule today. The tests of a cable (`os/tests/network-cable-guest.py`) use the links' numbers.

## In the order in which the kernel asks

The order is the decision. The values themselves are free.

| Rule | Number | What it does | Whose |
| --- | --- | --- | --- |
| The VPN app's own packets | 10000 | What carries the mark `0x1114` jumps past the persons' rules, to 20000 | `rouge-tunnel` |
| Free | 10001–14999 | For an exception that must come before a person's VPN | Nobody yet |
| A person's traffic | 15001–15999 | One rule a person: to the table of their tunnel | `rouge-tunnel` |
| The landing | 20000 | Does nothing (`nop`). The marked packets go on from here | `rouge-tunnel`, made with 10000 |
| What `main` has a route of its own for, asked from a link's address | 19001–19099 | A link's neighbours, containers: by `main`, without its default route. A VPN's rules stand before this | `rouge-network`, through networkd |
| A link's own address | 20001–20099 | What carries a link's address goes to that link's table | `rouge-network`, through networkd |

Every rule is there twice, for IPv4 and for IPv6.

## Tables and the order of links

| What | Number | Whose |
| --- | --- | --- |
| Table of a link | 10001–10099 | `rouge-network`, through networkd |
| Table of a person's tunnel. Its last route is "unreachable", so nothing goes out beside a tunnel that is gone | 30001–30999 | `rouge-tunnel` |
| Order of the links in the main table (metric): cables | 100, 110 … 170; 200 for a card past the eighth | `rouge-network`, through networkd |
| The same: Wi-Fi | 600 | NetworkManager until stage 2, then `rouge-network` |
| The same: phones | 800 | `rouge-network`, from stage 3 |

For IPv6 a link takes three numbers in a row, such as 100, 101 and 102: for routers that call themselves preferred, ordinary and spare.

A person's network for sandboxed apps (T2143) needs no rule and no table. It is three chains of the packet filter, and its helpers' sockets are the person's own.

## Why in this order

- **A person's VPN comes before the links.** Otherwise a program that binds to a cable's address would go out beside the tunnel.
- **The marked packets jump, and do not go straight to the main table.** They too must find the table of the link they began on. Otherwise the tunnel's own connection stalls as soon as another cable or Wi-Fi comes first.

## What was tried

In a container of the image (systemd 261.5, aarch64), with two cables and a made-up tunnel, the kernel was asked which way a packet takes. It was as above for a person, another person, the system and marked packets, with IPv4 and IPv6. After a restart of networkd all rules were as before, the tunnel's too.

Not tried: a real tunnel under traffic, and what Podman's network programs use of marks. A program that binds to the card itself, and not to its address, is the packet filter's to stop, in `rouge-tunnel`.
