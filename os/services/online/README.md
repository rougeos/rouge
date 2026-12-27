# rouge-online: does this network want a sign-in page?

A hotel's or a train's network lets a computer in and then shows it a page before anything else works. This program finds that out (task T751). [rouge-network](../network/README.md) starts it, writes what it says into its file, and is the only one that may ask. For programs there is `CheckInternet` in [com.rougeos.Network](../network/com.rougeos.Network.varlink).

## How

It asks for a web page at `http://192.0.2.1/`. That address is kept for examples in documents (RFC 5737), so no computer has it. A network with a sign-in page catches such a request, whatever its address. On any other network nobody answers.

No server is asked, ours or anyone's, and nobody learns that a computer is there but the network it is on.

One connection to `/run/rouge-online/socket` is one question. Nothing is sent. The answer is one line, within 6 s:

| Line | The network's reply |
| --- | --- |
| `sign_in PAGE` | It sends the computer to another address (301, 302, 303, 307, 308), and that is one that can be used. |
| `sign_in` | The same with an address that cannot be used, or with none; a page (2xx); or 511, "network authentication required" (RFC 6585). |
| `unknown` | None within 5 s, 204, 4xx, 5xx, or what is no web reply. |

- It uses the network that the computer uses: the one that programs without a VPN of their own go out by. With a cable and Wi-Fi that is the cable.
- **It misses** networks that only give wrong answers to names, and those that leave this address alone.
- **It cannot say** that the internet is there. That takes a server that we know.

It is a service of its own, and not a part of `rouge-network`, because it reads what strangers send and that one handles passwords.

## Threat list

- **Who can reach the socket.** `rouge-network` (mode 0600) and root. What they send is not read.
- **What it can do that its caller cannot.** Speak to one address, `192.0.2.1`. The kernel drops everything else for it (`IPAddressDeny=any`), so a fault in it leads nowhere: not to this computer, not to the network around it, not to a name server. It has no capability, no socket of this computer's own, no state and no secret.
- **What it reads that others control.** The reply of whoever has caught the request: anybody on the way.
  - Only its head is read: 16 KiB at most, 5 s for all of it, however slowly it comes. Then the connection is closed.
  - Nothing in it is followed, opened, looked up or run. Of the head, the first line and `Location` are looked at.
- **What goes on from there.** One address of a page, which is a stranger's text. It is left out unless every program would read it in the same way:
  - `http://` or `https://`, at most 2048 bytes, printable ASCII without spaces, quotes and brackets `< > { }`.
  - No name before an `@`, which would make it look like another place's.
  - No address of this computer: loopback, link-local, multicast, one that this computer has now, `localhost`, and numbers written so that programs differ on them (`127.1`, `0x7f.0.0.1`).
- **What is left to whoever opens the page.** A name in it can point at this computer, or do so later: only the one that connects can tell. So whatever opens it refuses this computer's addresses at each connection. An address in the network around (`10.0.0.1`) is not refused: many sign-in pages are there.
- **What a network can make it say.** Anything of the above. A network that lies can have a sign-in page shown, or keep one from being shown. It cannot have the computer called online.
- **Limits.** `rouge-network` asks one question at a time, at most once in 3 s. Four processes at most, each with one thread and 16 MiB, ended after 10 s in any case.

## Tests

`src/tests.rs`, against a server of its own: each kind of reply, endless headers, slow bytes, silence, an address of 3 KB, control characters, and every way of writing this computer's address. On the TEST image: NW19 to NW23 of `os/tests/integrity.py`, with virtual radios and a sign-in page of the test's.
