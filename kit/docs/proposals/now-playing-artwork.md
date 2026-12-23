# Now playing: the picture of what is playing

Status: a design for T677, accepted in outline by the framework's and the base system's
coordinators on 2026-12-23. Nothing is built. It is written to be read by reviewers who have only
this text.

**To check** marks what comes from public documentation or from memory and has not been tried on
our image.

## What is wanted

The desktop's bar shows what is playing: the title, the artist and a small picture. Music and
video players announce themselves on the session bus by a public interface (MPRIS), and name a
picture by an address, `mpris:artUrl`. The address is text the player chose. It can be a file, a
web address, or the picture itself inside the text (`data:`).

The owner, 2026-12-23: "It's not acceptable to have no artwork support." And: "When there's
actually no artwork (even after we support it), let's keep the color gradients we had before,
generated from a hash of the song name or something."

## What could go wrong

A player may be any app, a sandboxed one included, and a web page can name a picture through a
browser that passes page addresses on. So the address and the picture are hostile input, and
following one must not give its author anything they lack:

1. **Reading a file** the player cannot read, or showing it to someone.
2. **Reaching the network** from an app that has no network, by putting data inside an address.
3. **Making requests from this machine** to itself, to a router or to a device at home, for a web
   page that could not.
4. **Attacking the decoder** with a malformed picture.
5. **Attacking the web client** with a malformed answer, to hold what it can reach.
6. **Holding the machine:** an endless answer, a huge picture, a pipe that never gives, a new
   address every moment.
7. **Leaving a trace** of what a person listened to.

What is accepted: a player with the network can already make any request itself, and the server
that holds a picture sees one more request for it.

## The parts

| Part | Does | Never does |
| --- | --- | --- |
| The bar | Draws pixels | Sees an address, a path or a file's bytes |
| The player helper (`kit-system player`, exists: a child of the bar that follows the players) | Decides which player and which moment; keeps the last pictures | Opens or fetches what a player names |
| `artwork`, new: a small program of the account | Finds, bounds and fetches one picture | Decodes it, or takes an address from who asks |
| The base's decoding helper (T675) | Turns an open file into pixels, in a fresh sandbox with that file only: no network, no bus | Decodes without its sandbox |

### One run for one picture

`artwork` is started by a socket of the account's service manager, one instance a request
(`Accept=yes`), and ends with its answer. So the service manager itself holds the bounds, for the
fetch and the decoder's process together, whatever either does:

- **Time:** 5 seconds in all (`RuntimeMaxSec`), then everything in the unit is ended, a decoder
  that hangs included. The program holds the same limit itself, a little shorter, so that the
  usual end is an answer.
- **Memory:** one limit for the unit, the decoder within it. To be measured with an AVIF of 4,096
  pixels a side: one of 24 megapixels took 243 MB at its peak.
- **Number:** the socket takes a few connections at a time (`MaxConnections`), besides the start
  limit below.
- **Tasks**, and no new privileges.

A request that is no longer wanted is canceled by closing the connection.

**The unit confines little, so the program confines itself.** Two kinds of restriction cannot be
used on the unit:

- `RestrictNamespaces` or a system-call filter: in such a unit the image's picture library was seen
  to decode with no confinement and to say so only on its error output (T640). The decoding helper
  asks for its sandbox by name and gives an error without it.
- Anything that makes a mount namespace (`PrivateTmp`, `ProtectHome`, `ProtectSystem`): in an
  account's service manager it puts the program in a user namespace of its own, from which it can
  no longer read in `/proc` who the player is (met in T657).

### Three processes in one run

| Process | Holds | Confined by |
| --- | --- | --- |
| The parent | Reads who the player is and its address, opens a player's file, looks a web address's name up, decides. It parses addresses and no content | The unit's limits. Not Landlock: a process under it cannot mount, so the decoder's sandbox would fail |
| The web client, a child, for `https:` only | One connection and the memory file it fills | Landlock and a system-call filter of its own, both set before it reads a byte from the network (below) |
| The decoder, a child (T675) | The sealed memory file | Its own sandbox: no network, no bus, no file |

**The web client** gets from the parent the address, the numeric addresses its name has, and the
open memory file: no other descriptor, not the bus and not the socket. Then it closes itself in:

- **Landlock**: it may read the certificates and its libraries, and write nothing; connect by TCP to
  port 443 and nowhere else, with no UDP; and reach no socket of the account, by its path or
  abstract, nor signal a process outside. The session's bus is a socket by its path: through it a
  hijacked client could have the service manager start any program, outside every limit here.
  Landlock refuses such a connection from its ninth version and rules UDP from its tenth; the
  image's kernel has the twelfth. With a version below the tenth at run time there is no picture,
  not a weaker client.
- **A system-call filter**, for what Landlock leaves open: no new program, no change of a file's
  mode, owner or times; and no socket but an internet one, a second time. The filter is the child's
  own, set after the parent has started it, so the decoder never inherits it.

This is why the parent looks the name up: the system's resolver is reached through such a socket.

What a hijacked client could still do is make TCP connections to port 443 of any machine, the
home's included, for 5 seconds. Neither tool can refuse one by its address.

### Who may ask, and for what

The request is a player's unique name on the bus and nothing else. The program asks the bus for
that player's `mpris:artUrl` itself, and for the process behind the name (`ProcessFD` in the
connection's credentials), read as our app launches already read a caller: its user, its control
group, and whether its root holds `/.flatpak-info`, which says the app and its rights. The
descriptor is asked last whether the process still lives, so a reused number cannot pass.

So the socket cannot be used to fetch an address of the asker's choosing. A process that wants
that must be a player, and is then held to the player's own rights. Sandboxed apps are not given
the socket.

## Which addresses

At most 4 KB of text, but for `data:`. Whatever is not listed is "no picture": other schemes,
`http:`, a host in a `file:` address.

### `file:`

| Player | Folders |
| --- | --- |
| Sandboxed (Flatpak) | Its own `/tmp` (outside: `$XDG_RUNTIME_DIR/.flatpak/<app id>/tmp`), its data folder (`~/apps/<app id>/data`), and `$XDG_RUNTIME_DIR/app/<app id>` |
| One of our apps, with no sandbox | The app's own folder; the app is read from its unit |
| Any other process | None |

The folder is opened first, then the file beneath it with `openat2`, `RESOLVE_BENEATH` and
`RESOLVE_NO_SYMLINKS`, without blocking. It must be a regular file owned by the account. To check:
that a sandboxed app cannot replace any part of the path above its folder.

### `https:`

Only for a player that has the network itself (`shared=network` in its `/.flatpak-info`; a process
with no sandbox has it).

- Port 443, the system's certificates, no proxy (the address checked would be the proxy's), no
  cookies, no referrer, no name of the desktop in the request, no compressed answer.
- The client is libcurl, a direct dependency, held to the `https` protocol and to following no
  redirect by itself.
- **There is one lookup, the parent's**, and libcurl is given its answer, so that a second lookup
  cannot differ. The parent judges each address, and the client judges again the one its socket is
  about to connect to: libcurl's open-socket callback is given it and can refuse, and its security
  notes advise it for this. Refused:
  - loopback, private, link-local, shared (`100.64.0.0/10`), unique local, multicast, reserved
    and unspecified addresses;
  - an IPv6 address that carries an IPv4 one (mapped, NAT64, 6to4) whose IPv4 part is refused;
  - an address of this machine, and one on a network it is directly on: with IPv6 a device at home
    has a public address.
- At most 3 redirects. The client ends with the new address, and the parent holds it to every rule
  here and starts another client.
- The limit on size is held in the callback that receives the bytes: libcurl's own option does not
  cover an answer that announces no length.

**Known limit: a media server at home shows gradients.** A player with the network could ask such a
server itself. But a web page could name a local address through a browser that passes addresses
on, and we would make the request the page cannot. So local addresses need a reason to trust the
player, not a switch, and wait for a later version. The same holds for `http:`.

### `data:`

Base64 only, 1 MB at most once decoded, judged from the text's length before any of it is decoded.

## The bytes

A file and an answer are both copied into a sealed memory file, 10 MB at most, counted as they
come: a length announced is used only to refuse early. The decoder gets that and never the
player's file, so nothing changes under it.

The picture's sides may be 4,096 at most, read from its header by the decoding helper before it
decodes. The answer is always 128 by 128 pixels, RGBA, filled and cropped at the center by the
decoding helper: 64 KB. That is enough for the panel's 40 points at three pixels a point.

## When a picture is asked for

The player helper asks when the bar watches the picture (a new source, `player.artwork`, beside
`player.current`), and:

- **A new track, or a new address for the same track.** The same track at the same address is not
  asked again.
- **One at a time.** A newer request cancels the one running; one waits at most, the latest.
- **A start limit for each player:** three starts at once, then one a second; and ten for one
  track. So quick presses of next all work, and a player that changes its address each second soon
  stops costing anything.
- **What is right stays.** While the track is the same, its picture stays until another has come,
  and an address that gives nothing takes nothing away.
- **A file not there yet:** asked once more after a second, since a player can announce a track
  before it has written the picture. To judge with real players.

### Kept

The last 8 pictures, in the helper's memory: half a megabyte. Nothing is written to a disk, so
nothing has to be protected or emptied, and it goes when the bar does.

## What is seen

- No address, or any failure: the song's gradient. No error is ever shown.
- A new song with an address: the old picture stays 300 ms at most. If the new one is there by
  then, it turns over once, straight to it. If not, it turns to the gradient, and the picture
  cross-fades in when it comes. Without this, each song would turn it twice.

Both are the owner's to judge on the canvas, with a control for the time.

## Checks

A stand-in player and a local server, on both architectures:

- each kind of address; a player of each kind (sandboxed with and without the network, ours,
  another process);
- in a file's place: a link, a pipe, a folder, a file that grows while it is read, another
  account's file, a path that climbs out;
- a server that answers slowly, for ever, with more than it announced, with a redirect to each
  refused range, and a name that changes its address between two lookups;
- a picture whose header lies, one of 4,097 pixels, one that holds the decoder past its time; what
  the unit's limits leave running, which must be nothing;
- the decoder's sandbox refused, or Landlock absent: no picture, and never a decode or a fetch;
- a probe in the web client's place: it can read no file of the account, write none, start no
  program, and reach neither bus, nor any other socket of the account, nor a port but 443; and with
  Landlock said to be older than its tenth version, no picture;
- a new track in the middle of a fetch; an address that changes every 100 ms for a minute, its
  starts counted;
- no process of it at rest.

The address rules are a function tested alone over every range and its edges. The local server is
reached in tests by replacing that function in a test build, never by a setting the shipped program
reads.

## Open

- What real players name, sandboxed and not: the OS coordinator reads it on the test machine with
  two or three real players, before the folders above are settled. Not covered here: a picture
  handed over through the document portal.
- `player.artwork` starts work the bar alone wants, while other apps watch `player.current`. The
  helper has to be told which of its sources are watched: a new line in its protocol.
