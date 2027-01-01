# rouge-now-playing: the picture of the song that plays

The menu bar shows the picture of the song that plays. A media player names it on the session bus by an address, and any program can be a player. So the framework's program `kit-artwork` finds it, bounds it and has it decoded in a sandbox: one run for one picture, started by a socket of the person's service manager.

The program and its design are the framework's: `desktop/system/artwork`, [desktop/system/README.md](../../../desktop/system/README.md) ("The artwork program") and [the design](../../../kit/docs/proposals/now-playing-artwork.md) (T677). This folder holds what the base gives it: the socket, the unit and this page (T882).

- `rouge-now-playing-artwork.socket` listens on `$XDG_RUNTIME_DIR/rouge-now-playing/artwork`, 0600 in a folder of 0700, from the person's sign-in.
- `rouge-now-playing-artwork@.service` is one run: `/usr/lib/rouge/kit/kit-artwork` with the connection as its standard input.

It is not a service as the others are ([service.md](../../docs/service.md)): it has no user of its own and speaks no Varlink. The program is installed with the framework (`os/elements/kit/system.bst`), since it and the helper are one build and share the code that says what a song is. The two units are `os/elements/services/now-playing/now-playing.bst`.

In the TEST and dev images only, with the framework. Its test is integrity G14 (`os/tests/now-playing-guest.py`), beside G11 for the picture helper.

For a picture at a web address the program also loads `libcurl.so.4` by name and reads the computer's certificates. Nothing in the build shows either, so `os/elements/kit/system.bst` names `curl.bst` and `ca-certificates.bst` as runtime dependencies.

## Two kinds of lines the unit does not have

The program confines the part that matters, the decoder, by itself. The design leaves out two kinds of lines that could get in the way of that. The one exception is `SystemCallFilter=~@aio`, which every unit of ours has ([service.md](../../docs/service.md)) and which G14 passes with. Before another line is added, G14 is run with it.

- **A system-call filter of what is allowed or of whole kinds of calls, and the lines that systemd makes a filter for.** The decoder makes namespaces for its own sandbox. In a unit that forbids them the picture library was seen to decode with no confinement (T640). The picture helper refuses there instead, so the result is no picture.
- **A line that gives the unit a mount namespace.** In a person's service manager it comes with a user namespace, from which most of another process in `/proc` is closed.

What each line did, alone, on the dev image (aarch64, in a container, 2026-12-23), for a sandboxed app's picture inside its message and in its files, with a home folder that was the person's at its top, unlike a machine's:

| Line | Pictures |
| --- | --- |
| `SystemCallFilter=` (`@system-service`, or `~@privileged @resources`), `RestrictNamespaces=yes`, `ProtectHome=yes`, `ProtectKernelTunables=yes` | None |
| `RestrictSUIDSGID=yes` | Only the one inside the message: files are opened with `openat2`, which this line's filter refuses ([service.md](../../docs/service.md)) |
| `SystemCallFilter=~@aio`, which the unit has (G14, aarch64, in a VM, 2026-12-23) | All |
| `SystemCallArchitectures=native`, `RestrictAddressFamilies=AF_UNIX AF_NETLINK`, `RestrictRealtime=yes`, `LockPersonality=yes`, `MemoryDenyWriteExecute=yes` | All |
| `PrivateTmp=yes`, `PrivateDevices=yes`, `PrivateNetwork=yes`, `PrivateUsers=yes`, `ProtectSystem=strict`, `ProtectHome=read-only`, `ProtectControlGroups=yes`, `ProtectProc=invisible` | All: the program reads only the player's control group, which stays open to it |

The table was measured before web addresses were followed. The run now looks the name up, asks the kernel for its route over netlink and connects to port 443 itself, in the unit's own network. So a line that takes the network or one of those away takes the web pictures with it: `PrivateNetwork=yes`, and `RestrictAddressFamilies=` without `AF_INET`, `AF_INET6` and `AF_NETLINK`, the row above included.

The other lines of the last two rows could be added without losing a picture of the kinds that were tried. They are not, because the design rules both kinds out; whether it should is a question for its owner (T882).

## Threat list

- **Who can reach the socket.** Any program of the person's outside a sandbox, and root. Another person cannot (the folder is 0700). A sandboxed app does not find it, even when it asks for the folder: the permission ceiling has no line for it (G14, with the same probe outside as the control).
- **What it can do that its caller cannot.** Nothing. It runs as the person, with their rights, no capability and no new privileges. It does not check who calls, as [service.md](../../docs/service.md) asks of a service: a caller that is let in could read the same player, the same file and the same web address itself.
- **What it reads that the caller controls.** One line of at most 256 bytes, whole within a second: a player's name on the bus and a digest of the song and of its picture's address. Never an address. The program reads that from the player itself. A caller that closes its writing side has canceled, so it keeps it open until the answer.
- **What it reads that a player controls.** The song's texts and the address, from the bus. A picture inside the message, a file in one of the player's own folders, or what an `https:` address gives (the next points), copied, and decoded by the base's [picture helper](../../docs/picture-helper.md) in a sandbox with no network, bus or file. At most 1,048,576 bytes inside a message, and 10,000,000 from a file or the web.
- **Who gets what.** Any player may send the picture inside its message. A player that is surely a sandboxed app may also name a file in its `/tmp`, its runtime folder, its data folder, its cache or its `TMPDIR`. If its running instance also has the network, it may name an `https:` address. No other player may name a file or a web address: a file of the person's would otherwise be shown, or a server asked in the person's name, at the word of any program that says it is a player. An app without the network gets no lookup either, since a lookup alone carries data out.
- **Which web addresses.** `https:` only, on port 443, with no user name. The host is a number in its plain form, or a name of two labels or more that is not under `local`, `localhost`, `home.arpa` or `internal`. The name is asked of `systemd-resolved` once, DNS only: not `/etc/hosts`, not this computer's names, not names of the local network, no search domain. An address is connected to only if it is one of the public internet's and the kernel's way to it is the main table's default route, through a gateway that is not the address itself. So nothing is asked that the computer reaches without its gateway, and nothing that a VPN leads to by a route or a routing table of its own. Where the default route has no gateway there is no web picture.
- **What it cannot tell apart.** What is behind the gateway is all the internet to it. So the gateway's own public address is asked, and what the gateway sends back from there: a port forwarded to this computer or to another one of the home, and a neighbor whose addresses the network does not announce as its own. The same holds for a VPN that takes the main default route over through a gateway, a tunnel that has no route (an IPsec policy), and a change after the routing (a redirect, a packet filter's mark). Each of them still has to show a certificate for the name before a request is sent, and it is an app that has the network itself that names them.
- **The connection.** The run makes it, and gives it to a child of itself that has nothing else. Before that child reads the address or a byte from the server it closes itself in: Landlock with no file and no connection, and a system-call filter of what is allowed. It needs a kernel with Landlock of version 10 or later; without it there is no picture. TLS 1.2 or later, checked against the computer's certificates, so that an authority added to the computer counts. No proxy, no redirect, only the answer `200`, at most 10,000,000 bytes and 4 seconds. No compressed answer is asked for and none is unpacked, so one that comes anyway is no picture.
- **What is sent, and who sees it.** The name is asked of the computer's DNS servers as any name is, a VPN's own for the domains that are set to go there: the limits on addresses are for the connection, not for the lookup. Whoever is on the way sees that lookup where it is not encrypted, the server's address, and the name in the TLS handshake. The path and the query, as the player wrote them, go to the server alone. The request names them and the host and says it accepts anything: no cookie, no name of the program or the computer, nothing about the person. Each run asks anew, and the program keeps nothing; the answer to the lookup may come from, and stay in, `systemd-resolved`'s cache for its lifetime. So the server learns this computer's address and when the picture was wanted, which is about when the person listens.
- **What a player learns.** The answer goes to the caller, not to the player. A player that names a server of its own sees there that its picture was asked for.
- **When it cannot tell.** No picture. The answer is `none` and gives no reason (`changed` where the player has gone on to another song; a connection that closes with no answer counts as `none`), and nothing of the song, the address or the file is on the log. No run leaves a line there, one that fails or runs out of time included, and no refused connection, since the hour alone would say when the person listens (`LogLevelMax=err` in both units). Two rare things do, from the kernel: a crash, and an end for memory past `MemoryMax=`. Each such line has the hour and the program's name, and nothing of the song. So the journal does not say why pictures are missing.
- **What a flood does.** Two runs at once, and a third connection is closed at once; while the socket pauses it waits up to a second first, and longer behind many others (12 seconds behind 300). The socket takes 25 connections a second at most, and then waits; it never breaks, where systemd's own limit would close it until the next sign-in (G14, with that as the control). During a flood by the person's own program there is no picture, and one again after its end (G14 asks for it within 30 seconds of 300 connections at once).
- **Limits.** One run, its web client and decoder included: 6 seconds, 768 MB with no swap, 128 tasks. The program ends itself after 5. For a web address the lookup has 2 at most, each connection 1.5, and the exchange 4 or what is left. The memory is set by the largest picture that the program takes, 4,096 by 4,096 pixels. Measured on aarch64 with 3 processors, the most of three runs or more, 2026-12-23. An MB here is 1,048,576 bytes, as in the unit:

| Picture, 4,096 by 4,096 | Most memory | Most tasks |
| --- | --- | --- |
| JPEG, progressive JPEG | 10 MB, 103 MB | 6 |
| PNG, WebP, TIFF, JPEG XL | 120 to 136 MB | 19 |
| AVIF, 8 bits, 4:2:0 | 144 MB | 19 |
| PNG of 16 bits with alpha, GIF | 202 MB | 19 |
| AVIF, 8 bits, 4:4:4 | 244 MB | 19 |
| JPEG XL of 16 bits with alpha | 273 MB | 19 |
| AVIF, 10 or 12 bits, 4:4:4 | 435 MB | 20 |
| The same with film grain | 545 MB | 20 |
| The same in four tiles | 553 MB | 35 |

On x86_64, on a booted machine with 4 processors (G14, base run 51511654341): 141 MB and 19 tasks for an AVIF of 8 bits, 529 MB and 19 for the one with film grain, 390 MB and 35 for the one in four tiles.

A picture made to take more is slowed down from 640 MB on (`MemoryHigh=`) until the run's time for it is over, and the answer is `none`. Tried on x86_64 with one that takes all it can: 688 MB after two seconds and 701 after five, and no line of the kernel's, where the limit of 768 MB alone left one each time (2026-12-31). It is no guarantee: many threads at once may still reach the limit, and then the kernel ends the decoder.

A player's very large answer is refused before it is opened, and the answer is `none`. A run that went past the limit all the same would end, and nothing outside it is touched (G14 takes either and says which it was).

No start limit is in the way of the framework's helper, which asks for 60 pictures in a first minute at most and 30 a minute after that, one after the other. Each run is a unit of its own, so none has a count of starts, and of 60 as fast as they go none is refused (G14).

A crash leaves no file of the program's memory, where the song, its picture and its address are. `LimitCORE=0` holds for the run, its web client and its decoder. The run and the web client also set that limit themselves and make themselves not dumpable, which holds where the kernel sends a core to a program: the system's crash handler is not given them and writes no entry (G14, with a program of the test's own as the control that the handler hears). The program ends itself that way at any fault it finds. The kernel's own record of a crash stays in the journal: the hour, the program's name and the signal.

The decoder is another program, started anew, so it is dumpable. `LimitCORE=0` leaves no file of it, and the handler may write its one entry for it: the program's name, its limits, its environment, and what it had open. A crash of the decoder has not been tried.

## How the test stands in for the internet

The test machine has none, and the program refuses every address that is not public. So G14 makes a network namespace with a server and a name server, on addresses that read as public, puts a default route that leads there before the machine's own, adds an authority of its own to the machine's certificates, and takes all of it away again. The installed program is not changed and has no switch for this.
