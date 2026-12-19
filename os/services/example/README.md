# rouge-example: the skeleton of a service

What every service on Rouge is built like ([os/docs/service.md](../../docs/service.md); task T213). Copy it.

- `rouge-example` (system): socket-activated on `/run/rouge-example/socket`, as user `rouge-example` (850) with no capability. Varlink, one call per connection: `org.rouge.Example.Count()` adds one to the caller's counter (kept in `/var/lib/rouge/area/services/rouge-example/counts.json`, `[[uid, count], ...]`) and returns it with a MAC: HMAC-SHA256, in hex, of the text `<uid>:<count>` under the service's secret (`secret` beside it). A MAC, not a signature: checking it takes the same secret. `org.rouge.Example.Reset()` empties the counters.
- `rouge-example-user` (per-user, a user unit, started by nothing): keeps a secret of the person's in `~/config/xdg/state/rouge-example/`, calls `Count()`, takes the reply only if it is whole, and writes it there with a second MAC of the same text under the person's own secret.

In the TEST/dev image only. Its test: `os/tests/service-guest.py` (part SV of the accounts workflow's O job).

## Threat list

- **Who can reach each socket.** `/run/rouge-example/socket`, mode 0666: every local process, root and every person, and system services. A Flatpak app does not see it by default; one given the socket's folder makes a real `Count()` call and is refused as a sandbox of that app (seen, part SV9: the reply and the log line); one given `--filesystem=host` reaches it under `/run/host/root` and is seen as that app (SV9 checks that with a message that is not a call).
- **What it can do that its caller cannot.** Write in its own state folder in the machine area, and make MACs with its secret. `Reset()` changes every person's counter: root only. It has no capability and no network.
- **What it reads that the caller controls.** One message per connection, at most 4096 bytes within 10 s, parsed straight into its type (unknown fields refused; nothing nested is walked); no reply carries what the caller sent. The caller's `/proc/PID/cgroup` and nothing else of the caller's (through `rouge-peer`). It opens nothing at a path a caller gives.
- **Who gets what.** `Count()`: root, and a person's own processes outside a sandbox (each its own counter, by user ID). Refused: a Flatpak sandbox, a system unit not running as root. `Reset()`: root only. No call is given to a caller because of an app name.
- **When it cannot tell.** The caller is refused (`NotAllowed`, when its socket takes it at once; otherwise part of it or only the close) and the connection closed; a counter file it cannot read, or in a form it does not know, stops the service rather than starting it from zero; a save that fails before the new file takes its name leaves the counters as they were (memory and disk) and answers `Failed`; one that fails after (the folder could not be synced) marks the counters broken under their lock, so that no other call saves anything, and stops the service, which systemd starts again from what the disk holds. No machine area mounted: it does not start, and writes nothing on `/var`.
- **Limits.** Four connections per user ID and 32 in all (root apart, held to four), served by 36 threads made at the start (`rouge_peer::serve`), so 37 tasks whatever callers do: `TasksMax=37`, `MemoryMax=64M` (part SV12: two million connections in 20 s from one user, root served every time).
