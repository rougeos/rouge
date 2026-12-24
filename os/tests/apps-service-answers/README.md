# What `rouge-apps` answers: examples

Whole answers of the App Store's service (`os/docs/apps-service.md`), for the tests of programs that call it. The TEST image gave them in test F14 (`os/tests/apps-service-guest.py`), about the tests' own apps. F14 also compares the names and types of every field with what the image answers today, so they stay true.

Each file is a list of the messages that one call got, in order: several for `Refresh`, one for the others.

| File | The call |
| --- | --- |
| `list` | `List`: two sources, one installed app |
| `look` | `Look`: an app that is not installed, before its source's catalogue was fetched |
| `list-image-not-known`, `look-image-not-known` | `List`, and `Look` for an app the account does not have, while the system's own apps cannot be read |
| `look-too-many` | `Look`: an app that asks for more than the service answers for |
| `look-unknown-app`, `look-source-down`, `look-offline` | `Look`: its errors |
| `look-rules-not-readable`, `access-rules-not-readable` | `Look`, `Access`: this computer's own rules are missing |
| `access`, `access-with-grant` | `Access`: an app as it was installed, and one that was granted all devices |
| `refresh` | `Refresh`: every step, to the end |

- Replaced by fixed values, because each run has its own: every `commit` (the same app keeps the same one), and the catalogue's time, `asked`. Sizes are those of the recorded run.
- `access-with-grant` is put together from two recorded pieces: its `access`, and the fields around it from the same call for another app of the same source.
- What an app gets in four more cases is in `os/tests/flatpak-would-get`, compared word for word.
