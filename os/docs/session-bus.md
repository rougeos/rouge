# The session bus's limits

The programs of a signed-in person talk over one bus: `dbus-daemon` 1.16, the
user unit `dbus.service`, started with `/usr/share/rouge/session-bus.conf`
(`os/files/presets/`: freedesktop-sdk's settings, then ours). Task T2443.

An ended bus ends the session, so no limit here ends it. A limit of one
connection refuses or slows that connection alone.

## Limits

"Stock" is the value freedesktop-sdk's bus started with. "Seen" is the most
held on a test image with the desktop and five apps' windows. An app opened added
about five connections: ten apps would be near 100.

| Limit | Ours | Stock | Seen | What it counts, and why this value |
| --- | --- | --- | --- | --- |
| `max_completed_connections` | 8192 | 100000 | 59 | Signed-in connections: 140 times seen |
| `max_connections_per_user` | 8192 | 100000 | 59 | The same, the bus having one user |
| `max_incomplete_connections` | 10000 | 10000 | 0 | Connections not signed in yet: kept |
| `auth_timeout` | 30000 | 240000 | - | ms to sign in; local programs do it at once |
| `max_match_rules_per_connection` | 2048 | 50000 | 18 | Signals asked for; each costs time on every signal. 110 times |
| `max_names_per_connection` | 128 | 50000 | 2 | Names owned, the connection's own among them. 64 times |
| `max_replies_per_connection` | 1024 | 50000 | 5 | Calls waiting for their reply. 200 times |
| `max_pending_service_starts` | 512 | 10000 | - | Services being started at once; dbus's own default |
| `max_message_size` | 16777216 | 1000000000 | 17828 | Bytes in one message: 900 times |
| `max_incoming_bytes` | 67108864 | 1000000000 | 20187 | Bytes read from one and not yet passed on: then it waits. 3000 times |
| `max_outgoing_bytes` | 67108864 | 1000000000 | 14956 | Bytes waiting for one reader: then more are refused. 4000 times |
| `max_incoming_unix_fds` | 256 | 250000000 | 0 | Descriptors from one, not yet passed on. 85 times the most in one message |
| `max_outgoing_unix_fds` | 256 | 250000000 | 3 | Descriptors waiting for one reader. 85 times |
| `max_message_unix_fds` | 16 | 16 | 3 | Descriptors in one message: dbus's own default, kept |
| `MemoryHigh` | 1073741824 | none | 3096576 | Bytes of the unit: above it the bus is slowed. 350 times |
| `TasksMax` | 512 | 9473 | 2 | Tasks of the unit; the image's services are started by systemd, not by the bus. 250 times |

Stock values that stay: `service_start_timeout` 120000 ms,
`pending_fd_timeout` 150000 ms, no time limit for a reply.

- **Connections and unfinished sign-ins stay large.** These totals are shared by
  every program of the person's, so they are set far above what is used.
- **Message size** (T1538): what is large goes by a file descriptor.
- **No `MemoryMax`**: reaching it would end the bus. `MemoryHigh` only slows it.
  The bus is in `session.slice`, whose memory is protected.

## The system bus

It is not in the same state: freedesktop-sdk's settings leave dbus's own
defaults, which are made for a shared bus (256 connections a user, 2048 in all,
512 match rules and names and 128 waiting calls a connection, 127 MiB queued).
We add the message size (T1698). It held 42 connections here. Its unit has no
memory limit. Nothing is changed.

## Checked

Test F33 compares the running bus with this table, and has one connection
refused match rules, names and waiting calls while others are answered
(`os/tests/bus-limits-guest.py`). The counts of connections are not tried.
