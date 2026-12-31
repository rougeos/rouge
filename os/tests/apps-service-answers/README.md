# What `rouge-apps` answers: examples

Whole answers of the App Store's service (`os/docs/apps-service.md`), for the tests of programs that call it. The TEST image gave them in test F14 (`os/tests/apps-service-guest.py`), about the tests' own apps. F14 also compares the names and types of every field with what the image answers today, so they stay true.

Each file is a list of the messages that one call got, in order: several for `Refresh`, one for the others. Of `Watch` it is the first message, the only one while nothing changes.

| File | The call |
| --- | --- |
| `list` | `List`: three sources, one installed app |
| `list-open` | `List`: an app that is open with its old build after an update |
| `look` | `Look`: an app that is not installed, before its source's catalogue was fetched. Two things are refused now: `home`, which its first start will ask about (`asks`), and the whole session bus, which no answer gives |
| `list-image-not-known`, `look-image-not-known` | `List`, and `Look` for an app the account does not have, while the system's own apps cannot be read |
| `look-too-many` | `Look`: an app that asks for more than the service answers for |
| `look-unknown-app`, `look-source-down`, `look-offline` | `Look`: its errors |
| `look-rules-not-readable`, `access-rules-not-readable` | `Look`, `Access`: this computer's own rules are missing |
| `access`, `access-with-grant` | `Access`: an app as it was installed, and one that was granted all devices |
| `about` | `About`: one of the tests' own apps, which the TEST image confirms, without a name of its own |
| `refresh` | `Refresh`: every step, to the end |
| `install`, `remove`, `cancel` | `Install`, `Remove`, `Cancel`: what they answer at once |
| `install-already-installed` | `Install`: refused at once |
| `watch-installed` | `Watch`: an install that is done |
| `watch-interrupted` | `Watch`: an install that was cut |
| `watch-waits-for` | `Watch`: an install that waits for another source, which may have the runtime |
| `watch-update-all` | `Watch`: an `UpdateAll` that is done, with a row for each app, one of them open; before it a job that was cut, and its repeat |
| `settings`, `set-updates` | `Settings`, `SetUpdates`: updates by themselves are off |

- Replaced by fixed values, because each run has its own: every `commit` and `installation` (the same app keeps the same one), every `job`, the times `asked`, `date` and `installed`, and every `open_mark`, `sources_mark` and `mark` of a source or a catalogue, and the folder's name at the end of a `catalogue.path`. Sizes are those of the recorded run.
- `look` is the service's answer in a trial beside an image, on aarch64 with the TEST image's rules (December 2026); `asks` in the other `look-…` files was added by hand, as the code gives it.
- `access-with-grant` is put together from two recorded pieces: its `access`, and the fields around it from the same call for another app of the same source.
- What an app gets in four more cases is in `os/tests/flatpak-would-get`, compared word for word.
