# rouge-secrets: a secret of its own for each sandboxed app

The backend of the desktop portal's `Secret` interface (`org.freedesktop.impl.portal.Secret`). A Flatpak app asks the portal for a secret; it gets 64 bytes that are its own, the same every time, and locks what it saves in its folder with them. libsecret does this by itself inside a sandbox, so such an app needs nothing from us.

It is one program that runs as the signed-in person (`rouge-secrets.service`, a user unit). It and the portal's front end (`xdg-desktop-portal.service`) start with the session, the service first; a call through the session bus starts it too. Which backends the front end asks is in `rouge-portals.conf` (`os/files/services/portal/`).

## The secret

`~/apps/<app id>/secret`: 64 random bytes, mode 0600, made at the first request and never changed.

- It is beside the app's data, so deleting the app with its data deletes it, a restored snapshot of the folder brings it back, and a renamed app keeps it.
- The app does not see the file: Flatpak gives it the folders under `~/apps/<app id>/`, not that folder itself.
- It is written without a name, synced, and only then given its name. A crash or a full disk leaves no part of one. The syncs run on the program's one thread, so they hold the other requests too.
- A file that is not exactly 64 bytes is refused and left as it is. A new one would make what the app saved unreadable.

It protects what an app saved from other apps and, with the person's folder encrypted, from whoever has the disk. It protects nothing from the person's own unsandboxed programs, which can read it ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)).

## Threat list (os/docs/service.md)

- **Who can reach it.** The bus name `org.freedesktop.impl.portal.desktop.rouge-secrets`, on the person's session bus. A sandboxed app cannot call it: its bus is filtered. The person's own programs can, and only the holder of `org.freedesktop.portal.Desktop` is answered. A person's program could take that name while the front end is not running; it could read the files anyway.
- **What it can do that its caller cannot.** Nothing for another account. A sandboxed app gets, through the front end, the bytes of its own file, which it cannot open itself.
- **What it reads that the caller controls.** The app id the front end gives: it must be a D-Bus name, is compared whole, and `~/apps/<id>/` must already be a real folder of this account; no link is followed. The descriptor: only a pipe or a Unix stream socket, written without waiting, so a reader that does not read holds nothing up, and the flags of the app's own open file are left as they are. A pipe or socket that is nearly full can take a part of the bytes, and the answer is then a failure. The other arguments are not used.
- **When it cannot tell** who calls, which app, or whether the secret is whole: nothing is written, the portal answers that it failed, and the journal says the app's id and the reason, never a byte of a secret. After ten refusals, one in a hundred is logged.

If the service cannot start when the front end starts, the portal is missing until the front end is started again. The front end offers the portal a moment after it has taken its bus name. So if it ends in the middle of a session, a call in the first milliseconds after its new start fails once.

If the whole `apps` folder is put back while the person is signed in, the service sees the new one after its restart, and nobody restarts it today.

The service sees only `~/apps` of the person's folder, has no network, leaves no core dump and nothing in swap. It holds 1.3 MB of its own memory at rest.

## Tests

`cargo test`: the file and the descriptor. On the image, `F23` of `os/tests/accounts.py`.

```sh
os/tools/service-check sources
```
