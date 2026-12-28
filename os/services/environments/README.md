# rouge-environments

A service of each person's session that answers `org.freedesktop.Flatpak`, the name Flatpak's session helper takes on other systems (task T2355, decision [D457](../../../decisions/D457-a-linked-app-opens-in-its-environment-and-shares-it.md)). The helper runs a caller's command on the computer. This service runs no command for anybody, and the image has no helper.

Later tasks give it dev environments: links between apps and environments, and a linked app's commands inside one (T2353, T2356; [spec 37](../../../specs/37-containers.md)). None of that is here yet, and it reads no dev mode.

## What it answers

| Call | Answer |
| --- | --- |
| `org.freedesktop.Flatpak.SessionHelper.RequestSession` | `path`, the monitor folder, and `pkcs11-socket`, the certificate socket, when a server answers on it |
| `org.freedesktop.Flatpak.Development.HostCommand` | `AccessDenied`: "this app is not linked to a dev environment" |
| `...Development.HostCommandSignal` | No such pid |
| `version`, on both | 1 |

`flatpak run` asks for a session at every start of an app (`common/flatpak-run.c`, `add_monitor_path_args`). No sandboxed app can reach the name: the permission ceiling has no line for it. So nothing checks the caller, and every caller gets the same answer. The name is not one that another program may take over.

## The monitor folder

`$XDG_RUNTIME_DIR/rouge-environments-run/monitor` holds copies of `resolv.conf`, `host.conf`, `hosts`, `gai.conf` and `localtime`, where the computer has them, and `timezone`, the zone's name. `flatpak run` shows it to the app as `/run/host/monitor`. The folders of each file, and of everything its links lead through, are watched, and a copy is replaced by a rename. The folder stays over a restart of the service, since running apps hold it.

## The computer's certificates

An app's trust module is replaced by a client of the certificate socket, so that it trusts what the computer trusts, certificates added to it included. Programs that use PKCS#11 see them (GnuTLS, NSS); OpenSSL reads the runtime's own bundle and does not, with this service or with Flatpak's helper.

The socket is a unit of the person's manager (`rouge-environments-certs.socket`), and each connection is a unit of its own that runs `p11-kit remote` over the computer's trust store, read only. So:

- A restart of the service leaves running apps their certificates. With Flatpak's helper, whose server dies with it, a running app would trust no certificate at all.
- A connection that sends nothing is closed after 10 s. One that sends its first byte and then nothing stays, and counts.

**An app given a socket where nobody answers trusts no certificate at all.** So the service opens a connection and waits up to 5 s for the server's first byte before it names the socket. If there is none, the app is started without it and trusts its runtime's own certificates.

### How many connections

`MaxConnections=256`, a first figure: what an ordinary app takes is still to be counted.

systemd closes a connection over the bound as soon as it takes it. An app that starts then gets the runtime's own certificates. An app that was already running and connects then trusts nothing until it is started again. systemd can bound the connections of one source, which on this kind of socket is the user's id, the same for every app of the person, so no app has a bound of its own.

## If the service is down

- It does not start: `flatpak run` binds the computer's files itself. The app starts, with the runtime's certificates and without later changes to those files.
- It hangs as it starts: the app's start waits until `TimeoutStartSec=` ends it.
- It dies while apps run: their copies stay as they are until it is back. Their certificates keep working.

## Tests

- `cargo test` here: the copies and the watch, what counts as an answer on the socket, a silent connection.
- `os/tools/service-check`: it alone may install the bus file of `org.freedesktop.Flatpak`, and every image is checked for who is named there.
- F32, in the image (`os/tests/flatpak-guest.py`, `environments`).
