# Command or Control, as the person chooses (T1796, D257)

**Decided** ([D257](../../../decisions/D257-command-or-control-for-shortcuts.md)): the key for
shortcuts is Command or Control, one choice of the person's for the whole desktop. Command on a PC's
keyboard is the Windows key, so the earlier proposal to use the key beside the space bar, with a
swap, fell away.

**Built:** Command in our own apps ([commands.md](../commands.md), "The platforms"). Not built: the
choice. The rest of this page is a proposal for it.

**Asked of the owner, on T1796:** which of the two a new computer starts with, and what Command does
in apps of other makers.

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

## Apps of other makers

With Control chosen they get nothing: they work as on Windows. With Command chosen, the owner's
choice. The proposal, "translate":

- A letter, digit or click that comes with Command is given to the app with Control, for that moment
  only. Holding Control for as long as Command is down is carried to the next window (tried).
- Copy and paste go as Control-Insert and Shift-Insert. Terminals get nothing but those two.
- The desktop's own shortcuts are taken first. Control stays Control. An input method's text is left.
- Settings has a list of exceptions per app: virtual machines, remote desktops, and what we guess
  wrong. Their menus go on writing "Ctrl+C".

The smaller way is copy, cut and paste only.

**Tried** (hosted, 2026-12-26, branch `kit/t1796-command-key-trial`): GTK 4 and Qt 6 take no Command
today and type the letter; translated by combination, select all, copy and paste work in both. Not
tried: a browser, Electron, X11, a terminal, a layout without Latin letters, a click, a real
keyboard.

## Steps, each able to land alone

| Step | Size | Alone |
| --- | --- | --- |
| 1. The renderer's switch goes both ways | small: a few lines and a pin | changes nothing |
| 2. The file, the helper's family, the portal's namespace | medium: three programs and their checks | nothing reads it |
| 3. Apps and shell pieces follow it, at the start and at a change | medium to large: the native module, registries, `Shortcut`, menus | absent still means Command until the owner says |
| 4. The compositor: Alt-F4 with Control; the emoji keys' rule, with T876 | small | |
| 5. Translation for others' apps, if chosen; then the web view (T1656) | large | |

**The settings page (Apps').** One control on the Keyboard page, "Shortcut key": Command (⌘) or
Control, with a line that names the key on the keyboard at hand. It reads and writes the `keyboard`
family, and takes effect at once, with nothing restarted. A list of exceptions comes with step 5. The
setup asks only if the owner chooses that.
