# The screen reader

Orca reads the screen aloud (task T2423, D478). It is a program of the person's session, outside every app's sandbox, started by the user unit `rouge-screen-reader.service`, and on the installer's stick by a system unit of the same name. The desktop's keys start it (T2603). TEST/dev image only for now (`os/files/product-absent`).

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

## Sound and voice before anyone is signed in

At the sign-in screen (`rouge-greeter`) and in first setup (`rouge-setup`) nothing of sound runs. The compositor asks for it in its own user manager, and takes it back (task T2650):

```
systemctl --user start rouge-voice.target    # returns once the sockets listen; then %t/speech-dispatcher/speechd.sock
systemctl --user stop rouge-voice.target     # ends the sound server, the session manager and the voice
```

The target is for those two users only. A person's session has its sound already, and a stop of the target there would end it.

- **The bar.** The sound server's sockets and services, `wireplumber.service` and the voice's units start for those two users only while the target is up (`50-rouge-voice.conf`); `filter-chain` and `mpris-proxy` never do. A user is one of the two when the image has a file of its name in `/usr/share/rouge/voice/screen-users/`.
- **Outputs only.** For those two users WirePlumber also reads `/usr/share/rouge/voice/wireplumber`: no recording side of a sound card, no camera, no Bluetooth, nothing remembered from one start to the next.
- **Level.** Every output starts at 60 % and not muted: `device.routes.default-sink-volume` in `os/files/session/voice/90-rouge-voice.conf` (the cube of the figure that the controls show).
- **The compositor's end.** The units of both screens stop the target when their compositor ends, however it ends. A user's manager that does not answer holds the screen back 2 s at most (3 s if the call itself will not end); the stop is then made by `rouge-voice-over@.service`, which waits for the manager, so the voice ends once it answers again. A compositor that asks for the voice in the very moment the manager comes back could have it ended by that late stop, and asks again.
- The sockets listen as soon as the target has started. The voice's first answer takes longer, as its server starts then: 0.7 to 0.8 s on a 4-processor x86_64 virtual machine, 1.6 to 1.9 s with every processor busy (G50 prints both). Not measured on arm64.
- Stopping the target returns before its members have ended. A start that comes meanwhile wins.
- The level is an image setting that nobody at the screen changes for good. It is for hearing the reader, and has not been listened to on real hardware.

### On the installer's stick

The stick has no user manager for `rouge-setup`, so the same programs run there as system units of that user (`os/files/test-install/installer/rouge-voice*`, only with `rouge.installer=1`, TEST stick as the stick itself). Nothing is started or stopped by anyone:

```
connect to /run/rouge-voice/speech-dispatcher/speechd.sock    # starts the sound server, the session manager and the voice
close it                                                       # 5 s after the last client, all of it ends
```

- **One socket listens**, systemd's (`rouge-voice.socket`, wanted by `rouge-stick.target`). The folders are root's (0755), the sockets `rouge-setup`'s own (0600). The services have an empty HOME of root's. Everything else is up only while the voice is (`StopWhenUnneeded=`).
- **One limit for all four** (`rouge-voice.slice`: 192 MiB of memory, no swap, 128 tasks).
- **A program that ends takes the voice with it** (`BindsTo=`): the sound server, its Pulse half or the session manager. The next connection starts all of them again.
- **No right is given.** `rouge-setup` may start and stop no unit, and no polkit runs on the stick. A polkit rule for this one target would have needed `polkitd` on the stick, and every action it grants by default to a session with it.
- The same outputs-only settings and level as above. The screen's unit names the socket in `ROUGE_VOICE_SOCKET`. The volume is set with `wpctl` and `PIPEWIRE_RUNTIME_DIR=/run/rouge-voice`: the screen's own runtime folder has no sound server.
- A compositor that dies closes its connection, and that ends the voice.
- Image test I9 runs the stick on a computer with 1 GiB of memory, with sound (`os/tests/stick-voice-guest.py`), and tries the reader there.

## The reader in first setup

Setup is forms with lists and fields and nobody's data, so the reader itself runs there (T2603, T2711). The compositor, in `rouge-setup`'s own user manager:

```
systemctl --user start rouge-voice.target rouge-screen-reader.service    # on; returns once the reader is ready
systemctl --user stop rouge-screen-reader.service                        # off; stopping the target ends both
```

It is the same unit as a person's. It is also part of `rouge-voice.target`, so the setup unit's stop of that target, when its compositor ends, ends the reader too. At the sign-in screen the unit refuses to start (`ConditionUser=!rouge-greeter`).

`rouge-setup` has no home to write in. Its user manager is told to keep state and cache folders under `/run/user/855` (`50-rouge-setup-user.conf`), so the reader's settings are in memory and nothing of it reaches the machine area.

## The reader on the installer's stick

The stick has no user manager, so the reader is a system unit of `rouge-setup`, started as the voice is there, by a connection (`os/files/test-install/installer/rouge-reader*`, only with `rouge.installer=1`):

```
connect to /run/rouge-reader/reader.sock    # starts the reader, and the voice with its first words
close it                                    # ends the reader; the voice ends 5 s later
the other end closes                        # the reader is gone
```

Nothing is sent on the connection. One is held at a time; a second is closed at once. Each connection gets a reader started anew.

The stick also has a message bus of its own for the screen's session, `/run/rouge-reader/bus`, started by its first connection, which the compositor makes as it starts. The screen's unit names it in `DBUS_SESSION_BUS_ADDRESS`, and the reader's socket in `ROUGE_READER_SOCKET`. Only its own user may connect, and the one service it can start is the accessibility bus. The compositor serves the reader's keys on it, and the setup's program finds the accessibility bus there.

With no user manager, the compositor knows the reader by the system unit: the system manager's `MainPID` for `rouge-screen-reader.service`. The screen's Wayland socket has a fixed name, `wayland-rouge`, which the reader's unit names.

The reader, the bus and the accessibility bus have one limit (`rouge-reader.slice`: 384 MiB, no swap, 128 tasks) and no network, and the installer's service, which answers `rouge-setup`, is hidden from all of them. No right is given: `rouge-setup` starts and stops no unit.

**Size and memory** (task T2711, 2026-12-30). In the image the reader takes about 21 MB (Orca and dasbus) and the voice about 48 MB, most of it eSpeak NG's voices. On a stick started on a virtual x86_64 machine with 1 GiB (929 MiB usable), the installer's screen up: 624 MiB were available without sound and 544 MiB with the reader and the voice on. An installation with both on ended well, with 417 MiB available at the least (456 with nothing of sound). The reader's first words came 3 to 4 s after the connection there.

No sandboxed app is given the voice: the folder of its socket is not on the short list of names under the runtime folder ([flatpak-ceiling.md](flatpak-ceiling.md)). Image test G47 tries it with an app that asks, G50 tries sound at both screens (`os/tests/screen-voice-guest.py`), and the reader at both (`os/tests/screen-reader-guest.py`): in setup it reads a form of a field, a list and a password's field. A password's field is read by its name and its dots, never a letter. No key is pressed in these tests, so what the reader echoes of typed keys is not shown there.
