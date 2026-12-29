# The screen reader

Orca reads the screen aloud (task T2423, D478). It is a program of the person's session, outside every app's sandbox, started by the user unit `rouge-screen-reader.service` and by nothing else. Nothing starts that unit yet: the desktop's key will (T2603). TEST/dev image only until then (`os/files/product-absent`).

## Parts

| Element | What |
| --- | --- |
| `reader/orca.bst` | Orca 51.2, our patches (`os/patches/orca/`), and the unit (`os/files/reader/`) |
| `reader/dasbus.bst` | dasbus 1.7, the D-Bus library Orca uses |
| `reader/at-spi2-core.bst` | at-spi2-core 2.62.2, laid over freedesktop-sdk's 2.54.0 |

The voice (speech-dispatcher and eSpeak NG) is apart. Orca loads speech-dispatcher's Python module (`speechd`) when it runs; without it the reader starts and says nothing.

## Why a newer accessibility library

On Wayland a reader takes its keys through `org.freedesktop.a11y.KeyboardMonitor`, which the compositor serves. The client of that interface is inside libatspi, from 2.55.90 on. freedesktop-sdk has 2.54.0, so no release of Orca could take a key with it. Orca 51.2 asks for 2.58.6.

Our element depends on freedesktop-sdk's and is staged after it, and may write over its files. Theirs is not patched and nothing built against it is built again. Every program that had the library gets the newer one: GTK 3 and what uses it, the bus launcher and the registry. The desktop's apps do not link it (they speak the bus protocol themselves). One old file of `libatk-1.0` stays beside the new one, unused: the names carry the version.

What a program can notice:

- `org.a11y.Status` `IsEnabled` is true while a program on the accessibility bus listens for events, or once somebody sets it. It no longer follows the GSettings key `toolkit-accessibility`.
- `ScreenReaderEnabled` is gone. The framework's renderer reads `IsEnabled` alone.
- `at-spi-bus-launcher` has no `--a11y` or `--screen-reader` option, and stops with a usage message when given one.

## The unit

It has no network, a read-only system and home, a `/tmp` of its own and no new privileges, as our other user units. Its settings are a key file in its state folder (`~/config/xdg/state/rouge-screen-reader`), since the image has no dconf; its config, data and cache folders point there too. It leaves `DISPLAY` out, because with it Orca changes an X server's keys with a program the image does not have. It runs Python with `-I`.

The first patch takes away three ways in: the remote control over the session bus (`org.gnome.Orca1.Service`), `orca-customizations.py`, and the person's own extensions.

`MemoryDenyWriteExecute=` is set; the reader starts and speaks with it.
