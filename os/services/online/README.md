# rouge-online: does this network want a sign-in page, and is the internet there?

A hotel's or a train's network lets a computer in and then shows it a page before anything else works. This program finds that out, and whether the internet answers (task T751). [rouge-network](../network/README.md) starts it, writes what it says into its file, and is the only one that may ask. For programs there is `CheckInternet` in [com.rougeos.Network](../network/com.rougeos.Network.varlink).

One connection to `/run/rouge-online/socket` is one round of questions. Nothing is sent. The answer is one line, within 6 s: `online`, `sign_in`, `sign_in ADDRESS`, `no_internet` or `unknown`.

## Without a server of ours

So it is in the image today: the file that would name one is not there ([below](#the-file-that-names-our-servers)).

It asks for a web page at `http://192.0.2.1/`. That address is kept for examples in documents (RFC 5737), so no computer has it. A network with a sign-in page catches such a request, whatever its address. On any other network nobody answers. No server is asked, and nobody learns that a computer is there but the network it is on.

| Line | The network's reply |
| --- | --- |
| `sign_in` | It sends the computer to another address (301, 302, 303, 307, 308), or answers with a page (2xx) or with 511, "network authentication required" (RFC 6585). |
| `unknown` | None within 5 s; 204, 4xx, 5xx, something else before its answer (1xx); or what is no web reply. |

It misses networks that only give wrong answers to names, and those that leave this address alone. It cannot say that the internet is there.

## With a server of ours

The owner has agreed to a small server of ours for this ([D453](../../../decisions/D453-a-small-server-says-whether-a-computer-is-online.md)). For now it is a Cloudflare Worker ([D565](../../../decisions/D565-small-services-on-one-cloudflare-worker.md), [its source](../../cloud/README.md)). Its name is still open (T2329). The file names a server by its addresses, or by its [name alone](#a-server-with-a-name-alone).

It is asked for the page `/`, over HTTPS and plain, and its one right answer is 204, "no content". The request holds the server's name and nothing of this computer: no version, number, cookie or name of a browser.

| HTTPS | Plain | Line |
| --- | --- | --- |
| right | not needed | `online` |
| right but for the certificate's date | right | `online`: this computer's clock may be wrong |
| not right, or silent | a page, or where one is | `sign_in ADDRESS`, the server's own |
| not right, or silent | anything else | `unknown` |
| silent, at two servers | silent, at both | `no_internet` |

- **Only HTTPS says `online`.** Anybody on the way can give the plain answer.
- **Silent** means that no connection came about. Somebody who refuses one, or takes it and says nothing, is not silent.
- **`no_internet` takes two servers**, named by their addresses. One that is silent may be away itself, so with one server in the file it is `unknown`. A server that this network has no way to, such as an IPv6 address on a network without IPv6, is not asked and does not count as silent.
- **Two servers, two answers.** `online` wins, whichever server says it. Else a page counts, the first server's before the second's.
- **The clock.** HTTPS goes first. The plain question goes out as soon as HTTPS is not right, or beside it after 0.7 s: a network with a sign-in page often drops HTTPS without a word, and somebody waits for the page. The second server is asked when the first is silent for 2 s, or at once when both questions to the first have ended in silence. All of it ends after 5 s.
- **A slow line.** Where the plain question is caught while HTTPS has a connection, HTTPS has 3 s from its start to answer, and not longer than the round lasts: else a page would open by mistake.

## What both have in common

- **The page's address is not handed on.** Whoever shows the page opens `http://192.0.2.1/`, or the server's address where that was caught, and the network sends it on: that is how it was found. The address in the reply is a stranger's text, and often holds the computer's hardware address or a ticket. No redirect is followed.
- It uses the network that the computer uses: the one that programs without a VPN of their own go out by. With a cable and Wi-Fi that is the cable.
- No name is looked up where the file names addresses, or where there is no file.
- A network can also announce its page itself (RFC 8910). NetworkManager 1.58 does not ask for that, so nothing here uses it.

It is a service of its own, and not a part of `rouge-network`, because it reads what strangers send and that one handles passwords.

## A server with a name alone

A Worker shares its addresses with others, and they may change. So the file names it by its name, and the program looks the name up, through the system's resolver.

- **The look-up** has 2 s of the round's 5. The name is asked with a dot at its end, so no network's own domain is put after it.
- **Of what comes back**, one IPv6 and one IPv4 address that this network has a way to are asked, as one server: the second when the first is silent. Addresses of this computer, of the cable alone and of many are passed over. A private one is kept: a hotel's page can be there.
- **No address**, or none in time: it asks `192.0.2.1`, as without a file. So a network that gives no names before its sign-in page is still found.
- **A network that answers every name with its page:** HTTPS is not right there, the plain question is caught, and the line is `sign_in` with that address.
- **Never `no_internet`.** The addresses of one name are one server, which may be away itself, and a line that is down usually fails the look-up, which is not silence. It says `unknown`, which the menu shows as "Connected".
- **Another network's answer kept** by the resolver could say `sign_in` for as long as it is kept. Not tried.

## The file that names our servers

`/usr/share/rouge-online/server`, which this program alone reads:

```text
# A line of words.
name online.example
address 203.0.113.7
address 2001:db8::7
until 2028-06-30
-----BEGIN CERTIFICATE-----
```

One name; up to two addresses; the last day; then the roots that the servers' certificates come from, and no others are trusted.

- **The roots** are those in the file and no others, not the system's. For the Worker: the roots of the authorities that [Cloudflare names](https://developers.cloudflare.com/ssl/reference/certificate-authorities/) for its certificates. Cloudflare may change authority without notice. Outside the list, HTTPS fails and the plain answer is right, so computers say `unknown`, nothing worse, until an update. Something of ours should check the certificates that are served against the list (not built).
- **The name** stays ours until the last day. Leaving a place means pointing the name elsewhere: a plain 204 with no redirect, TLS 1.3, and a certificate under a listed root.
- **The addresses** in a version of the system stay ours, and answer, until the last day in that version's file.
- **The last day.** Afterwards they, or the name, may be anybody's, so the file counts as absent: a computer that was not updated asks nobody's address again, and says `sign_in` or `unknown`. It neither calls a network "no internet" because our servers have moved, nor opens a page at an address that is somebody else's by then. A clock that is behind keeps the file in use for longer.
- **A damaged file.** What the program sees counts as absent too, and the log says so: a line that is missing, unknown, there twice or not to be read, and no root at all (its first line, `-----BEGIN CERTIFICATE-----`, has to be a line of its own). It does not see a root that cannot be read: then no server is ever right, so never `online`. Nor a day that no month has, such as 31 February: it counts as one of the days after. The build excludes both: a test loads the roots of the file as the program does, and looks at the day.
- **To add it:** put the file here as `server`, install it in [the element](../../elements/services/online/online.bst), list it in [allowed-paths](../../files/services/online/allowed-paths), and add its addresses to `IPAddressAllow=` in the unit. A test holds the unit and the file together, and fails the build where one names an address that the other does not.
- **For a name alone** the unit's `IPAddressAllow=` and `IPAddressDeny=any` go, and these lines take their place (the test asks for them):

```ini
IPAddressDeny=localhost link-local multicast
RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX
TemporaryFileSystem=/run:ro
BindReadOnlyPaths=/sys
BindReadOnlyPaths=-/run/systemd/resolve/io.systemd.Resolve
```

  `ReadOnlyPaths=/run` goes too. This has not run on a built image.

## Whether a router answers

Where the cables are networkd's ([specs/42-networks.md](../../../specs/42-networks.md), section 2.2), one connection to `/run/rouge-online/router` brings one line: `routers`, and after it `NAME=silent` or `NAME=answers` for each card whose default router the kernel has an entry for. `rouge-network` asks every 30 s, while such a card has a carrier and an IPv4 address. A card that was silent stays so until it answers, or is not named three times in a row, since the kernel throws away an entry that it looked for in vain.

Nothing is sent and no socket is opened (`rouge-online-router@.service`). The kernel's table of neighbours says whether the router's hardware address was found when it was last looked for, and that is all that is read. So it does not see:

- **a router that dies while nothing is sent** to it or through it: the kernel does not look for it;
- **anything on a network with IPv6 alone:** only the IPv4 tables are read;
- **a router that answers for its hardware address and passes nothing on.**

The table does not say all that the kernel knows: a router that is still being looked for reads as silent. A word too many costs one asking, which keeps the address.

## How it is made

| File | What |
| --- | --- |
| `src/main.rs` | The line, the look-up, and whom this network has a way to. |
| `src/server.rs` | The file that names our servers. |
| `src/router.rs` | Which routers do not answer. |
| `src/round.rs` | Whom to ask when, and what the replies say together. |
| `src/question.rs` | One question to one address, and what is read of the reply. |
| `src/tls.rs` | HTTPS with the system's OpenSSL, through the few of its functions that this takes, and all that is unsafe. |

OpenSSL never has the connection. It is handed the bytes that came and hands out those that go, so the program's own code counts them and keeps the time. It takes TLS 1.3 alone and reads none of the system's settings for it.

A fault in the program ends it without a line (`panic = "abort"`). `rouge-network` then tells its caller `Unavailable`, and its file says what it said before: `unknown`, if nothing was found since the computer joined.

## Threat list

- **Who can reach the socket.** `rouge-network` (mode 0600) and root. What they send is not read.
- **What it can do that its caller cannot.** As the image is, speak to `192.0.2.1` and to the servers in the file. The kernel drops everything else for it (`IPAddressDeny=any`), so a fault in it leads nowhere: not to this computer, not to the network around it, not to a name server. It has no capability, no socket of this computer's own, no state and no secret.
- **With a server named by its name alone** that is weaker: a fault in it could reach the internet and the local network, and the system's resolver. Loopback stays shut, and of `/run` only the resolver's socket is there. Sockets with abstract names become reachable.
- **What a name server says** (only then) is a stranger's: it chooses whom the two requests go to. They hold the server's name and nothing else, and HTTPS still has to prove the server.
- **What it reads that others control.** The reply of whoever has the connection: anybody on the way.
  - Plain: its first line, 512 bytes at most. Three digits of it are looked at.
  - Over HTTPS: 32 KiB at most in all, of it 16 KiB of certificates, which OpenSSL reads. Of the page the same first line, and only once the certificate has proven the server.
  - All of it within 5 s, however slowly it comes. Then the connection is closed.
- **What goes on from there.** One of four words, and with `sign_in` an address in numbers out of our own file, or of what the look-up gave. `rouge-network` takes nothing else from it, and makes the web address of the number itself.
- **What a network can make it say.** `sign_in`, `unknown` or `no_internet`. A network that lies can have a sign-in page shown, or keep one from being shown. For `online` it takes a certificate of our server's.
- **What is left to whoever opens the page.** The network can send it anywhere, to this computer too. So whatever opens it refuses this computer's addresses at each connection.
- **What our server learns.** The address that the computer goes out by, and when. Nothing here tells two computers behind one address apart.
- **Limits.** `rouge-network` asks one round at a time, at most once in 3 s. Four processes at most, each with five threads and 16 MiB, ended after 10 s in any case.

## Tests

`src/tests.rs` and `src/tests/`, against servers of their own: each kind of reply, a damaged line, one without an end, slow bytes and silence; the table and the clock above; each certificate that is not right, with a root that the tests make; the file, its roots, and that the unit names the same addresses; what is picked from a look-up, and what a round with a name alone says. No test asks a real server.

On the TEST image: NW19 to NW23 and NW25 of `os/tests/integrity.py` (`os/tests/network-online-guest.py`), with virtual radios, a hotel of the test's, and for NW25 servers of ours in it.
