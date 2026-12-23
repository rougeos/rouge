# The desktop's portal backend

`rouge-portal` is the one session service behind the portals that show or hold something of the desktop's (T340). An app, sandboxed or not, asks the portal's front end (`xdg-desktop-portal`, in the image); the front end asks this program. Today it implements one interface, the settings portal. The file chooser, notifications and the app chooser come later, as modules of the same program.

It is a Cargo workspace of its own, a member of neither `kit/`'s nor the compositor's.

## What it serves

The bus name is `org.freedesktop.impl.portal.desktop.rouge` on the session bus, the object `/org/freedesktop/portal/desktop`, the interface [`org.freedesktop.impl.portal.Settings`](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.impl.portal.Settings.html): `ReadAll`, `Read`, the signal `SettingChanged`, and `version` (1). Nothing in it writes.

| Namespace | Key | Value |
| --- | --- | --- |
| `org.freedesktop.appearance` | `color-scheme` | 0 no preference, 1 dark, 2 light |
| | `accent-color` | red, green and blue, 0 to 1 |
| | `contrast` | 0 normal, 1 high |
| | `reduced-motion` | 0 no preference, 1 reduced |
| `org.gnome.desktop.interface` | `enable-animations` | the opposite of `reduced-motion`, for GTK 3 and GTK 4 before 4.20 |
| | `font-name`, `document-font-name`, `monospace-font-name`, `text-scaling-factor`, `font-antialiasing`, `font-hinting`, `icon-theme`, `cursor-theme` | fixed: our font and size (D223) |
| `org.gnome.desktop.wm.preferences` | `button-layout` | fixed: `close,minimize,maximize:`, our side and order (D223) |

The fixed values are not decoration. Once the portal answers a single value, GTK 4 takes all of its settings from the portal, and has values of its own for what is missing. With the four appearance keys alone, a GTK 4 window's text grew from 10 to 11 pt and its minimize and maximize buttons went (seen, GTK 4.22.5).

## Where the setting lives

`~/config/desktop/appearance.json`, in the folder [specs/04-state-model.md](../../specs/04-state-model.md) (9.3) gives the desktop's own settings. Settings writes it, through the framework's helper: a new file renamed over the old. This program only reads it, and is its only reader; our own apps and the shell ask the portal like any other app.

```json
{ "colorScheme": "dark", "accentColor": "#f0b100", "contrast": "high", "isMotionReduced": true }
```

- `colorScheme`: `"dark"` or `"light"`. `accentColor`: `#rrggbb`. `contrast`: `"high"` or `"normal"`. `isMotionReduced`: `true` or `false`.
- An absent key, or `null`, is the default: no preference, our light accent `#f0b100`, normal contrast, motion on.
- A key this version does not know is passed over, so that an older image still reads the file after a rollback. For the same reason a key never changes its meaning: a new meaning is a new key.

What happens when the file is not as it should be:

| The file | While it runs | At the start |
| --- | --- | --- |
| is not there, or its folder is not | the defaults, and its coming is followed | the same |
| has a value that is not understood | the default for that key only; the log names the key | the same |
| is cut short or not JSON, over 16 KB, a link, a pipe, a folder, or not readable | what was last understood stays; the log says why | the defaults |
| is rewritten without end | read ten times a second at most | the same |
| is on a disk that does not answer | answers go on from memory | the defaults after half a second, then the change is signaled |

The log never quotes the file. The program never repairs or replaces it.

## How it is made

- `main.rs`: starts the rest, takes the name, and ends when the bus does.
- `appearance.rs`: the file's text to values, and the values to the portal's keys. No input or output.
- `store.rs`: reads and watches the file, on a thread of its own. At rest nothing wakes.
- `settings.rs`: the interface, and the signals.

**An answer waits for nothing.** The front end calls this program and waits: once as it starts itself, and once for each read by an app. GTK 4 then waits for the front end with no limit of time. So whatever holds up an answer here holds up the start of apps.

**A new interface** is a module with its own state and its own task, served beside the others in `main.rs`:

- No lock is shared with another interface, and no handler reads a file, starts a program and waits, or does any other blocking work: one thread answers for all of them.
- What asks another program or a person has, from its first version, a limit on the requests under way and a time after which the caller gets an error. That is what the owner's choice in T692 rests on: a stalled Files ends in an error for the app, never in a wait.
- What a caller sends is bounded as it is read. Its words go neither into a reply nor into the log.

## Threats

Who can reach it: every program of the person, directly; every sandboxed app, through the front end only (the image's permission ceiling keeps the `org.freedesktop.impl.portal` names from sandboxes).

- **What it can do that its caller cannot:** nothing. It runs as the person, answers everyone the same and holds nothing private: how the desktop looks. It checks no caller because no answer depends on one.
- **What a caller controls:** the list of namespaces of `ReadAll`, which the front end passes on uncut, and the two names of `Read`. The list is refused past 64 names or 255 bytes a name, and nothing of it is kept.
- **A flood:** a message is received whole before it can be refused, up to the bus's own limits (64 MB a list, 128 MB a message).
  - Under a flood of the largest, sent to it directly, it held 199 MB at most and gave it back after. Another caller waited 2.3 s at the longest, 4 ms in the median.
  - At the unit's limit, 384 MB with no swap, the kernel ends it. The calls under way get an error, and the next call starts it again.
  - So a caller that never stops can keep the others at their toolkits' defaults. A sandboxed app may be able to, through the front end (a list of 100,000 names was tried there, not the largest).
- **What the person's programs control:** the file, and everything else the person owns. The table above is what bad content can do. A sandboxed app cannot reach the file.
- **When it cannot tell:** the defaults, or what it last understood.
- **A panic:** the lints forbid what panics (`unwrap`, `expect`, indexing, unchecked arithmetic), and `unsafe` is forbidden. One that happened all the same would end that call: its caller gets no answer, the others do.

## In the image

`units/` holds what the base system installs: the user unit, the bus's service file, and the front end's two files, `rouge.portal` (what this program implements) and `rouge-portals.conf` (which portals the desktop answers). Those two name an interface only once it is there.

The unit may read the person's folder and write nowhere, and has no network and no devices. The whole of `test/check.py` passes with the program confined by these lines.

## Checks

```sh
cargo test --locked --profile checked
python3 -I test/check.py --program target/checked/rouge-portal
python3 test/toolkits.py --program target/checked/rouge-portal
```

- `test/check.py` runs the program on a private bus, started by it as in the session, and calls it directly and through the real front end. It covers each line of the table above, wrong and very large calls, a flood of them, rest, a restart, and the end of the bus. The workflow `desktop` runs it (job `portal`). It takes about 40 s.
- `test/toolkits.py` starts a GTK 4, a libadwaita, a GTK 3 and a Qt 6 app behind the front end, reading their settings as in a sandbox, and changes the file under them. It is run by hand, where those toolkits are.

## Crates

`zbus` (MIT), `tokio` (MIT), `serde` and `serde_json` (MIT or Apache 2.0), `rustix` (MIT, or Apache 2.0 with or without the LLVM exception). All five, and everything they bring, were already in `kit/system`'s lock file at the same versions. The interface is written from its public description; no code of another backend is in it.
