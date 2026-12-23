# What an app would get: examples

The real output of our Flatpak (patch `0006`, `os/docs/flatpak-ceiling.md`) for three apps made for the tests. Test F13 of `os/tests/accounts.py` compares them with what the image prints, so they stay true. Code that reads these answers can be written and tested from the same files.

| Example | What it asks for |
| --- | --- |
| `all` | Only what every app may have, its own names among it: all of it is given. |
| `part` | All devices, among other things: `all` is refused and `dri` (rendering) is given. |
| `none` | The whole session bus, the machine's files and Flatpak's own name: all refused. |

For each:

- `asks`: the permissions in the app's own metadata;
- `at-install.gets`, `at-install.refused`: for an app that is **not installed**, what it would get and what it would not, before the person has answered anything (`flatpak remote-info --show-permissions` and `--show-refused`);
- `installed-with-grant.gets`, `installed-with-grant.refused` (`part` only): for the **installed** app, what it has now, once it has been granted all devices (`flatpak info`, the same two options).

None of them says what the app will ask at its first start.

- The rules are the test's own strict ceiling (`CEIL_STRICT` in `os/tests/flatpak-guest.py`) and the TEST image's overrides, so that a change of the image's list does not change them.
- `filesystems=~/user;` is in every `gets`: the image's override gives it to every app. No example asks for it, so `none` still gets something.
- An empty file is an answer: nothing is refused.
- An app owns its id, its player's name and the names under them without asking. `all` declares two of them, as many apps do: they are in neither `gets` nor `refused`.
- The order of the entries means nothing.
