# rouge-bluetooth: the computer's Bluetooth

What the desktop, Settings and the setup of a new computer speak to about Bluetooth (task T2252). What it does, who may call it, how a pairing goes and how it is tested: [os/docs/bluetooth-service.md](../../docs/bluetooth-service.md). [com.rougeos.Bluetooth.varlink](com.rougeos.Bluetooth.varlink) is the truth for names, limits and ends.

## How it is made

| File | What |
| --- | --- |
| `src/messages.rs` | The interface's words as types. |
| `src/screen.rs` | Who may call. |
| `src/model.rs` | From BlueZ's list to what a caller is told: names, numbers, order, rows. |
| `src/inputs.rs` | What else the computer has to type and point with; a switch that holds Bluetooth off. From `/sys`. |
| `src/bus.rs` | BlueZ's and the login service's calls, signals and questions. |
| `src/core.rs` | The one thread that drives BlueZ: what is under way, and what ends it. |
| `src/hub.rs` | Where that thread and the callers' threads meet. |
| `src/file.rs` | The state file, replaced whole. |

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **What it can do that its caller cannot.** Pair, forget, search and switch the computer's Bluetooth: BlueZ lets only root and this user. It has no capability, no network and no Bluetooth socket.
- **Who gets what.** A program of the person at the screen, outside a sandbox; the setup of a new computer while it is at the screen, for keyboards and pointers; root. Changes are refused while the screen is locked. Everyone else: `not_allowed`. An `Add` and its `Pair`, `Answer`, `Cancel` and `Search` are one process's, told apart by its pidfd.
- **Who can read the file.** Every program outside a sandbox: whether there is an adapter and whether it is on. No name and no address.
- **What it reads that others control.**
  - From a caller, one message of at most 4096 bytes within 10 s, into its type.
  - From the air, devices' names and kinds, through BlueZ. Shown without control characters and those that turn the direction of writing, 64 characters at most. Never logged.
  - A device may ask BlueZ to pair by itself. The agent refuses every question about a device that no caller is pairing with, with nothing shown.
  - From the system bus: only BlueZ's and the login service's connections are heard, and only BlueZ's calls are answered.
- **What it lets a caller pair with.** Only a device listed by the caller's own search.
- **What it logs.** Error names and counts. Never a name, an address or a code.
- **When it cannot tell.** Who is at the screen is not known: `not_allowed`. BlueZ is not known: no file. How a call ended: `NotKnown`.
- **Limits.** Eight connections per user ID and 32 in all, root apart; one `Add` in the computer; `MemoryMax=64M`. A program of the person at the screen can hold the one `Add` for 10 minutes, and keep others from searching; it could switch Bluetooth off too.

## Tests

The unit tests hold every line of `examples.jsonl` to the code's types, and check who may call, the lists and the reading of `/sys`. On the TEST image, `BS` tests of `os/tests/integrity.py` run the service against BlueZ with two virtual controllers.
