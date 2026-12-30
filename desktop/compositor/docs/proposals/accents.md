# Accents for everybody, and a held letter that offers its accents (T2693)

A trial and a proposal for D481, the owner's decision on task T332 (its record lands with the menu's look, T2699).
Nothing here is built. The trial's code was test-only and is in the branch's history, not in the tree.

## The answer

- **Offering text input to everybody leaves typing as it is**, if keys stay keys: the desktop makes accents only for
  apps that leave them to it (GTK 4). One case is worse, in GTK 4 only: an app that stands still for more than a second.
- **A held letter can offer its accents** in GTK 3, GTK 4, Qt 6, Firefox, Chromium and Electron, with one request: delete the
  letter and commit the accented one together.
- **Our own apps get typed text only, for now.** Our framework ignores the delete and does not send the words round the
  caret.
- **Terminals keep a held key repeating.** They get typed text only.
- **Some places lose the chosen accent** and keep the plain letter: web editors that make their text from `keydown`.
  No letter was lost or doubled in a plain field of the six toolkits above.

| App | Offered: typing and order | Held letter, delete and commit | Gets |
| --- | --- | --- | --- |
| GTK 3 | as today | yes | menu |
| GTK 4 | as today, but for an app stopped 1.5 s; vim mode works | yes (1) | menu |
| Qt 6 | as today, order faults included | yes | menu |
| Firefox, Chromium, Electron | as today | yes; not in an editor built on `keydown` | menu |
| LibreOffice | not measured (3) | not measured (3) | not known |
| Our framework | as today | no: the delete is ignored, "eé" | typed text |
| Konsole | as today | no: "eé" | typed text |
| Xfce's terminal, GNOME Console | as today (2) | no: a delete stops them | typed text |
| foot, Alacritty, kitty | not offered; as today | not offered | typed text |
| SDL programs and games | not offered; as today | not offered | keys |

(1) Measured while the desktop still sent GTK 4's letters as text, not with keys kept as keys.
(2) Console's order was not measured. It takes text input and says it is a terminal.
(3) The test could not read the document back: its reading script ended as it set Writer up. Offered text input and
asked, Writer gives a caret and sends surrounding text, so the menu would open; what a delete does there is not known.
In T1594's trial an emoji typed as a key reached it.

## How it was tried

Hosted arm64 machines, the compositor with no screen, Fedora 44's packages: GTK 4.22, GTK 3.24, Qt 6.11, Firefox 162,
Chromium 159, Electron 45, LibreOffice Writer, our framework's text field, the terminals foot, Alacritty, kitty, Konsole,
Xfce's and GNOME Console, gVim, Kate, GNOME's Text Editor, a small SDL 2 program. Keys were real key codes on "US,
international" with a Compose key. Three setups:

- **none:** nothing offered, a person without a typing method today;
- **leaves:** offered, keys stay keys (proposed);
- **all:** offered, and the desktop sends every letter as text in every app.

## Part 1: offered to everybody

Ten cases (plain, Shift, dead key and letter, dead key and space, Compose, AltGr, Backspace, shortcut, caret moved, 35
letters at once), a held key, and a dead key in a password field came out the same in all three setups in every app
tried (LibreOffice gave no result). One difference, seen once: with nothing offered, Qt 6's password field got "b" for "éb"; with it offered, "éb".

**GTK 4 is the exception to "keys stay keys".** Once it is offered text input, the desktop today sends it every
letter as text (so for a person with a typing method now). Text Editor's vim mode then does nothing: `x j x :w` left
the file as it was. A second trial sent letters as keys and only the made accents as text: the ten cases and 50 tries
at each speed were right, as was 20 of 20 with the app stopped 0.4 s; stopped 1.5 s, which is past the 1 s the desktop
waits for an app to read a key, all 20 were out of order. Vim mode works under it: the same `x j x :w` gave the three
shortened lines.

**Order.** The string "étésa©b " (two dead keys and a Compose) was typed 50 times at each of three speeds, and 20 times
with the app stopped for 0.4 and 1.5 seconds. Wrong results:

| App | 40 ms apart | 5 ms apart | All at once | App stopped |
| --- | --- | --- | --- | --- |
| GTK 4, GTK 3, Firefox, Chromium, Electron, ours (all setups) | 0 | 0 | 0 | 0 |
| Qt 6, none and leaves | 0 | 0 | 29 and 28 of 50 | 20 of 20 |
| Qt 6, all | 0 | 0 | 0 | 0 |
| Konsole, none (30 tries) | 0 | 0 | 2 of 30 | not run |
| foot, Alacritty, kitty (20 tries), Xfce's terminal (30) | 0 | 0 | 0 | not run |

GTK 4 was out of order in earlier figures and no longer is. Qt 6 still is, with or without the offer: it composes
accents late by itself.

**Cost.** Key to the app's report (median), and the app's processor time for 1500 keys and its memory after them. The
compositor's own time and memory did not change with the setup.

| App | none | leaves | all | Processor, none / leaves | Memory, none / leaves |
| --- | --- | --- | --- | --- | --- |
| GTK 4 | 0.41 ms | 0.33 | 0.33 | 3.1 / 3.4 s | 274 / 274 MB |
| GTK 3 | 0.39 | 0.46 | 0.38 | 7.3 / 7.4 | 82 / 76 |
| Qt 6 | 0.53 | 0.48 | 0.45 | 1.8 / 1.9 | 60 / 61 |
| Firefox | 4.8 | 4.3 | 4.4 | 19.8 / 19.2 | 1180 / 1198 |
| Chromium | 4.0 | 4.2 | 2.8 | 18.5 / 19.3 | 484 / 487 |
| Electron | 3.8 | 3.7 | 2.3 | 15.2 / 15.0 | 411 / 410 |
| Ours | 0.39 | 0.38 | 0.53 | 2.9 / 2.4 | 156 / 153 |

**Why not "all".** It puts Qt 6 in order. But a web page no longer learns which key was pressed: `keydown` says
"Process" in Firefox and nothing in Chromium. An editor that reads keys then gets nothing at all, and pages with
shortcuts on letters stop working. So: keys stay keys.

**What an app learns that it does not today.** With "leaves", an app other than GTK 4 learns only that the desktop has
text input; it sends nothing until the desktop asks for its field, which is when the menu would open or the emoji
picker is used. It can tell from that that a letter was held. GTK 4 is asked all the time, as with a typing method
today.

**What the desktop learns, and drops.** When asked, an app says where its caret is, what kind of field it is, and often
the text round the caret (up to 4000 bytes; GTK 4 sends it at every key; a password comes as dots from GTK). The
compositor keeps one yes or no from it, "the character before the caret is the held letter, and nothing is selected",
and drops the text as it arrives. Nothing is logged.

## Part 2: a held letter

### The rule

1. A letter that has accents for this person goes to the app at once, as today.
2. If it is still held after 250 ms, the desktop asks the app for its field (20 ms or less).
3. The menu is allowed if the app answers, its field is not a terminal, password or PIN, and the yes or no above is yes.
   If not, nothing is done and the app repeats the letter as today.
4. If allowed, just before the repeat delay (600 ms) the desktop sends the app the release of the key. The app stops
   repeating, exactly as after a tap. At 600 ms the menu opens.
5. A number, a click, or arrows and Return: delete the letter and commit the accented one, in one `done`. The desktop
   takes these keys. Escape or any other key closes the menu and leaves the letter; a typing key then goes to the app.
   Letting go does not close it.

No menu, and the key repeats: with Control, Option or Command held; while a typing method is on; digits, arrows,
Backspace and letters with no accents; apps not offered text input (games, SDL, X11 programs, unknown toolkits, the
terminals foot, Alacritty and kitty); the lock screen. The launcher is an ordinary field and gets the menu.

### Why delete and commit

Five tries each, plain field, the field asked as the menu opens. "Stopped" is the app standing still as the choice is
made, with a letter right behind.

| Way | GTK 4 | GTK 3 | Qt 6 | Firefox | Chromium, Electron | Ours | Konsole |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Delete and commit: end, middle, selection, typing on | yes | yes | yes | yes | yes | **no** (é is added after e) | **no** |
| Backspace key, then text at once | yes | 1 to 4 of 5 | 0 to 2 | 1 to 2 | yes | yes | 0 to 1 |
| Backspace key, then text 150 ms later | yes | yes | yes | yes | yes | yes | yes |
| Letter held as unfinished text until the choice | yes | yes | yes | yes | yes | yes | yes |

- **A Backspace key** also goes to shortcuts and to editors that read keys, and needs a wait no one can size.
- **Unfinished text** works everywhere, but the letter does not arrive at once, no `keydown` is sent for it, and every
  press of such a letter would have to ask for the field first. Editors that read keys lose the letter itself.
- **An app that stands still** as the choice is made, with a letter right behind: delete and commit was right 10 of 10
  in GTK 3, Qt 6, Firefox and Chromium, once the field had been asked. The Backspace key was wrong 10 of 10 in the
  first three. GTK 4 was not tried this way. If the field was not asked before the app stopped, the é was dropped and
  "e" stayed.
- **An app that ignores the delete** (our framework, Konsole) shows both letters: "eé".
- **It breaks Xfce's terminal and GNOME Console** (both VTE): after `delete_surrounding_text` they take nothing more
  (Console's process ends). Terminals send no surrounding text, so the rule never sends it to them. The emoji picker
  must not either.

Undo after it gives back "e" (GTK 4, Qt 6), or takes the é and then gives back "e" (Firefox, Chromium). GTK 3's entry
has no undo.

**Stopping the repeat.** Sending the release early changes only that app and that press. The other way, telling apps a
repeat rate of 0 (`wl_keyboard.repeat_info`), was honoured by all tried toolkits, but it changes every keyboard of
every app for a moment. The early release itself was not measured; to the app it is a tap.

**Where the menu stands.** Every app offered gave a caret. Where none is given, the menu stands at the bottom middle of
the window.

### Web pages and programs whose letters are commands

| Page or program | With delete and commit |
| --- | --- |
| Plain field, and an editor built on `beforeinput` | right |
| Editor that makes its text from `keydown` (a worst case written for the trial) | the é shows and is lost with the next key; "e" stays |
| A field that completes the word and selects the rest | GTK 3 and Qt 6 report a field that the rule refuses: no menu. Sent anyway: GTK 3 doubles the e, Qt 6 does nothing, Chromium is right, Firefox puts é before the completion |
| gVim, Kate in vi mode | take text input; their field stays on in command mode |

- Real web editors (CodeMirror, Monaco, ProseMirror, online documents) were not tried.
- **A command mode cannot be known.** gVim and Kate report a field and a caret in command mode as in insert mode.
- **The vim motions h j k l are mostly safe.** In the common list and in most languages none of them has an accent.
  Latvian has k and l; Polish and Slovak have l; Maltese has h. Vim in a terminal never gets the menu.
- **No list of programs, and no setting for one app, is proposed.** The one setting turns the menu off everywhere. A
  per-app setting can come if people ask.

## Which letters

[`data/accent-letters.json`](../../data/accent-letters.json), made by `data/accent-letters.py` from Unicode CLDR 48
(`common/main`, the main letters of 30 languages; Unicode License v3, in [`data/NOTICE`](../../data/NOTICE)).

For a held letter: what the person's languages have, in their order, then the keyboard layout's language, then a common
list; no letter twice; the first nine. None: no menu. A capital offers capitals (the capital of ß is ẞ).

The common list (our choice, close to the Mac's): a àáâäæãåā, c çćč, e éèêëēėę, i íìîïīį, n ñń, o óòôöœøõō, s ßśš,
u úùûüū, y ýÿ. Some languages put their own first:

| Language | Its own letters |
| --- | --- |
| French | à â æ, ç, é è ê ë, î ï, ô œ, ù û ü, ÿ |
| German | ä, ö, ß, ü |
| Spanish | á, é, í, ñ, ó, ú ü |
| Portuguese | á à â ã, ç, é ê, í, ó ò ô õ, ú |
| Polish | ą, ć, ę, ł, ń, ó, ś, ź ż |
| Czech | á, č, ď, é ě, í, ň, ó, ř, š, ť, ú ů, ý, ž |

Vietnamese is left out (17 accented forms of a; a typing method does it better). Cyrillic and Greek are not in it yet.

## Settings

- **When a letter is held:** "Show accents" (default) or "Repeat it". Settings > Keyboard; `isHeldLetterMenu` in
  `keyboard.json`, written through `keyboard.settings`.
- **The accent key, then the letter** is part of the keyboard layout and the Compose key, on the same page. It has no
  switch of its own and works beside the menu.

## The emoji picker (T876, T1594)

It can commit text into GTK 4, GTK 3, Qt 6, Firefox, Chromium, Electron and our own apps. Typing it as a
key (text-insert.md, section 13) stays for programs that take no text input: foot, Alacritty, kitty, SDL and games.
Chromium was the one engine where typing as a key fails, and it takes text.

## Order of building

| # | What | Size |
| --- | --- | --- |
| 1 | Offer text input to everybody with a tried toolkit, keys staying keys; order cases in the compositor's check | small |
| 2 | Keep the one yes or no from surrounding text, drop the rest | small |
| 3 | Our framework: take `delete_surrounding_text`, send surrounding text (area `kit`, below) | not sized |
| 4 | The held letter: the timer, the early release, the rule, delete and commit, the menu's keys; letters from the data file | medium |
| 5 | The menu as designed (T2699) | medium |
| 6 | The setting and its row in Settings > Keyboard | small |

## What our own apps need

A task for area `kit`: **our text fields take `delete_surrounding_text` and send the text round the caret.**

The smallest example: a window with one `TextInput`, text input offered. Type "cafe". The desktop sends
`delete_surrounding_text(1, 0)`, `commit_string("é")` and `done`. The field should read "café". It reads "cafeé".
It also never sends `set_surrounding_text`, so the desktop's rule opens no menu there.

Where it lies: a plain window hears the input method through winit, whose events in the version we build have no
delete and no way to send surrounding text. Shell surfaces (the launcher, the bar) have their own text input code in
our fork of the renderer. Both need it. Until then our apps get no menu.

## Open for the owner

- **Qt 6 apps** can put accent-key letters out of order when typed all at once or while the app stands still, today and
  with this. Accept it, or look for a way for the desktop to compose for Qt only.
- **A field that completes words** (an address bar) repeats the letter and shows no menu. Accept it?
- **Editors that read keys themselves** keep the plain letter. Accept it, with the setting as the way out?

## Not tried

A real screen and keyboard; the delete and commit in GTK 4 with keys kept as keys, and our framework's shell surfaces;
X11 programs; real web editors and sites; the launcher itself; JetBrains, Emacs; a password
field inside our own apps with the menu; right-to-left fields; the early release of a key.
