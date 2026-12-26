# Other toolkits' apps: controls about the size of ours

Status: a study for the owner to decide from (task T481). Nothing here is built.

The owner's words, 2026-12-22, answering the study of other toolkits' look ([other-toolkits-look.md](other-toolkits-look.md), decided in [D223](../../../decisions/D223-other-toolkits-apps-take-our-settings-and-colors.md)):

> "The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS."

This study measures how much bigger other toolkits' controls are than ours, tries each way of bringing them close, and says what each costs.

Every claim is marked:

- **(P)**: a primary source (the toolkit's own source or documentation), linked;
- **(S)**: a secondary source;
- **(U)**: not verified;
- **(T)**: tried and measured by us, on our compositor (see "How it was measured").

## In short

- **"Gigantic" is about 1.4 times, on buttons and fields.** A libadwaita button or text field is 34 px tall against our 24 (1.42). Its header bar is 46 against our 38-pt title bar (1.21), a menu item 32 against 24 (1.33), a sidebar row 36 against 28 (1.29), and its boxed list rows 55 against 24 (2.3) (T).
- **The text is not the problem.** Their text is 14.7 px against our 13 (1.13). With our font setting (Inter at 13 px), the text matches and **no height moves**: GTK's heights are fixed minimums in its stylesheet, not derived from the text (T, P).
- **Qt 6 is already our size.** Its Fusion style sizes controls from the font: 25 px at its defaults, 24 with our font (1.00 everywhere) (T). Nothing beyond the settings is needed.
- **GTK 3 and plain GTK 4 are as tall as libadwaita** on buttons and fields (34), shorter on menus (26 and 30) and plain lists (T).
- **No toolkit offers a density setting.** Not libadwaita, not GTK 4, not GTK 3 (P). Qt Quick's Material style has a "Dense" variant; Qt Widgets do not need one (P).
- **Two ways close the gap, each with a real cost:**
  - **A stylesheet of heights** in the account's `gtk.css` (about 12 rules) brings libadwaita's button, field, header bar and menu to exactly ours (1.00), GTK 3 and plain GTK 4 to 1.08, sidebar rows to 0.86 and boxed rows to 1.21. It is sharp, keeps hit areas at our size, and grows with larger text. It is unsupported upstream, and a selector can stop matching at any release (T).
  - **A per-client scale** (the compositor shows GTK apps at 0.75 of their size) with GTK's font raised to compensate brings buttons and fields to 1.06, menus to 1.00, the header bar to 0.91 and boxed rows to 1.72. It needs no selector, but it shrinks everything else too: icons, images, web pages, documents. GTK 3 turns soft. The compositor must recognize GTK apps, and the font setting then fits only apps that are scaled (T, P).
- **Recommendation (mine): the stylesheet of heights, on by default, in the same generated file as D223's colors; Qt through settings alone; no per-client scale.** Reasons and the owner's question are at the end.

## Our sizes

From `kit/design/tokens.md` and the components (P, ours):

- Button, text field, menu item, list row: **24 pt** (regular control; small 20, large 28).
- Sidebar row: **28 pt** (D62).
- Title bar without a toolbar: **38 pt**; with a toolbar, the toolbar's controls plus 16 (**44** with large controls, the window's default).
- Text: **13 px** on 16 px lines.
- Window controls: three **12 px** lights, close on the left.

A GNOME header bar holds both the title and the tools. So it is compared with our 38-pt title bar, and with our 44-pt toolbar where that is fairer.

## How big they are (the first table)

Measured on our compositor, headless, with small test windows of each toolkit (see "How it was measured"). Heights on the screen, in our points; the ratio to ours in brackets. The ratios are the same at scale 1 and at scale 2 (T).

| | Button | Text field | Header bar | Menu item | Sidebar row | List row | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Ours** | 24 | 24 | 38 (44 with toolbar) | 24 | 28 | 24 | 13 px |
| libadwaita 1.9, defaults | 34 (1.42) | 34 (1.42) | 46 (1.21; 1.05 of 44) | 32 (1.33) | 36 (1.29) | 55 boxed (2.29) | 14.7 (1.13) |
| libadwaita, our font | 34 (1.42) | 34 (1.42) | 46 (1.21) | 32 (1.33) | 36 (1.29) | 55 (2.29) | 13 (1.00) |
| GTK 4.22 plain, defaults | 34 (1.42) | 34 (1.42) | 47 (1.24) | 30 (1.25) | 36 (1.29) | 23 (0.96) | 14.7 (1.13) |
| GTK 4.22 plain, our font | 34 (1.42) | 34 (1.42) | 47 (1.24) | 30 (1.25) | 36 (1.29) | 21 (0.88) | 13 (1.00) |
| GTK 3.24, defaults | 34 (1.42) | 34 (1.42) | 47 (1.24) | 26 (1.08) | 23 (0.82) | 23 (0.96) | 14.7 (1.13) |
| GTK 3.24, our font | 34 (1.42) | 34 (1.42) | 47 (1.24) | 26 (1.08) | 21 (0.75) | 21 (0.88) | 13 (1.00) |
| Qt 6.11 Fusion, defaults | 25 (1.04) | 25 (1.04) | our frame, 38 | 25 (1.04) | n/a | 17 (0.71) | 12 (0.92) |
| Qt 6.11 Fusion, our font | 24 (1.00) | 24 (1.00) | our frame, 38 | 24 (1.00) | n/a | 16 (0.67) | 13 (1.00) |

Read plainly:

- In GTK apps, every clickable thing is about **1.3 to 1.4 times** ours in height. That is the "gigantic" the owner sees. A row of buttons and fields takes 10 px more each.
- libadwaita's **boxed list rows** (its settings-style lists) are **2.3 times** our list rows. These are a different pattern (a card of rows, like macOS's grouped settings), but they dominate a libadwaita window.
- The **text is only 1.13 times** ours, and our font setting already fixes that.
- **Qt widgets** follow the font. With D223's settings they are our size. Qt's plain list rows (16) are shorter than ours, as on macOS's classic tables.

Why the font does not move GTK's heights: libadwaita's button is `min-height: 24px; padding: 5px 10px` in its stylesheet, literal values with no variable (P, [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/main/src/stylesheet/widgets/_buttons.scss)). Its row header is `min-height: 50px` and its title box has 6 px margins (T, read in 1.9.4's compiled stylesheet). Text of 13 or 14.7 px fits inside those minimums, so the box does not change. Text larger than the minimum would grow it.

## The ways of bringing them close

Each way was tried on the same windows. The ratios are to ours, as above.

### 1. The font size and the text scale alone

What it is: D223's settings. Our font at 9.75 pt (13 px) through the settings portal for GTK and through `kdeglobals` for Qt.

- **Ratios:** text 1.00 everywhere. GTK heights unchanged (1.42 on buttons and fields). Qt 1.00 everywhere (T).
- **The text scale** (`text-scaling-factor`) multiplies the font's size (P, see [other-toolkits-look.md](other-toolkits-look.md)). So it is the same lever, and it moves no GTK height either.
- **Blurs or breaks:** nothing.
- **Upkeep:** none beyond D223.
- **Flatpak:** reaches it, through the portal (P, T378).

Conclusion: necessary, already decided, and enough for Qt. Not enough for GTK.

### 2. A smaller scale for those apps, set by the compositor

What it is: the compositor shows a GTK app's window at 0.75 of its own size. Smithay, which our compositor is built on, has this: `CompositorClientState::set_client_scale` maps a client's coordinates to the compositor's by a factor, "used in the same way as if the client was setting the surface.buffer_scale on every surface" (P, [Smithay at our pin](https://github.com/Smithay/smithay/blob/82b88fd40dfe0c15bf2823d20964082911909d1c/src/wayland/compositor/mod.rs)). For 0.75 the factor is 4/3. The client must then also be told a fractional scale of 0.75 times the screen's, so that it draws at the screen's resolution and stays sharp. Smithay does not do that part: our compositor sends that number, and would have to divide it (P, below).

How it was tried: by running the apps on an output at 0.75 of the reference scale (0.75 for scale 1, 1.5 for scale 2). A GTK 4 app draws the same buffer there as it would under a per-client scale of 0.75 (T: GTK 4 reported a surface scale of 0.75 and 1.5). What was not tried is Smithay's own client scale; see the costs.

Text shrinks with everything else, to 9.75 px. So GTK's font has to be raised by 4/3, to 13 pt, to land at 13 px on the screen. That pair was measured:

| 0.75 scale, GTK font 13 pt | Button | Field | Header bar | Menu item | Sidebar row | List row | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| libadwaita | 25.5 (1.06) | 25.5 (1.06) | 34.5 (0.91) | 24 (1.00) | 27 (0.96) | 41 boxed (1.72) | 13 (1.00) |
| GTK 4 plain | 25.5 (1.06) | 25.5 (1.06) | 35 (0.93) | 22.5 (0.94) | 27 (0.96) | 19.5 (0.81) | 13 (1.00) |
| GTK 3 | 25.5 (1.06) | 25.5 (1.06) | 35 (0.93) | 19.5 (0.81) | 19.5 (0.70) | 19.5 (0.81) | 13 (1.00) |

What it blurs or breaks:

- **Sharpness.** GTK 4 draws at fractional scales (since 4.12) and stayed sharp at 1 and 2 (T; [display-scale.md](../../compositor/docs/proposals/display-scale.md)). **GTK 3 knows only whole scales**: it draws at 1 or 2 and the compositor shrinks it, so its text and lines go soft (T, visible in `gtk3-C`). It does not bind the fractional scale protocol at all (T).
- **Everything shrinks, not only controls.** Icons go from 16 to 12 px, smaller than ours. Images, a document's page, a map, a web page in GNOME Web all show at 0.75. The raised font brings back the interface text, and a document's text if it follows the setting; nothing brings back the rest.
- **1-pixel lines** land on fractions of a device pixel: 0.75 at scale 1, 1.5 at scale 2. How GTK rounds them was not measured (U).
- **Hit areas** shrink with the controls, to about ours (25.5). That is right for a pointer, but small for a touch screen.
- **The font setting becomes wrong for anything not scaled.** GTK apps and Firefox (a GTK 3 app) read the same font setting (P, see [other-toolkits-look.md](other-toolkits-look.md)); whether Chromium does was not checked (U). Any of them that the compositor does not scale would show 17-px text. The settings portal answers every app the same: its backend's `ReadAll` and `Read` take a namespace and a key, and no app id (P, [org.freedesktop.impl.portal.Settings](https://github.com/flatpak/xdg-desktop-portal/blob/main/data/org.freedesktop.impl.portal.Settings.xml)). So "scaled" and "13 pt font" must go together, app by app, and the compositor must never miss.
- **A window dragged between screens** is told the new screen's scale times 0.75, as now. It keeps working, since the factor is per client and not per output (P, Smithay's design; U in our code).
- **Smithay's warning:** "Only the minimal set of protocols used by xwayland are guaranteed to be supported" with a client scale (P, same link). Read in the source at our pin (P):
  - Smithay converts for the client scale: surfaces and their buffers, subsurface offsets, damage and regions, `wp_viewporter`, `wl_output` and xdg-output, and the pointer, touch, tablet and gesture events.
  - **It does not convert xdg-shell**, which every Wayland app's windows use: configure sizes and bounds, the window's geometry, minimum and maximum sizes, and the positioners that place menus. Nor does it convert the fractional scale it passes on, the text cursor's rectangle for input methods, or pointer constraints.
  - So with `set_client_scale` alone, a GTK window would be told wrong sizes and its menus would open in the wrong place. That part is ours to write, in our compositor or as a patch to Smithay.

How the compositor would know the toolkit:

- **Flatpak apps:** Flatpak tells the compositor which app every connection belongs to, through `wp_security_context_v1`, with the engine `org.flatpak`, the app id and the instance id (P, [flatpak-run-wayland.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-run-wayland.c); [protocol](https://wayland.app/protocols/security-context-v1)). The instance's file `/run/user/$UID/.flatpak/$INSTANCE/info` names its runtime (P, [flatpak ps](https://docs.flatpak.org/en/latest/flatpak-command-reference.html)). `org.gnome.Platform` means GTK, mostly libadwaita; `org.kde.Platform` means Qt. Apps on `org.freedesktop.Platform` (Electron, Firefox, games, bundled GTK) are unknown. **Our compositor does not offer `wp_security_context_v1` today** (T, `git grep`).
- **By the interfaces a client binds:** GTK 4 binds the fractional scale protocol and KDE's old server decoration protocol; GTK 3 binds the KDE one and no fractional scale; Qt 6 binds `zxdg_decoration_manager_v1` and not the KDE one (T, `WAYLAND_DEBUG`). It tells them apart today, but nothing promises it: a toolkit release can change it.
- **By app id** (`xdg_toplevel.set_app_id`): it arrives with the first window, after the first surface exists, and a list of app ids per toolkit would be ours to keep.

Upkeep: a compositor feature (security-context, a per-client scale through every protocol we offer, the toolkit table), and the font coupling. **Flatpak:** reaches it, through security-context.

### 3. The toolkits' own density settings

- **libadwaita and GTK 4:** none. The button's heights are literal values, and the only "compact" in libadwaita is a style class for status pages (P, [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/main/src/stylesheet/widgets/_buttons.scss); T, the compiled stylesheet). libadwaita's maintainers ask that apps not be restyled (P, see [other-toolkits-look.md](other-toolkits-look.md)).
- **GTK 3:** none; its sizes come from the theme (P, T378).
- **Qt Quick, Material style:** a "Dense" variant that "uses smaller sizes for controls and their fonts", "recommended … on desktop platforms", chosen by `QT_QUICK_CONTROLS_MATERIAL_VARIANT=Dense` or `qtquickcontrols2.conf`, default `Normal` (P, [Qt docs](https://doc.qt.io/qt-6/qtquickcontrols-material.html)). It applies only to Qt Quick apps on the Material style. It could be set in the session and passed to Flatpaks as an environment variable (U, not tried).
- **Qt Widgets:** no setting needed. Fusion's metrics follow the font (T).

### 4. Heights and paddings by stylesheet

What it is: a user stylesheet (`~/.config/gtk-4.0/gtk.css` and `gtk-3.0/gtk.css`) that sets the minimum heights to ours. It is the same file and the same channel as D223's colors. The trial's second cut, 12 rules:

```css
button { min-height: 24px; padding-top: 0; padding-bottom: 0; padding-left: 8px; padding-right: 8px; }
button.image-button { min-width: 24px; padding-left: 0; padding-right: 0; }
entry, spinbutton { min-height: 24px; }
headerbar, window:not(.ssd-frame) > headerbar.titlebar, toolbarview > .top-bar headerbar, headerbar.flat { min-height: 38px; }
windowcontrols > button { min-height: 20px; min-width: 20px; padding: 0; }
row > box.header { min-height: 24px; padding-top: 0; padding-bottom: 0; }
row > box.header > box.title { margin-top: 2px; margin-bottom: 2px; }
.rich-list > row, .navigation-sidebar > row, sidebar .navigation-sidebar > row > box { min-height: 24px; padding-top: 0; padding-bottom: 0; }
popover.menu modelbutton, popover.menu list > row, modelbutton { min-height: 24px; padding-top: 0; padding-bottom: 0; }
toolbar { padding: 4px; }
```

| Our font, plus the stylesheet | Button | Field | Header bar | Menu item | Sidebar row | List row | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| libadwaita | 24 (1.00) | 24 (1.00) | 38 (1.00) | 24 (1.00) | 24 (0.86) | 29 boxed (1.21) | 13 (1.00) |
| GTK 4 plain | 26 (1.08) | 26 (1.08) | 39 (1.03) | 24 (1.00) | 24 (0.86) | 21 (0.88) | 13 (1.00) |
| GTK 3 | 26 (1.08) | 26 (1.08) | 39 (1.03) | 24 (1.00) | 24 (0.86) | 21 (0.88) | 13 (1.00) |

(T, at scale 1 and 2; GTK 4 and GTK 3's themes add a 1-px border to the 24.) The sidebar rule should say 28, not 24, to match our sidebar; that is a one-number change.

What it blurs or breaks:

- **Sharpness:** none. The app draws at the screen's scale as before (T).
- **Hit areas:** our size, 24 pt (T).
- **Larger text still works:** these are minimums, so text larger than the line grows the control, as GTK intends (P, CSS `min-height`; U, not tried at a large text scale).
- **Seen in the pictures:** the window buttons of libadwaita keep their 16-px icons in 20-px buttons, which looks cramped (`adw-S2`). GTK 3's toolbar icons touch, because image buttons lost their padding (`gtk3-S2`). Each such case is one more rule.
- **What it cannot reach:** an app's own stylesheet loaded at a higher priority, an app that sets sizes in code, and heights the stylesheet does not name (a new widget, a renamed node). A user stylesheet is at priority 800, above the theme (200) and the app's own CSS (600) (P, [gtksettings.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtksettings.c), as read for T378). So most apps take it.
- **Upkeep:** the selectors are libadwaita's and GTK's internal structure. They are not an interface, and libadwaita's maintainers have said so (P, T378). Each GNOME release (every six months) can rename a node. The measuring scripts of this study can be a check that fails when a ratio leaves about 0.9 to 1.15, run against each new GNOME runtime.
- **Two GTK majors:** one file serves both here, but some selectors are each major's own (GTK 3's `toolbar`, GTK 4's `windowcontrols`).
- **Accessibility:** libadwaita's 34-px controls are partly for touch. On a touch screen ours would be too small, for our own apps as well.
- **License:** our own rules, written from reading the stylesheet's node names. No theme code is copied (MIT).

**Flatpak:** reaches it only with the filesystem overrides `xdg-config/gtk-4.0:ro` and `xdg-config/gtk-3.0:ro`, the same as D223's option (b) (P, T378).

### 5. For Qt, its style's own metrics

Not needed: with D223's settings, Qt 6 Fusion is 1.00 on buttons, fields and menu items (T).

`QT_SCALE_FACTOR` exists and is documented "for debugging and testing purposes" (P, [Qt high DPI](https://doc.qt.io/qt-6/highdpi.html)). At 0.75 it made Qt 0.75 of ours everywhere, text included (T). It is a whole-app scale like way 2, with no reason to use it here.

Qt 5 was not measured this time. Its Fusion style follows the font the same way (U).

## Pictures

A page with every picture, ours beside theirs at the same scale, before and after each way, is in the main checkout's `build/t481/index.html` (not tracked). For each scale, the ratio table comes first. Then come three of our canvas entries (the toolbar window, buttons and fields, a menu). Then, for each toolkit, its window before (`0`), with our font (`F`), with the stylesheet (`S2`) and at the per-client scale (`C`); and for Qt, with `QT_SCALE_FACTOR` (`Q`). Every picture is shown at its true size for its scale.

## Recommendation (mine)

**Use the stylesheet of heights for GTK apps, on by default, written into the same generated `gtk.css` as D223's colors but with its own switch. For Qt, the settings alone. No per-client scale.**

Why:

- The owner asked for size first. The stylesheet is the only way that reaches ours exactly (1.00 in libadwaita on buttons, fields, header bar and menus) without making anything else smaller. Icons, images and web pages keep their size.
- It is sharp everywhere, GTK 3 included, and keeps hit areas at ours.
- It reaches Flatpaks through the same two overrides that D223's colors already need.
- Its cost is upkeep of about a dozen selectors against each GNOME release. A check made from this study's scripts turns a silent break into a red build. The colors behind D223's switch carry the same risk; heights are the part the owner cares about most.
- The per-client scale is tempting because it needs no selectors, but it is a large hammer. It shrinks content, softens GTK 3, needs security-context and a toolkit table in the compositor, and couples the GTK font setting to the scale. One app scaled wrongly, or one not scaled, shows text a third too big or too small.
- Qt needs nothing more than D223 already decided.
- What stays bigger than ours: libadwaita's boxed lists (1.21 with the stylesheet). They are a card pattern of their own. Shrinking their rows further crowds rows that carry a title, a subtitle and a switch.

## What the base system and the compositor would have to do

For the recommendation (all of it lands in T482, D223's build):

- **Base system:** the settings daemon writes the heights rules into the account's `gtk-4.0` and `gtk-3.0` stylesheets. They go in a file of ours imported from `gtk.css`, so a user's own `gtk.css` is kept. The daemon removes them when the switch is off.
- **Base system, Flatpak:** the overrides `xdg-config/gtk-4.0:ro` and `xdg-config/gtk-3.0:ro` for every app, in the permission ceiling (D190). These are the same entries as D223's (b).
  - Each is a change to the ceiling's default for every app, so it is the owner's ruling under D184 and D190 (the second question below). The OS coordinator changes the ceiling's file once it is ruled.
  - On our layout these folders are `~/config/xdg/config/gtk-4.0` and `gtk-3.0`. Whatever else the account keeps there, its own `gtk.css` included, becomes readable by every app too.
- **A check, kit's own:** it runs a libadwaita, a GTK 4 and a GTK 3 window in each new GNOME runtime with the stylesheet, and fails when a measured ratio leaves 0.9 to 1.15. The scripts of this study are its start. It needs the runtime fetched, so it cannot be one of the image's offline tests. It runs on a schedule or by hand, not in the base system's workflow (OS coordinator, 2026-12-22).
- **Compositor:** nothing.

If the per-client scale were chosen instead:

- **Compositor:** offer `wp_security_context_v1` and read each Flatpak instance's runtime; apply Smithay's client scale before the first configure; convert what Smithay leaves out (xdg-shell's sizes, geometry and positioners, the fractional scale, the text cursor's rectangle, pointer constraints); check popups, cursors and drag icons under it; keep a table of what is scaled.
- **Base system:** serve GTK's font at 13 pt and accept that any GTK reader left unscaled shows large text.

## The owner's questions

1. **How should GTK apps be brought to about our size?**

   - (lean) **A stylesheet of heights, on by default**, beside D223's colors, with a check against each GNOME release. Buttons, fields, header bars and menus become ours; boxed lists stay a little taller.
   - The same stylesheet, but **behind the switch with the colors, off at first**, as D223 did for colors. GTK apps stay 1.4 times ours until a user turns it on.
   - **A per-client scale of 0.75 for GTK apps**, set by the compositor, with GTK's font raised to compensate. No selectors to keep, but everything in those apps shrinks, GTK 3 goes soft, and it is compositor work.
   - **The font only**, accepting GTK's controls at 1.3 to 1.4 times ours.

2. **A permission, needed by the stylesheet (and by D223's colors) to reach Flatpak apps: "every app may read the account's GTK stylesheet folders, read-only."** Those folders are `~/config/xdg/config/gtk-4.0` and `gtk-3.0`, so an account's own `gtk.css` there becomes readable by every app as well.
   - (lean) Allowed, read-only, as written.
   - Allowed, but only for a folder of ours inside them that holds the generated file (U: whether GTK in a Flatpak would still find our file through `gtk.css` was not tried).
   - Not allowed: the stylesheet then reaches apps installed in the image only, and Flatpak apps keep GTK's sizes.

## How it was measured

Where: the remote build machine, in the workflow's own Fedora 44 container (aarch64), with no root. The packages were downloaded and unpacked into a folder, as for T378. Versions: GTK 4.22.5, libadwaita 1.9.4, GTK 3.24.52, Qt 6.11.3 (PyQt6), xdg-desktop-portal 1.22.1, Inter.

The compositor: ours (`desktop/compositor`, built in the container), headless, 1280 by 900 points, at output scales 1, 2, 0.75 and 1.5. The last two emulate a per-client scale of 0.75 on screens at 1 and 2. Each picture was taken with the `picture` control command and cropped to the window. Menus were opened by a press through the compositor's test input (`ROUGE_COMPOSITOR_TEST_INPUT=1`, `test_click`). GTK 3's menu was opened by the app itself.

The portal: the real frontend with a settings backend in Python, as in T378. Each lever's values were written before the app started.

The windows: a small script for each toolkit builds a window with a header bar, a menu button with four items, a button, a text field, a boxed list of three rows (an `AdwActionRow` in libadwaita), and a sidebar list (`navigation-sidebar`). GTK 3's window also has a tool bar. For Qt it is a main window with a menu bar, a tool bar, a button, a text field and a list. With the menu open, each script printed:

- each control's height, as its border box (`gtk_widget_compute_bounds` in GTK 4, the allocation in GTK 3, the widget's height or `actionGeometry` in Qt);
- its font's family and size in pixels (the point size times the DPI over 72);
- the surface's scale.

A height on the screen is that height times the output's scale over the reference scale. The ratios are those, divided by ours.

The levers:

- `0`: the portal sends `color-scheme` only.
- `F`: D223's settings: Inter 9.75 pt, Fira Code 9, the button layout on the left. For Qt, the same font in `kdeglobals` with `QT_QPA_PLATFORMTHEME=kde`.
- `S2`: `F` plus the stylesheet above, in `gtk-3.0/gtk.css` and `gtk-4.0/gtk.css`. (`S`, the first cut, lacked the title box margins; it left libadwaita's boxed rows at 33.)
- `C`: `F` with GTK's font at 13 pt, at output scales 0.75 and 1.5.
- `Q`: `F` plus `QT_SCALE_FACTOR=0.75`.

`WAYLAND_DEBUG=client` listed the interfaces each toolkit binds.

Not done: Qt 5, Electron and Firefox; Flatpak itself (bubblewrap is refused in the container, as in T378); x86_64; Smithay's own client scale (it was emulated by the output's scale); a large text scale with the stylesheet; a touch screen.
