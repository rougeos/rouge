# The network of a person's apps and containers

Task T2143, decisions D454 and D455. `rouge-person-net` gives each signed-in
person a network of their own, in which their apps and their containers run
and reach each other on `localhost`, and from which nothing of this computer
outside it can be reached.

| Part | What it is |
| --- | --- |
| `hold` (`rouge-person-net.service` and `.socket`, the person's) | Makes the network, keeps it and gives it to who asks; answers names inside on `127.0.0.53` by passing each question to the computer's resolver. |
| `helper` (`rouge-apps-net@UID.service`, the system's, as the person) | Runs `pasta`, which joins the network to the computer's. |
| `enter` | Flatpak's launcher (`/usr/share/flatpak/network-launcher`, patch 0017): puts a sandbox into the network before it is built. |
| `relay` (`rouge-apps-relay@UID.service`, the system's, as the person) | Asks the home network for an app which devices are there, and brings the answers in (task T2333). |
| `podman` | Runs Podman's service inside (`podman.service.d`). |
| `reached` (`rouge-person-reached.service` and `.path`, the person's) | Lets another device at home reach a server inside an app that the person has said yes for (task T2334). |

## The namespaces

The holder makes two user namespaces. **H** is mapped as rootless Podman maps:
the person is 0 and their subordinate IDs follow. H owns the network and a
mount namespace, so Podman takes it for its own namespace and makes none. **M**
is inside H, and the person has their own number there again. An app is started
through H and the network into M: it has no right over a network that H owns.

No process is needed to keep them. The holder has them open, sends the open
files over its socket (`/run/user/UID/rouge-person-net/socket`), and leaves
the four of them, and nothing else, with the person's service manager (its file
descriptor store). A holder that ends and comes back takes them up again: the
same network, so running apps and containers keep theirs. Whoever receives them
checks that each is of its kind, that they are this person's and that they
belong together. The sockets that names are asked on are made new at each start
of the holder, in the network that was kept. The file `network` beside the socket
has the network's number: what stays in the network, an environment's engine
(`os/services/environments`), ends when it is another one.

No process of Podman's holds any of this: `podman system migrate` and the end
of Podman's pause process leave the network as it is.

The holder's unit has no call filter (`SystemCallFilter=`), and
`os/tools/service-check` excepts it by name: in a unit of a person's manager a filter takes new rights from all that
the unit starts, and `newuidmap` needs its own to give the person's containers
their numbers.

## The helper

Its unit keeps every socket of it off the loopback interface, which is the way
to every address of this computer. At each start the program tries it: only "not
permitted" will do, and anything else is no network.

Nothing that an app sends to many leaves its network, not to this computer and
not to the home's devices. The program makes the interface that `pasta` takes,
with a filter: `pasta` is handed only what is sent to its own hardware address,
which multicast is not. The unit refuses multicast and `255.255.255.255` on the
line besides, and that too is tried at each start. Both are needed. A broadcast
is handed to `pasta`, which never asks the kernel to send one; G35 looks that it
stays so, here and at the other end of the line.

That interface stays while `pasta` is away, and no app can take it: its group is
the computer's root. While `pasta` opens the network, for a moment, a process of
ours is inside it.

The limits of this unit are against apps, not against the person: it runs as
them, so a program of theirs outside every sandbox may do to it what the kernel
lets one program of an account do to another.

A packet inside may have 65520 bytes, the most that `pasta` takes. It hands on
what is in a packet, not the packet, so the size inside says nothing about the
line outside. Over a line of 1 Gbit/s this fills it both ways, as without the
helper; with 1500 an upload got less than half of it (measured on arm64). And
with 1500 a datagram over 1472 bytes never arrived: the kernel inside splits
it, and `pasta` drops the pieces.

It starts beside the person's service manager and ends with it. It has limits
of its own (memory, tasks, open files), as it runs outside the person's slice.

## The relay

An app that looks for a player, a TV or a printer asks everything on the home
network at once, and that question does not leave its own network. The relay asks
instead. It knows three ways: mDNS (names under `.local`), SSDP and
WS-Discovery.

- **Out goes only a question of ours.** Of the app's, what it looks for and the
  number by which it knows the answer are read, checked and written into a new
  one; for WS-Discovery only the number, as we ask for any device. An app cannot
  announce anything.
- **An answer goes in as it came**, to the port that asked, for 6 seconds. What
  devices say to all goes to all inside. Inside, it has the device's address and
  the port of its kind (5353, 1900 or 3702), not the device's port. An mDNS answer
  is taken only from port 5353.
- **It asks on a cable or Wi-Fi only**, not on a VPN or a bridge. An answer has to
  come in there, from an address of that network, and not from this computer.
- **A network that goes** ends the questions that are open on it. What was asked
  on one is not asked on the next.
- **There are limits**, for all apps of the person together; relay.rs has them and
  where each number is from. The journal has how many were dropped, and nothing
  of who asked what.

It runs as the person and has no right over anything. Its sockets inside, which
may send under a device's address, are opened by a child that ends at once.
It asks only for the addresses that apps have inside. It reads them when it
starts, and again when a question comes from another one, at most once a second.

It starts with the helper and ends with it, as the interface inside is made anew
at each start of the helper; the helper's unit is ready only once `pasta` has that
interface. A relay that ends by itself is started again and the helper stays. Its
unit cannot keep it off the loopback interface, as the helper's does: an answer to
an app goes through the one inside. It keeps it off `127.0.0.1` and `::1`.

What it does not do:

- A device that gives only an `fe80::` address is found and cannot be reached:
  that address means nothing inside.
- A computer with two cards in the same network hears our question by the other
  one, and so may a program on it that listens there.
- An app that takes one of the three ports for itself alone does not get it: the
  relay listens there. Those that share it, as they have to beside any other
  program that searches, do.
- A firewall, which this system does not have, would have to let the answers in:
  the kernel does not take one for the reply to a question that was sent to all.
- A network that gives each computer a single IPv6 address (DHCPv6 without a
  prefix) does not say who else is in it: an answer over IPv6 from such an
  address is dropped. The same device is found over IPv4.

## Addresses

- IPv4 inside is `192.0.0.2/29`, from the block for use inside one computer
  (RFC 7335), which no home network and no VPN uses.
- IPv6 inside is a private address, and there always is one, also when the
  computer has no IPv6. A program therefore takes IPv4 where a name has both,
  and IPv6 where it has only that.
- The names inside and outside are the same.

## Reached from home

Another device reaches a server inside an app only after the person has said yes
for that app (D454): the word `reached` in
[rouge-answers](../services/answers/README.md), no by default.

- **Which apps.** Only TCP, from port 1024 up, and only a port where every
  listener that such a connection may come to is an app's with a yes, IPv4 and
  IPv6 each judged on its own. An app is its scope; the kernel says which a
  socket belongs to. Who listens is asked again before a connection is made, and
  who took it is judged before a byte of it is passed.
- **From where.** A cable or Wi-Fi, as for the relay, from an address of that
  network, to the computer's own address there. Not a VPN, not this computer,
  not beyond a router, not an address that the person's network has.
- **What the app sees.** The other device's own address. The connection inside is
  made from it, with a mark that the app's end takes over; one routing rule sends
  what carries the mark back. The rule and the three settings that go with it
  are the same whatever apps do, and stay as long as the network.
- **Turning it off** ends what is open and what is being made, with a reset. So
  does the loss of the home network or of the address that a device came to.
- **Limits.** 8 ports an app and 32 in all, the lowest first. 128 connections for
  all apps of the person, 32 for one device (an IPv6 /64 is one). A device that
  says nothing for two minutes is given up. An app that is slow to take a
  connection holds up no other; after 3 seconds the device's is closed.
- **Nothing runs** while no app has a yes. With one, the service sleeps until
  such an app runs, and then looks once a second.
- **Not reached:** a device that uses an `fe80::` address; a second person's app
  on a port that another person's already has; a server that waits for data
  before it takes a connection (`TCP_DEFER_ACCEPT`), or that writes and closes at
  once: who took the connection can then no longer be told, so it is refused.
- **A port is the computer's too.** While it is offered, a program of the
  computer's gets it on the loopback and on other addresses, but cannot take it
  on all addresses at once.

## Containers

- An app reaches what a container publishes on `localhost`.
- A container has a `localhost` of its own. It reaches an app of the person's at
  `169.254.1.3`, or by the name `host.containers.internal` when the app listens
  on every address.

## When something is missing

- **No holder, or one that does not answer:** after 5 seconds an app starts with
  a network of its own with nothing in it, and the journal says why. A call to
  Podman waits: its service gives up after 30 seconds, and the manager starts it
  again while the call is still there, until the holder answers.
- **The helper down:** no network for those seconds; then new connections work
  again in the same running app.
- **The holder ends:** what runs keeps its network. For the second until it is
  back, a name fails at once and the program asks again.
- **The holder is stopped by hand** (`systemctl --user stop`): its network is let
  go. The next start makes a new one; what still runs in the old one has none.
- **No subordinate IDs**, or the tools that give them refuse: the network is
  there, and the journal says so. A container that needs more than one ID may
  fail.

## Not covered

- `flatpak enter` and `flatpak build` do not go through the launcher.
- Multicast and broadcast, but for the three ways that the relay knows. What an app
  is given by name or address it reaches.
- A datagram that is larger than the computer's own line takes (1500 bytes on
  most, less on some VPNs) is split there, also when the program marks it as not
  to be split; a program outside gets an error at once. It arrives where the
  pieces do, and is lost where a network on the way drops them. `pasta` passes no
  word back about the size that fits, so a program that looks for it finds none.
- An upload over 1 Gbit/s swings: from 64 to 923 MiB/s with the largest packet,
  while the processor is idle (measured on arm64, over no real line). The cause
  is not known. A line of 1 Gbit/s is filled.
- What answers on an address that is not this computer's own is reached, also
  when a program here is behind it: a VPN's name server, say.
- A UDP stream that runs while the computer's address changes (a call) goes on
  from the old address and gets nothing back until the program opens a new one.
- `podman` typed outside any environment (a development image only, D413)
  makes a namespace of its own, on the computer's network.
