# rouge-online: does this network want a sign-in page?

A hotel's or a train's network lets a computer in and then shows it a page before anything else works. This program finds that out (task T751). [rouge-network](../network/README.md) starts it, writes what it says into its file, and is the only one that may ask. For programs there is `CheckInternet` in [com.rougeos.Network](../network/com.rougeos.Network.varlink).

## How

It asks for a web page at `http://192.0.2.1/`. That address is kept for examples in documents (RFC 5737), so no computer has it. A network with a sign-in page catches such a request, whatever its address. On any other network nobody answers.

No server is asked, ours or anyone's, and nobody learns that a computer is there but the network it is on.

One connection to `/run/rouge-online/socket` is one question. Nothing is sent. The answer is one word, within 6 s:

| Word | The network's reply |
| --- | --- |
| `sign_in` | It sends the computer to another address (301, 302, 303, 307, 308), or answers with a page (2xx) or with 511, "network authentication required" (RFC 6585). |
| `unknown` | None within 5 s; 204, 4xx, 5xx, something else before its answer (1xx); or what is no web reply. |

- **The page's address is not handed on.** Whoever shows the page opens `http://192.0.2.1/`, and the network sends it on: that is how it was found. The address in the reply is a stranger's text, and often holds the computer's hardware address or a ticket.
- It uses the network that the computer uses: the one that programs without a VPN of their own go out by. With a cable and Wi-Fi that is the cable.
- A network can also announce its page itself (RFC 8910). NetworkManager 1.58 does not ask for that, so nothing here uses it.
- **It misses** networks that only give wrong answers to names, and those that leave this address alone.
- **It cannot say** that the internet is there. That takes a server that we know.

It is a service of its own, and not a part of `rouge-network`, because it reads what strangers send and that one handles passwords.

## Threat list

- **Who can reach the socket.** `rouge-network` (mode 0600) and root. What they send is not read.
- **What it can do that its caller cannot.** Speak to one address, `192.0.2.1`. The kernel drops everything else for it (`IPAddressDeny=any`), so a fault in it leads nowhere: not to this computer, not to the network around it, not to a name server. It has no capability, no socket of this computer's own, no state and no secret.
- **What it reads that others control.** The reply of whoever has caught the request: anybody on the way. Only its first line is read, 512 bytes at most and 5 s for all of it, however slowly it comes. Three digits of it are looked at. Then the connection is closed.
- **What goes on from there.** One of two words. `rouge-network` takes nothing else from it.
- **What a network can make it say.** Either word. A network that lies can have a sign-in page shown, or keep one from being shown. It cannot have the computer called online.
- **What is left to whoever opens the page.** The network can send it anywhere, to this computer too. So whatever opens it refuses this computer's addresses at each connection.
- **Limits.** `rouge-network` asks one question at a time, at most once in 3 s. Four processes at most, each with one thread and 16 MiB, ended after 10 s in any case.

## Tests

`src/tests.rs`, against a server of its own: each kind of reply, a damaged line, one without an end, slow bytes and silence. On the TEST image: NW19 to NW23 of `os/tests/integrity.py` (`os/tests/network-online-guest.py`), with virtual radios and a hotel of the test's.
