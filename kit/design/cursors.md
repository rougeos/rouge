# Cursor sets compared

The desktop needs a pointer cursor set: the arrow, the hand, the I-beam, the resize arrows, the busy cursors and the rest. This note reviews the open sets that are alive today so that the owner can pick one, the way the icon sets were reviewed (D68). The comparison is a page built from the sets' own files; how to build it is under "Rerunning". No cursor files are committed: the sets have different licences and only one will be kept.

Status: research, 2026-12-17 (T093). Nothing here is decided.

## Summary

- Eight open sets were fetched and measured, and about fifteen more were surveyed from their repositories. Six are on the shortlist: **Adwaita** (GNOME), **Breeze** (KDE), **Bibata Modern**, **Phinger**, **Hackneyed** and **apple_cursor**. The last one imitates Apple's cursors.
- **No set covers every kind.** Phinger 2.2 comes closest: it has all 36 shapes of the Wayland cursor-shape protocol. Every other shortlisted set lacks one or two, usually `all-resize` or `dnd-ask` (both new in version 2 of the protocol) or `move`.
- **Only Hackneyed is under a permissive licence (MIT).** Every other complete set is copyleft (GPL, LGPL) or share-alike (CC BY-SA). One widely liked set, Posy's, is non-commercial. Whether copyleft or share-alike artwork may ship in the image is the owner's decision; this note marks each set and excludes none for it.
- **My recommendation: Adwaita, taken at its last Xcursor release (51.0) as our own copy.** Of the sets that do not copy Apple, it is closest to the classic Mac: a black arrow with a white edge, a black pointing hand, plain double arrows, and colour only where macOS has it. It is drawn at 1.5x as well as 1x and 2x. The costs are a share-alike or LGPL licence, no `move` drawing, and an upstream that has moved on to SVG cursors inside gnome-shell. The runner-up is Phinger (see "Shortlist").

## What we hold a set to

The kinds come from CSS's `cursor` values. The framework's `Cursor` enum (`kit/crates/core/src/surface.rs`) uses CSS names. So does the Wayland cursor-shape protocol, through which a toolkit asks the compositor for a shape by name, and so does KDE's SVG cursor format. The freedesktop "cursor-spec" is a draft from 2003 that was never adopted. A merge request to replace it with "use the CSS names" has been open since 2023 ([draft](https://wiki.freedesktop.org/Specifications/cursor-spec/), [MR 72](https://gitlab.freedesktop.org/xdg/xdg-specs/-/merge_requests/72)).

The list, 36 kinds: the 34 CSS values the cursor-shape protocol has had since version 1, and the two it added in version 2 ([cursor-shape-v1.xml](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/cursor-shape/cursor-shape-v1.xml); version 2 first released in wayland-protocols 1.42):

| Group | Kinds |
| --- | --- |
| General | default, context-menu, help, pointer, progress (animated), wait (animated) |
| Selection | cell, crosshair, text, vertical-text |
| Drag and drop | alias, copy, move, no-drop, not-allowed, grab, grabbing |
| Resizing and scrolling | all-scroll, col-resize, row-resize, n-, e-, s-, w-, ne-, nw-, se-, sw-resize, ew-, ns-, nesw-, nwse-resize |
| Zoom | zoom-in, zoom-out |
| Version 2 (not CSS) | dnd-ask, all-resize |

- **Our enum today** has 25 kinds. It has every general, selection and zoom kind, and alias, copy, grab, grabbing, not-allowed, move, the six two-way resizes and `none`. It lacks no-drop, all-scroll, the eight one-way resizes, dnd-ask and all-resize. The renderer underneath already has all-scroll and the one-way resizes.
- **Older names.** A theme for today's Linux also ships the X11 and Qt names that older programs ask for: left_ptr, xterm, hand2, watch, left_ptr_watch, fleur, X_cursor, openhand, closedhand, size_fdiag and others, plus libXcursor's hash names. Breeze's [alias list](https://invent.kde.org/plasma/breeze/-/blob/master/cursors/Breeze/src/alias.list) is a complete working example. If we take a set that lacks these (Adwaita has none), we add them as links at build time; no drawing is needed.
- **Animation.** `progress` and `wait` are animated in every shortlisted set (16 to 60 frames). macOS's busy cursor is the spinning wheel.
- **Left-handed variants.** No cursor format has a left-handed flag. A left-handed set is a separate theme: Bibata's `-Right`, Phinger's `-left`, Hackneyed's left-handed archives, Posy's `Left`. KDE declined to mirror cursors automatically ([bug 248007](https://bugs.kde.org/show_bug.cgi?id=248007)). This is optional for us.

## Formats a compositor loads

- **Xcursor.** One file per name holds bitmaps at several nominal sizes, with frames and delays for animation. libwayland-cursor and wlroots read it and pick the stored size nearest to the one asked for; they never scale ([xcursor.c](https://gitlab.freedesktop.org/wayland/wayland/-/blob/main/cursor/xcursor.c)). A set therefore looks right at a scale only if it ships that size: 24 px for 1x, 36 for 1.5x, 48 for 2x.
- **SVG cursors** (KDE Plasma 6.2 and later). A theme adds a `cursors_scalable/<name>/` folder with SVG files and a `metadata.json` that gives the nominal size, the hot spot (fractions allowed) and the frame delays ([format](https://invent.kde.org/plasma/breeze/-/blob/master/cursors/svg-cursor-format.md), [background](https://planet.kde.org/vlad-zahorodnii-2024-10-06-svg-cursors-everything-that-you-need-to-know-about-them)). The compositor draws them at any scale. They reach only clients that use the cursor-shape protocol; other clients still get Xcursor, so a theme ships both. GNOME 51 uses the same layout for its own Adwaita, now built into gnome-shell ([folder](https://gitlab.gnome.org/GNOME/gnome-shell/-/tree/main/data/cursor-theme/icons/Adwaita/cursors_scalable)). Breeze, Phinger 2.2 and Hackneyed 0.9.3 ship `cursors_scalable` in their archives.
- **hyprcursor** (Hyprland, BSD-3-Clause). A folder per cursor with PNG or SVG files and a `meta.hl`, packed as `.hlc` ([repository](https://github.com/hyprwm/hyprcursor), [making themes](https://github.com/hyprwm/hyprcursor/blob/main/docs/MAKING_THEMES.md)). It is not relevant unless we adopted its library.

Our compositor will draw the cursor itself, so we can take whichever form a set publishes. SVG sources let us render exact sizes for every scale, and recolour and redraw individual cursors as we do with icons. Clients that do not use the shape protocol still need Xcursor files in the image.

## The sets

"Measured" means read from the set's released Xcursor files by `cursors/fetch.mjs`, on 2026-12-17. "From source" means counted from the repository's name lists, not from built files.

| Set | Maker | Licence | Vector sources | Formats shipped | Sizes (px) | Coverage of the 36 | Busy frames | Latest release, upkeep |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Adwaita](https://gitlab.gnome.org/GNOME/adwaita-icon-theme) | GNOME (drawn by Jakub Steiner) | [LGPL-3.0 or CC-BY-SA-3.0](https://gitlab.gnome.org/GNOME/adwaita-icon-theme/-/blob/51.0/COPYING), either | One large SVG plus render scripts (51.0); one SVG per cursor in gnome-shell since GNOME 51 (GPL-2.0-or-later, the shell's licence) | Xcursor, Windows | 24, 30, 36, 48, 72, 96 | 34, measured; lacks move and dnd-ask; no older names | 60 at 16 ms | 51.0, 2026-09-14, the last with Xcursor files; moved to [adwaita-icon-theme-legacy](https://gitlab.gnome.org/GNOME/adwaita-icon-theme-legacy) |
| [Breeze](https://invent.kde.org/plasma/breeze/-/tree/master/cursors) | KDE (drawn by Ken Vermette) | [GPL-2.0](https://invent.kde.org/plasma/breeze/-/blob/master/cursors/Breeze/COPYING) in the cursor folder; its other file, COPYING-ICONS (LGPL-3.0-or-later), says it covers the icon theme, so which applies to the cursors is not stated | One SVG per cursor | Xcursor, SVG | 12 to 72 in steps of 6 (24 at 50 to 300%) | 34, measured; lacks dnd-ask and all-resize; one-way resizes are the two-way pictures | 23 at 30 ms | Plasma 6.8.4, 2026-11-26; cursors barely touched in 12 months |
| [Bibata](https://github.com/ful1e5/Bibata_Cursor) | Abdulkaiz Khatri | [GPL-3.0](https://github.com/ful1e5/Bibata_Cursor/blob/main/LICENSE) | One SVG per cursor; recolour at bibata.live | Xcursor, Windows | 16, 20, 22, 24, 28, 32, 40, 48 … 96 (no 36) | 35, measured; lacks all-resize | 54 at 40 ms | 2.0.7, 2024-06-18; 1 commit in 12 months |
| [Phinger](https://github.com/phisch/phinger-cursors) | Philipp Schaffrath | [CC-BY-SA-4.0](https://github.com/phisch/phinger-cursors/blob/master/LICENSE) | Figma file, exported to SVG on 24 and 32 grids | Xcursor, SVG | 24, 32, 48, 64, 72, 96, 128 (no 36) | 36, measured | 38 at 40 ms | 2.2, 2026-10-09; light and dark, each with a left-handed set |
| [Hackneyed](https://gitlab.com/Enthymeme/hackneyed-x11-cursors) | Richard Ferreira | [MIT](https://gitlab.com/Enthymeme/hackneyed-x11-cursors/-/blob/master/LICENSE) | SVG per size and hand | Xcursor, SVG, Windows | 24, 36, 48, 60, 72, 84, 96 | 35, measured; lacks all-resize | 16 at 30 ms | 0.9.3, 2024-11-09; no commits in 12 months |
| [apple_cursor](https://github.com/ful1e5/apple_cursor) | Abdulkaiz Khatri | [GPL-3.0](https://github.com/ful1e5/apple_cursor/blob/main/LICENSE) for the drawing; the design is Apple's | One SVG per cursor | Xcursor, Windows | as Bibata (no 36) | 35, measured; lacks all-resize | 40 at 20 ms | 2.0.1, 2024-05-05; no commits in 12 months |
| [Yaru](https://github.com/ubuntu/yaru) | Ubuntu | [CC-BY-SA-4.0](https://github.com/ubuntu/yaru/blob/master/LICENSE_CCBYSA) for the art, GPL-3.0 for the scripts | One large SVG | Xcursor, Windows | 24, 32, 48, 64, 96 (no 36) | 35, measured; lacks all-resize | 60 at 16 ms | 27.04.0, 2026-11-23; cursors last changed 2025-09 |
| [Posy's cursor](https://github.com/simtrami/posy-improved-cursor-linux) (Linux port) | Michiel de Boer; port by simtrami | [CC-BY-NC-4.0](https://github.com/simtrami/posy-improved-cursor-linux/blob/main/LICENSE): **non-commercial** | None in the port (converted from Windows files); a vector remake, [posys-cursor-scalable](https://github.com/Morxemplum/posys-cursor-scalable), is also NC | Xcursor | 32, 48, 64, 96, 128 (no 24) | 31, measured; lacks vertical-text, copy, zoom-in, zoom-out, all-resize; many kinds are the same picture | 77 at 33 ms | tag 1.6, 2022; remake 1.3, 2025-04 |
| [capitaine-cursors](https://github.com/keeferrourke/capitaine-cursors) | Keefer Rourke | [LGPL-3.0-or-later](https://github.com/keeferrourke/capitaine-cursors/blob/master/COPYING) | Inkscape SVG per cursor | none released; build with Inkscape and xcursorgen | 24 × chosen scales | from source: lacks ew-resize, ns-resize, zoom-out | 24 | r4, 2020; no commits since 2022. "Inspired by macOS" |
| [Simp1e](https://gitlab.com/cursors/simp1e) | community | [GPL-3.0-or-later](https://gitlab.com/cursors/simp1e/-/blob/master/LICENSE) | One SVG template, 25 colour schemes | Xcursor (Pling only) | 24, 32, 48, 72 | not verified | not verified | 20250223; no commits in 12 months |
| [Volantes](https://github.com/varlesh/volantes-cursors) | varlesh | GPL-2.0 | SVG per cursor | Xcursor | 24, 32, 48, 64 | not verified | not verified | no releases; last push 2022 |
| [Catppuccin](https://github.com/catppuccin/cursors) | Catppuccin | GPL-2.0 (from Volantes) | SVG | Xcursor, SVG, hyprcursor | Breeze's steps | not verified | not verified | 2.0.0, 2025-02 |
| [McMojave](https://github.com/vinceliuice/McMojave-cursors), [WhiteSur](https://github.com/vinceliuice/WhiteSur-cursors) | Vince Liuice | GPL-3.0; the design imitated is Apple's | SVG | Xcursor; WhiteSur also SVG | 32, 40, 48, 64 (no 24) | not verified | not verified | no releases; last push 2021 and 2025-04 |
| Others: BreezeX, Google Dot, Rose Pine (ful1e5 and forks, GPL-3.0); Vimix, Fluent (Vince Liuice, GPL-3.0); Oreo (GPL-2.0); elementary (GPL-3.0); Pop (CC-BY-SA-4.0); Vanilla-DMZ (CC-BY-SA-3.0, no live upstream) | | | | | | not measured | | |

Sources for the unmeasured columns: each project's repository and release pages, read on 2026-12-17. The coverage counts of the measured sets count a kind as present when its name exists, even when it is the same picture as another kind. The comparison page lists, set by set, the kinds that share a picture: for example, Breeze's one-way resizes are its two-way ones, and Bibata's ew-resize is its col-resize.

### Licences

- **Permissive:** Hackneyed (MIT). Nothing else on the shortlist.
- **Weak copyleft or share-alike:** Adwaita 51.0 (LGPL-3.0, or CC-BY-SA-3.0 at our choice); capitaine (LGPL-3.0-or-later).
- **Share-alike:** Phinger and Yaru (CC-BY-SA-4.0). Changed versions must carry the same licence; using them unchanged in an image needs attribution.
- **Copyleft:** Bibata, apple_cursor, Simp1e, McMojave and WhiteSur (GPL-3.0), Breeze (GPL-2.0, see the table), Volantes and Catppuccin (GPL-2.0). GNOME's own SVG Adwaita in gnome-shell falls under the shell's GPL-2.0-or-later.
- **Non-commercial:** Posy's cursor (CC-BY-NC-4.0), in both the port and the remake.
- **Imitations of Apple's cursors:** apple_cursor, McMojave and WhiteSur, and capitaine in part. Their licences cover the authors' drawings. The designs they reproduce are Apple's: the arrow's proportions, the hand, the spinning wheel's colours. That is a risk the owner weighs, separate from the licence.

Cursor files are artwork shipped beside the system, not linked code. Distributions ship such sets in their images with the licence text and sources carried alongside: Fedora Workstation's default is Adwaita and Ubuntu's is Yaru. Whether we accept that is the owner's call.

## Shortlist

**Adwaita (GNOME, 51.0).** The closest to the classic Mac without copying it: black shapes with a white edge, a black pointing hand, plain double arrows, and colour nowhere except the spinner. It ships 24, 36 and 48 px, so 1x, 1.5x and 2x are each drawn and not resampled. Against it: it lacks `move`, `dnd-ask` and every older name, all of which we would add. Upstream has frozen the Xcursor set as "legacy" and moved GNOME's cursors into gnome-shell as SVG files under the shell's GPL-2.0-or-later. Taking 51.0 means owning our copy, as with the icons. Its sources are one large SVG with render scripts, under LGPL-3.0 or CC-BY-SA-3.0.

**Phinger (2.2).** The only set with all 36 kinds, released two months ago, with SVG cursors for any scale and light, dark and left-handed variants. The drawing is modern and flat: rounded arrows, thin lines, small coloured badges for copy and alias. That is less classic Mac than Adwaita, and its thin lines are soft at 24 px. It ships no 36 px size, so at 1.5x a compositor using Xcursor picks 32 or 48. CC-BY-SA-4.0.

**Breeze (KDE).** Carefully drawn and maintained with Plasma, with SVG sources and `cursors_scalable`, and sizes in 25% steps. Its look is KDE's: teal dots in the resize arrows and a coloured spinner, which macOS would not do. Its one-way resizes are its two-way pictures. The cursor folder's licence is GPL-2.0, but KDE's files leave room for doubt.

**Bibata Modern Classic.** The most used community set, polished and heavy, with very rounded shapes and a busy animation. It has every kind but `all-resize`. It has no 36 px size, and only one commit in the past year. GPL-3.0.

**Hackneyed.** The only permissive set (MIT), with every kind but `all-resize`, SVG files, 24/36/48 px, and left-handed archives. The look is Windows 3.x and NT: white arrows, chunky outlines. It suits a retro theme, not D63.

**apple_cursor ("macOS").** The closest look to what the owner uses daily, and the page shows it next to the real thing. GPL-3.0 covers only the drawing; the design is Apple's. It has had no commits in the past year and has no 36 px size. Kept on the list for comparison, not as a recommendation.

**Recommendation: Adwaita 51.0**, for its fit with D63 and its true 1.5x size. Phinger is second if completeness and an active upstream matter more than the classic look. Hackneyed is the only way to avoid copyleft and share-alike entirely; that would mean drawing our own in time.

## macOS, for comparison

The page shows the macOS set in two ways:

- **Live.** A strip of hover zones, one per kind, each with CSS's `cursor` keyword. On the owner's Mac the browser shows the system's own cursor over each zone; nothing is copied. Both Chromium and WebKit take every keyword from macOS. They use AppKit's public cursors where one exists, and the system's private cursors (busy, help, move, cell, the window resizes) where none does; neither browser draws one itself on a current macOS. Two differences between them: Chromium uses macOS 15's frame-resize cursors for the one-way and two-way resizes and the new column and row cursors, while Safari uses the older window-resize and left-right cursors ([Chromium cursor_utils.mm](https://github.com/chromium/chromium/blob/main/ui/base/cocoa/cursor_utils.mm), [WebKit CursorMac.mm](https://github.com/WebKit/WebKit/blob/main/Source/WebCore/platform/mac/CursorMac.mm)).
- **As images.** These are read through AppKit's public API: each `NSCursor`'s image and hot spot, drawn into bitmaps at 1x, 1.5x and 2x by `cursors/macos-cursors.swift`. There is no screen capture, no input and no setting changed. They show as one more row, labelled as Apple's artwork. They live only in the gitignored `build/`, never in a tracked file, commit, branch or CI artifact. A page that holds them is for the owner's comparison and must not be shared publicly. On macOS 27.0.1, 26 public cursors were read. There is no public cursor for help, progress, wait, cell, move, all-scroll, the four diagonal one-way resizes, dnd-ask or all-resize: AppKit keeps those private, so they are not shown. Every picture on the page that is not Apple's is drawn from the open sets' own files.

**In our own canvas** on macOS the renderer maps nearly every kind of our enum to a system cursor. The exceptions: `move` and all-scroll use an image the renderer loads itself, `cell` uses its own image, and our backend sends `context-menu` and `vertical-text` to the renderer as the plain arrow (`crates/backend-rune/src/surface.rs`). For wait, progress and help it calls AppKit's private selectors (`busyButClickableCursor`, `_helpCursor`), as Chromium and WebKit do. But the framework gives components no way to set a cursor today. The style compiler accepts only `cursor-default` ("the cursor follows the element's role"), and only a surface's producer (the web view) can set one. So the comparison is a web page, not a canvas entry.

**What a "try it" area in the canvas would need:** a `cursor` property on views in the framework (protocol, style compiler, `kit-core`, the backend's mapping), and an image cursor. The renderer already has image cursors (a PNG at 2x with a hot spot), but it takes the bytes as `&'static`, so the backend would have to keep the images it is given for the life of the process. That is a change to the native module; it was not made. The page's "try it" pads do the same thing in the browser with CSS `cursor: url(…)`.

## Rerunning

```sh
node kit/design/cursors/fetch.mjs                     # the six shortlisted sets; --all adds Yaru and Posy
node kit/design/cursors/fetch.mjs --out build/t093-page
```

The script downloads each set's archive into `build/cursors/dl/`, checks it against the SHA-256 pinned in `cursors/sets.mjs`, takes out the cursor folder, reads the Xcursor files (`cursors/xcursor.mjs`), and writes the page: `index.html`, `page.js`, `data.js`, and one PNG sprite per set and scale under `img/`. It needs Node 22 or later and a `tar` that reads `.tar.xz` and `.tar.bz2`; nothing is installed. The numbers in the table come from its last lines of output.

macOS's cursors, on a Mac (the coordinator's, or the macOS test VM), before the page is built:

```sh
mkdir -p build/cursors
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcrun swiftc -O kit/design/cursors/macos-cursors.swift -o build/cursors/macos-cursors
build/cursors/macos-cursors build/cursors/macos
```

`fetch.mjs` shows them when `build/cursors/macos/index.json` exists; `--no-macos` leaves them out.

| File | What it does |
| --- | --- |
| `cursors/sets.mjs` | Each set: archive URL, SHA-256, the folder inside it, licence, maker |
| `cursors/fetch.mjs` | Fetches, checks, reads, writes the page; prints coverage, shared pictures, animation and sizes |
| `cursors/xcursor.mjs` | Reads Xcursor files; writes and reads PNG |
| `cursors/macos-cursors.swift` | Reads macOS's cursors through `NSCursor` into `build/` |
| `cursors/page.html`, `cursors/page.js` | The page and its views |

## Not verified

- The look at 1.5x of the sets without a 36 px size is what libXcursor would pick (the nearest size: 32 for Bibata, apple_cursor, Phinger and Yaru). A compositor that scales SVG would do better for Phinger.
- Whether a browser applies a cursor image's hot spot in 1x or 2x units with `image-set()`. The "try it" pads give the 1x coordinates. Whether cursors made from `image-set()` work in every browser was not tested (headless browsers do not draw the pointer). The pads fall back to the 1x image.
- Phinger's, Hackneyed's and Simp1e's frame counts were measured only for the fetched archives. Simp1e, Volantes, Catppuccin, McMojave and WhiteSur were not fetched.
- Whether GNOME 51 loads third-party `cursors_scalable` themes; Phinger's release notes say so.
- Which licence KDE means for the Breeze cursor drawings.
- How the gnome-shell SVG Adwaita differs in drawing from 51.0's.
