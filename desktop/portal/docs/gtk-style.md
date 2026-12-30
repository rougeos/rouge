# The text size of GTK apps

GTK's controls are a third larger than ours, so the compositor shows GTK apps at three quarters of their size (T761, D235). Their text would then be too small. It is raised by a third first, so that it ends at our 13 px.

This page is about the program that raises it, `rouge-gtk-style`, and the switch it leaves for the compositor. It also gives apps built on libadwaita our colors, for a person who asks for them ([below](#our-colors)). How the scale works is in the compositor's README, and what was tried is in [the study](../../docs/proposals/gtk-three-quarters.md).

**It is on**, since 2026-12-24. Sandboxed apps may read the two files and cannot change them (T1188, D243).

## What it does

`rouge-gtk-style on` runs at the session's start, before the session's apps, and ends:

1. It writes our part into two files of the account's settings: `gtk-4.0/gtk.css` and `gtk-3.0/gtk.css`.
2. It writes the switch, with the names of the folders whose file is in place.

It runs again whenever the person changes how the system looks: `rouge-portal-gtk-style.path` watches `~/config/desktop/appearance.json`. The switch is then there all along, because our text stays in the files.

`rouge-gtk-style off` takes the switch away, then our part. A file with nothing else in it goes too. Qt's file below is written all the same: off is for GTK's text size.

It has no name on the bus, and nothing of an app's reaches it. The one word in its unit, `rouge-portal-gtk-style.service`, is what turns the scale on or off.

**The compositor does not wait for it.** The unit starts once the compositor is ready, and `graphical-session.target` waits for it, 5 seconds at most. So a GTK app that belongs to the session starts after that target, as its other units do. One that connects in the moment before finds no switch and keeps its own size until it ends.

**The unit may write in `~/config/xdg/config` and in the runtime folder alone.** The first is what the session gives as `XDG_CONFIG_HOME`. If the two ever differ, the program can write neither file, says so in the journal and leaves no switch.

## The two files

Our part stands at the top, between two lines of its own:

```css
/* rouge: begin: the desktop writes this part at each sign-in. Yours goes after its end, and wins. */
window, popover, tooltip { font-size: 13pt; }
/* rouge: end */
```

GTK 3's has two rules more: one for drop-down lists (below), and one for Firefox, which takes the font of its tabs from GTK 3 and is not scaled.

- **A person's own text stays**, and comes after ours, so it wins.
- **An `@import` of theirs goes on working** below our part: GTK 4 and GTK 3 take one anywhere in the file (read in `parse_at_keyword` of [GTK 4.22.0](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.22.0/gtk/gtkcssprovider.c) and [3.24.51](https://gitlab.gnome.org/GNOME/gtk/-/blob/3.24.51/gtk/gtkcssprovider.c); not tried). Sandboxed apps are not given the file it names.
- **A file is whole at every moment.** The new one is written beside it and renamed. One that is right already is not written again.
- **No link is followed**, neither for a file nor for its folder. Sandboxed apps would get nothing through one.
- **Left as it is**, with a line in the journal: a link, a file that is not text or is over 1 MB, and one where a line of ours is missing or there twice. Apps of that GTK version then keep their own size.

## Drop-down lists in GTK 3

```css
combobox button cellview { margin-top: -3px; margin-bottom: -3px; }
```

Some apps hold their drop-down lists at a fixed height, whatever the list asks for. Those built on wxWidgets do: 27 px in Tenacity and about 25 in Aegisub. Our larger text does not fit there, and was cut at the bottom. With this rule (the owner's choice, T1844) the words may use 3 px of the empty space above and below them.

What it does to a list, measured with GTK 3.24.52:

| List | Without the rule | With it | A button with the same in it |
| --- | --- | --- | --- |
| words, or a picture of up to 24 px | 36 px | 34 | 34 |
| a picture of 32 px | 42 | 36 | 42 |
| two lines | 55 | 49 | 51 |
| words, held at 25 px | cut through the words | whole down to the line they stand on | |

- **An opened list stays as it was.** Its rows are below `combobox` too in GTK's tree of styles, but not below `button`. Without that word they would go from 34 px to 28.
- **What stays cut:** the ends of g, p and y, by 3 rows of pixels of 18 in lists held at 25 px (Aegisub) and by 1 at 27 px (Tenacity); GNOME's own text size loses 6 rows of 15 at 25 px.
- **What gets tight:** a list in an app whose own style leaves no room around it, where a picture of 24 px then touches both edges (tried with a style made for it; seen in no app, and GIMP's tight lists look right).
- **Why not more than 3 px:** 4 above and 5 below would show those letters whole at 25 px, and take more from the lists of such apps.
- **GTK 4 has no such rule.** No app on it that holds a list too low is known.

## Our colors

Apps built on libadwaita take our colors while `isColoringOtherApps` is `true` in `~/config/desktop/appearance.json` ([README](../README.md#where-the-setting-lives)). It is off until the person says so (D223).

- **The colors are the design's tokens**, in `src/gtk-colors.css`. A test in the kit makes that file from `kit/design/theme.css` and holds the two equal: `node kit/packages/components/test/gtk-colors.test.mjs --write` after a token changes.
- **An app that runs follows light and dark by itself.** The file has a block for each, under `@media (prefers-color-scheme: …)`. libadwaita tells GTK what the app itself wants, so an app that is always dark gets the dark ones.
- **High contrast takes them away**, also in an app that runs: both blocks ask for `(prefers-contrast: no-preference)`.
- **A person's own accent stays theirs.** Our file holds our own yellow only. When `accentColor` is another color, the lines of the accent are left out, and libadwaita shows the nearest of its nine, as it does without our colors.
- **An app keeps an accent of its own** when it sets it as libadwaita documents it, by the variable `--accent-bg-color`. Ours are the named colors that those variables are made from. The words on it are then our dark ink, unless the app sets `--accent-fg-color` too: on a dark accent they are hard to read.
- **An app reads the file once, as it starts.** So the switch, and an accent chosen while ours is shown, act on apps opened after it.
- **What an app colors itself stays:** the page of GNOME's text editor has the colors of its own scheme, between bars in ours.
- **Not reached:** GTK before 4.20 (GNOME's runtime 48 and older), which knows no `@media` and passes over the blocks; apps on GTK 4 without libadwaita, whose own look has no such names; GTK 3.

## Qt's and KDE's apps

The same program writes `icons/rouge-look/kdeglobals` in the account's data folder (T2534): our font, our colors with the person's accent, light or dark, and the icon theme's name, made as the settings portal's answers under `org.kde.kdeglobals.*` are (`src/kde.rs`). The accent is made by the framework's rule (`kit/design/accent.md`), and words in it that could not be read on their ground are the ink. The colors are not behind `isColoringOtherApps`: Qt takes them as one of its settings (D223). A sandbox sees that folder, read only, at `/run/host/user-share/icons`, if the icons folder is there as the app starts, so the program makes it before the session's apps.

The base system's global override for sandboxed apps names it, with KDE's theme:

```
QT_QPA_PLATFORMTHEME=kde
PLASMA_INTEGRATION_USE_PORTAL=1
XDG_CONFIG_DIRS=/run/host/user-share/icons/rouge-look:/app/etc/xdg:/etc/xdg
```

**The portal answers KDE's names only while this file holds the look it serves**, byte for byte, as a plain file in a folder that is no link. An app that had the portal's dark grounds and no file wrote KDE's light words on them. So:

- At a change of the look KDE's names are gone until the file has been written, and then all of them are signaled: an app that reads at that signal finds the new file.
- A file that is deleted, or a link, takes the names away. Nothing is signaled, so a running app keeps what it was told until the next change of the look. When the file is there again they are signaled.
- The file is read by the thread that reads `appearance.json`, never for a call: an answer comes from memory, and on a slow disk it is the last one known.

The person's own `kdeglobals` is never read, written or moved.

The unit may write only the three folders, so the base system makes them for each account before the session, with these lines of the person's own `systemd-tmpfiles`:

```
d %h/config/xdg/config/gtk-3.0 0700
d %h/config/xdg/config/gtk-4.0 0700
d %h/config/xdg/data/icons 0700
d %h/config/xdg/data/icons/rouge-look 0700
``` High contrast has no colors of its own: the faint words are written as the others. Dolphin turns only in part until it is opened again (T482; the cause is not known).

## The switch

`$XDG_RUNTIME_DIR/rouge-gtk-style`, for example:

```
gtk-3.0
gtk-4.0
```

- The compositor looks at it when an app connects, and scales the apps of the versions named. What it finds then holds for as long as the app runs, as the style file does.
- It is written after our text and taken away before it, so no app is scaled without the raised text.
- Sandboxed apps do not see this folder. A program outside a sandbox could write the switch, and gain larger or smaller windows of GTK apps by it.
- No file, or anything but a plain one, is "off".

## Text and size are decided in two places

Every GTK app gets the larger text, by the file. Only the apps that the compositor recognizes are shown smaller. **One that it does not recognize has text a third too large.**

- The compositor goes by the libraries that an app has loaded at its first window (`desktop/compositor/src/toolkit.rs`). An app that also loads SDL or libdecor is left out, because those draw windows of their own.
- Apps built on wxWidgets load SDL to play sounds, and were left out by that rule until T1844. GIMP's image library, GEGL, loads plugins that need SDL, and GIMP was left out until T2091.
- Eleven more apps from Flathub were looked at on 2026-12-27, ten of them on GTK 3 and one on GTK 4: all are recognized. Darktable loads SDL as well, but only after its first window.
- The file cannot wait for the compositor: GTK 3 reads it once, as it starts, before the app has a window (read in `settings_init_style` of [3.24.51](https://gitlab.gnome.org/GNOME/gtk/-/blob/3.24.51/gtk/gtksettings.c)).

## Checks

- Unit tests in `src/bin/rouge-gtk-style.rs`: each case above, on folders of their own.
- `kit/packages/components/test/gtk-colors.test.mjs`: our colors are the design's.
- The compositor's step `app_scaled` (`desktop/compositor/test/headless-check.py`): which apps are scaled, by toolkit and by switch.
- `test/lists.py`: the heights of GTK 3's drop-down lists and the rows of pixels of their words, with the file as the program writes it and once more without the rule for them. It needs GTK 3 and Xvfb. The workflow `desktop` runs it (job `portal`).
- `test/style.py`: the units from `units/`, started by the person's own service manager between stand-ins for the compositor and for an app, with the settings folder of an account: on, off, hanging, writing where it may not, and the colors asked for and not while the session runs. It is run by hand: the workflow's machines have no such manager.
- Not checked: the unit in an image.
