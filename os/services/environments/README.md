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

The socket is a unit of the person's manager (`rouge-environments-certs.socket`). `rouge-environments-certs.service` answers on it: `p11-kit server`, which starts one `p11-kit remote` over the computer's trust store, read only, for each connection. There is no code of ours in it. It is started with the service, and the socket starts it again when asked. Both are started by the first app of a session, not at sign-in: in a virtual machine that start took 17 to 34 ms longer than with Flatpak's helper, once, and a later start of an app about 3 ms longer.

A restart or a crash of either unit leaves running apps their certificates: the processes of open connections stay (`KillMode=process`), and a new connection is answered by the next server. With Flatpak's helper, whose server dies with it, a running app would trust no certificate at all.

**An app given a socket where nobody answers trusts no certificate at all.** So the service opens a connection and waits up to 5 s for the server's first byte before it names the socket, asking again where the connection is closed without one (a server that is starting anew closes those that waited). If there is none, the app is started without it and trusts its runtime's own certificates.

### How many connections

`p11-kit`'s client opens one connection for each process that loads the trust module (`p11-kit/rpc-client.c`, `rpc_unix_connect` from `C_Initialize`, 0.26.6). The unit allows 128 at once (`TasksMax=129`, one of them the server). Each is a process of about 1.7 MB while it is open. A running Chromium and a running LibreOffice each hold one (counted in a virtual machine, both without a window). Past that, an app that starts gets the runtime's own certificates, after the 5 s that the check waits. `systemctl --user restart rouge-environments-certs` starts the server afresh.

## If the service is down

- It does not start: `flatpak run` binds the computer's files itself. The app starts, with the runtime's certificates and without later changes to those files.
- It hangs as it starts: the app's start waits until `TimeoutStartSec=` ends it.
- It dies while apps run: their copies stay as they are until it is back. Their certificates keep working.

## Tests

- `cargo test` here: the copies and the watch, what counts as an answer on the socket.
- `os/tools/service-check`: it alone may install the bus file of `org.freedesktop.Flatpak`, and every image is checked for who is named there.
- F32, in the image (`os/tests/flatpak-guest.py`, `environments`).
