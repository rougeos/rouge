# How agents use apps: what was tried

The evidence for [38-agents-use-apps.md](../38-agents-use-apps.md) (task T1613). The trial's own files, named here with their folders, are kept outside the repository.

All of it was run on 2026-12-26, in a virtual machine of our image (run 51923950704, aarch64, test build), which is stopped and removed. The checks of the types ran in the shared Linux machine.

## 1. The toolkits, in our image and in our sandbox

Installed from Flathub into the person's own apps. Read with `tree.py`, over the session's accessibility bus.

| | Version | Objects | All they say, tokens | The cut list, tokens |
| --- | --- | --- | --- | --- |
| GTK 4, Text Editor 51.0 | 4.24.2 | 85 | 3,604 | 80 |
| GTK 3, Mousepad 0.7.1 | 3.24.52 | 319 | 16,557 | 55 |
| Qt 6, KWrite 26.12.0 | 6.11.3 | 278 | 17,026 | 107 |
| Chromium with a small page | 159.0 | 264 | 15,450 | 263 |
| Electron, Joplin 3.7.27 | - | 264 | 16,356 | 1,350 |
| Firefox with the same page | 162.0.2 | 147 | 7,437 | 249 |
| Ours, Demo | - | 43 | 1,669 | 138 |
| Ours, Files | - | 76 | 3,007 | 150 |
| Ours, Tasks | - | 112 | 4,711 | 474 |
| Ours, the desktop | - | 37 | 1,512 | 164 |

"All they say" is one line an object in my own form (role, name, interfaces, actions, text, place). Another form would give another number. The cut list keeps what is showing and has a name, a text or an action. The lists are in `trees/`.

What was tried in each, by name:

| | Tree without a switch | A button's own action | Setting a text | Place of a control |
| --- | --- | --- | --- | --- |
| GTK 4 | yes | New Tab opened a tab | yes, read back | right: a real press at the place, in a window drawn at 0.75, opened a tab |
| GTK 3 | yes | New answered yes; I did not look at what it opened | yes, read back | not tried |
| Qt 6 | yes | New File opened a document | yes, read back | not tried |
| Chromium | no | the page's button worked | no such call; focus by name, then real keys, worked | 16 and 10 points off: probably it counts from the edge of its shadow |
| Electron | no | New note made a note (5 notes, then 6) | not tried | not tried |
| Firefox | no | the page's button worked | yes, and the page took it | not tried with a press |
| Ours | after the session's switch | + counted up | yes, and the page followed | not tried |

How each of the three without a tree got one:

- The three ask the name `org.a11y.Bus` whether anybody needs a tree. Inside our sandbox that name does not answer, also for Firefox and Joplin, whose packages ask for it, and also with `--talk-name` on the command line. `IsEnabled` and `ScreenReaderEnabled` were both true outside.
- Firefox: `GNOME_ACCESSIBILITY=1` in its environment is enough, even with the session's switch off.
- Chromium and Joplin: `ACCESSIBILITY_ENABLED=1` gives the windows only (2 and 4 objects). With `--force-renderer-accessibility` as well, everything. The flag alone gives nothing.
- GTK and Qt take the bus's address from the sandbox and need nothing.

Also seen:

- Which app a tree belongs to can be known without trusting its name: the connection's process sits in the control group `app-flatpak-<id>-<instance>.scope` (Text Editor, KWrite, Firefox).
- From inside a sandbox an app sees no other app's tree. A call to the registry's root was refused.
- A password field reads as bullets in Firefox and Chromium. Other toolkits were not tried.

Not known: menus, scrolling, long texts, tables of thousands of rows, apps under Xwayland, a password field in GTK and Qt, what it costs an app to keep its tree up to date, and all of it inside an agent's own desktop.

## 2. The trial of the main path

`trial/`: a copy of the real commands package with three new files (`fields.ts` 79 lines, `agents.ts` 88, `agentLine.ts` 109) and small changes in the others. The package's own 45 tests pass with them.

| Part | In the trial |
| --- | --- |
| The declaration, its types, its handlers | the real package, extended |
| The app | a stand-in: a board of tasks in memory, a real `CommandWindow`, drawn by React's test renderer, no screen |
| The compositor | a script that starts the service on an inherited socket and hands it the app's line with the app's name |
| The service | 220 lines of Python |
| The bridge | 22 lines of C, static, 629 KB with glibc |
| The agent | the protocol's own TypeScript clients (2.6.0 at 2026-07-28, and 1.32.3 for the older kind) in a rootless container: no network, read-only, no capabilities, one folder with a socket and one program mounted |

`trial/check.txt`: 24 checks, all right. `trial/screen.txt`: 16 checks on Text Editor, KWrite, Firefox and Chromium through the same service, all right. One call from the container to the app and back took 1 ms in the middle and 6 ms at the longest, of 50.

Mistakes found on the way, all in the trial's own code: a call ran in every window that could take it; the check for a dropped message matched another line. Both are corrected, and the checks above are from after that.

`types/check.tsx` holds eight mistakes that the type checker must refuse (a command with no entry, no effect, an effect on a reading, an unknown effect, an entry for no command, a missing `on`, a missing result, a wrong input name). It refuses all eight. `types/tasks-after.tsx` is the page's example, whole.

No real agent program was run: only its protocol client.

To run it again: `npm install --ignore-scripts` in `trial/`, `npx tsc -p .`, `node app/build.mjs`, then `app/check.py` as the signed-in user of a virtual machine (it needs Podman and the `node:22-alpine` image).

## 3. What an agent has to read

Counted with `o200k_base`. Claude's own count differs, and I had no way to ask for it. From `trial/measure.txt`; the app is a mail app with 40 commands that I wrote for this (`app/forty.ts`).

| | Bytes | Tokens |
| --- | --- | --- |
| 40 tools of its own, with what they give | 16,293 | 3,770 |
| 40 tools of its own, without what they give | 11,890 | 2,727 |
| The system's seven tools | 2,782 | 657 |
| `find_actions` with "reply to a mail" | 2,807 | 721 |
| `find_actions` with "find the mails from the bank and archive them" | 2,723 | 683 |
| `find_actions` with the app alone: 8 whole, 32 by name | 2,427 | 651 |

The simple search by words is weak: for the second question it put `mail.archive` first, not `mail.search`.
