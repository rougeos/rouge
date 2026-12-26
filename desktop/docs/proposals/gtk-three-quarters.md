# GTK apps at three quarters of their size: the trial

Status: a trial in our compositor (task T761), off by default. Nothing here is on for anyone.

The decision it tries is [D235](../../../decisions/D235-gtk-apps-at-three-quarters.md): the compositor shows GTK apps at three quarters of their size, with their font raised so that text keeps the system's size. The study before it, with every size measured, is [other-toolkits-size.md](other-toolkits-size.md).

Every claim is marked:

- **(T)**: tried and measured by us, on our compositor (see "How it was measured");
- **(P)**: a primary source, linked;
- **(U)**: not verified.

## In short

- **It works, and GTK 4 loses nothing.** At three quarters, every pixel of a GTK 4 or libadwaita window is the one GTK draws by itself at that scale (T).
- **GTK 3 is softer** at a display scale of 1 and at 2: its text edges are a fifth to a quarter less steep. The owner is to see it before anything ships.
- **It is all ours.** One new file and small changes in ten others, no patch of the library. A frame's time changes by less than one run differs from the next (T).
- **Browsers should not be scaled:** their pages would shrink with them. Whether the raised font reaches them depends on how it is raised, and Chromium can be kept out of it entirely (T).
- **My answer: go,** with GTK 3 at scale 1 as the owner's to judge. The next steps are at the end.

## How it works

A scaled app does not know it is scaled. It keeps its own points, opens at the size it wants, and is told a display scale of three quarters of the screen's. The compositor converts at the window's edge, both ways.

- **What goes to the app** is in the app's points: the sizes it is asked for, the area its menus may use, the pointer, scroll distances and gestures.
- **What comes from the app** is turned into ours: its size, its least and largest size, the place of its menus.
- **Its picture** is drawn one for one. An app told 1.5 draws at 1.5, and each of its pixels is one pixel of the screen.

Inside the compositor a scaled window is a window like any other, in our points. Placing, lining up, maximizing and the frame need nothing of their own.

The factor belongs to the app's connection, so all of its windows and menus have it. It is set from the app's id before its first size is asked, so the window never opens large and then shrinks.

**The factor is moved to what the protocol can say.** Wayland gives a scale in 120ths (P, [fractional-scale-v1](https://wayland.app/protocols/fractional-scale-v1)). At 1.25, three quarters would be 112.5 of them. The app is told 113, and the compositor draws at 113 too: 0.753 of its size in place of 0.75.

**Ours, not a change of the library.** Smithay, which our compositor is built on, has a scale per client. It leaves out window sizes, menus and the fractional scale, and it rounds each surface to whole points of ours, which makes text soft at scale 2 whenever a window's size is not even (P, [its source at our pin](https://github.com/Smithay/smithay/blob/82b88fd40dfe0c15bf2823d20964082911909d1c/src/wayland/compositor/mod.rs)). The trial does not use it and patches nothing.

## Sharpness

**GTK 4 and libadwaita: no softness is added.** At 1, 1.25, 1.5 and 2, the window and its open menu were compared with the same app on a screen of that smaller scale, where it draws by itself. Not one pixel differs (T).

**The words in GTK 4's buttons had lost their top row, with our scale or without it.** The owner saw it in the pictures.

- GTK 4 draws letters stretched to whole rows of pixels (hinting "slight", its own choice). It reckons a text's box from the letters unstretched, so at some sizes a whole row of theirs is outside the box (S, GTK 4.22.5: `gsk_get_glyph_string_extents` and `gtk_widget_update_pango_context`). Where GTK cuts to the box, the row is lost.
- At a scale of 2, in pixels missing from the top of the B, which is 2.2 thick in GTK 4's own button and 3.3 in libadwaita's (M):

| | Not scaled, before | Three quarters, before | Both, now |
| --- | --- | --- | --- |
| GTK 4, drawn with OpenGL | 1.01 | 1.01 | 0 |
| GTK 4, drawn with Cairo | 0.76 | 1.25 | 0 |
| libadwaita, drawn with OpenGL | 1.03 | 1.02 | 0 |
| libadwaita, drawn with Cairo | 0 | 0.08 | 0 |

- **Our settings service now asks GTK for letters as the font has them** (`font-rendering` "manual", `font-hinting` "none"), as our own apps draw them. `desktop/portal/test/letters.py` fails with the old values in 10 of 40 sizes and passes with the new in all.
- Left: with Cairo, which GTK uses where there is no OpenGL, a third of a pixel at the top of the unscaled GTK 4 button at 1.25. It was whole there before.
- GTK 3 reads the second value too. Its letters are no longer stretched either, and none was cut before or after.
- Browsers, measured with the store's Firefox 162 and Chromium 159 at 1, 1.25 and 2 (M): Chromium's page text is the same to the pixel. Firefox's letters, in pages and in its own interface, have top and bottom edges 6 to 11 % less steep: plain when enlarged, faint at true size. The coordinator accepted it on 2026-12-24, since our own apps draw text that way. The portal is not told which app asks, so GTK 4 cannot have other values than Firefox.

**GTK 3 is softer.** It knows whole scales only. It draws at 1 or at 2, and the compositor shrinks the picture.

How steep the edges of its text are (1 is a step within one pixel; "How it was measured"):

| Display scale | GTK 3 unscaled, our font | GTK 3 at three quarters | How it is drawn |
| --- | --- | --- | --- |
| 1 | 0.70 | 0.52 | at 1, shrunk to 0.75 |
| 1.25 | 0.63 | 0.69 | at 2, shrunk to 0.94 |
| 1.5 | 0.56 | 0.64 | at 2, shrunk to 1.125 |
| 2 | 0.66 | 0.53 | at 2, shrunk to 1.5 |

(T.) For comparison, GTK 4 at three quarters measures 0.61 to 0.64 at every scale. At 1.25 and 1.5, GTK 3 is shrunk even without us, and the smaller size happens to suit it. At 1.25 it is shrunk by more than half, where smoothing reads only some of the pixels, so its number may flatter it; in the pictures it reads well.

**A way to better GTK 3 at scale 1, not tried (U).** It draws at the whole number the screen gives it, not at the scale told for its window. Told 2 on a screen of 1, it would draw twice the pixels and be shrunk from there, as at 1.25. That needs a screen described differently to each app, which the library does not offer apart from its own client scale.

The software renderer had a fault here, found by the trial and fixed: it shrank a GTK 3 window by leaving pixels out, since it has one filter for enlarging and shrinking and ours was set for enlarging (T; P, [its source](https://github.com/Smithay/smithay/blob/82b88fd40dfe0c15bf2823d20964082911909d1c/src/backend/renderer/pixman/mod.rs)). Only scaled apps are changed. An app that is not scaled and draws at twice the screen's scale is still shrunk that way on that renderer.

## Using it

Tried in real windows of GTK 4, libadwaita and GTK 3, at 1, 1.5 and 2 (T):

- a press on a button, and a menu opened, reach the right place; in GTK 4 and libadwaita a menu's item does too;
- typing in a field;
- a window's edge dragged 60 points makes it 60 points wider, and the other edge stays;
- a window moved by its bar follows the pointer;
- the screen's scale changed while the app is open: it draws at the new one, and its window stays as large in points (2 points larger at 1.25, where the factor is 0.753);
- text selected by a drag, tried at 1: from the middle of a field's text to past its end, the same letters are selected as in a window that is not scaled.

The compositor's own check covers the same with a small client, and more: menus kept on the screen, a press held outside the window, scroll distances, maximized and fullscreen to the last pixel and back. It passes on both renderers (T).

## What it costs

- **Code:** one new file, 362 lines of code without its comments and tests, and about 150 changed lines in ten others. All in our compositor.
- **A frame:** next to nothing. A whole frame, scaled against unscaled at the same number of pixels, medians in ms (T):

  | Machine, renderer | Scaled | Unscaled |
  | --- | --- | --- |
  | Build machine, software, two runs | 0.93; 0.89 | 0.92; 0.98 |
  | Build machine, OpenGL without a GPU, two runs | 2.60; 2.90 | 2.50; 2.62 |
  | Workflow's runner, software | 3.64 | 3.62 |
  | Workflow's runner, OpenGL without a GPU | 16.12 | 16.07 |

  Scaled is slower in five of the six, by 0.01 to 0.28 ms, and faster in one. That is as much as the same measurement changes from one run to the next. No real GPU was measured (U).
- **Upkeep:** every protocol we add that carries a place or a size in an app's points needs its line at the same edge.

## The raised font and browsers

Firefox and Chromium read GTK's font for their own tabs and menus, never for the page tried (T). There are two ways to raise the font, and they differ:

| | GTK apps | Chromium | Firefox |
| --- | --- | --- | --- |
| Through the settings portal | raised | its tabs and notices grow by a third | its tabs, address bar and menus grow to 17 px |
| Through the account's GTK stylesheet | raised, the same picture | not one pixel changes | the same as through the portal |

All of this is measured with browsers that are not scaled (T).

Scaled to three quarters, both browsers draw their pages at three quarters too: a box of 200 px is 150 (T). A page then reads as if zoomed out, and it is told a smaller scale.

So:

- **Browsers are not scaled.** Their pages matter more than their buttons.
- **The font is raised by the stylesheet, not the portal** (my lean). The portal goes on telling our real size to everyone, which is also right for whatever else reads it.
- **Firefox needs two more things.** It reads its fonts from a window it names `MozillaGtkWidget` (P, [GtkWidgets.cpp](https://github.com/mozilla-firefox/firefox/blob/main/widget/gtk/GtkWidgets.cpp)). One rule in the stylesheet for that name gives its tabs and address bar our 13 px back (T).
  Its menus keep 17 px (T): it reads their font from a menu that no rule can tell from a GTK 3 app's. Firefox has a setting of its own for each kind of text, menus included (P, `ui.font.menu.size` in [nsXPLookAndFeel.cpp](https://github.com/mozilla-firefox/firefox/blob/main/widget/nsXPLookAndFeel.cpp)). It was not tried, nor how to give it to a sandboxed Firefox (U).
  If GTK 3 apps are left out (question 1), Firefox needs nothing: its font comes from GTK 3's stylesheet alone.

The stylesheet has a price: a sandboxed app sees it only if it may read that file of the account. Through the portal no permission is needed. It is the same permission D223's colors need.

**Two files, not the folders.** GTK 3 and GTK 4 both keep the places a person saved in the file dialog in `gtk-3.0/bookmarks`: names of folders, addresses of servers (P, [gtkbookmarksmanager.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkbookmarksmanager.c)). Read access to the folder would show them to every app. So every app gets two entries of one file each: `xdg-config/gtk-4.0/gtk.css:ro` and `xdg-config/gtk-3.0/gtk.css:ro`.

Tried on 2026-12-24 in Flatpak 1.18.6 on arm64, beside the image's own entries (`host:reset`, `~/user`), with GNOME Calculator's sandbox and Firefox (T):

- **The entries alone do nothing for a new app, and Flatpak does not say so.** It mounts the file where the app looks for it only if the folder around it is already in the app's own data (`config/gtk-4.0`), and a new app has none (S, `flatpak_bwrap_add_bind_arg` in [flatpak-bwrap.c](https://github.com/flatpak/flatpak/blob/1.18.6/common/flatpak-bwrap.c)). With an entry for a whole folder this does not show, since `config` is always there.
- **With the two folders made first, it works.** GTK 3 and GTK 4 take the raised font, and Firefox's tabs and address bar the 13 px of its rule. The app cannot write to the files, and sees neither `bookmarks` nor anything else of the account's folders.
- With entries for the two folders, an app does read `bookmarks`.
- **No file at the start** is no error: the app has GTK's own look. Where a file was mounted before, an empty one stays in the app's data.
- **A file that is replaced** reaches apps started after that. One that runs keeps what it had.
- **`gtk.css` has to hold our rules itself.** One that imports a file of ours beside it brings nothing, since that file is not given.
- **It has to be a plain file in a real folder**, written beside it and renamed. In stock Flatpak a link in its place works (T), but the base's own part (T1188) follows no link, neither for the file nor for its folder.
- **Flatpak has to be started with the session's `XDG_CONFIG_HOME`.** Without it, it looks in `~/.config`, where our accounts have nothing.

Two kinds of apps are GTK and show a page or a document: web browsers built on GTK (GNOME Web), and office or drawing apps. By the decision they are scaled, pages included. GNOME Web was tried (the end of the next section); no office or drawing app was (U).

## Which apps are scaled

Approved by the desktop's coordinator on 2026-12-23. It is on since 2026-12-24, when sandboxed apps were given the two files (T1188) and it was seen on a real machine: [gtk-style.md](../../portal/docs/gtk-style.md) says how the font is raised and what the switch is.

**An app is scaled when GTK 4 or GTK 3 draws its windows, as `toolkit.rs` already finds out for scrolling** (T755). There is no list of names.

| What the app's process has loaded | Scaled |
| --- | --- |
| GTK 4, libadwaita included | Yes |
| GTK 3, and nothing below | Yes |
| Firefox's or Chromium's engine (Electron too), Qt, or a library that draws the window itself (SDL, libdecor), also beside GTK 3 | No |
| Our own apps, and whatever is not known | No |

- **When.** Once, for as long as the app runs, before its first window is told a size. That window waits for the answer already, 100 ms at most. The read took 0.4 to 1.0 ms when T755 measured it.
- **With the raised font, never alone.** One switch turns on both. The style files are written first, then the scale holds for apps that start from then on. An app that runs keeps both as they were, since GTK reads its style file at its start.
- **The font's rule and D223's colors share those files but not a switch.** The colors step aside under high contrast, and the font must not.

**When the two come apart, text has the wrong size:**

- The raised font without the scale: text a third too large. That is an app whose answer came late, one that does not let itself be read, and a GTK app that runs through X11.
- The scale without the raised font: text at 9.75 px in place of 13, which is hard to read. That is a GTK app that does not get the style file. So the base's part comes first.

**What a false mark gains an app:** its own window is smaller. Nothing else changes.

**GTK apps that show web pages** (GNOME Web, some mail readers) are scaled like every GTK app. The owner had been told that browsers keep their own size, because their pages would shrink, so it was tried both ways before the code (T).

GNOME Web 51 in its Flatpak sandbox, under our compositor without a screen, with the raised font, at scale 1 and 2:

| | Scaled | Left out |
| --- | --- | --- |
| The text of its own bar | 13 px, as ours | 17 px |
| Its buttons | our size | a third larger |
| A box of 200 px in its page | 149 to 149.5 points: the page is at 75 % | 200 points |

- The raised font reaches it in any case, so left out it has text and controls a third too large.
- The person can bring its pages back with the app's own zoom. That was not tried (U).

**Checked** with stand-ins, in the compositor's own check (`app_scaled`): each row of the table; an answer that comes late; the switch turned while an app runs; and 100 points of finger movement still move a scaled app's content 100 points.

**Tried with real apps** in their Flatpak sandboxes, at scale 1 and 2, with the switch off and on (T; arm64, software renderer, the two files given by stock Flatpak's own entries):

| App | Draws with | Switch on | Reading its process took |
| --- | --- | --- | --- |
| PulseAudio Volume Control 6.1 | GTK 4 | three quarters | 0.4 ms |
| GNOME Calculator 51 | GTK 4, libadwaita | three quarters | 0.5 ms |
| gedit 51 | GTK 3 | three quarters | 0.5 ms |
| GNOME Web 51 | GTK 4, libadwaita | three quarters | 0.7 ms |
| KCalc 26.12 | Qt | its own size | 0.4 ms |
| Firefox 162 | its own engine | its own size | 0.8 ms |
| Chromium 159 | its own engine | its own size | 0.5 to 0.7 ms |

- With the switch off, all seven keep their own size.
- gedit's title is 128 px wide with the switch on and 130 with it off, with its controls at our size: its text stays as large as it was.
- KCalc is not told apart as Qt: for T755 it is unknown. Why was not looked at (U). Its size is right either way; its scrolling is not divided.
- Not tried: a real screen, x86_64 with real apps, and the base's own way to give the two files (T1188).

## What is not done

- **Touch.** The compositor has no touch screen support yet. When it does, a finger's place and the size of its contact are converted the way the pointer's are, in one more wrapper of the same kind.
- **Text input** (input methods, on-screen keyboards). The compositor does not offer the protocol yet. An app gives the place of its text cursor in its own points, and that rectangle is to be converted before the input method's window is placed by it.
- **Pointer lock and confinement** (games, 3D tools). Not offered yet. The region and the position hint an app gives are in its own points.
- **Dragging between two screens.** The compositor drives one screen today. A change of the screen's scale while the app is open stands in for it.
- **Drag and drop** goes through the same conversion as the pointer, but no check covers it.
- **Rounded corners on the software renderer.** A scaled window with our frame keeps square corners there. The GPU renderer rounds them.
- **A wheel's steps** are passed on as they are, so an app scrolls the same number of its own lines, which are smaller on the screen.

## Questions for the owner

**1. Do GTK apps at three quarters look right?** The pictures show one GTK 4, one libadwaita and one GTK 3 window beside one of ours, before and after, at display scales 1 and 2. GTK 4 and libadwaita stay as sharp as they are. **GTK 3 gets softer**, more visibly on a screen at scale 1.

- **Yes, all three (my lean).** Older GTK 3 apps then have the size of the rest, a little soft. The text of Firefox's menus becomes too large (17 px in place of 13) until we give Firefox its own setting, which is not tried yet.
- **GTK 4 and libadwaita only.** GTK 3 apps stay sharp and about 1.4 times our size. Firefox is not touched.
- **Not yet:** say what looks wrong.

**2. May every sandboxed app read two small style files of the account?** They are how GTK apps are told the larger font, and later our colors.

- What is in them: a font size, and our colors when that switch is on. We write them; nothing in them is about the person, unless they add to them by hand.
- What an app could learn: that it runs on our system, and those settings. It cannot change them.
- What it does not get: the rest of those folders. One of them also lists the places a person saved in the file dialog.
- If GTK 3 is left out in question 1, it is one file, GTK 4's.

The options:

- **Yes, those two files, read only (my lean).**
- **No.** The font is then raised through the settings every app reads, and the tabs of Firefox and Chromium become too large (17 px in place of 13). Our colors reach only apps that are not sandboxed.

## Next steps

1. **The owner sees the pictures:** GTK 4, libadwaita and GTK 3 windows beside ours, before and after, at 1 and 2. The question is GTK 3 at scale 1.
2. **Turning it on:** the font and the factor together, once sandboxed apps are given the two files (T1188).
3. **Our colors (T482)** in the same two files.
4. **With T755's scroll distances:** GTK 3 scrolls by the size of its page in its own points, which are a third more than ours. Its preset is to use the size the app sees.
5. **When they come:** touch, text input and pointer confinement each get their conversion in the change that adds them, with its check.
6. **Before it is on for everyone:** a Flatpak app, a laptop's panel, and x86_64.

## How it was measured

- Our compositor without a screen (its headless mode), in a Fedora container on arm64. Nothing was tried on x86_64, on a laptop's panel or in a Flatpak sandbox.
- The windows are small test apps of each toolkit that say what reaches them, plus GNOME Calculator (libadwaita) and GTK's own samplers of controls. GTK draws them with its software renderer, so that pixels can be compared.
- The sharpness number is the steepness of the text's edges: how much of the step from background to ink happens between two neighboring pixels, from 0 to 1.
- The compositor's own check has a step for it, `app_scaled`, with a small client of ours: the sizes, the pointer, scroll, menus, resizing, maximizing and a change of scale, at 1, 1.25, 1.5 and 2, on both renderers.
