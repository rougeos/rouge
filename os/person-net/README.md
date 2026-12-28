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
| `podman` | Runs Podman's service inside (`podman.service.d`). |

## The namespaces

The holder makes two user namespaces. **H** is mapped as rootless Podman maps:
the person is 0 and their subordinate IDs follow. H owns the network and a
mount namespace, so Podman takes it for its own namespace and makes none. **M**
is inside H, and the person has their own number there again. An app is started
through H and the network into M: it has no right over a network that H owns.

No process lives in them. The holder keeps them open, sends the open files over
its socket (`/run/user/UID/rouge-person-net/socket`), and leaves them with the
person's service manager (its file descriptor store). A holder that ends and
comes back takes them up again: the same network, so running apps and
containers keep theirs. Whoever receives them checks that they are this
person's and belong together.

No process of Podman's holds any of this: `podman system migrate` and the end
of Podman's pause process leave the network as it is.

## The helper

Its unit keeps every socket of it off the loopback interface, which is the way
to every address of this computer. At each start the program sends itself a
datagram that way: only "not permitted" will do, and anything else is no
network. The unit also keeps multicast and broadcast from leaving, which would
come back to this computer's listeners.

A packet inside may have 65520 bytes, the most that `pasta` takes. It hands on
what is in a packet, not the packet, so the size inside says nothing about the
line outside. Over a line of 1 Gbit/s this fills it both ways, as without the
helper; with 1500 an upload got less than half of it (measured on arm64). And
with 1500 a datagram over 1472 bytes never arrived: the kernel inside splits
it, and `pasta` drops the pieces.

It starts beside the person's service manager and ends with it. It has limits
of its own (memory, tasks, open files), as it runs outside the person's slice.

## Addresses

- IPv4 inside is `192.0.0.2/29`, from the block for use inside one computer
  (RFC 7335), which no home network and no VPN uses.
- IPv6 inside is a private address, and there always is one, also when the
  computer has no IPv6. A program therefore takes IPv4 where a name has both,
  and IPv6 where it has only that.
- The names inside and outside are the same.

## Containers

- An app reaches what a container publishes on `localhost`.
- A container has a `localhost` of its own. It reaches an app of the person's at
  `169.254.1.3`, or by the name `host.containers.internal` when the app listens
  on every address.

## When something is missing

- **No holder:** after 5 seconds an app starts with a network of its own with
  nothing in it, and the journal says why. A call to Podman waits: its service
  gives up after 30 seconds, and the manager starts it again while the call is
  still there, until the holder answers.
- **The helper down:** no network for those seconds; then new connections work
  again in the same running app.
- **The holder ends:** nothing changes for what runs. It is started again, and
  takes up the same network.
- **No subordinate IDs**, or the tools that give them refuse: the network is
  there, containers are not, and the journal says so.

## Not covered

- `flatpak enter` and `flatpak build` do not go through the launcher.
- Multicast and broadcast: an app cannot search the home network (casting,
  finding a printer or a player by itself). What it is given by name or address
  it reaches.
- A datagram that a program marks as not to be split is split on the line all
  the same when it is over 1500 bytes, where a program outside gets an error at
  once. It arrives where the pieces do, and is lost where they are dropped.
- Where a line further on takes less than 1500 bytes, a datagram that is larger
  than it takes is lost, as `pasta` drops pieces.
- A UDP stream that runs while the computer's address changes (a call) goes on
  from the old address and gets nothing back until the program opens a new one.
- `podman` typed outside any environment (a development image only, D413)
  makes a namespace of its own, on the computer's network.
