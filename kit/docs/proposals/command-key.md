# Command is the key for shortcuts on our desktop (T1796)

**Answered by the owner on 2026-12-27** ([D257](../../../decisions/D257-command-or-control-for-shortcuts.md)):
the person chooses Command or Control for the whole desktop, and Command on a PC's keyboard is the
Windows key. So section 1's proposal (the key beside the space bar, with a swap) falls away, and a way
with Control is added. The rest of this page is to be brought in line with that.

**Status:** our own apps take Command; that was settled with D63 and is being built (step 2 below).
Two choices are the owner's ([below](#the-two-questions)): which key it is on a PC's keyboard, and
what apps of other makers get. Neither changes what our apps see.

## Where we stand

Our design says that on our desktop the key for shortcuts is Command, as on a Mac
([D63](../../../decisions/D063-the-classic-macos-guidelines-are-the-ux-reference.md), [commands.md](../commands.md),
"The platforms"). It is not built. Read in the source:

- `currentPlatform` (`packages/commands/src/notation.ts`) knows a Mac and "other", so an app of ours
  writes "Ctrl+C".
- The renderer's "command" flag (`Mods::cmd`) is Control on Linux (`mods_from_keys`), so that app
  also copies with Control-C.
- Until it is built, Command with a letter types the letter: with text selected in a field,
  Command-C replaces the text with "c" (seen, under our compositor).
- The desktop's own shortcuts already are Command's, with the Windows (logo) key: Command-Space,
  Control-Command-Q (`desktop/compositor/src/launcher.rs`, `lock.rs`).

## 1. Which key it is

On a Mac's keyboard Command lies beside the space bar. On a PC's keyboard Alt lies there, and the
Windows key one further out.

- Someone from a Mac has the thumb beside the space bar. On a PC keyboard macOS takes the Windows key
  for Command by default, and offers to change it.
- Someone from Windows copies with Control and the little finger. Either choice is new to them.
- A keyboard does not say where its keys are. It says which key was pressed, a maker's number and a
  name. On a Mac's keyboard there is nothing to decide. Some keyboards of other makers are built like
  a Mac's and cannot be told apart for certain.

**Proposal.** Command is the key beside the space bar on every keyboard. On a PC keyboard the
compositor swaps left Alt and the left Windows key, keyboard by keyboard. Settings has one switch per
keyboard, for a keyboard that is guessed wrong and for people who want the Windows key. Right Alt is
never swapped: many layouts type with it (AltGr).

Windows-period opens the emoji picker on a PC keyboard (the owner, T876). That key is taken as it is
printed, before the swap, so it stays the Windows key and the period.

**What it costs.** The swap in the compositor, with the picker's key taken before it, the switch in
Settings, and a list of which keyboards are Apple's (by maker number).

**Against it.** The keycap says "Alt" and the key is Command. Command is on the left only on a PC
keyboard with AltGr. Alt-Tab and Alt-F4 habits from Windows move one key out.

What may differ by keyboard: which physical key, and nothing else. What never differs: what
Command-C does, what the screen writes, and that Control-C is the terminal's.

## 2. Our own apps

**One fact, told once.** The session already sets `XDG_CURRENT_DESKTOP=Rouge`
([34-session.md](../../../specs/34-session.md)). Our core reads it once, tells the renderer, and tells
JavaScript. Nothing else guesses. On any other Linux, Control stays.

What takes the word today, and what has to change:

| What | Today (read in source) | Change |
| --- | --- | --- |
| Commands, menus, the list of shortcuts | `currentPlatform` reads `process.platform` | Ours: the Mac's entries and notation. Our code. The one other user of the function, the cursors' canvas page, asks about the system and keeps its own test |
| A key as the app hears it | `cmd` is Control; the logo key is not sent to the app at all | Renderer patch |
| Text fields | The renderer has a Mac's set of keys and can be told to use it, window by window (`Runtime::set_key_platform`) | Tell it to on our desktop. Tried: told so, the field copies, cuts, selects all and undoes with the logo key, goes to a line's ends with Command-arrows, and takes Control-A, E and K, with no patch. A command letter that does nothing types nothing (read). A Cyrillic letter with Command does not copy without the patch (tried) |
| Clicks in lists and tables | Add to the selection with `cmd` | Follows the patch |
| Canvas and pictures (zoom with the wheel) | Take Control or `cmd` | None |

**The patch to the renderer** (at our pin, `ed9fbb936`): one switch for the whole program, "Command
is the logo key", that four places consult: `mods_from_keys` (which makes `cmd`), `held` (which folds
it for chords), `Shortcut::from_physical_key`, and `KeyPlatform::current`. All key paths of a Linux
window (ordinary, popup, layer surface) go through the first. Built since, for our own apps: it became
two patches, in the pin from 2026-12-26 and on [the list of our patches](../../patches/rune/README.md)
like the others.

**Which apps are ours** has to be known to the compositor too, once it translates for the others
(section 3): our framework says so to it. How is not designed.

**Against the Mac's whole set.** In our fields Control-A and Control-E then go to the ends of a line,
as on a Mac, and Control-A no longer selects all. Someone from Windows meets that too.

## 3. Apps of other makers

GTK, Qt, Electron, old X11 programs and browsers know only Control.

| Choice | Command-C in them | Cost and risk |
| --- | --- | --- |
| A. Leave them | Types the letter "c" today, over any selected text (tried). The desktop should at least keep the key from them | Small. Two habits on one desktop |
| B. Copy, cut and paste only | Works | Small. The compositor sends Control-Insert, Shift-Insert and Control-X, as Omarchy does ([its bindings](https://github.com/omacom/omarchy/blob/master/default/hypr/bindings/clipboard.conf)). Command-A, -Z, -S, -T, -W still do nothing |
| C. Every Command combination (advised) | Works, as do save, undo, new tab | More work, and the rules below |

**Rules for C.**

- **The combination is translated, not the key.** The app is given Control at the moment a letter,
  digit or click comes with Command held, and gets it back when that is let go. Giving Control for as
  long as Command is down goes wrong when the window changes meanwhile: the next window is told that
  Control is held (tried).
- **Copy and paste go as Control-Insert and Shift-Insert.** They copy and paste in text fields, and
  where a terminal sits inside an app (an editor) they do not interrupt the running program, as
  Control-C would. Not tried in such an app.
- **Terminal programs** of other makers (their desktop file says `TerminalEmulator`) get nothing
  but copy and paste.
- **The desktop's own shortcuts** are taken first and are never translated.
- **Control stays Control.** Pressing it does what it did.
- **Games** that use the logo key alone still get it: only combinations are translated. A game that
  binds a combination with it loses that.
- **Text typed for an app** (an input method, an agent's typing) is not translated. An agent that
  presses keys is treated as a person.
- **Layouts without Latin letters**: the app gets Control with whatever the key types, and its
  toolkit finds the Latin letter as it does for a real Control. Not tried (T1797).
- **A remote desktop or virtual machine window** receives Control. Right for a Windows or Linux guest,
  wrong for a Mac one: the window's app needs an exception.
- **A list of exceptions** per app, in Settings, for what we guess wrong.

**Against C.** The compositor changes what a person pressed, and there will be apps where the guess is
wrong. A browser's web page sees Control, so a site's help says "Ctrl". Their menus still write
"Ctrl+C" whatever we do. Others who do this (Kinto, Toshy) keep per-app tables and keyboard tables,
and maintain them for ever.

## 4. Terminals and dev environments

Control-C stays the terminal's. Command-C copies, Command-V pastes. In our own Terminal this needs
nothing special: Command and Control arrive as two keys. A dev environment's graphical apps are apps
of other makers (section 3).

## 5. What the screen writes

**Proposal.** ⌘ ⌥ ⌃ ⇧ everywhere on our desktop, on any keyboard, as a Mac does with a PC keyboard:
menus, buttons' hints, the list of shortcuts, Settings. Settings' keyboard page says in words which
key is Command on the keyboard at hand. `Meta` in a shortcut table means Command there.

**Against it.** No PC keycap has ⌘. The alternative, writing "Alt+C" on a PC keyboard, makes text
change with the keyboard plugged in.

## 6. The checks

Counted in the Python suites under `kit/`, `apps/` and `desktop/`: **98** key presses or clicks
written with Control, in **14** files. 45 are Control-Home and Control-End, mostly to put a caret
somewhere for a picture.

- They run under sway, which is "another Linux". They stay as they are and go on proving that
  Control works there.
- Our desktop gets its own small part, under our compositor with the fact set: copy, paste, cut, undo,
  select all, a menu's and a button's written shortcut, a click that adds a row, and Control-C not
  copying. No suite is written twice.
- Where one check must run both ways, the helper takes `mod+c` and presses the key of the run.
- The unit tests of the command package already name their platform and do not change.
- The translation for other makers' apps is checked in the compositor's own check, with a GTK window.

## 7. Others' work

| Work | What it means for it |
| --- | --- |
| T741, the list of shortcuts and the launcher's commands | The shell formats what apps send ("Shift+Mod+N"), so it follows the same fact |
| T1774, the keyboard's layout | The swap is by key and per keyboard, so it does not touch the layout or its options |
| T1797, layouts without Latin letters | The patched renderer finds the Latin letter for Command as it does for Control today (read) |
| T1613, agents | Agents name commands, not keys, where they can |
| T1656, the web view | A web page inside our app knows only Control: the view translates as section 3 does |
| The apps' shortcut tables | On our desktop the `mac` entry holds, not the default. Each table is read once when this lands |

## What was tried

All on 2026-12-26, in hosted jobs. Branch `kit/t1796-command-key-trial`, which never lands.

- **A field of the renderer on Linux, told to use the Mac's set of keys** (36 cases, events made as
  the Linux host makes them, run 52011017222): as in section 2.
- **A field of ours as built, under our compositor** (run 52011404282): with text selected, Command-C
  left "c" in its place, Command-V "v".
- **A GTK 4 entry and a Qt 6 line edit, under our compositor** (run 52011928576). The test input
  pressed what a translating compositor would send; the compositor itself was not changed.
  - Command-A and Command-C typed "a" and "c".
  - Control-A, Control-Insert and Shift-Insert selected, copied and pasted.
  - By combination (Command let go, Control and the key, Command down again): select all, copy and
    paste worked in both, and the extra presses of Command did nothing visible.
  - With the whole key given as Control and held while the keyboard moved to another window, that
    window was told Control is held. By combination it was told nothing wrong.

Not tried: a browser, Electron, an X11 app, a terminal, a layout without Latin letters, a click with
Command, a real keyboard.

## Steps, each able to land

1. The fact, and `currentPlatform` following it. *Being built, needs no answer.*
2. The renderer patch and the text fields, with the small part of checks: our apps are done, and
   Command-C no longer replaces selected text with "c". *Being built, needs no answer.*
3. The compositor's swap for PC keyboards, and the switch in Settings.
4. The translation for other apps (if chosen), terminals first as the exception, then the list of
   exceptions.
5. The web view.

## The two questions

**1. On an ordinary PC keyboard, which key should do what Command does on a Mac?**

- The key right next to the space bar, where your thumb is on a Mac (it says "Alt"). *Advised.*
- The key with the Windows logo, one further out, as a Mac does by itself with such a keyboard.

Either way a switch in Settings gives the other.

**2. In apps made by others (a browser, for instance), what should Command do?**

- The same as on a Mac: copy, paste, save, undo and the rest. The desktop passes them on in the form
  the app understands. Terminals keep Control-C to stop a program. *Advised.*
- Only copy, cut and paste.
- Nothing: those apps keep Control.
