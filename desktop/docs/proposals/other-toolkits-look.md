# Other toolkits' apps: how far our look can reach them

Status: decided, 2026-12-22 ([D223](../../../decisions/D223-other-toolkits-apps-take-our-settings-and-colors.md)). The owner chose (a) with (b) for libadwaita behind a switch that starts off, and asked for something this study did not chase: that other toolkits' controls be about the size of ours (task T481). Building it is task T482. The text below is the study as it was put to the owner.

The owner's question, 2026-12-21:

> "Think to check: to what extend we can pass a custom theme to GTK apps so that they match our design a little more (font size, colors)."

Most apps that are not ours will be Flatpaks from Flathub, built on GTK 4 with libadwaita, GTK 3, Qt 6 or Qt 5, Electron, or Firefox. This study says what each takes from the system, how far a theme of ours can go beyond that, what it costs to keep, and what the base system would have to ship.

Every claim is marked:

- **(P)**: a primary source (the toolkit's own source or documentation), linked;
- **(S)**: a secondary source, linked;
- **(U)**: not verified;
- **(T)**: tried by us, in the pictures described at the end.

## In short

- **Settings reach almost every app, and cheaply.** The font and its size, light or dark, the window buttons on the left in our order, the icon and cursor themes and reduced motion all reach GTK 4, libadwaita and Qt 6 apps, Flatpaks included. One channel carries them: the settings portal, which needs a backend of ours. GTK 3 and Qt 5 take less.
- **Our accent does not reach libadwaita apps as ours.** libadwaita rounds any accent to the nearest of nine colors of its own. Our light accent, `#f0b100`, becomes its yellow, `#c88800`, with white text on it; our dark accent, `#d08700`, becomes its **orange**, `#ed5b00` (T).
- **Our colors reach libadwaita apps exactly, through a stylesheet in the account.** A file of about 45 lines that sets libadwaita's color variables to our tokens gave every sampled pixel our value: `#ececec` bars, `#ffffff` content, `#f0b100` accent with dark text; `#262626`, `#121212` and `#d08700` in dark (T).
- **The same file reaches plain GTK 4 and GTK 3 apps only on a theme that reads those colors.** GTK's own themes have their colors written into every rule (measured). The adw-gtk3 theme (LGPL) reads them, for GTK 3 and for GTK 4; with it, the widget factories of both took our colors (T).
- **Our shapes do not reach them in a way that holds.** Corner radii, control heights, the header bar's height and the window buttons' look are fixed in libadwaita's stylesheet. Selector-level CSS reaches them (we drew our three lights in a libadwaita header bar, T), but libadwaita's developers call that unsupported, and every release can break it.
- **Qt apps take our font and colors through a file that Qt itself reads.** Qt's built-in `kde` platform theme reads `kdeglobals`; with one written from our tokens, Qt 6 and Qt 5 widgets took Inter and our colors (T). In Flatpak the same values go through the portal.
- **Recommendation (mine): option (a), settings only, everywhere, served by a portal backend of ours, with our accent sent so that it rounds to yellow in both schemes; plus the recoloring stylesheet of option (b) for libadwaita, behind a switch, off at first.** Skip full themes (option c). Detail and reasons under "Recommendation".

## What our desktop has today

Read on the image built from `main` by the base system's coordinator (2026-12-22):

- The portal frontend (`xdg-desktop-portal` 1.22.1) is in the image, but **no backend**: nothing answers the settings portal.
- GTK 3 is in the image, with the GSettings schemas of `gsettings-desktop-schemas`. GTK 4, libadwaita, Qt 5 and Qt 6 are not.
- There is **no dconf**, so GSettings keeps values in memory only. A value set is lost when the program ends, and every program reads the schemas' defaults.
- No `settings.ini`, no toolkit environment variables (`GTK_THEME`, `QT_QPA_PLATFORMTHEME`), no `kdeglobals`.
- Icon themes: `hicolor` only. Our cursor theme is arriving (`desktop/cursor-theme/`), with `XCURSOR_THEME` and `XCURSOR_SIZE` in the session.
- Fonts: Noto, DejaVu and others. **Inter is not installed** where fontconfig reads; the font preferences are T373.
- Flatpak: one global override (our file policy), under the permission ceiling of D190. Anything every app should receive (a folder, a variable) must be inside that ceiling.

So a Flatpak app on our image today gets toolkit defaults for everything. Our own spec measured that GTK waits up to 50 s at start when the portal is installed with no backend (spec 02, section 10.16) (S).

## What each toolkit takes today

### Through which channel

On a desktop that is neither GNOME nor KDE, in December 2026:

| Toolkit (version tried) | Channel on the host | Channel in Flatpak | Which wins |
| --- | --- | --- | --- |
| GTK 4 (4.22) | The settings portal, if one is installed; else `~/.config/gtk-4.0/settings.ini` | The settings portal | The portal. With a portal, every key it does not send takes GTK's built-in value, and that beats `settings.ini` (P, T) |
| libadwaita (1.9) | The portal, then GSettings, then the GTK theme's name | The portal only | The portal, key by key (P) |
| GTK 3 (3.24.52) | GSettings; `settings.ini` loses to it, even with GSettings keeping only its defaults, as on our image (P, T) | The portal | GSettings, or the portal in a sandbox (P, T) |
| Qt 6 (6.11) | A platform theme plugin, chosen by `QT_QPA_PLATFORMTHEME` or by the desktop's name | The same, and the portal theme by default | The variable, then the desktop's name (P) |
| Qt 5 (5.15) | As Qt 6 | As Qt 6, but its portal theme reads no appearance | As Qt 6 (P) |

The sources:

- **GTK 4.** Since 4.22 (its 4.21.0 development release), the Wayland backend reads settings from the portal only, with no GSettings fallback ([NEWS](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/NEWS), "Stop using gsettings as fallback in the wayland settings code") (P). It uses the portal outside a sandbox too, whenever `org.freedesktop.portal.Desktop` can be started on the session bus ([gdk.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gdk/gdk.c), `gdk_display_should_use_portal`) (P). Its table of keys, and the built-in value used when the portal sends none, is in [gdksettings-wayland.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gdk/wayland/gdksettings-wayland.c) (P). A value from the display outranks one from `settings.ini` ([gtksettings.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtksettings.c), `settings_update_xsetting`) (P).
- **libadwaita.** [adw-settings.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/main/src/adw-settings.c) tries the portal, then GSettings (only outside a sandbox: [adw-settings-impl-gsettings.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/main/src/adw-settings-impl-gsettings.c)), then the theme's name (P).
- **GTK 3.** [gdkscreen-wayland.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/gtk-3-24/gdk/wayland/gdkscreen-wayland.c) reads the portal only in a sandbox or with `GTK_USE_PORTAL=1` ([gdk.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/gtk-3-24/gdk/gdk.c)), else GSettings (P).
- **Qt.** [qguiapplication.cpp](https://github.com/qt/qtbase/blob/dev/src/gui/kernel/qguiapplication.cpp) and [qgenericunixtheme.cpp](https://github.com/qt/qtbase/blob/dev/src/gui/platform/unix/qgenericunixtheme.cpp) (P). With `XDG_CURRENT_DESKTOP=Rouge`, Qt first looks for a platform theme plugin named `rouge`, then falls back to its generic theme. Inside Flatpak it puts the portal theme first.

### What each takes

"Portal" below means the portal's standard keys (`org.freedesktop.appearance`) or GNOME's keys that the portal passes on (`org.gnome.desktop.interface` and others). A backend of ours can serve both: the frontend passes on any namespace a backend serves (P, [Settings](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)).

| Setting | GTK 4 + libadwaita | GTK 4 alone | GTK 3 | Qt 6 | Qt 5 |
| --- | --- | --- | --- | --- | --- |
| Interface font, size | Portal `font-name` (P, T) | Same (P, T) | Same, or GSettings (P, T) | Platform theme: `kdeglobals` `font`, qt6ct, the GTK 3 theme; the generic theme says "Sans Serif" 9 pt (P, T) | Same (P, T) |
| Monospace font | Portal `monospace-font-name` (1.7+) (P) | App's own | App's own | Platform theme (P) | Same |
| Text scale | Portal `text-scaling-factor` (P) | Same | Same | None of its own; the font size | Same |
| Light or dark | Portal `color-scheme` (P, T) | Portal `color-scheme`, as CSS `prefers-color-scheme` (4.20+) (P); GTK's own theme did not turn dark from it in 4.22, only from a theme name (T) | Only through the theme's name (`Adwaita-dark`) or `gtk-application-prefer-dark-theme` (P, T) | Portal theme (6.5+) or a platform theme (P, T) | Platform theme only (P) |
| Accent | Portal `accent-color`, rounded to one of 9 (1.6+) (P, T) | Portal `accent-color` as the named color `accent_color` (4.24+) (P) | None | Not from the portal; a platform theme's palette (P, T) | Same |
| High contrast | Portal `contrast` (P) | Portal `contrast` (P) | Theme name `HighContrast` | Portal theme (6.10+) (P) | None |
| Reduced motion | Portal `reduced-motion` (1.9+) (P) | Same (4.20+) (P) | `enable-animations` | Portal theme (6.12+) (P) | None |
| Cursor theme, size | Portal; drawn by the compositor through cursor-shape-v1 (P) | Same | Portal or GSettings | `XCURSOR_*`; cursor-shape-v1 from 6.6 (P) | `XCURSOR_*` (P) |
| Icon theme | Portal `icon-theme` (P) | Same | Same | Platform theme (P) | Same |
| Double-click time | Portal `org.gnome.desktop.peripherals.mouse` (P) | Same | Same | Platform theme (P) | Same |
| Window buttons: which, which side | Portal `button-layout` (GNOME key); the standard `button-placement` from GTK 4.25.1 (P, T) | Same (P) | `button-layout` (P, T) | Server-side frame: ours (P) | Ours, or Qt's own frame (P) |
| Frame | Drawn by the app; never asks for ours (P) | Same | Drawn by the app; asks for ours only through KDE's older protocol with `GTK_CSD=0` (P) | Asks for ours, always (6.x) (P, T) | Lets the compositor choose (P); on ours it drew its own frame, buttons on the right (T) |

Notes on the table:

- GTK 4's accent setting arrived in 4.24 (September 2026) and `button-placement` in 4.25.1 (November 2026, a development release) ([NEWS](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/NEWS)) (P). Flathub's GNOME 51 runtime carries 4.24 (U).
- libadwaita sets GTK's theme name to an empty theme of its own and ignores the one asked, unless `GTK_THEME` is set ([adw-style-manager.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/main/src/adw-style-manager.c)) (P).
- Qt sources: the portal theme reads `color-scheme` (6.5+), `contrast` (6.10+) and `reduced-motion` (6.12+), never `accent-color` ([qxdgdesktopportaltheme.cpp](https://github.com/qt/qtbase/blob/dev/src/plugins/platformthemes/xdgdesktopportal/qxdgdesktopportaltheme.cpp)) (P). Qt 6 always asks for a server-side frame ([qwaylandxdgshell.cpp](https://github.com/qt/qtbase/blob/dev/src/plugins/platforms/wayland/plugins/shellintegration/xdg-shell/qwaylandxdgshell.cpp)) (P).
- KDE apps (built on KDE Frameworks) outside Plasma force the Breeze style and a Breeze color scheme that follows light or dark, unless `QT_STYLE_OVERRIDE` is set ([kstylemanager.cpp](https://invent.kde.org/frameworks/kconfigwidgets/-/blob/master/src/kstylemanager.cpp), [kcolorschememanager.cpp](https://invent.kde.org/frameworks/kcolorscheme/-/blob/master/src/kcolorschememanager.cpp)) (P).

### What a Flatpak app can see

- **The portal.** Every app reaches it; this is the one channel that needs no permission (P, [Flatpak: desktop integration](https://docs.flatpak.org/en/latest/desktop-integration.html)).
- **Fonts.** The host's fonts are mounted at `/run/host/fonts`, the user's at `/run/host/user-fonts`; the host's fontconfig rules are not (P, [flatpak-run.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-run.c)). So Inter must be installed in the image for an app to have it, and "system-ui means Inter" (T373) does not cross: the app asks for the font by the name the portal gives.
- **Icon and cursor themes.** The host's `/usr/share/icons` is mounted at `/run/host/share/icons`, always (P, flatpak-run.c `add_icon_path_args`). Whether our permission ceiling lets that through is open on T288 (U).
- **Files in the account** (`gtk.css`, `settings.ini`, `kdeglobals`). Not seen: an app's `XDG_CONFIG_HOME` is its own folder. An override such as `--filesystem=xdg-config/gtk-4.0:ro` mounts the host's folder over the app's own copy ([flatpak-context.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-context.c), "Special case subdirectories of the cache, config and data xdg dirs") (P).
- **GTK 3 themes.** Only as Flatpak extensions, `org.gtk.Gtk3theme.<name>`, installed automatically when the host's GSettings key `org.gnome.desktop.interface gtk-theme` names one ([flatpak-utils.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-utils.c), `flatpak_get_gtk_theme`) (P). On our image that key always reads its default, `Adwaita` (no dconf), so nothing would be installed automatically.
- **GTK 4 themes.** No extension point exists; a theme reaches an app only by a filesystem override of the themes folder (S, [adw-gtk3's README](https://github.com/lassekongo83/adw-gtk3)).
- **Qt styles and platform themes.** The KDE runtime has extension points `org.kde.KStyle.*` (installed automatically by the GTK theme's name, as above) and, from its 6.12 branch, one for platform themes ([org.kde.Sdk.json.in](https://invent.kde.org/packaging/flatpak-kde-runtime/-/blob/qt6.12/org.kde.Sdk.json.in)) (P). It ships Breeze and plasma-integration, KDE's platform theme, which inside a sandbox reads `kdeglobals` through the portal as `org.kde.kdeglobals.*` namespaces ([khintssettings.cpp](https://invent.kde.org/plasma/plasma-integration/-/blob/master/qt6/src/platformtheme/khintssettings.cpp)) (P).
- **The environment.** Flatpak passes `XDG_CURRENT_DESKTOP` and `QT_*` into the sandbox, and clears a few others ([flatpak-run.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-run.c), `default_exports`) (P).

## How far a theme can go beyond settings

### GTK 4 with libadwaita

Most new GNOME apps on Flathub are built on libadwaita.

**What its developers say.**

- The 2019 open letter "Please don't theme our apps" asked distributions not to restyle third-party apps: "The problem we're facing is the expectation that apps can be arbitrarily restyled without manual work" ([stopthemingmy.app](https://stopthemingmy.app/)) (P).
- With libadwaita 1.0 its stylesheet became part of its API. `GTK_THEME` and a user `~/.config/gtk-4.0/gtk.css` "keep working", but "the fact that the themes keep working doesn't mean they are supported" ([a GNOME developer's post, 2021](https://blogs.gnome.org/alatiera/2021/09/18/the-truth-they-are-not-telling-you-about-themes/)) (P).
- A recoloring API for vendors, apps and users has been an open issue since January 2021 ([libadwaita#53](https://gitlab.gnome.org/GNOME/libadwaita/-/issues/53)) (P). In December 2026 there is still no supported way for a desktop to restyle libadwaita apps (P, from its source at `main`).

**What exists.**

- **Colors.** Since 1.6 (September 2024) every named color is a CSS variable (`--accent-bg-color`, `--window-bg-color`, `--headerbar-bg-color` and about 60 others), documented for apps to override ([CSS variables](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/css-variables.html)) (P). GTK loads the user's `gtk.css` above both the theme and the app's own CSS ([gtksettings.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtksettings.c), priority `USER`, 800, against the app's 600 and the theme's 200) (P). So a user stylesheet that sets these variables recolors every libadwaita app, and wins over an app's own colors (T).
- **The accent.** Since 1.6 libadwaita reads the portal's accent and rounds it to the nearest of nine colors in Oklch: blue, teal, green, yellow (`#c88800`), orange, red, pink, purple, slate ([adw-accent-color.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/main/src/adw-accent-color.c), `adw_accent_color_nearest_from_rgba`) (P). Its line between orange and yellow is a hue of 75.5°. Our light accent's hue is 82.7°, so `#f0b100` becomes yellow `#c88800`, with white text on it where ours has `#1a1a1a`. Our dark accent's hue is 71.5°, so `#d08700` becomes orange `#ed5b00` (P, T: the calculator's equals key in `calc-A-light` and `calc-A-dark`). The portal carries one accent for both schemes, so a backend of ours can send the light one always, and libadwaita shows its yellow in both. A user stylesheet can set any accent; the nine are only what the setting reaches.
- **Fonts.** The interface font is GTK's `font-name`; since 1.7, `document-font-name` and `monospace-font-name` too (P).
- **Shapes.** One geometry variable exists, `--window-radius` (15 px) (P). Everything else is written into the stylesheet: buttons 34 px high (24 + padding) with a 9 px radius, cards 12 px, popovers and dialogs 15 px, the header bar 47 px ([src/stylesheet](https://gitlab.gnome.org/GNOME/libadwaita/-/tree/main/src/stylesheet)) (P). Only CSS rules on its selectors reach them, which is the unsupported route.
- **Opting out.** An app cannot refuse the system's accent except by setting its own in CSS, and cannot refuse high contrast ([Styles and appearance](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/styles-and-appearance.html)) (P).

### GTK 4 without libadwaita

- GTK 4's own theme ("Default", formerly Adwaita) has its colors written into each rule. Measured in 4.22: its light stylesheet (147 KB) uses no CSS variable and one named color in its rules; it only declares the old named colors for apps (`theme_bg_color` and others) (T, from the stylesheet inside `libgtk-4.so`).
- So redefining named colors in a user `gtk.css` changes nothing in a plain GTK 4 app's own widgets under GTK's own theme. A theme chosen by `gtk-theme-name` (from a themes folder), or rules on GTK's selectors in the user stylesheet, reach them.
- adw-gtk3 ships a GTK 4 theme too: its `gtk-4.0/gtk.css` imports a copy of libadwaita's whole stylesheet (432 KB), so a plain GTK 4 app looks like a libadwaita one and takes the same variables. With it and our stylesheet, `gtk4-widget-factory` took our accent, grays and fonts (T, `gtk4-B-light` and `gtk4-B-dark`). That copy is libadwaita's own code, LGPL 2.1 or later.
- GTK 4.24 adds the portal's accent as a named color, `accent_color`, for the theme to use (P); GTK 4's own theme does not use it in 4.22 (T).
- In Flatpak, a GTK 4 theme reaches an app only through a filesystem override of the themes folder; there is no extension point (S, [adw-gtk3's README](https://github.com/lassekongo83/adw-gtk3)).
- Our own earlier proof found the same (spec 02, section 10.16): plain GTK 4 apps take a theme of ours completely; libadwaita apps ignore it, and forcing it with `GTK_THEME` broke GNOME Calculator (S).

### GTK 3

- A GTK 3 theme can restyle everything: it is a full stylesheet with images, and GTK 3 apps were written expecting themes (P).
- GTK 3's own Adwaita has its colors written into each rule too (measured in 3.24.52: no variables, one named color used) (T). So a user `gtk.css` of named colors recolors nothing unless the theme underneath reads them.
- **adw-gtk3**, a GTK 3 theme made to look like libadwaita, reads libadwaita's named colors in its rules (`@window_bg_color` 210 times, `@accent_bg_color` 173 times, measured in 6.5) (T). On it, the same small stylesheet that recolors libadwaita recolors GTK 3 apps. It is LGPL 2.1 ([LICENSE](https://github.com/lassekongo83/adw-gtk3/blob/main/LICENSE)) (P) and on Flathub as `org.gtk.Gtk3theme.adw-gtk3` and `-dark` (P).
- GTK 3 does not read the portal's light or dark setting (P, [gdkscreen-wayland.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/gtk-3-24/gdk/wayland/gdkscreen-wayland.c): no `org.freedesktop.appearance` key in its table). A desktop serves `gtk-theme` as `<theme>-dark` for dark, and that theme must exist: `Adwaita-dark` for GTK 3 is a separate package (gnome-themes-extra), and without it GTK 3 falls back to light Adwaita (T, `gtk3-A-dark` is light). `adw-gtk3-dark` worked (T).

### Qt 6 and Qt 5

What can change Qt apps, from least to most ([sources above](#what-each-takes); the Qt runtime and platform theme sources are KDE's and Qt's own repositories) (P unless marked):

- **A palette and fonts from a platform theme.** Qt has no stylesheet of the system's. Its colors come from the platform theme's palette, its controls from a style (Fusion by default outside KDE).
  - Qt's built-in `kde` platform theme (in qtbase, no KDE library needed) reads `kdeglobals` from the account and from `/etc/xdg`, with `KDE_SESSION_VERSION` set ([qkdetheme.cpp](https://github.com/qt/qtbase/blob/dev/src/gui/platform/unix/qkdetheme.cpp)): fonts, colors, the icon theme, double-click time, the style's name.
  - Inside Flatpak, the KDE runtime's plasma-integration reads the same keys through the portal (`org.kde.kdeglobals.<group>`), so our portal backend can serve them with nothing of ours inside the sandbox.
  - `qt6ct` and `qt5ct` do the same from their own files; the original project is archived (P, [repository](https://github.com/trialuser02/qt6ct)), and neither is in the KDE runtime (U).
  - Qt's `gtk3` platform theme builds a palette from the GTK 3 theme and its colors (T: on adw-gtk3 with our stylesheet, Qt 6 took our accent as its selection, and Inter at 9 pt where we asked 9.75).
  - What we saw: with the portal theme, Qt 6 took dark and nothing else (its font stayed "Sans Serif" 9 pt, its selection Fusion's blue); with `kdeglobals` (Qt 6 and Qt 5) and with qt6ct, it took Inter 9.75 pt and our colors (T).
  - Qt's palette has roles our tokens do not name (the bevel shades Light, Midlight, Mid, Dark, Shadow). The trial used neutral grays for them; a real `kdeglobals` needs those values added to `kit/design` first.
- **A style.** Our own `QStyle` plugin, or Kvantum (SVG themes, maintained), reaches the controls' shapes. Inside Flatpak only through `org.kde.KStyle.*` extensions, or the 6.12 runtime's platform theme extension point.
- **A platform theme plugin named after our desktop** (`rouge`), which Qt loads with no variable on our session. It uses Qt's private interfaces, so it is rebuilt for each Qt minor version and each runtime branch (U).
- **Out of reach:** Qt Quick apps on the Material, Universal or Basic styles; apps that set their own style or ship their own stylesheet; KDE apps, which use Breeze with their own color scheme unless told otherwise (see the notes under the table).
- **Upkeep cost of the old routes:** adwaita-qt and QGnomePlatform, which made Qt apps look like GNOME's, are archived ([adwaita-qt](https://github.com/FedoraQt/adwaita-qt)).

### Electron and Chromium

- On an unknown desktop Chromium uses its "Classic" look, not GTK's colors. It reads the portal's `color-scheme`, `accent-color`, `contrast`, `reduced-motion` and `button-placement` ([portal_settings_linux.h](https://github.com/chromium/chromium/blob/main/ui/linux/portal_settings_linux.h)) (P). The milestone each key arrived in is not verified (U).
- An Electron window with a native frame uses ours whenever the compositor offers xdg-decoration ([native_window.cc](https://github.com/electron/electron/blob/main/shell/browser/native_window.cc)) (P); Chromium draws its own frame unless "Use system title bar and borders" is on (P).
- Inside the window, nothing beyond light or dark and the accent: web content is the app's.

### Firefox

- Firefox is a GTK 3 app. It reads the portal's `color-scheme`, `contrast`, `reduced-motion` and `accent-color`, GTK's font, its theme and `gtk-decoration-layout` ([nsLookAndFeel.cpp](https://github.com/mozilla-firefox/firefox/blob/main/widget/gtk/nsLookAndFeel.cpp)) (P).
- It applies the portal's accent only when the GTK theme is Adwaita or one of its family; otherwise it takes the theme's `accent_bg_color` (P). So our accent reaches it through either route.
- It draws its own title bar on Wayland, with the buttons where `gtk-decoration-layout` puts them ([nsWindow.cpp](https://github.com/mozilla-firefox/firefox/blob/main/widget/gtk/nsWindow.cpp)) (P).
- Tried with the Flathub build, 162.0.2, under our compositor at scale 2 (T2535). By default it draws its own frame: the buttons are on our side, in our order, and are its own pictures. A person's `gtk.css` does not change them, also with `widget.gtk.non-native-titlebar-buttons.enabled` off.
- With `browser.tabs.inTitlebar` 0 it asks for a server frame through KDE's protocol and gets ours: the bar, its buttons, a double press to maximize and full screen. The bar costs 32 points of height.
- A Flatpak of it reads defaults for every profile from `/app/etc/firefox`, which is its `systemconfig` extension: `defaults/pref/*.js` or `policies/policies.json`. A person's own choice (Customize Toolbar, "Title Bar") wins over both.

### What other desktops do

| Desktop | GTK 3 | GTK 4 and libadwaita | Flatpak | How it has held up |
| --- | --- | --- | --- | --- |
| elementary OS | Its own stylesheet | Granite 7 ships its own GTK 4 stylesheet; libadwaita turns its own off when Granite is loaded ([adw-style-manager.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/main/src/adw-style-manager.c)) (P) | Its apps use its own runtime, `io.elementary.Platform` = GNOME's plus its stylesheet (P, [flatpak-platform](https://github.com/elementary/flatpak-platform)) | Works for its own apps; Flathub's libadwaita apps keep Adwaita, with the accent rounded to the nine (P) |
| COSMIC (System76) | adw-gtk3 | "Apply current theme to GNOME apps" writes `~/.config/gtk-4.0/gtk.css` and `gtk-3.0/gtk.css`: 36 named colors, no shapes (P, [gtk4_output.rs](https://github.com/pop-os/libcosmic/blob/master/cosmic-theme/src/output/gtk4_output.rs)) | `flatpak override --user --filesystem=xdg-config/gtk-4.0:ro` (and 3.0) (P, cosmic-settings-daemon) | Off by default; colors only |
| KDE Plasma | Breeze GTK, plus `colors.css` written by kde-gtk-config (P) | An option to recolor libadwaita from Breeze colors landed in November 2026, off by default, not yet released (P, kde-gtk-config commit `cacfb400`) | `org.gtk.Gtk3theme.Breeze` on Flathub (P) | Recoloring libadwaita came last and stays off by default |
| Linux Mint | Its themes | libAdapta, a fork of libadwaita that follows the GTK 3 theme, because "LibAdwaita... refused requests to support theming" (P, [libadapta](https://github.com/xapp-project/libadapta)) | Not reached | Stalled at libadwaita 1.5 since June 2025 (P) |
| Zorin OS | Its themes | A patched libadwaita, for themes that opt in (P, [Zorin help](https://help.zorin.com/docs/system-software/third-party-themes/)) | "Flatpak and Snap... won't" be affected (P) | Reported unreliable on 18 (S) |
| Ubuntu | Yaru | Patches its own libadwaita for Yaru's accents (P, [patches.ubuntu.com](https://patches.ubuntu.com/liba/libadwaita-1/libadwaita-1_1.10.0-0ubuntu2.patch)) | Not reached (U) | Carried on every release |

What this says: the desktops that tried to restyle libadwaita itself (Mint, Zorin, Ubuntu) had to patch or fork it, and none of that reaches Flathub. The ones that reach Flathub (COSMIC, and KDE's new option) recolor only, through the account's `gtk.css` and an override, and leave it off by default.

## Our look, lever by lever

Our look is in `kit/design/` (tokens for colors, type, radii and control sizes, light and dark). What each lever can match:

| Part of our look | Settings (a) | Recoloring stylesheet (b) | Full theme (c) |
| --- | --- | --- | --- |
| System font, Inter 13 px (9.75 pt) | Yes: GTK 4, libadwaita, GTK 3 through the portal, Qt through `kdeglobals` (T); host GTK 3 through a schema override (argued, U). Needs Inter in the image | – | – |
| Monospace, Fira Code 12 px | libadwaita 1.7+ and Qt; others use their own | – | – |
| Light and dark | libadwaita, Qt 6 (T); GTK 3 and GTK 4's own theme only through a theme name that exists (T) | – | – |
| Accent `#f0b100` / `#d08700` | libadwaita: rounded to yellow `#c88800` (or orange, see above), white text (T). GTK 4.24+ and Chromium take it as sent. Qt: through `kdeglobals` (T) | Exact, with our dark text on it, in libadwaita; in GTK 3 and GTK 4 on adw-gtk3 (T) | Exact everywhere it is applied |
| Grays and backgrounds (`chrome`, `surface-1..3`, fills, lines) | Qt through `kdeglobals` (T); nothing in GTK | Exact in libadwaita and on adw-gtk3 (T) | Exact |
| Selection (accent at 35%) | Qt: as the selection role | libadwaita derives it from the accent; close, not exact (U) | Exact |
| Focus ring (accent at 50%, 2 px) | No | libadwaita derives its focus ring from the accent; width fixed (U) | Exact |
| Corner radii (controls 9, popups 12, window 18) | No | Only `--window-radius` (one value) | Yes, by selector |
| Control heights (24 pt regular) | No | No | Yes, by selector; libadwaita's are 34 px, and its layouts assume them |
| Scroll bars (overlay, 6 to 11 px) | Overlay: yes in GTK (`overlay-scrolling`) | No | Yes, by selector |
| Header bar height (our bar 38 pt) | No | No | By selector (T: `adw-C`, 38 px) |
| Window buttons: which, which side | Yes: close, minimize, zoom on the left, in GTK 4, libadwaita, GTK 3, Firefox, Chromium (P, T) | – | – |
| Window buttons: our three round lights | No: GTK draws its own buttons | No | By selector only (T: `adw-C`, `gtk4-C`), unsupported |
| Frame of Qt 6 and Electron windows | Ours: they ask for a server-side frame (T for Qt 6) | – | – |
| Cursor | Yes, our theme by name, if the image ships it where apps look | – | – |
| Icons | Yes, a theme by name (only `hicolor` today) | – | – |

What cannot be reached, and why:

- **Shapes in libadwaita apps, in a way that holds.** libadwaita exposes colors as variables and one radius. Heights, paddings and radii are literal values in about 430 KB of CSS, chosen with its layouts. Rules of ours on its selectors work today (T) and can break with any release.
- **Our window lights.** A GTK app draws its own title bar and window buttons. The setting chooses which buttons and which side, never their look. Our lights in a GTK window (T, `adw-C`) are a stylesheet on `windowcontrols`, the same unsupported route.
- **An app's own CSS and its hardcoded colors.** An app can ship CSS above the theme; only the user stylesheet is above it. Colors set in code (drawing areas, custom widgets) are out of reach of every lever.
- **Qt Quick apps on Material, Universal or Basic, and KDE apps' Breeze.** They do not ask the platform for a style.

## What we saw

Pictures of four real apps and a Qt window, each before (toolkit defaults) and after each lever, at scale 1 and 2, light and dark, on our own compositor running headless. How they were made is at the end. Names are `<app>-<lever>-<scheme>.png`.

| App | Toolkit | 0: defaults | A: settings | B: (A) + our stylesheet | C: (B) + geometry sketch |
| --- | --- | --- | --- | --- | --- |
| `adw` (libadwaita's demo) | libadwaita 1.9.4 | Adwaita Sans 11, close on the right | Inter, close-minimize-zoom on the left | Our grays: bars `#ececec`, content `#ffffff`; dark `#262626`, `#121212` | Our 38 px bar and three lights |
| `calc` (GNOME Calculator) | libadwaita 1.9.4 | Blue `#3584e4` equals key | Yellow `#c88800` (light), orange `#ed5b00` (dark), white text | `#f0b100` / `#d08700` with `#1a1a1a` text | – |
| `gtk4` (gtk4-widget-factory) | GTK 4.22.5 | GTK's theme, stays light when dark is asked | Inter, buttons on the left; dark only with the theme name | On adw-gtk3: libadwaita's look in our colors | Our control height and radii, our lights |
| `gtk3` (gtk3-widget-factory) | GTK 3.24.52 | Adwaita | Inter, buttons left; stays light (no `Adwaita-dark` theme) | On adw-gtk3: our colors, dark works | – |
| `qt6` (a small PyQt window) | Qt 6.11.3 | Fusion, Sans Serif 9 pt, blue selection, our server frame | `P` (portal theme): dark only. `K6` (`kdeglobals`): Inter 9.75, our colors. `T6` (qt6ct): the same. `G` (gtk3 theme): Inter 9, our accent | – | – |
| `qt5` | Qt 5.15.18 | As Qt 6, own frame, never dark | `K5`, `T5`: Inter and our colors, dark works; `G`: as Qt 6 | – | – |

At scale 2 (`s2/`), libadwaita, GTK 4, GTK 3 and Qt 6 rendered sharp at twice the size, with no lever needing a change for scale (T).

## What breaks and what it costs

| Lever | Value | What can break | Upkeep | Rank |
| --- | --- | --- | --- | --- |
| Portal backend with appearance and GNOME's keys | High: font, dark, button side, reduced motion, contrast, icons, cursor, accent for every GTK 4, libadwaita, Chromium, Firefox and Qt 6 app, Flatpaks included | Little: these are the toolkits' public settings | Low: one D-Bus interface of ours. GTK reads GNOME's key names, which may change between releases (P: GTK 4.25 added the standard `button-placement` beside GNOME's key) | 1 |
| `kdeglobals` for Qt (file on the host, `org.kde.kdeglobals.*` through the portal) | High for Qt: font and all colors | Fusion only; KDE apps keep Breeze; Qt Quick apps ignore it | Low: a file format stable since KDE 4 (U). Needs bevel-shade tokens | 2 |
| GSettings defaults for host GTK 3 (a schema override in the image) | Medium: font and button side for the few GTK 3 apps on the host | Nothing | Very low | 3 |
| Recoloring stylesheet for libadwaita (`gtk.css` in the account) | Medium to high: exact colors in every libadwaita app | Contrast: libadwaita's colors are tuned together, and ours must stay legible in every pairing (a yellow accent with white text already fails, hence our dark text). Apps that hardcode colors look mixed. Unsupported upstream: a bug report with our stylesheet on will be closed | Medium: libadwaita adds or renames variables (1.6 renamed every color to variables) | 4 |
| adw-gtk3 for GTK 3 and plain GTK 4 | Medium: GTK 3 and plain GTK 4 apps match libadwaita ones and take the same stylesheet | Two copies of libadwaita's stylesheet to follow; plain GTK 4 apps written for GTK's own theme can look off | Medium, and LGPL 2.1: shipped as a separate package in the image and as Flathub's extension, never copied into our repository | 5 |
| Geometry by selector (radii, heights, our lights) | Low to medium: a closer look in GTK apps | Every release can break a selector; layouts assume their heights; our lights in a GTK header bar sit next to GTK's own button spacing | High: three stylesheets (libadwaita, GTK 4, GTK 3) to keep in step with three projects | 6 |
| A Qt style or Kvantum theme of ours | Medium for Qt widget apps | KDE apps, Qt Quick apps | High: C++ against Qt's private interfaces, rebuilt per Qt minor version, and Flatpak extensions per runtime branch | 7 |
| A full GTK 3 and GTK 4 theme of ours | Highest reach in GTK 3 and plain GTK 4 | libadwaita apps ignore it (S, spec 02) | Highest, and no channel into Flatpak for GTK 4 | 8 |

Accessibility in all of this: high contrast and reduced motion are settings (a), and they must stay above any stylesheet. A recoloring stylesheet of ours has to give way when high contrast is on (libadwaita's `prefers-contrast: more` media query), or it erases what high contrast asks for (U: not tried).

## Options, and what each needs from the base system

### (a) Settings only

What apps get: our font and size, light or dark, the accent (rounded by libadwaita), window buttons on the left in our order, reduced motion, contrast, icons, cursor, double-click time. Qt apps also get our colors through `kdeglobals`.

What the base system ships:

1. **A portal backend of ours for `org.freedesktop.impl.portal.Settings`** (spec 34 plans `rouge-portals.conf`), serving:
   - `org.freedesktop.appearance`: `color-scheme`, `accent-color` (the light accent in both schemes), `contrast`, `reduced-motion`, `button-placement` (`close, minimize, maximize` on the left);
   - `org.gnome.desktop.interface`: `font-name` (`Inter Variable 9.75`: the family as the font's file names it), `document-font-name`, `monospace-font-name` (`Fira Code 9`), `gtk-theme`, `icon-theme`, `cursor-theme`, `cursor-size`, `text-scaling-factor`, `enable-animations`, `overlay-scrolling`, the font rendering keys;
   - `org.gnome.desktop.wm.preferences`: `button-layout` (`close,minimize,maximize:`);
   - `org.gnome.desktop.peripherals.mouse`: `double-click`, `drag-threshold`; `org.gnome.desktop.a11y.interface`: `high-contrast`;
   - `org.kde.kdeglobals.General`, `.KDE`, `.Icons` and `.Colors:*`: fonts and our colors, for Qt apps in the KDE runtime;
   - and the `SettingChanged` signal when any of them changes, so that apps follow without a restart.
   - The trial's stand-in for this backend was about 80 lines of Python; a real one belongs in our session's services.
2. **`/usr/share/xdg-desktop-portal/portals/rouge.portal` and `rouge-portals.conf`**, with `XDG_CURRENT_DESKTOP=Rouge` in the session. Today the frontend is installed with no backend, which also makes GTK wait at start (spec 02, 10.16).
3. **Fonts in the image:** Inter and Fira Code (both under the SIL Open Font License, U). Flatpak apps see the host's fonts at `/run/host/fonts`.
4. **An icon theme.** Only `hicolor` is in the image. Adwaita's icons are LGPL 3 or CC BY-SA 3.0 (U), a cost to weigh; an icon theme of ours is a separate project.
5. **Our cursor theme** where both host apps and Flatpaks look (`/usr/share/icons/<name>`; whether it crosses our permission ceiling is T288).
6. **For host GTK 3 apps:** a GSettings schema override in the image (`/usr/share/glib-2.0/schemas/*.gschema.override`) with the same font and button layout, since GTK 3 reads GSettings before `settings.ini` and our image has no dconf (T).
7. **For host Qt apps:** `/etc/xdg/kdeglobals` and, in the session, `QT_QPA_PLATFORMTHEME=kde` with `KDE_SESSION_VERSION=6` (Qt 6's built-in theme; Qt 5's reads the same file with `5`). Or a small platform theme plugin named `rouge`, loaded with no variable: more work, and per Qt version.
8. **Flatpak:** nothing beyond the portal. The ceiling (D190) needs no new entry.

### (b) (a) plus a recoloring stylesheet

What apps get in addition: our exact accent with dark text, our grays and backgrounds, our status colors, in every libadwaita app; in GTK 3 and plain GTK 4 apps too if adw-gtk3 is chosen.

What the base system ships in addition:

1. **The stylesheet, written by our settings daemon into each account** at `~/.config/gtk-4.0/gtk.css` (and `gtk-3.0`), regenerated from the tokens when the scheme or the accent changes, and removed when the switch is off. About 45 lines of variables; the light one is under "How the pictures were made". It should live in our own file, imported from `gtk.css`, so that a user's own `gtk.css` is kept (COSMIC does this with a symlink).
2. **Flatpak overrides** in the permission ceiling (D190): `xdg-config/gtk-4.0/gtk.css:ro` and `xdg-config/gtk-3.0/gtk.css:ro` for every app. Without them the stylesheet reaches host apps only. Corrected on 2026-12-23 (T761): this said the two folders, as COSMIC sets them (P). The folder `gtk-3.0` also holds `bookmarks`, the places a person saved in GTK's file dialog, which no app needs to read. The two entries need one thing more to work, and `gtk.css` has to hold our rules itself, not import them as item 1 says ([gtk-three-quarters.md](gtk-three-quarters.md), "Two files, not the folders").
3. **For GTK 3 and plain GTK 4 (optional):** the adw-gtk3 theme in the image (`/usr/share/themes/adw-gtk3*`, LGPL 2.1, as its own element), `gtk-theme` served as `adw-gtk3` or `adw-gtk3-dark`, and for Flatpak, Flathub's `org.gtk.Gtk3theme.adw-gtk3` extensions. Flatpak installs those automatically only when the host's GSettings key names the theme (P), so our schema override must set it too. For plain GTK 4 in Flatpak, the themes folder would need a filesystem override as well (`xdg-data/themes:ro`), and the theme installed in the account.
4. **A switch** in our settings, and the rule that the stylesheet steps aside under high contrast.

### (c) Full themes

What apps get in addition: our radii, control heights, scroll bars, focus rings and window lights in GTK apps; our shapes in Qt widget apps.

What it needs in addition: three stylesheets of ours (libadwaita's selectors, GTK 4's, GTK 3's) kept in step with each release, a Qt style plugin in C++ built per Qt version and shipped as Flatpak extensions per runtime branch, and a filesystem override for GTK 4 themes. Every project concerned asks desktops not to do this, and libadwaita apps' layouts are built around their own heights.

## Recommendation (mine)

**Do (a) now, and (b) for libadwaita behind a switch that starts off. Do not do (c).**

Why:

- (a) is what every toolkit supports, it reaches Flatpaks through one channel, and its pieces are needed anyway: our session has a portal frontend with no backend, which already costs GTK apps a wait at start. The settings make the largest visible difference for their price: Inter at our size, dark that follows ours, and the window buttons on our side in our order (compare `adw-0-light` with `adw-A-light`).
- Sending our light accent in both schemes keeps libadwaita apps on one yellow instead of yellow by day and orange by night.
- `kdeglobals`, on the host and through the portal, gives Qt apps our font and colors at the cost of a file (compare `qt6-0-light` with `qt6-K6-light`).
- (b) closes most of the remaining gap in libadwaita apps for about 45 lines of generated CSS, and two desktops already ship exactly this (COSMIC, and KDE behind an option). It is unsupported upstream and can make an app look wrong, which is why it should be a choice, off at first, and why it should step aside under high contrast. Turning it on by default can come later, after living with it.
- adw-gtk3 for GTK 3 and plain GTK 4 is worth it only if those apps matter to us; most of Flathub's GTK apps appear to be on libadwaita now (U, not counted). I would wait.
- (c) buys shapes we cannot keep: every release of three projects can break it, libadwaita's layouts assume their own heights, and its maintainers ask not to. The honest boundary is: our apps have our shapes, other toolkits' apps have our font, our colors and our button order.

## Questions for the owner

1. **How far should other toolkits' apps be made to look like ours?**
   - (lean) Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first.
   - Settings, and our colors on by default.
   - Settings only.
   - Full themes, shapes included.
2. **libadwaita rounds our accent to one of its own. Which do we accept?**
   - (lean) Its yellow `#c88800` with white text by default, and our exact accent when the recoloring switch is on.
   - Always our exact accent (the stylesheet on for everyone).
3. **Ship adw-gtk3 (LGPL 2.1, a third-party theme) for GTK 3 and plain GTK 4 apps?**
   - (lean) Not now; revisit if GTK 3 or plain GTK 4 apps we care about look out of place.
   - Yes, in the image and as Flathub's extension.
   - Write our own GTK 3 theme.
4. **Restyle GTK's window buttons into our three lights?**
   - (lean) No: the side and order are ours through settings; the look stays the toolkit's.
   - Yes, as part of the stylesheet, knowing it is unsupported.
5. **Qt apps: through `kdeglobals` (on the host and through the portal)?**
   - (lean) Yes; it needs a few palette roles added to `kit/design` (the bevel shades).
   - A platform theme plugin of ours instead.
6. **Q19 (how close to Adwaita's geometry our own controls are) is unchanged by this study**, but it is the question behind (c): the closer ours are to Adwaita's, the smaller the gap that settings and colors leave.

## How the pictures were made

Where: the remote build machine, in the workflow's own Fedora 44 container (aarch64), with no root. So nothing was installed: the packages were downloaded with `dnf download --resolve` (274 of them) and unpacked into a folder, with the environment pointed at it. Versions: GTK 4.22.5, libadwaita 1.9.4, GTK 3.24.52, Qt 6.11.3, Qt 5.15.18 (with PyQt6 and PyQt5), xdg-desktop-portal 1.22.1, adw-gtk3 6.5, Inter and Fira Code.

The compositor: ours (`desktop/compositor`, built in the container in 20 s), headless, 1280×900 at scale 1 and 2560×1800 at scale 2, taking each picture with its `picture` control command, cropped to the window.

The portal: the real frontend (`xdg-desktop-portal`, started with `-r`), a session bus of our own on which it can be started, the permission store, a stand-in for the document portal (it needs FUSE, which the container lacks), and a settings backend of ours in Python that answers `ReadAll` and `Read` from a JSON file. Each picture's values were written to that file before the app started. `GTK_USE_PORTAL=1` made GTK 3 read the portal as a Flatpak app would; GTK 4 and libadwaita read it on their own once it can be started.

Apps: `adwaita-1-demo`, `gnome-calculator`, `gtk4-widget-factory`, `gtk3-widget-factory`, and a small PyQt window (menu bar, tabs, buttons, check boxes, combo box, text field with a selection, slider, progress bar, list with a selected row), run with `GSK_RENDERER=cairo` and the Wayland backends.

The levers:

- `0`: the portal sends `color-scheme` only.
- `ini`: no portal values beyond that; `settings.ini` in `gtk-3.0` and `gtk-4.0` with Inter 9.75 and the button layout.
- `A`: the full settings of option (a), as listed under "Options".
- `B`: `A` with `gtk-theme` `adw-gtk3`, plus the stylesheet below in `gtk-3.0/gtk.css` and `gtk-4.0/gtk.css`.
- `C`: `B` plus a geometry sketch for GTK 4: header bar 38 px; buttons and entries 24 px high, radius 9; popovers 12; windows 18; the window buttons as 12 px circles in the accent, then the accent under black at 18% and 34%.
- `P`, `G`, `K6`/`K5`, `T6`/`T5` (Qt): `QT_QPA_PLATFORMTHEME` set to `xdgdesktopportal`, `gtk3`, `kde` (with `KDE_SESSION_VERSION` and a `kdeglobals` of our tokens), or `qt6ct`/`qt5ct` (with a color scheme of our tokens).

The settings' precedence was checked apart from the pictures, by printing GTK's own settings objects with a `settings.ini` in the account: GTK 4 without a portal on the bus took the file (font, layout, dark); GTK 3 took dark from it but font and button layout from GSettings' defaults.

The light stylesheet of option (b), as generated from `kit/design/tokens.md` (the dark one has the same names with the dark values):

```css
:root {
  --accent-bg-color: #f0b100;
  --accent-fg-color: #1a1a1a;
  --accent-color: #956c00;
  --window-bg-color: #ffffff;
  --window-fg-color: rgba(0,0,0,0.9);
  --view-bg-color: #ffffff;
  --view-fg-color: rgba(0,0,0,0.9);
  --headerbar-bg-color: #ececec;
  --headerbar-fg-color: rgba(0,0,0,0.9);
  --headerbar-backdrop-color: #ececec;
  --headerbar-shade-color: rgba(0,0,0,0.07);
  --sidebar-bg-color: #ececec;
  --sidebar-fg-color: rgba(0,0,0,0.9);
  --sidebar-backdrop-color: #ececec;
  --sidebar-shade-color: rgba(0,0,0,0.07);
  --sidebar-border-color: rgba(0,0,0,0.07);
  --card-bg-color: rgba(0,0,0,0.03);
  --card-fg-color: rgba(0,0,0,0.9);
  --card-shade-color: rgba(0,0,0,0.07);
  --dialog-bg-color: #ffffff;
  --dialog-fg-color: rgba(0,0,0,0.9);
  --popover-bg-color: #ffffff;
  --popover-fg-color: rgba(0,0,0,0.9);
  --popover-shade-color: rgba(0,0,0,0.07);
  --destructive-bg-color: #c53a3a;
  --destructive-fg-color: #ffffff;
  --destructive-color: #c53a3a;
  --success-bg-color: #18864b;
  --success-fg-color: #ffffff;
  --success-color: #18864b;
  --warning-bg-color: #9a6700;
  --warning-fg-color: #ffffff;
  --warning-color: #9a6700;
  --error-bg-color: #c53a3a;
  --error-fg-color: #ffffff;
  --error-color: #c53a3a;
}
/* For adw-gtk3 and older libadwaita, the same values as named colors:
   @define-color accent_bg_color #f0b100; and so on for each name above. */
```

The trial also set the secondary sidebar and thumbnail variables to the same values. Pictures and scripts are kept outside the repository, as the brief asked.
