# rouge-now-playing: the picture of the song that plays

The menu bar shows the picture of the song that plays. A media player names it on the session bus by an address, and any program can be a player. So the framework's program `kit-artwork` finds it, bounds it and has it decoded in a sandbox: one run for one picture, started by a socket of the person's service manager.

The program and its design are the framework's: `kit/system/artwork`, [kit/system/README.md](../../../kit/system/README.md) ("The artwork program") and [the design](../../../kit/docs/proposals/now-playing-artwork.md) (T677). This folder holds what the base gives it: the socket, the unit and this page (T882).

- `rouge-now-playing-artwork.socket` listens on `$XDG_RUNTIME_DIR/rouge-now-playing/artwork`, 0600 in a folder of 0700, from the person's sign-in.
- `rouge-now-playing-artwork@.service` is one run: `/usr/lib/rouge/kit/kit-artwork` with the connection as its standard input.
- `$XDG_RUNTIME_DIR/kit-artwork.sock` is a link to the socket. The framework's helper connects by that name today; the line goes when it uses the other.

It is not a service as the others are ([service.md](../../docs/service.md)): it has no user of its own and speaks no Varlink. The program is installed with the framework (`os/elements/kit/system.bst`), since it and the helper are one build and share the code that says what a song is. The two units are `os/elements/services/now-playing/now-playing.bst`.

In the TEST and dev images only, with the framework. Its test is integrity G14 (`os/tests/now-playing-guest.py`), beside G11 for the picture helper.

## Two kinds of lines the unit must not have

Both look like hardening, and each undoes a protection that matters more.

- **A system-call filter, or any line that systemd makes one from:** `SystemCallFilter=`, `SystemCallArchitectures=`, `RestrictNamespaces=`, `RestrictAddressFamilies=`, `RestrictRealtime=`, `RestrictSUIDSGID=`, `LockPersonality=`, `MemoryDenyWriteExecute=`. The decoder makes namespaces for its own sandbox. In a unit that forbids them the picture library was seen to decode with no confinement (T640). The picture helper refuses there, so today the result would be no picture at all.
- **A line that gives the unit a mount namespace:** `PrivateTmp=`, `PrivateDevices=`, `PrivateNetwork=`, `PrivateUsers=` and the `Protect` ones. In a person's service manager they put the program in a user namespace of its own, from which it cannot read who the player is.

G14 reads the unit as the manager has it and holds it to this.

## Threat list

- **Who can reach the socket.** Any program of the person's outside a sandbox, and root. Another person cannot (the folder is 0700). A sandboxed app does not find it, even when it asks for the folder: the permission ceiling has no line for it (G14, with the same probe outside as the control).
- **What it can do that its caller cannot.** Nothing. It runs as the person, with their rights, no capability and no new privileges. It does not check who calls, as [service.md](../../docs/service.md) asks of a service: a caller that is let in could read the same player and the same file itself.
- **What it reads that the caller controls.** One line of at most 256 bytes, whole within a second: a player's name on the bus and a digest of the song and of its picture's address. Never an address. The program reads that from the player itself.
- **What it reads that a player controls.** The song's texts and the address, from the bus. A picture inside the message, or a file in the folders of the player's own sandbox: at most 10 MB, copied, and decoded by the base's [picture helper](../../docs/picture-helper.md) in a sandbox with no network, bus or file. No web address is followed.
- **Who gets what.** A player that is surely a sandboxed app may name a file in its own folders. Any other may only send the picture inside its message: a file of the person's would otherwise be shown, or opened, at the word of any program that says it is a player.
- **When it cannot tell.** No picture. The answer is `none` and gives no reason, and nothing of the song, the address or the file is on the log.
- **What a flood does.** Two runs at once, and a third connection is closed at once. The socket takes 25 connections a second at most, and then waits; it never breaks, where systemd's own limit would close it until the next sign-in (G14, with that as the control). During a flood by the person's own program there is no picture, and one again within 30 seconds of its end.
- **Limits.** One run, its decoder included: LIMITS
