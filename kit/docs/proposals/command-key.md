# Command or Control, as the person chooses (T1796, D257)

**Decided** ([D257](../../../decisions/D257-command-or-control-for-shortcuts.md)): the key for
shortcuts is Command or Control, one choice of the person's for the whole desktop. Command on a PC's
keyboard is the Windows key, so the earlier proposal to use the key beside the space bar, with a
swap, fell away.

**Built:** Command in our own apps ([commands.md](../commands.md), "The platforms") and the choice,
which they follow while they run (steps 1 to 3, on main); Alt-F4 and the start by the keyboard (step 4);
Command in apps of other makers (step 5, but the web view).

**Answered (the owner, 2026-12-28, T1796):** a new computer starts by its keyboard and the setup asks
nothing; with Command chosen, apps of other makers get Command by translation; a flag of the app's own
says that it follows the choice itself; no list of exceptions and no setting for now; our own Terminal
always takes Control-C and Control-V for copy and paste, Control-C only with a selection (Apps').

## The switch

**One word, `command` or `control`,** kept and told like the appearance.

| | Proposal |
| --- | --- |
| Kept | `~/config/desktop/keyboard.json`, `{ "shortcutKey": "control" }`. Absent: what a new computer starts with. A file of its own, since it is no matter of looks |
| Written by | Settings, through a `keyboard` family of the framework's helper, as `appearance` is |
| Told to apps | `rouge-portal`, as a namespace of our own in the settings portal, so a sandboxed app has it too. To be tried: that the portal's front end passes it on |
| Read by the compositor | The file itself, watched as the layout's is: it starts before the portal |
| `XDG_CURRENT_DESKTOP` | Still says that the desktop is ours. Elsewhere the word is not asked for and Control stays |

**Who follows, and how it hears a change:**

| Who | At a change |
| --- | --- |
| The native module | Follows the portal's signal. Turns the renderer's switch, sets each window's and surface's set of keys, draws again, tells JavaScript |
| Command registries | The platform is no longer fixed when a registry is made: it reads its tables again. Conflicts are looked for in both forms at once, so that a switch cannot throw |
| `Shortcut`, menus, hints | Draw again. A rule for apps: a shortcut's text is made while drawing, never kept |
| Text fields, clicks that add to a selection | Nothing of their own: the renderer |
| The global menu bar, the launcher, the list of shortcuts | Shell pieces, so as apps |
| The compositor | The picker's key below, and the translation for others' apps if that is chosen |

At its start an app asks the portal once, with a short limit, so that the first picture is right. A
late answer is a change like any other. The cost at the start is to be measured.

**The renderer** (our patch, in the pin). `set_command_is_logo()` takes no argument and cannot be
taken back. It becomes `set_command_is_logo(bool)`. Read in its source: the keys held, chords and
shortcuts ask the switch each time; each window's set of keys is kept and has a setter
(`Runtime::set_key_platform`). Its own menu bar and sidebar take a default when they are made, and we
use neither. A change comes from a click, with no key held. Not tried.

## What Control means in our own apps

The same as on any other Linux, which the framework has and our suites check. No third set.

| | With Control | Proposal |
| --- | --- | --- |
| Fields | Control-A selects all; Home and End go to a line's ends; Control with arrows or Backspace goes by a word; no Control-E or -K of a Mac's | Take it: it is what "as they are used to" means |
| Redo | Shift-Control-Z and Control-Y | Both |
| Back and Forward | Alt-Left and -Right, and Control-[ and -] | As is |
| Quit, Close | Control-Q, Control-W | As is |
| Settings, Hide, Minimize | No key | As is. The menus have them |
| Alt-F4 | Nothing answers it on our desktop | The compositor closes the window, only with Control chosen: a hand from Windows expects it |
| Edit menu, a field's own menu | The same entries, written "Ctrl" | As is |
| Click in a list | Control adds a row | As is |
| A terminal | Control-C stops the program; copy is Shift-Control-C | For our Terminal |
| Files and Preview | Their tables follow `Mod` (Control-Up is the enclosing folder) | Apps' to judge |

## The desktop's own shortcuts

**One set for both, on the Windows key (the Command key).** With Control chosen they never meet an
app's. With Command chosen they are a Mac's.

| Shortcut | State | With Control | With Command |
| --- | --- | --- | --- |
| Launcher, Windows-Space | built | free. On Windows it changes the layout | Command-Space, as on a Mac |
| Lock, Control-Windows-Q | built | free. Windows-L is not added | a Mac's |
| Desktops, Control-Windows-arrows | built | Windows's own keys | a Mac's |
| Move or resize a window, Control-Windows-drag | built | free | a Mac's |
| Virtual terminals (Control-Alt-F keys), volume and brightness keys | built | the same | the same |
| Emoji, Control-Windows-Space and the Globe key | T876 | free | a Mac's |
| Emoji, Windows-period | T876 | opens the picker | **gives way:** it is Command-period, Cancel |
| List of shortcuts, Windows-? | T741 | free | a Mac's Command-? |
| App switcher | not built | Alt-Tab and Windows-Tab | Command-Tab |
| Screenshots, the Print key and Shift-Windows-3, 4, 5 | T065 | free | a Mac's |

**The rule behind it:** a habit from Windows (Windows-period, Alt-F4, Alt-Tab, and Shift-Windows-S if
wanted) answers only with Control chosen. With Command the Windows key is Command, and what it means
on a Mac comes first. None of our apps binds Command-period today.

## What the screen writes

With Command: ⌘ ⌥ ⌃ ⇧, on any keyboard. With Control: "Ctrl+C". The desktop's own shortcuts then
name the Windows key "Win", not "Super" as the notation does today.

## Apps of other makers (step 5)

With Control chosen they get nothing: they work as on Windows. All that follows is for Command chosen
(5a and 5b: `desktop/compositor/src/translate.rs`).

### Which apps

The compositor translates for an app only when it knows all of this. In any doubt, the app gets the
keys as they are typed.

| The window is of | Translated |
| --- | --- |
| A Flatpak app (its sandbox gave its id, `sandbox.rs`), with no flag | yes |
| The same, with the flag | no |
| The same, its metadata not read yet, not readable or not there | no |
| A sandbox of another kind, or a program in none: ours, the image's, one run from a terminal | no |
| A shell piece, the lock | no |

- **Several windows** are one app: the answer is the app's, and popups follow their window.
- **X11 apps** come through their app's own security context (x11-apps.md), so they are a Flatpak app
  like any other. Not tried.
- A program in no sandbox of another maker gets no Command. That is the price of "in doubt, not": nothing
  says who it is, or that it is not one of ours.

### The flag

```ini
[X-Rouge]
follows-shortcut-key=true
```

- In the app's Flatpak metadata, written by the app's manifest
  (`--metadata=X-Rouge=follows-shortcut-key=true` in `finish-args`; not tried). Our framework's
  packaging writes it for every app built with it (`kit/packages/cli/node/package.mjs`).
- The compositor reads `app/<id>/current/active/metadata` under Flatpak's folders, in the order that says
  which entry an id means (installed, then the person's). On a thread of its own, as `keyboard.json` is:
  once when the app's first window comes, and again for a context it has not seen.
- The flag can only take the translation away, so an app that claims it gains nothing.
- **The answer stays for a run.** An app updated while it runs, from without the flag to with it (or
  back), is translated as before until it has ended and started again.
- **An app with the flag hears a change of the choice by the portal** (`com.rougeos.desktop.keyboard`,
  `shortcut-key`), not by the keys it gets.
- **A terminal** is known by `Categories=TerminalEmulator` in its installed entry, read at the same
  moment.

### What is translated

The desktop's own shortcuts are taken first, as today. Control and Option stay as typed.

| With Command | An app gets | A terminal of another maker gets |
| --- | --- | --- |
| C, V | Control | Control-Shift |
| Other letters and digits, and Shift with them | Control | as typed |
| `-` `=` `,` `.` `/` `[` `]`, Return | Control | as typed |
| A click or a scroll | Control | as typed |
| Tab, `` ` ``, Space, arrows, Backspace, Delete, Home, End, Page keys, Escape, F keys, media keys | as typed | as typed |

- A letter is the key's, on a layout without Latin letters too (`layout::letter_of`).
- Arrows and Backspace stay out: Command-Left on a Mac is the line's start, Control-Left a word. A later
  table may map them.
- **Copy, cut and paste** are Control-C, X and V, and in a terminal Control-Shift-C and V (the trial
  below). Control-Insert, Shift-Delete and Shift-Insert are never sent.
- **The cost:** in a terminal inside another program (Kate's pane) Command-C interrupts what runs, as
  Control-C does there.

### The trial: copy, cut and paste (5c, 2026-12-28)

Each program under our compositor without a screen, keys through its test input, the clipboard read and
set by our probe. American layout; "all three" is copy, cut and paste.

| Program | Control-C, X, V | Control-Insert, Shift-Delete, Shift-Insert | Control-Shift-C, X, V |
| --- | --- | --- | --- |
| GTK 3, GTK 4, Qt 6 text fields | all three | all three | nothing |
| Kate's editor | all three | all three | nothing |
| Firefox, Chromium: a text field and an editable block | all three | all three | nothing; what was typed after did not reach the field |
| Electron: the same two | all three | all three | paste only |
| A page with a `keydown` handler of its own (Firefox, Chromium, Electron) | the handler gets them | the handler gets no C, X or V; the browser's own copy, cut and paste happen | the handler gets them |
| Konsole | C interrupts; V sends a byte to the program | copy and paste | copy and paste |
| Xfce Terminal (VTE) | the same | copies; Shift-Insert pastes the picked text, not the clipboard | copy and paste |
| foot | the same | Control-Insert goes to the program; Shift-Insert pastes the picked text | copy and paste |
| Kate's terminal pane | the same | Control-Insert goes to the program; Shift-Insert pastes nothing | paste; copy was not seen (cause not found) |

- **The Insert pairs** did nothing else in a text field (no overwrite mode). In terminals they send
  bytes to the program or paste the picked text. Shift-Delete was not tried in a file manager, where by
  convention it deletes for good.
- **A page with its own handler** listens for Control, since the platform it reads says Linux. So
  Control is what reaches it.
- **A Russian layout alone:** Control-C and Control-A did nothing in GTK, Qt and Firefox, and typed a
  letter in Konsole, also when Control itself was pressed. Chromium copied. Our own apps go by the
  key's place (T1797).
  - Those programs read the keyboard's layout themselves, so the keymap that they get has the American
    layout too (T2376; `src/layout.rs`), for each layout without Latin letters. With it copy, cut, paste
    and select all work with a Russian layout in GTK 3, GTK 4, Qt 6, Firefox, Chromium and Kate, and copy
    and paste in foot and Konsole, with Control and with Command; what is typed is Russian. So they do in
    GTK 3, Qt 6 and Firefox as X11 programs, with Control. foot, GTK 4, Qt 6 and Firefox were tried with
    Greek and Hebrew too. In Xfce's terminal paste works; its copy was not judged, as the trial picked
    an empty text there, with the American layout too.
  - The American one is the first of the two. With the person's first, foot found no shortcut: its
    Control-Shift-C interrupted the program that ran.
- **Not tried:** VS Code; X11 programs with Command; Electron with a Russian layout; a real keyboard.

### What the app sees of the keys held

- While Command is down over a translated app, the modifiers it is told say Control in Command's place.
  So a click and a scroll with it are Control's, with nothing made up.
- Before a key that stays as typed, it is told the true modifiers, and Control again after that key is up.
- The Command key itself arrives as the key it is.
- At each change of the keyboard's focus the modifiers are told by the new window's rule, a key held
  included. An app that loses the focus is left with nothing held.
- A terminal is told the true modifiers but for the two keys of the table.
- A release goes as its press went, also if the choice or the focus changes between.

### Passwords and the lock

- At the lock every key is the password's before any of this (`KeyFate::Locked`): nothing is translated.
- Typing a password uses no Command, so no character of it changes.
- **What cannot be held today:** the compositor does not know which field of another maker's app is a
  password's; it offers no text input yet (text-insert.md). So Command-V would paste there, as Control-V
  does with Control chosen. To withhold that, translation would wait for text input, and then only in
  toolkits that say a field's kind.

### In parts

| Part | What | Checked by |
| --- | --- | --- |
| 5a | Who is translated: identity, the flag, the terminal, the thread | unit tests; the headless check with a sandboxed client |
| 5b | The table and the modifiers | a client that reports each key and mask it got, with each row and each "no" seen to fail |
| 5c | Real programs (done, above); an X11 app and a real keyboard | the trial, then the image |

## Step 4, and the start

- **Alt-F4** closes the window with the keyboard, only with Control chosen.
- **The emoji keys' rule** (Windows-period only with Control chosen) goes to T876, which builds the key.
- **The start by the keyboard:** with no `keyboard.json`, a Mac's keyboard (by its maker's number) means
  Command and any other Control. The compositor writes the file once, at the first session on a screen
  (`src/shortcut_key.rs`), so every other reader stays as it is. It asks the keyboards there at that
  moment: one that comes later changes nothing. An account from before has no file either, and is
  given one the same way.

## Steps, each able to land alone

| Step | Size | Alone |
| --- | --- | --- |
| 1. The renderer's switch goes both ways | small: a few lines and a pin | changes nothing |
| 2. The file, the helper's family, the portal's namespace | medium: three programs and their checks | nothing reads it |
| 3. Apps and shell pieces follow it, at the start and at a change | medium to large: the native module, registries, `Shortcut`, menus | absent still means Command until the owner says |
| 4. The compositor: Alt-F4 with Control; the start by the keyboard (the emoji keys' rule is T876's) | small | |
| 5. Translation for others' apps; then the web view (T1656) | large | |

**The settings page (Apps').** One control on the Keyboard page, "Shortcut key": Command (⌘) or
Control, with a line that names the key on the keyboard at hand. It reads and writes the `keyboard`
family, and takes effect at once, with nothing restarted. The setup asks nothing.
