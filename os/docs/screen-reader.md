# The screen reader

Orca reads the screen aloud (task T2423, D478). It is a program of the person's session, outside every app's sandbox, started by the user unit `rouge-screen-reader.service` and by nothing else. Nothing starts that unit yet: the desktop's key will (T2603). TEST/dev image only until then (`os/files/product-absent`).

## Parts

| Element | What |
| --- | --- |
| `reader/orca.bst` | Orca 51.2, our patches (`os/patches/orca/`), and the unit (`os/files/reader/`) |
| `reader/dasbus.bst` | dasbus 1.7, the D-Bus library Orca uses |
| `reader/at-spi2-core.bst` | at-spi2-core 2.62.2, laid over freedesktop-sdk's 2.54.0 |
| `reader/speech-dispatcher.bst` | speech-dispatcher 0.12.1, the voice's server, its units (`os/files/reader/`) and our one patch |
| `reader/espeak-ng.bst`, `reader/dotconf.bst` | eSpeak NG 1.52.0, which makes the sound, and dotconf 1.4.1 |

Orca depends on the voice: it loads speech-dispatcher's Python module (`speechd`) when it runs, and without it would start and say nothing. The reader's unit wants `speech-dispatcher.socket`, and the first line it speaks starts the server, which runs as the person, in `session.slice`, with no network and no folder of the person's, and reads the image's configuration alone.

Image test G47 checks the voice by itself (`os/tests/voice-guest.py`), G48 the reader speaking through it (`os/tests/reader-guest.py`).

## Why a newer accessibility library

On Wayland a reader takes its keys through `org.freedesktop.a11y.KeyboardMonitor`, which the compositor serves. The client of that interface is inside libatspi, from 2.55.90 on. freedesktop-sdk has 2.54.0, so no release of Orca could take a key with it. Orca 51.2 asks for 2.58.6.

Our element depends on freedesktop-sdk's and is staged after it, and may write over its files. Theirs is not patched and nothing built against it is built again. Every program that had the library gets the newer one: GTK 3 and what uses it, the bus launcher and the registry. The desktop's apps do not link it (they speak the bus protocol themselves). One old file of `libatk-1.0` stays beside the new one, unused: the names carry the version.

What a program can notice:

- `org.a11y.Status` `IsEnabled` is true while a program on the accessibility bus listens for events, or once somebody sets it. It no longer follows the GSettings key `toolkit-accessibility`.
- `ScreenReaderEnabled` is gone. The framework's renderer reads `IsEnabled` alone.
- `at-spi-bus-launcher` has no `--a11y` or `--screen-reader` option, and stops with a usage message when given one.

## The unit

The compositor alone starts it and starts it again (five times in 60 s at most, T2603): the unit has `Restart=no` and no `[Install]`, a stop ends every process of it within a second (`KillMode=control-group`), and a reader that hangs is ended by the unit's watchdog, which the compositor sees. It reads only the unit's `ActiveState` and `MainPID`. The voice's server is started again by its socket.

It has no network, a read-only system and home, a `/tmp` of its own and no new privileges, as our other user units. Its settings are a key file in its state folder (`~/config/xdg/state/rouge-screen-reader`), since the image has no dconf; its config, data and cache folders point there too. It leaves `DISPLAY` out, because with it Orca changes an X server's keys with a program the image does not have. It runs Python with `-I`.

Whatever the manager's environment says, the unit names the voice's socket, the session's bus and the image's data and settings folders, forbids a speech server of its own (`SPEECHD_CMD`) and drops the variables that load code. It has 512 MB at most. The voice logs to the journal, and refuses a client's `SET ... DEBUG ON`. By default modifier and action keys are not echoed (letters are); the person's own setting of Orca's stays.

The first patch takes away three ways in: the remote control over the session bus (`org.gnome.Orca1.Service`), `orca-customizations.py`, and the person's own extensions.

`MemoryDenyWriteExecute=` is set; the reader starts and speaks with it.
