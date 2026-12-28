# The network of a person's apps and containers

Task T2143, decisions D454 and D455. `rouge-person-net` gives each signed-in
person a network of their own, in which their apps and their containers run
and reach each other on `localhost`, and from which nothing of this computer
outside it can be reached.

| Part | What it is |
| --- | --- |
| `hold` (`rouge-person-net.service`, the person's) | Makes the network and keeps it; answers names inside on `127.0.0.53` by passing each question to the computer's resolver. |
| `helper` (`rouge-apps-net@UID.service`, the system's, as the person) | Runs `pasta`, which joins the network to the computer's. Its unit keeps every socket of it off the loopback interface, which is the way to every address of this computer, and from sending multicast and broadcast, which would come back to this computer's listeners, and the program looks at each start that this holds. |
| `enter` | Flatpak's launcher (`/usr/share/flatpak/network-launcher`, patch 0017): puts a sandbox into the network before it is built. |
| `podman` | Runs Podman's service inside (`podman.service.d`). |

## The namespaces

The holder makes two user namespaces. **H** is mapped as rootless Podman maps:
the person is 0 and their subordinate IDs follow. H owns the network and a
mount namespace, so Podman takes it for its own namespace and makes none. **M**
is inside H, and the person has their own number there again. An app is started
through H and the network into M: it has no right over a network that H owns.

No process of Podman's holds any of this: `podman system migrate` and the end
of Podman's pause process leave the network as it is.

## When something is missing

- **No holder:** after 5 seconds an app starts with a network of its own with
  nothing in it, and the journal says why. Podman's service fails instead, and
  its socket starts it again at the next call.
- **The helper down:** no network for those seconds; then new connections work
  again in the same running app.
- **The holder ends:** running apps stay without a network until they are
  started again.

## Not covered

- `flatpak enter` and `flatpak build` do not go through the launcher.
- Multicast and broadcast: an app cannot search the home network (casting,
  finding a printer or a game by itself).
- `podman` typed outside any environment (a development image only, D413)
  makes a namespace of its own, on the computer's network.
