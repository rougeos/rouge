# rouge-now-playing: the picture of the song that plays

The menu bar shows the picture of the song that plays. A media player names it on the session bus by an address, and any program can be a player. So the framework's program `kit-artwork` finds it, bounds it and has it decoded in a sandbox: one run for one picture, started by a socket of the person's service manager.

The program and its design are the framework's: `kit/system/artwork`, [kit/system/README.md](../../../kit/system/README.md) ("The artwork program") and [the design](../../../kit/docs/proposals/now-playing-artwork.md) (T677). This folder holds what the base gives it: the socket, the unit and this page (T882).

- `rouge-now-playing-artwork.socket` listens on `$XDG_RUNTIME_DIR/rouge-now-playing/artwork`, 0600 in a folder of 0700, from the person's sign-in.
- `rouge-now-playing-artwork@.service` is one run: `/usr/lib/rouge/kit/kit-artwork` with the connection as its standard input.

It is not a service as the others are ([service.md](../../docs/service.md)): it has no user of its own and speaks no Varlink. The program is installed with the framework (`os/elements/kit/system.bst`), since it and the helper are one build and share the code that says what a song is. The two units are `os/elements/services/now-playing/now-playing.bst`.

In the TEST and dev images only, with the framework. Its test is integrity G14 (`os/tests/now-playing-guest.py`), beside G11 for the picture helper.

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

So the other lines of the last two rows could be added without losing a picture today. They are not, because the design rules both kinds out; whether it should is a question for its owner (T882).

## Threat list

- **Who can reach the socket.** Any program of the person's outside a sandbox, and root. Another person cannot (the folder is 0700). A sandboxed app does not find it, even when it asks for the folder: the permission ceiling has no line for it (G14, with the same probe outside as the control).
- **What it can do that its caller cannot.** Nothing. It runs as the person, with their rights, no capability and no new privileges. It does not check who calls, as [service.md](../../docs/service.md) asks of a service: a caller that is let in could read the same player and the same file itself.
- **What it reads that the caller controls.** One line of at most 256 bytes, whole within a second: a player's name on the bus and a digest of the song and of its picture's address. Never an address. The program reads that from the player itself. A caller that closes its writing side has canceled, so it keeps it open until the answer.
- **What it reads that a player controls.** The song's texts and the address, from the bus. A picture inside the message, or a file in one of the player's own folders (the next point): at most 10 MB, copied, and decoded by the base's [picture helper](../../docs/picture-helper.md) in a sandbox with no network, bus or file. No web address is followed.
- **Who gets what.** A player that is surely a sandboxed app may name a file in its `/tmp` or its runtime folder. A file in its data folder, its cache or its `TMPDIR` is not shown yet (T1277). Any other may only send the picture inside its message: a file of the person's would otherwise be shown, or opened, at the word of any program that says it is a player.
- **When it cannot tell.** No picture. The answer is `none` and gives no reason, and nothing of the song, the address or the file is on the log.
- **What a flood does.** Two runs at once, and a third connection is closed at once; while the socket pauses it waits up to a second first, and longer behind many others (12 seconds behind 300). The socket takes 25 connections a second at most, and then waits; it never breaks, where systemd's own limit would close it until the next sign-in (G14, with that as the control). During a flood by the person's own program there is no picture, and one again within 30 seconds of its end.
- **Limits.** One run, its decoder included: 6 seconds, 768 MB with no swap, 128 tasks. The memory is set by the largest picture that the program takes, 4,096 by 4,096 pixels. Measured on aarch64 with 3 processors, the most of three runs or more, 2026-12-23. An MB here is 1,048,576 bytes, as in the unit:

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

A picture made to take more is ended by the kernel, and the answer is `none`.

A player's very large answer is refused before it is opened, and the answer is `none`. A run that went past the limit all the same would end, and nothing outside it is touched (G14 takes either and says which it was).

No start limit is in the way of the framework's helper, which asks for 60 pictures in a first minute at most and 30 a minute after that, one after the other. Each run is a unit of its own, so none has a count of starts, and of 60 as fast as they go none is refused (G14).

A crash leaves no file of the program's memory, where the song and its picture are: `LimitCORE=0` holds for the program and its decoder. The program ends itself that way at any fault it finds.

The system's crash handler still writes one entry to the journal: the program's name, its limits, its environment, and what it had open. Asked about a run that was held while it decoded a file, it named no title, address or path (2026-12-23, in a container). The file itself is open only while it is copied, before that; a crash in that moment would name it.
