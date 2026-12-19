# rouge-example: the skeleton of a service

What every service on Rouge is built like ([os/docs/service.md](../../docs/service.md); task T213). Copy it.

- `rouge-example` (system): socket-activated on `/run/rouge-example/socket`, as user `rouge-example` (850) with no capability. Varlink, one call per connection: `org.rouge.Example.Count()` adds one to the caller's counter (kept in `/var/lib/rouge/area/services/rouge-example/counts.json`) and returns it signed with the service's secret (`secret` beside it); `org.rouge.Example.Reset()` empties the counters.
- `rouge-example-user` (per-user, a user unit, started by nothing): keeps a secret of the person's in `~/config/xdg/state/rouge-example/`, calls `Count()` and writes the reply there, signed again.

In the TEST/dev image only. Its test: `os/tests/service-guest.py` (part SV of the accounts workflow's O job).

## Threat list

- **Who can reach each socket.** `/run/rouge-example/socket`, mode 0666: every local process, root and every person, and system services. Not a Flatpak app (no `/run` in its sandbox unless it was given it).
- **What it can do that its caller cannot.** Write in its own state folder in the machine area, and sign with its secret. `Reset()` changes every person's counter: root only. It has no capability and no network.
- **What it reads that the caller controls.** One message per connection, at most 4096 bytes within 10 s, parsed as JSON. The caller's `/proc/PID/cgroup` and nothing else of the caller's (through `rouge-peer`). It opens nothing at a path a caller gives.
- **Who gets what.** `Count()`: root, and a person's own processes outside a sandbox (each its own counter, by user ID). Refused: a Flatpak sandbox, a system unit not running as root. `Reset()`: root only. No call is given to a caller because of an app name.
- **When it cannot tell.** The caller is refused (`NotAllowed`) and the connection closed; a counter file it cannot read stops the service rather than starting it from zero; a failed save leaves the count as it was and answers `Failed`.
- **Limits.** Four connections per user ID and 32 in all (root apart), a thread each, `TasksMax=48`, `MemoryMax=64M`.
