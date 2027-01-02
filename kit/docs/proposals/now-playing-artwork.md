# Now playing: the picture of what is playing

**State: built** (T677), both steps of [the order of building](#the-order-of-building). The first
step's place in the image is T882's. The second is not in an image yet, and has not met the image's
kernel, certificates or resolver ([As built](#the-web-part-as-built)).

Two outside readers have read its first form, and this one holds what the
framework's coordinator took from them on 2026-12-23.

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
4. **Attacking the decoder** with a malformed picture, or **the web client** with a malformed answer.
5. **Holding the machine:** an endless answer, a huge picture, a pipe that never gives, a new
   address every moment.
6. **Leaving a trace** of what a person listened to.

What is accepted: a player with the network can already make any request itself. The server that
holds a picture sees one more request for it, and the name is looked up once more, by the system's
resolver and not by one the player may have of its own.

## The parts

| Part | Does | Never does |
| --- | --- | --- |
| The bar | Draws pixels | Sees an address, a path or a file's bytes |
| The player helper (`kit-system player`, exists: a child of the bar that follows the players) | Decides which player and which moment; keeps the last pictures | Opens or fetches what a player names |
| `artwork`, new: a small program of the account | Finds, bounds and fetches one picture | Decodes it, or takes an address from who asks |
| The base's decoding helper (T675) | Turns an open file into pixels, in a fresh sandbox with that file only: no network, no bus | Decodes without its sandbox |

### One run for one picture

`artwork` is started by a socket of the account's service manager, one instance a request
(`Accept=yes`), and ends with its answer. So the service manager holds the bounds, for the fetch and
the decoder's process together, whatever either does:

- **Time:** 5 seconds, held by the program, so that the usual end is an answer; and by the unit a
  second later (`RuntimeMaxSec`), which ends everything in it, a decoder that hangs included.
- **Memory and tasks:** one limit for the unit, the decoder within it: 768 MB and 128 tasks. The
  largest picture, 4,096 pixels a side, took 553 MB and 35 tasks (measured by the base, T882).
- **Number:** two connections at most (`MaxConnections`), and a request that has not come whole
  within a second is dropped. A third connection is closed at once, but for a burst: while the
  socket pauses, it waits up to a second first, and longer behind many others (12 seconds behind
  300). The player helper has one run at a time and waits for its end.
- **A burst never breaks the socket.** By default, too many starts put a socket into a failure that
  lasts until it is restarted: no artwork ever again. The polling limit is set below that one,
  since it only pauses the socket (`PollLimitBurst`, `TriggerLimitBurst`).
- **Nothing left behind:** a run that failed is collected (`CollectMode=inactive-or-failed`), no
  core dump, nothing on the log but a count. Never an address, a path or a title.
- No new privileges, few tasks.

A request no longer wanted is canceled by closing the connection. The program watches for that the
whole time and ends the web client and the decoder at once. Closing only the writing side cancels
too, so a caller keeps it open until it has the answer.

**The unit confines little, so the program confines itself.** What stops the pictures, or may, stays
out of the unit. The base tried each line alone on the image's own service manager, with a sandboxed
app's picture inside its message and in its files (T882; aarch64, in a container, not yet in a booted
machine).

- **Every picture stopped:** a system-call filter, `RestrictNamespaces`, `ProtectHome=yes` and
  `ProtectKernelTunables`. With one of the first two the image's picture library was once seen to
  decode with no confinement and to say so only on its error output (T640). The decoding helper asks
  for its sandbox by name and gives an error without it.
- **Both pictures still came:** `PrivateTmp`, `PrivateDevices`, `PrivateNetwork`, `PrivateUsers`,
  `ProtectSystem=strict`, `ProtectHome=read-only`, `ProtectControlGroups` and `ProtectProc=invisible`.
  - Most of them make a mount namespace, which in an account's service manager brings a user namespace
    too. From there most of another process in `/proc` is closed (met in T657), but not its control
    group, which is all that today's program reads of a player. A later step that reads more would not
    survive it.
  - They stay out until one is shown to be worth having. `PrivateNetwork` stays out for good: this
    program opens the connection to a web address (step 2).

### Three processes in one run

| Process | Does | Confined by |
| --- | --- | --- |
| The parent | Reads who the player is and its address; opens a player's file; looks a name up, judges its addresses and connects; counts the bytes into the sealed memory file. It parses addresses and no content | The unit's limits. Not Landlock: a process under it cannot mount, so the decoder's sandbox would fail |
| The web client, for `https:` only | TLS and HTTP over the one connection it was given; writes the body to a pipe | A list of the system calls it may make, and Landlock (below) |
| The decoder (T675) | Turns the sealed memory file into pixels | Its own sandbox: no network, no bus, no file |

**The web client** is a program of its own, started fresh (`execve`) with an empty environment, `/`
as its folder, and four descriptors: the connected socket, the pipe it writes to, one it reads its
request from, and its error output, which goes nowhere. Before it reads its request or a byte from
the connection, it reads the system's certificates into memory, then closes itself in:

- **A system-call filter that lists what is allowed;** anything else ends it. Allowed: reading,
  writing and waiting on what it has open, memory that cannot be executed, clocks, random numbers,
  thread synchronization, its own end. So not: a socket or a connection, `io_uring` (which can open
  sockets past a filter), a new program, process or thread, opening a file, tracing or signaling
  another process, keys, namespaces, changing a file's mode, owner or times.
- **Landlock**, a second time: no file, no connection, no socket of the account by path or
  abstract, no signal outside. The image's kernel has its twelfth version; below the tenth there is
  no picture, not a weaker client.

So a hijacked web client has the server that hijacked it, a pipe, and the seconds left. It cannot
reach the home network, the bus or a file.

libcurl takes a socket that is already connected: its open-socket callback returns it, and its
socket-option callback answers that it is connected. It is also given the address with the name
(`CURLOPT_RESOLVE`), so that it looks nothing up. HTTP/1.1 only; no proxy, `Alt-Svc`, HSTS store,
`.netrc` or compressed answer. To check: that the TLS library opens nothing once it has the
certificates (the list ends it otherwise, so a test says so), and the exact list on both
architectures.

## Who may ask, and for what

The request is a player's unique name on the bus, and a digest of the song and of the address the
asker read there. The program asks the bus for that player's metadata itself, and for the process
behind the name (`ProcessFD` in the connection's credentials), on one connection. So the socket
cannot be used to fetch an address of the asker's choosing.

**The digest ties the picture to its song.** The program reads the player later than the asker did,
and by then it may have gone on, or answer another address than it announced. If the two digests are
not those of what it says now, the answer is `changed`, before anything is opened: without this, one
song's picture was shown and kept with another's. A file is held to it a second time, once its picture
is decoded, since a player can keep one file and write each song's picture into it. One written long
before the player says its song is not caught. Both sides make it with one function, of a
published algorithm with no key, since they are two processes and may be of two builds. The song is
its id, title, artists, album and address (`xesam:url`): a player with files that have no title can give
one id to all of them. Of a text its length and its first 4096 bytes count, and of a list its length and
its first 64.

What this promises is for the song: a picture shown is one that was asked for that song. It is not
always that of the address the player names now. When the same song gets a new address and that one
gives no picture, the old one stays.

**A sandboxed app does not speak on the bus itself: a proxy process does** (seen on our image). So
the process behind the name is not the app's, and finding no sign of a sandbox in it proves
nothing. What names the app is the proxy's control group, `app-flatpak-<app id>-<instance>.scope`,
which an app cannot leave. The number in it names the running instance, and its rights are in
`$XDG_RUNTIME_DIR/.flatpak/<instance>/info`, as they are after the image's permission ceiling: the
network is `shared=network;` there. The app cannot reach that file. The folder's `pid` file must name
a process of the same scope. (All seen on our image, x86_64, 2026-12-23.) A browser may run a second
instance of itself for its own sandboxed parts, with a scope of its own and no proxy: the player's
proxy is in the first, which passes all of the above (seen with Chromium, the same day). An app's id is never taken
from what the player says of itself: one browser gives another name there.

| The player | May name |
| --- | --- |
| Positively a sandboxed app: its group is such a scope, and its running instance is found | `data:`; a file in its own folders; `https:` if that instance has the network |
| Anything else | `data:` |

"Anything else" holds a player with no sandbox (one of ours included), one started in a terminal, a
group or an instance that cannot be read or matched, and any error on the way. An error never
gives more. The process is asked last whether it lives, by waiting on its descriptor for no time:
one that has exited and is not yet collected still accepts a signal, so a signal is not the
question.

This grants nothing by an app's name (D183). A program outside a sandbox could put itself in a
group of that form, or write that file, and would gain what it has already: the person's files and
network. It is given less here only because nothing says what it is. Our own apps send `data:`.

## Which addresses

At most 4 KB of text, but for `data:`. Whatever is not listed is "no picture": other schemes,
`http:`, a host in a `file:` address.

### `file:`

The folders of a sandboxed app: its `data`, `cache` and `tmp` in `~/apps/<app id>`, and
`$XDG_RUNTIME_DIR/app/<app id>`. Its own `/tmp` is that `tmp` folder too (T2546,
[D474](../../../decisions/D474-temporary-files-in-one-folder-for-ten-days.md)), shared by the app's
running instances; it stays after they end. The path the player names, as it sees it, is turned into
one of these; the app id is a single name in it, never `.` or `..`. Two browsers were seen to write a
page's picture to a file of their own and name that, so a page does not choose the path: one in its
`/tmp`, one in its `data` (T680). `cache` and `tmp`, which the app's `TMPDIR` names (T756), are as
much its own, and other players may write there.

1. **To the folder.** Every step from a root the app cannot write (`$HOME`, `$XDG_RUNTIME_DIR`) is
   taken with no link followed (`RESOLVE_NO_SYMLINKS`, `RESOLVE_NO_MAGICLINKS`), and each must be a
   directory of the account. So is the folder started from, except that `$HOME` may be root's, as on the
   system's image, where nobody but root can then change what is in its place. An app that can
   write its own `~/apps/<app id>` could otherwise put a link in the place of `data` that means
   nothing inside its sandbox and names a person's folder outside.
2. **Beneath it**, with `RESOLVE_BENEATH`, no link, and no other mount (`RESOLVE_NO_XDEV`), to a
   descriptor that opens nothing (`O_PATH`).
3. **What it is** is read from that descriptor: a regular file of the account. Only then is that
   same object opened to be read, without blocking. A pipe or a device is never opened.
4. It is copied by reading it, never mapped, so one cut short in the middle is only a shorter copy.

### `https:`

Only for a sandboxed app whose instance has the network. This is settled before any name is looked
up, since a lookup alone can carry data out.

- **The address** is parsed once. Refused: any port but 443, a user name, a numeric host in any
  form but the plain one, a zone, a name of one label, and names under `.local`, `.localhost`,
  `.home.arpa` and `.internal`.
- **One lookup**, by the parent, asked of the system's resolver service by its own interface: DNS
  only (the service also answers names of the local network), with no search domain. Not the C
  library's lookup: on our image it asks the same service, but parses DNS answers in the asking
  process when the service is down. Then there is no picture here.
- **An address is judged by what is allowed**, in binary form:
  - IPv4: unicast, less every block of the IANA special-purpose registry (`0.0.0.0/8`, private,
    loopback, link-local, `100.64.0.0/10`, benchmarking, documentation and the rest);
  - IPv6: `2000::/3`, less `2001::/23`, `2001:db8::/32`, `2002::/16` and `3fff::/20`. So no form that
    carries an IPv4 address passes.
- **The kernel's route to it must be the default one, through a gateway.** That refuses this
  machine's own addresses, a device on a network the machine is directly on (which can have a public
  IPv6 address), and a network a VPN adds by a route of its own. What it does not refuse is under
  "Known limits". Only the kernel's answer to the question asked is read.
- The parent connects to an address it judged, and hands the connection over.

**Known limits.**

- **A picture beside the song shows a gradient.** A player of the person's own files may name a cover
  in the person's folders (one was seen to). See "A second step".
- **A media server at home shows gradients.** A player with the network could ask such a server
  itself. But a web page could name a local address through a browser that passes addresses on, and
  we would make the request the page cannot. So local addresses need a reason to trust the player,
  not a switch, and wait for a later version. The same holds for `http:`.
- With a VPN that takes all traffic, a private service with a public address behind it cannot be
  told from the web.
- **Some things at home are reached by the default way out, and are followed:** a device on another
  subnet of the home's IPv6 range, the router's own public address, a translation the router does
  under a prefix of the home's range, and whatever a firewall mark or a rule by port or by group
  sends elsewhere (the question to the kernel carries none of these). What gets there is a TCP
  connection and a TLS greeting, which carries the name asked for. No request follows unless the
  device shows a certificate, from a public authority, for that very name or number; then it is one
  `GET`, with no cookie and no login, and the answer is at most a picture on this screen, which
  whoever chose the address does not see. A player with the network, the only kind followed, can
  make the same request itself. Accepted, with no further rule.
- On a network with IPv6 only, a server with IPv4 only is reached by a translated address, which is
  refused: gradient.

### `data:`

Base64 only, 1 MB at most once decoded, judged from the text's length before any of it is decoded.

## The bytes

A file, an answer and a `data:` picture all end in a memory file that the parent fills, 10 MB at
most, counted as they come: a length announced is used only to refuse early. It is sealed, and the
decoder gets that and nothing else.

The picture's sides may be 4,096 at most, read from its header by the decoding helper before it
decodes. The answer is always 128 by 128 pixels, RGBA, filled and cropped at the center by the
decoding helper, and its length is checked: 64 KB. That is enough for the panel's 40 points at three
pixels a point.

## When a picture is asked for

The player helper asks when the bar watches the picture (a new source, `player.artwork`, beside
`player.current`). Other apps watch the player and not its picture, so the package tells the helper
which are watched (`{"watch":["player.artwork"]}`), and until then it asks for none. The song has a
number in both sources, so that a picture is never shown with another song. And:

- **A new track, or a new address for the same track.** The same track at the same address is not
  asked again.
- **One at a time.** A newer request cancels the one running; one waits at most, the latest.
- **For each player:** three starts at once, then one a second; ten for one track; and 20 places,
  which come back one every three seconds. So no player alone keeps another's picture waiting, and
  whoever skips through a long list has the last song's picture within three seconds of stopping.
- **For all players together:** 30 places, which come back one every two seconds, canceled starts and
  second tries counted: 30 a minute in the long run, 60 in the first at most. A player that takes a
  new name on the bus each time spends these. Nothing has to be reset, and it is the latest request
  that has the next place.
- **What is right stays.** While the track is the same, its picture stays until another has come,
  and an address that gives nothing takes nothing away.
- **An answer is for the player and the track it was asked for.** If either has changed, or the bus
  was lost, it is dropped. If the player said another song to the program, there is none, it counts
  in the limits, and the player's word of its change is the next request. With no such word in a
  second, the player is read again and asked once more, and what it says then is shown: some go on
  with no signal. The next mismatch is final, until the player itself
  says another song.
- **A picture that comes late:** a browser was seen to name it up to 2 seconds after the song
  starts, so a new address for the same track is the usual case, not a rare one. A file that is not
  there yet is asked for again after 1 second and after 3, while the track is the same.

### Kept

The last 8 pictures, in the helper's memory, as the text they are sent in: 0.7 MB. Nothing is written to a disk, so
nothing has to be protected or emptied, and it goes when the bar does.

## What is seen

- No address, or any failure: the song's gradient. No error is ever shown.
- A new song: what is shown stays 300 ms at most. If the new picture is there by then, it turns
  over once, straight to it. If not, it turns to the gradient, and turns once more when the picture
  comes. Without this, each song would turn it twice. Another player's picture is never held: it
  turns at once. With motion reduced it fades instead of turning.

The time and the movement are the owner's to judge (T2222).

## Checks

A stand-in player and a local server, on both architectures. Each line is one that must give no
picture, or no more than is said:

- **The player:** a sandboxed app with the network and without; one that names an address and exits
  at once, uncollected; a sub-sandbox; one of ours; a program in a terminal; a process that cannot
  be read. Without the network, not even a lookup: the resolver is watched.
- **The folder:** `~/apps/<app id>/data` replaced by a link to a folder of the person's, on its own,
  and each step above and below it the same way.
- **The file:** a link, a pipe, a device, a folder, another mount, a path that climbs out, a file
  that grows or is cut short while it is read.
- **The address:** the rule is a function tested alone, over every registry block and its edges; a
  name that changes its address between two lookups; a route that is not the default one.
- **The server:** slow, endless, more than it announced.
- **A probe in the web client's place:** no file, socket, program, process or signal; and with
  Landlock said to be older than its tenth version, no picture.
- **The picture:** a header that lies, 4,097 pixels, one that holds the decoder past its time; the
  decoder's sandbox refused. Nothing of the unit left after its end.
- **The limits:** an address that changes every 100 ms for a minute, its starts counted; a thousand
  connections at once, and artwork working a minute later; the log read for any address.
- No process of it at rest.

The local server is reached in tests by replacing the address rule in a test build, never by a
setting the shipped program reads.

The first step's are in `desktop/system/tests/artwork.py`, over a stand-in decoder and control groups
written by hand. They do not show:

- a real sandboxed player's scope, facts and folders, the base's own decoder with its limits, or
  the unit's: these are for the image, the thousand connections among them;
- a file on another mount, or one that grows or is cut short while it is read: by reading only;
- the address changed for a whole minute (14 seconds of it are run).

## The order of building

1. `data:`, and `file:` from a sandboxed app's own folders: what the players read so far need.
2. `https:`, with the web client: one player is known to need it.

The program, its limits and who the player is come whole in the first. Each step is read by both
outside readers as code before it lands.

## The web part, as built

The second step is `desktop/system/artwork/src/web/`. Where it differs from the text above, or says
more:

- **No trace of a crash.** The parent and the web client are each not dumpable, so neither leaves a
  core or a crash entry, whatever the unit says and wherever the kernel sends cores.
- **The decoder is given its three descriptors and no more.** The service manager passes the
  caller's connection a second time, as descriptor 3; it is marked closed before anything else.
- **Each step has what is left of the 5 seconds:** the lookup 2 seconds at most, each address its
  share of the rest less 1.5 seconds (1.5 at most), the exchange 4 at most and half a second less
  than what is left. The decoder has its own limit, and the run's end above it.
- **Who may ask needs no proof:** no app in a sandbox can see the socket, or the folder of
  Flatpak's facts of an instance. The image's Flatpak gives an app no part of the runtime folder but
  three named sockets of ours, whatever a manifest, a grant file or the permission ceiling says
  (patch 0003, `ceiling_run_names`; [flatpak-ceiling.md](../../../os/docs/flatpak-ceiling.md)).
- **The scope's number is the instance's** (Flatpak 1.18.6, `common/flatpak-run.c`, line 1014:
  `app-flatpak-%s-%s.scope` of the app's id and `instance_id`), the name of its folder of facts.
- **Seen by others, and left so:** during a fetch the list of connections shows the server's
  address, and the system's resolver keeps the name as long as it says.
- **The web client is the same file, started fresh** (`/proc/self/exe web`), not a second program to
  install. Nothing of the parent's memory, environment or descriptors reaches it.
- **libcurl is loaded by name** when the client starts, before it closes itself in. Nothing is
  needed to build; the image must have `libcurl.so.4` and the system's certificates.
- **Only an answer of 200** with a body gives a picture: no redirect, no part of a file.
- **At most 3 judged addresses** are tried, 1.5 seconds each, and the exchange has 4 seconds; the
  run's 5 are above both.
- **The request says no more than it must:** the path, the host and `Accept`. No user agent.
- **The lookup's flags** are DNS only, no search domain, nothing synthesized, nothing from the local
  zone and no local trust anchor.
- **A route through several gateways at once** (multipath) is refused, as is a default route with no
  gateway (a point-to-point link, a VPN by WireGuard's way): gradient.
- **The filter's list** is in `web/confine.rs`. It allows a descriptor's flags to be read and set,
  and no other `fcntl`; memory is never executable.
- **One thing is answered and ends nothing:** asking whether a file is there (`access`) gets "not
  there". A TLS library may look for a system's settings at the handshake; on the checks' system it
  does, and ending the client for it gave no picture at all. Nothing is learned by the answer.
- **Read before the doors shut,** so that nothing is opened later: the certificates, and the time
  zone (the client's times are UTC). The client names its TLS 1.2 ciphers itself (forward secret,
  AES-GCM or ChaCha20). curl makes one descriptor of its own to wake itself.
- **One thread, and the filter on all of them.** With a second thread there is no client. The
  Landlock rights are those of the kernel's header up to its twelfth version (v7.4, the image's):
  files to `RESOLVE_UNIX`, TCP and UDP, abstract sockets and signals, and the use of namespaces and
  capabilities.
- **The socket's options:** the library may set `TCP_NODELAY`, the one it was seen to set on both
  processors, and read none; any other call of the two is answered "not permitted".
- **The client ends at once** (`_exit`), so that nothing a library leaves for the end is run under
  the filter.

**Not shown by the checks,** and for the image's test: the Landlock that the shipped client asks
for (the tenth version; a hosted runner's kernel is older, so the checks ask for the runner's own),
with the rights of the ninth to the twelfth version; the resolver service's answer; the
certificates' path; the image's libcurl under the filter; a picture from a real server; and that the
journal has no line of a run's start, stop or crash, and no core is kept (the unit's `LimitCORE=0`,
`StandardError=null`, `LogLevelMax=warning`).

## Later: a cover beside the song

A player's instance may have been given folders of the person's to read, listed in the same file
as its network (`filesystems=`). Opening a picture there gives the app nothing it cannot read
already, so it can be done, under the same walk, for a narrow form of it:

- only an entry that names one folder (`xdg-music`, `~/Music`), its own path or a standard folder's;
- not `home` or `host`: the sandbox leaves places out of those (other apps' data among them), and
  to follow that list here would be a second copy of its rules, wrong the day they change;
- an entry that takes a folder away (`!`) wins over any that gives it;
- no link on the way, as everywhere here, so a music folder that is itself a link shows gradients.

It is worth it only if real players come with such an entry. To read on the image first: what the
usual ones have after the permission ceiling.

## Not taken from the readers

- **`data:` and gradients alone in the first version.** The owner asked for the real artwork.
- **A web client of our own instead of libcurl.** More to get wrong than it removes.
- **No `file:` from a browser,** against a page that names a picture in the browser's own folders.
  Both browsers read on our image name a file they wrote themselves: refusing it would take the
  picture from every page that plays.

## Open

- **Real players are not seen at all today** (T680, the owner's to rule): several browsers and
  players take a name on the bus that the image's rules refuse a sandboxed app. The readings here
  were made with it allowed.
- No player read so far gives a web address; one that is known to needs an account, and was not
  tried. The first version follows no redirect unless that one needs it; if so, each is a new
  request held to every rule here, the lookup's included.
- Not covered: a picture handed over through the document portal; a file named by a player of the
  image's own, which runs as `app-<id>.service` and not in a sandbox. Such a player sends its
  picture inside the message, or its folder is added here: `~/apps/<id>/tmp` since T756.
