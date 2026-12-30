# The session bus's limits

The programs of a signed-in person talk over one bus: `dbus-daemon` 1.16, the
user unit `dbus.service`, started with `/usr/share/rouge/session-bus.conf`
(`os/files/presets/`: freedesktop-sdk's settings, then ours). Task T2443.

An ended bus ends the session, so no limit here ends it. A limit of one
connection refuses or slows that connection alone.

## Limits

"Stock" is the value freedesktop-sdk's bus started with. "Seen" is the most
held on a test image with the desktop and its services, ten programs having a
window at once: six apps of ours, zenity, the sample app of our framework and
two Wayland test programs, one of them sandboxed (the two test programs ask the
bus for nothing). The desktop with its first two apps held 43 connections.

| Limit | Ours | Stock | Seen | What it counts, and why this value |
| --- | --- | --- | --- | --- |
| `max_completed_connections` | 100000 | 100000 | 73 | Signed-in connections: shared by all of the person's programs, so kept large |
| `max_connections_per_user` | 100000 | 100000 | 73 | The same, the bus having one user |
| `max_incomplete_connections` | 10000 | 10000 | 0 | Connections not signed in yet: kept |
| `auth_timeout` | 30000 | 240000 | - | ms to sign in; local programs do it at once |
| `max_match_rules_per_connection` | 2048 | 50000 | 20 | Signals asked for; each costs time on every signal. 100 times |
| `max_names_per_connection` | 128 | 50000 | 2 | Names owned, the connection's own among them. 64 times |
| `max_replies_per_connection` | 1024 | 50000 | 5 | Calls waiting for their reply. 200 times |
| `max_pending_service_starts` | 512 | 10000 | - | Services being started at once; dbus's own default |
| `max_message_size` | 16777216 | 1000000000 | 18076 | Bytes in one message: 900 times |
| `max_incoming_bytes` | 33554432 | 1000000000 | 20459 | Bytes read from one and not yet passed on: then it waits. Two of the largest message |
| `max_outgoing_bytes` | 33554432 | 1000000000 | 14956 | Bytes waiting for one reader: then more are refused. Two of the largest message |
| `max_incoming_unix_fds` | 256 | 250000000 | 0 | Descriptors from one, not yet passed on. 85 times the most in one message |
| `max_outgoing_unix_fds` | 256 | 250000000 | 3 | Descriptors waiting for one reader. 85 times |
| `max_message_unix_fds` | 16 | 16 | 3 | Descriptors in one message: dbus's own default, kept |
| `TasksMax` | 512 | 9473 | 2 | Tasks of the unit; the image's services are started by systemd, not by the bus. 250 times |

In all, with the ten windows: 92 names, 166 match rules at most, 3.1 MB for the
unit at its peak and about 310 open descriptors in the bus; no connection still
signing in when looked at, and no call left unanswered.

Stock values that stay: `service_start_timeout` 120000 ms,
`pending_fd_timeout` 150000 ms, no time limit for a reply.

- **Connections** are shared by all of the person's programs, so kept large.
  Unfinished sign-ins likewise.
- **Message size** (T1538): what is large goes by a file descriptor.
- **No memory limit on the unit.** `MemoryMax` would end the bus. `MemoryHigh`
  would slow it, and with it the desktop, which then could not ask which app to
  end. The memory guard asks, and ending an app frees what waits for it. The bus
  is in `session.slice`, whose memory is protected.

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
