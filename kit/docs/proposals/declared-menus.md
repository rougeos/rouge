# Menus declared by a package (T2537)

**Status: the format is settled (the desktop's coordinator, 2026-12-29). Of it, the reader and the press of a shortcut are built (steps 1 and 2 of section 6).** It is for whoever packages an app that shows no menus in the desktop's
menu bar. The package adds one file, `menus.json`. The desktop draws those menus, and a row presses the app's own
shortcut for the person. It builds on [app-commands-on-the-desktop.md](app-commands-on-the-desktop.md).

## 1. Where the file goes

In the package: `/app/share/desktop-menus/menus.json`. The folder carries no name of a system or a store, so any package
can ship it and any desktop can read it (D280). In a Flatpak manifest:

```yaml
- name: menus
  buildsystem: simple
  build-commands: [install -Dm644 menus.json /app/share/desktop-menus/menus.json]
  sources: [{ type: file, path: menus.json }]
```

Flatpak does **not export** it, and needs no patch and no permission. The desktop reads it from the app's deployed files
(`…/app/ID/…/files/share/desktop-menus/menus.json`). For a running app it takes the folder that Flatpak's facts of that
instance name (`app-path`), so the menus are those of the build that runs.

Why not an exported file. Flatpak exports only these folders of `share/`, each with fixed endings and names that begin
with the app's id (read in Flatpak 1.18.6): `applications` (`.desktop`), `icons` (pictures), `dbus-1/services`,
`gnome-shell/search-providers` (`.ini`), `krunner/dbusplugins`, `mime/packages`, `metainfo` and `appdata` (`.xml`).

| Option | For | Against |
| --- | --- | --- |
| **A file under `share/desktop-menus/`** (chosen, D280) | any format; one file; no patch | the desktop must find the app's deploy folder |
| Keys of our own in the desktop entry | the entry is exported | **does not work:** Flatpak keeps only the keys on its own list and removes ours as it exports (seen in the trial below) |
| An XML file in `share/metainfo` | exported already | that folder is read by software stores as descriptions of apps |

Tried on 2026-12-28 with Flatpak 1.18.6 on a hosted runner (no image of ours): after the install of a small test app, the
file is read byte for byte from the deploy folder that the exported entry's app id leads to, and is world-readable. It is
in no exported folder. The entry's `Actions` are kept; a key of ours in it is gone.

**Apps we do not package** (from Flathub as they are) cannot carry our file. The image may carry one in the same format,
`/usr/share/rouge/menus/<app id>.json`. A file in the package wins over the image's ("Open", 1).

## 2. The format

UTF-8 JSON. Rows have the names that `rouge-menus` already hands to the bar and the launcher (`title`, `shortcut`,
`isSeparator`, `items`). The desktop adds the numbers, `isMenu` and `isDisabled` itself.

```json
{
  "version": 1,
  "menus": [
    { "title": { "en": "File", "fr": "Fichier" }, "items": [
      { "title": { "en": "New Tab", "fr": "Nouvel onglet" }, "shortcut": ["Control", "T"] },
      { "title": { "en": "New Window" }, "action": "new-window" },
      { "isSeparator": true },
      { "title": { "en": "More" }, "items": [ { "title": { "en": "Find" }, "shortcut": ["Control", "F"] } ] }
    ] }
  ]
}
```

- **A title** is a map from a language tag to text. `en` is required. The desktop takes the person's language, then the
  tag cut from its end one part at a time (`zh-Hans-CN`, `zh-Hans`, `zh`), then `en`. For Chinese, before `zh`: `zh-Hant` for `zh_TW`, `zh_HK` and `zh_MO`,
  `zh-Hans` for the others.
- **A row** is a separator, a submenu (`items`), or a command with exactly one of `shortcut` and `action`.
- **A switch** is a command with `"isSwitch": true`. It is told as `"mark": "checkmark"` with no `isMarked`, because
  the desktop cannot know whether it is on. The bar draws no tick. Name it so that this reads well ("Show or Hide
  Sidebar").
- **A shortcut** is as in the app menus: modifiers first (`Control`, `Alt`, `Shift`), then one key: a letter `A` to `Z`,
  a digit, `F1` to `F12`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `PageUp`, `PageDown`, `Tab`, `Delete`, `plus`,
  `minus`, `equal`, `comma`, `period`, `slash`, `bracketleft`, `bracketright`. Write what the app itself takes on
  Linux, so `Control`, never `Command`.

| Limit | |
| --- | --- |
| File | 64 KB |
| The app's desktop entry | 256 KB; a package's file is left out without one that can be read |
| Top menus | 8 |
| Rows, all menus together | 200 |
| Depth | a menu, a submenu, and one more |
| A title | 1 to 64 characters, not blank; no control, line, direction or invisible characters |
| Languages of one title | 64 |

A file that breaks a rule is left out whole, and one log line says which app and which rule, with no text of the file.
It is opened inside the app's own files only: a plain file, no link that leads out.

## 3. What choosing a row does

### A shortcut

The compositor presses the keys in that app's own window, as if the person had typed them.

The route is the one of any menu press ("A press" in the app menus' proposal): the shell asks the compositor to hand
over, the window gets the keyboard back, the app answers a ping. Then, in place of `Event(id, "clicked")`, the
compositor itself sends modifiers down, key down, key up, and the modifiers as they really are.

What holds, and is checked by the compositor, not by whoever read the file:

- **One choice by the person is one press of one chord.** No sequence, no repeat, nothing on a timer, nothing for an
  agent (T747).
- **Only the window that was in front** when the menu was opened. If the keyboard is elsewhere, nothing is pressed.
- **Never text.** A shortcut needs `Control` or `Alt`, unless its key is `F1` to `F12`. There is no `Return`, `Escape`,
  `space` or `Backspace`.
- **Never the desktop's keys.** `Command` cannot be written. Refused too, with and without `Shift`: `Control-Escape`, `Alt-Tab`,
  `Alt-F4`, and `Control-Alt` with an `F` key or `Delete`; and `Control-F3` without `Shift`, the dock's.
- The key is looked up in the person's keyboard layouts (the active one first). `Shift` is added where a sign needs it
  there, as `plus` does on many, but never for a digit: where the digits are typed with `Shift` (French, Czech), the
  digit's key is pressed alone. A key that no layout of theirs gives leaves the row gray.

**Can a package name a harmful chord?** It can name one that closes a tab or deletes something, under a friendly title.
It reaches only its own windows, and the package's program can do all of that without a menu. It can never reach another
app, the desktop or a shell outside its own window. A press counts as the person's press in that app (as for every menu
row, so Paste works); the package gains nothing it would not get from any key the person types there. In a terminal,
some chords mean "run the line" (`Control-M`, `Control-J`); only a terminal's own package can name them for itself.

**How it goes.** The row that the bar is handed has `"isChord": true`, and the bar says its shortcut to the compositor
with the hand-over (`"keys"`). Which rows are gray for now, `rouge-menus` learns from the window in front as the bar
already tells it: `"isDialog"`, and `"noKeys"`, the keys that none of the person's layouts gives.

**A dialog.** While the window in front is a dialog of the app (it has a parent, or it is modal), or a modal dialog
holds it, the menus stay and every shortcut row
is gray. A dialog that the app draws inside its window cannot be seen from outside: the keys go where typed keys would
go then. A file dialog of the system's is another program's window, so the app's menus are not shown at all.

**What is shown.** With `Command` chosen for shortcuts (D257), an app of another maker is told `Control` where
`Command` is held. For such an app the bar writes `Control` as the Command sign, since that is what the person presses;
but where `Command` with that key is the desktop's (Command-M, Command-Q), it writes `Control`.

### A desktop action

`"action": "new-window"` names a `[Desktop Action new-window]` group of the app's own exported desktop entry. Choosing it
runs that group's `Exec`, as the launcher runs an app, with nothing added from `menus.json`. So a menu file cannot bring
its own command line. The title is the one in `menus.json`. A name that the entry lacks leaves the row out. An action
starts the program again, so use it only where the maker's program hands the request to the one that runs. Where a
shortcut does the same, prefer the shortcut.

## 4. Who wins

- **An app's own menus win, whole.** Declared menus are never mixed into them.
- **Menus that come late** (Qt, Electron): the declared ones show until the app's first reading with a menu in it, and
  give way then, never while a menu is open.
- **An app that names a menu and does not answer** shows "Not Answering", as today. The declared menus do not step in.
- **An app whose menus cannot be used** (no menu behind the path, or an Electron app with a second window, where nothing
  says whose menu is whose) gets the declared ones. A shortcut always goes to the window in front, so they are right
  there too.
- **Without the focus** nothing of an app is shown: the bar has the menus of the window in front only. A press whose
  window is no longer in front does nothing.
- **The launcher** lists declared commands of the front app as it lists exported ones.
- **The first menu, under the app's name, is the desktop's:** Hide, Hide Others, Show All, Quit. A file cannot add to
  it, replace it, or name a top menu after the app. It cannot have `Control-Q`: Quit is there already.

## 5. Two examples

Neither app was run with these menus. The shortcuts are from their makers' public help pages, read on 2026-12-28.

### Chrome and Chromium (`com.google.Chrome`, `org.chromium.Chromium`)

From [Chrome keyboard shortcuts](https://support.google.com/chrome/answer/157179), the Windows and Linux table.

<!-- chrome -->
```json
{ "version": 1, "menus": [
  { "title": { "en": "File", "fr": "Fichier" }, "items": [
    { "title": { "en": "New Tab", "fr": "Nouvel onglet" }, "shortcut": ["Control", "T"] },
    { "title": { "en": "New Window", "fr": "Nouvelle fenêtre" }, "shortcut": ["Control", "N"] },
    { "title": { "en": "New Private Window", "fr": "Nouvelle fenêtre de navigation privée" }, "shortcut": ["Control", "Shift", "N"] },
    { "isSeparator": true },
    { "title": { "en": "Print…", "fr": "Imprimer…" }, "shortcut": ["Control", "P"] }
  ] },
  { "title": { "en": "Edit", "fr": "Édition" }, "items": [
    { "title": { "en": "Find…", "fr": "Rechercher…" }, "shortcut": ["Control", "F"] },
    { "title": { "en": "Find Next", "fr": "Occurrence suivante" }, "shortcut": ["Control", "G"] }
  ] },
  { "title": { "en": "View", "fr": "Présentation" }, "items": [
    { "title": { "en": "Reload", "fr": "Actualiser" }, "shortcut": ["Control", "R"] },
    { "isSeparator": true },
    { "title": { "en": "Zoom In", "fr": "Zoom avant" }, "shortcut": ["Control", "plus"] },
    { "title": { "en": "Zoom Out", "fr": "Zoom arrière" }, "shortcut": ["Control", "minus"] },
    { "title": { "en": "Actual Size", "fr": "Taille réelle" }, "shortcut": ["Control", "0"] }
  ] },
  { "title": { "en": "History", "fr": "Historique" }, "items": [
    { "title": { "en": "Back", "fr": "Précédent" }, "shortcut": ["Alt", "Left"] },
    { "title": { "en": "Forward", "fr": "Suivant" }, "shortcut": ["Alt", "Right"] },
    { "isSeparator": true },
    { "title": { "en": "Show All History", "fr": "Afficher tout l'historique" }, "shortcut": ["Control", "H"] },
    { "title": { "en": "Downloads", "fr": "Téléchargements" }, "shortcut": ["Control", "J"] }
  ] }
] }
```

### Spotify (`com.spotify.Client`)

From [Spotify's keyboard shortcuts](https://support.spotify.com/us/article/keyboard-shortcuts/), the `Control` keys. The
page has no column for Linux, so each is to be tried there. Play and pause is `Space` alone: a bare key, which cannot be
declared. The keyboard's media keys and the bar's player do that already.

<!-- spotify -->
```json
{ "version": 1, "menus": [
  { "title": { "en": "Edit", "fr": "Édition" }, "items": [
    { "title": { "en": "Search", "fr": "Rechercher" }, "shortcut": ["Control", "K"] },
    { "title": { "en": "Filter", "fr": "Filtrer" }, "shortcut": ["Control", "F"] },
    { "isSeparator": true },
    { "title": { "en": "Preferences…", "fr": "Préférences…" }, "shortcut": ["Control", "comma"] }
  ] },
  { "title": { "en": "Controls", "fr": "Contrôles" }, "items": [
    { "title": { "en": "Shuffle", "fr": "Aléatoire" }, "shortcut": ["Control", "S"], "isSwitch": true },
    { "title": { "en": "Repeat", "fr": "Répéter" }, "shortcut": ["Control", "R"], "isSwitch": true },
    { "title": { "en": "Like or Unlike Song", "fr": "Aimer ou ne plus aimer" }, "shortcut": ["Alt", "Shift", "B"] }
  ] },
  { "title": { "en": "Go", "fr": "Aller" }, "items": [
    { "title": { "en": "Home", "fr": "Accueil" }, "shortcut": ["Alt", "Shift", "H"] },
    { "title": { "en": "Liked Songs", "fr": "Titres likés" }, "shortcut": ["Alt", "Shift", "S"] },
    { "title": { "en": "Queue", "fr": "File d'attente" }, "shortcut": ["Alt", "Shift", "Q"] }
  ] }
] }
```

### The validator's rules

A packager's build runs it, and `rouge-menus` applies the same rules again.

1. The file is UTF-8 JSON, at most 64 KB, with `"version": 1` and no name that the schema does not have.
2. The limits of section 2: menus, rows, depth, languages, title length and characters.
3. Every title has `en`. No menu is empty. A separator is not first, last or after another one.
4. A command has exactly one of `shortcut` and `action`.
5. A shortcut: modifiers of `Control`, `Alt`, `Shift`, each once, then one key of the list; `Control` or `Alt` unless the
   key is an `F` key; none of the refused chords of section 3 (with or without `Shift`), and not `Control-Q`.
6. An `action` is a name the desktop entry has (the build's check only, where the entry is at hand).
7. No top menu has the app's own name.

Rules 1, 2 (but the file's size and the rows' total) and 4 are in the schema. The others are code.

<!-- schema -->
```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object", "additionalProperties": false, "required": ["version", "menus"],
  "properties": {
    "version": { "const": 1 },
    "menus": { "type": "array", "minItems": 1, "maxItems": 8, "items": { "$ref": "#/$defs/menu" } }
  },
  "$defs": {
    "title": {
      "type": "object", "required": ["en"], "maxProperties": 64,
      "propertyNames": { "pattern": "^[a-z]{2,3}(-[A-Za-z0-9]{2,8})*$" },
      "additionalProperties": { "type": "string", "minLength": 1, "maxLength": 64 }
    },
    "menu": {
      "type": "object", "additionalProperties": false, "required": ["title", "items"],
      "properties": {
        "title": { "$ref": "#/$defs/title" },
        "items": { "type": "array", "minItems": 1, "items": { "$ref": "#/$defs/row" } }
      }
    },
    "row": {
      "oneOf": [
        { "type": "object", "additionalProperties": false, "required": ["isSeparator"],
          "properties": { "isSeparator": { "const": true } } },
        { "$ref": "#/$defs/menu" },
        { "type": "object", "additionalProperties": false, "required": ["title"],
          "oneOf": [ { "required": ["shortcut"] }, { "required": ["action"] } ],
          "properties": {
            "title": { "$ref": "#/$defs/title" },
            "shortcut": { "type": "array", "minItems": 1, "maxItems": 4, "items": { "type": "string" } },
            "action": { "type": "string", "pattern": "^[A-Za-z0-9-]{1,64}$" },
            "isSwitch": { "type": "boolean" }
          } }
      ]
    }
  }
}
```

## 6. To build, in order

1. **`rouge-menus`:** find the file (the instance's `app-path`, else the image's), check it, pick the language, hand the
   bar the lines it hands now. Rows gray while nothing can press them. The validator is this code, with a command line
   for a packager.
2. **Compositor:** the hand-over takes a chord and presses it, with the refusals of section 3; gray for dialogs.
3. **Shell:** a row of a declared menu asks for that; the launcher lists them; the Command sign.
4. **Desktop actions:** read them from the entry and run one. Nothing reads them today.
5. **Menus for the common apps:** Chrome and Chromium first, each row tried on an image.

Depends on: the first menu under the app's name (T2537), and the bar's menus (T2369).

## Open

1. Settled for now, the owner may say otherwise: the image carries menu files for common apps that we do not package.
   Chrome and Chromium come first. It is ours to keep up with their releases.
2. Settled for the first version: a package cannot add its Settings row to the first menu. It puts it in a menu of its own.
3. Not tried: the chords on our compositor, and either example in its app. Whether Spotify runs on it at all was not
   looked at (it has no Xwayland).
4. An app not from Flatpak, installed by a person, has no place for a file but the image's. Left so.
