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

**In our own canvas** on macOS the renderer maps nearly every kind of our enum to a system cursor. The exceptions: `move` and all-scroll use an image the renderer loads itself, `cell` uses its own image, and our backend sends `context-menu` and `vertical-text` to the renderer as the plain arrow (`crates/backend-rune/src/surface.rs`). For wait, progress and help the renderer can call AppKit's private selectors, as Chromium and WebKit do, but our build leaves that off (`apple-private-apis`): those three show the arrow. When this was written (2026-12-17) the framework gave components no way to set a cursor, so the comparison is a web page. Components now name one with the `cursor-*` classes (`packages/style/README.md`, "Pointer shapes", which lists what each system lacks).

**What a "try it" area in the canvas would need:** an image cursor (the kinds themselves are the canvas entry "Pointer shapes"). The renderer already has image cursors (a PNG at 2x with a hot spot), but it takes the bytes as `&'static`, so the backend would have to keep the images it is given for the life of the process. That is a change to the native module; it was not made. The page's "try it" pads do the same thing in the browser with CSS `cursor: url(…)`.

## The second round: more sets

The owner found the six shortlisted sets outdated beside Apple's. Every other surveyed set that can honestly be called current-looking was added to the page, pinned by archive and SHA-256 in `cursors/sets.mjs`, and measured the same way. Coverage is of the 36 kinds; frames are of the wait cursor.

| Set | Pinned at | Licence | Kinds | Busy cursor | What it looks like |
| --- | --- | --- | --- | --- | --- |
| Yaru | 27.04.0 | CC-BY-SA-4.0 | 35 | | Adwaita's arrow, an orange-and-grey spinner |
| Posy | 1.6 (Linux port) | CC-BY-NC-4.0 (not open for commercial use) | 31 | | Deliberately odd, drawn small; not a candidate |
| Pop | `pop-os/icon-theme` v3.5.1 | CC-BY-SA-4.0 | 35 | 60 frames, 16 ms | Adwaita's drawing with Pop's spinner |
| elementary | `elementary/icons` 9.0.0 (SVGs rendered) | GPL-3.0 | 24 | 16 frames, 40 ms | The most modern of the added sets: rounded, black with a white edge, a soft shadow; lacks the one-way and row/column resizes |
| Fluent | `Fluent-icon-theme` 2026-07-27 | GPL-3.0 | 34 | 23 frames, 30 ms | Windows 11's look, thin and light |
| BreezeX | v2.0.1, Black | GPL-3.0 | 35 | 60 frames, 10 ms | Breeze redrawn by Bibata's maker |
| Vimix | 2020-02-24 | GPL-3.0 | 34 | 23 frames, 30 ms | capitaine's family, flatter |
| Google Dot | v2.0.0, Black | GPL-3.0 | 35 | 58 frames, 10 ms | Nearly every kind is a dot: Chrome OS's style, not a classic desktop |
| Volantes | commit b13a4bb (SVGs rendered with its own `xcursorgen` config) | GPL-2.0 | 34 | 12 frames, 30 ms | Older, angular |

Imitations of Apple's design, shown in their own group: apple_cursor (round one), capitaine r4 (SVGs rendered from its `.spec` files; LGPL-3.0), WhiteSur (commit e190baf) and McMojave (commit 7d0bfc1), each 33 to 35 kinds. They copy the look closely enough that we would not ship them.

Not shown: Simp1e has no pinnable archive of built cursors (its releases are on a store site, and building it needs its generator as a submodule); Catppuccin and Rose Pine are recolours of sets already shown; Oreo and DMZ were not fetched (older, and DMZ is Adwaita's ancestor).

**Verdict.** None of the added sets stands clearly above the first shortlist for a classic-Mac desktop. elementary comes closest in look, but draws only 24 kinds and is GPL-3.0; Pop is Adwaita's drawing. This is why the owner asked for a set of our own.

## Our own set (draft)

One set, MIT, drawn from scratch in SVG for this review; nothing is traced or measured from Apple's or Microsoft's images. Three generated directions were shown first (2026-12-17); the owner found three rough variants messy and the capsule-built hands amateurish, so the page now shows one set whose arrow and hands are drawn by hand.

On our desktop these SVGs are the cursors themselves ([D83](../../decisions/D083-cursors-are-vector-drawings-the-compositor-draws.md)): the compositor draws the vector cursor at each display's scale, a moving cursor such as the spinner is an animation of our renderer rather than a strip of frames, and an app chooses a cursor by its kind. The bitmap rows and the frame strips on the review page are only how the review shows them beside sets that ship bitmaps.

A kind comes from one of two places:

- **Drawn by hand:** `cursors/ours/drawn/<kind>.svg`, one file per kind (or `<kind>-01.svg`, `<kind>-02.svg` and so on for frames), with `viewBox="0 0 W H"` (24 × 24 for most kinds; a larger box, in whole points, for a cursor that needs one: 28 × 40 for the pointers with a sign, 28 × 28 for the hands) and the hot spot in points on the root element: `data-hot="x y"` (and `data-delay` in ms for frames). Any `width` and `height` are ignored. These replace the generated drawing of the same kind. A drawing that turns has a `<kind>.json` beside it giving the turn (below). Drawn: default, pointer, grab, grabbing, ew-resize, ns-resize, nwse-resize, nesw-resize, move, cell, zoom-in, zoom-out, and the pointers with a sign: copy, not-allowed, progress, alias, help, context-menu, dnd-ask. `fetch.mjs --ours-drawn DIR` reads another folder instead, to try drawings before they are committed.
- **Generated, for now:** `cursors/ours/generated/`, in KDE's SVG cursor format (`<kind>/<kind>.svg` or `<kind>-NN.svg`, and `metadata.json` with the hot spot, nominal size and frame delay), written by `cursors/ours/draw.mjs` from a few numbers (corner radius 1.6 pt, 1 pt white edge) out of rounded polygons, capsules and circles: text, vertical-text, crosshair and wait. Resize kinds and the pointers with a sign come only from the hand-drawn files, so that the row never mixes two styles. wait is one SVG with a turning group (below). Edit `draw.mjs` and run it to remake them; do not edit them by hand.

### Rules every drawing keeps

- **Canvas and scale.** A 24 pt box (`viewBox="0 0 24 24"`, nominal size 24), larger where a kind needs it (the box is only room: it does not change the scale); at 1x one point is one pixel. The drawing does not fill the box: each kind is drawn at the size of the Mac's cursor of the same kind, measured as the box of solid pixels (alpha 200 or more, white edge included) at 1x.

  | Kind | Solid box at 1x | Hot spot |
  | --- | --- | --- |
  | default (arrow) | 11 × 17 | (6, 4), the tip |
  | pointer | 17 × 20 | (10.5, 3), the index fingertip, in a 28 pt box |
  | grab | 17.5 × 19 | (15, 17), the palm's centre, in a 28 pt box |
  | grabbing | 15.5 × 14.5 | (15, 17), the same point, so the hand does not jump when it closes |
  | text | 7 × 18 | (11, 12) |
  | vertical-text | 18 × 7 | (11, 11) |
  | crosshair | 15 × 15 | (11, 11) |
  | cell | 16 × 16 | (12, 12), the centre |
  | move | 22.5 × 22.5 | (14, 14), the centre, in a 28 pt box |
  | zoom-in, zoom-out | 20 × 20 | (10, 10), the lens's centre |
  | ew-resize, ns-resize | 19 × 10, 10 × 19 | (12, 12), the centre |
  | nwse-resize, nesw-resize | 14 × 14 | (12, 12), the centre |
  | copy, not-allowed, progress, alias, help, context-menu, dnd-ask | 20 × 33 | (6, 3), the arrow's tip, in a 28 × 40 box (the Mac's copy is 19 × 31.5 at 2x) |
  | wait | 22 × 22 | (14, 14), in a 28 pt box |

  Hot spots are in points from the top left, rounded down to the pixel at each scale. macOS has no public progress or wait cursor to measure. The hands were drawn at the Mac's size and are now 15% larger (round 7: the owner found them too small beside our arrow, which is heavier than the Mac's); they were scaled about the hot spot with the outline's weight kept, and the pointing hand moved half a point right so that its index finger keeps a white column at 1x. A 25% larger version was shown beside them for the owner to choose. Without their white outer edge (round 9) they lost about 0.7 pt all round and were not scaled up for it: measured at 2x, the pointing hand is 17 × 20 pt (the Mac's 16.5 × 19.5, Windows's 17 × 23), the open hand 17.5 × 19 (the Mac's 16 × 19), the closed hand 15.5 × 14.5 (the Mac's 14 × 13.5).
- **Black and white only**, apart from the accent.
- **The white outer edge, and when a shape has one.** The owner, round 9: "I'm not sure I love the big white outline around every single one. There should be a rule for when it's needed and when it's not. The macOS and windows hand pointers don't have an outside and they work [well]. So maybe the outline is only when the middle is primarily black?" The rule: **a shape has a 1 pt white outer edge when its outermost ink is a solid fill that a ground can match: black (lost on dark grounds) or a colour (lost on a ground of its own colour or lightness); a shape whose outermost ink is a black line around a white body has none**, because that line and that body are already a dark and a light edge (the Mac's and Windows's hands, and Windows's arrow, are drawn that way). The edge is 1 pt wide, the Mac's own (measured at 2x on the arrow's left side: ours 1.0 pt, the Mac's 1.0 pt; Windows's arrow, a white body in a black line, has none).

  | Kind | Outermost ink | Outer edge | Why |
  | --- | --- | --- | --- |
  | default | black fill | yes | primarily black |
  | pointer, grab, grabbing | black line around a white body | no (removed in round 9) | the line and the body carry both edges, as the Mac's and Windows's hands |
  | text, vertical-text, crosshair | black fill (1 pt bars) | yes | primarily black |
  | cell, move | black fill | yes | primarily black |
  | zoom-in, zoom-out | black ring and handle around a white lens | yes | the handle is solid black |
  | ew-, ns-, nwse-, nesw-resize | black fill | yes | primarily black |
  | copy, not-allowed, progress, alias, help, context-menu, dnd-ask: the head | black fill | yes | primarily black |
  | progress, alias, help, context-menu, dnd-ask: the disc | black fill | yes (the 1 pt ring) | primarily black |
  | copy, not-allowed: the disc | the accent, or red | yes (the 1 pt ring); not decided by the owner's words | see below |
  | wait | black disc | yes (the 1 pt ring) | primarily black |

  Not decided by the owner's words: the coloured discs of copy and not-allowed, which are neither black nor a white body. Measured without the ring, as WCAG contrast of the disc's colour against the ground: the accent (`#f0b100`) 1.9:1 on white, 1.8 on light grey, 2.1 on mid-grey, 8.7 on dark; the red (`#ff453a`) 3.4 on white, 1.2 on mid-grey, 4.9 on dark; on the photo-like ground half of the pixels are under 1.5:1 against the red and 38% against the accent. On flat greys the hue still tells them apart, but a red or yellow ground would swallow them, which is the same failure as black on black; so they keep the ring, and the round-9 page shows both. Half and half: none of the set's kinds is drawn half black and half white.
- **The arrow.** Black, with a 1 pt white edge (the outline stroked 2 pt wide in white under the fill). Its left side sits at x = 6 and the underside of its right wing at y = 14, on pixel edges. The tip is tighter than the tail, whose corners are softer.
- **The hands.** One white silhouette each, with a 1.32 pt black outline (the same at every size) and no white outside it (see the outer edge, below); a heavier line crowded the white inside the folded fingers at 1x. The palm is one egg-shaped form with no wrist, and the same two curves close the bottom of all three palms. Fingers are even, with round tips, about 2.6 pt apart at the palm between stroke centres, spreading to about 3 pt at the tips of the open hand. Where two fingers meet they share one round-ended line of the outline's weight; the rest of the palm stays clear. The thumb stays in place on the open and pointing hands and tucks in when the hand closes.
- **Resizes.** Two small arrowheads pointing apart, with nothing between them, so the divider or window edge under the cursor stays visible through its middle. Each head is black with the arrow's 1 pt white edge; its tip is slightly rounded, its wings end softly, and a shallow notch is cut into its back, which keeps the tip heavy enough to show direction. All four are one drawing: the horizontal pair (ew-resize), whose second head is the first turned half a turn about the hot spot (12, 12) and which points along y = 12. ns-resize is that pair turned a quarter turn about (12, 12), and nwse-resize and nesw-resize are it turned an eighth of a turn either way, as the Mac turns its triangles. They were drawn 16 × 8 and 8 × 16 (white edge included), even so that the same number of pixels falls on each side of the centre, with the diagonals 12 × 12 at 1x. The owner then found them "just a little too small. But only by a little bit." (round 10): the shared head is now scaled by 1.113 about the centre, which makes the horizontal pair's overall length 10% longer (17.25 to 19 pt with the white edge, measured at 8x; the diagonals 13 to 14.25 pt), with the 1 pt white edge and the shadow unchanged; +5% and +15% were shown beside it. Scaled, the heads' straight edges no longer fall on whole pixels, so at 1x they are a little softer than before. The Mac's are 23 × 14 pt (its left-right resize, the divider bar included) and 15 × 15 (its diagonals), Windows's 23 × 9.5 and 17 × 17. Turned by an eighth, the diagonal heads no longer sit on whole pixels and are a little softer at 1x than the straight ones. Tried and set aside: open chevrons (read as brackets, and on the diagonal as a frame's corners), plain triangles and heads drawn square to the axes for the diagonals (the pair reads as a square cut in two), and a connecting line (it covers the divider and steps on the diagonal).
- **Move.** One drawing for move, all-scroll and all-resize: four of the resizes' heads at 80%, pointing apart, their tips 10.25 pt from the hot spot, nothing between them. Larger or closer, their white edges run into each other and the four read as one diamond. People would not tell the three apart, and the classic Mac has no cursor for any of them: it moves with the arrow and scrolls with the hand. So a move of our own (a window's title bar) keeps the arrow, and this drawing is for a program that asks for it.
- **Cell.** A thick plus, its arms 4 pt wide on whole points and 14 pt across, so that it is not the crosshair (1 pt bars around an open centre).
- **Zoom.** One magnifying glass: a black ring 14 pt across and 2 pt thick, a white lens, and a handle 3 pt wide down to the right. The sign in the lens (a plus or a minus, 6 pt across, 2 pt bars) is the only difference.
- **Vertical text** is the I-beam turned a quarter turn.
- **Symbols** (text, crosshair, the spinner) are black with the arrow's 1 pt white edge (they are primarily black). Straight edges sit on whole points: the I-beam's stem and the crosshair's bars are 1 pt wide on whole points.
- **Pointers with a sign** (copy, not-allowed, progress, alias, help, context-menu, dnd-ask) are one family built the same way, so that a sign beside the pointer always looks alike: the base arrow's head, unmoved and without its tail, with a disc centred on the arrow's axis under the head, where the tail would be, as macOS places its badges.
  - The arrow is the plain arrow's own outline (`default.svg`) without its tail: the path `head` follows it from the tip round the right wing, then runs from the wing's underside straight to the left wing's corner, where the tail was (owner, round 8: "For the cursors: when there's a circle, remove the pointer's tail."). The whole drawing sits 1 pt higher in its box than the plain arrow does in its own; its hot spot is therefore (6, 3) where the plain arrow's is (6, 4). Both are the arrow's tip, so on screen the arrow does not move when a sign appears: aligned at their hot spots, the head of every cursor of the family is pixel for pixel the plain arrow's at 1x and 2x (checked on the review page's images; only the disc's edge differs, where it meets the head).
  - The disc is at the Mac's proportion to the arrow (measured on its copy cursor at 2x: a disc 18 pt across, its left edge level with the black of the arrow's left edge, its top 2.5 pt above the arrow's black bottom, its centre 9 pt right of and 21 pt below the tip). Ours: the coloured disc 18 pt across with a 1 pt white ring (20 pt in all), centred at (15, 25) in the box, 9 pt right of and 22 pt below the tip, on the arrow's axis (the line through the tip at 22.5 degrees from the vertical); its coloured left edge is on the arrow's black left edge (x = 6) and its top 2.5 pt above the arrow's black bottom. The centre is on whole points so that the signs' straight lines fall on pixels at 1x. With the tail gone, about 2 pt of the ground shows between the head's underside and the disc's white ring (the disc was placed in round 7, when the tail joined them, and was not moved). Every cursor of the family is 20 × 33 at 1x, white edge included, in a 28 × 40 box.
  - A sign sits on the disc and keeps its ink within about 6 pt of the centre, so a band of the disc's colour shows all around it. Its lines are 1.6 to 2.25 pt wide, after the Mac's plus (2 pt in an 18 pt disc). Adding a sign means adding it to the common drawing, nothing else.
  - copy: an accent disc with a white plus, its bars 2 pt thick and 10 pt across, the outer 0.5 pt of the ends rounded. The disc is painted with `url(#accent)`, so it follows the accent.
  - not-allowed: a fixed red (`#ff453a`), not the accent: a red disc around a white centre 12 pt across, crossed by a red diagonal 2.25 pt wide that joins the rim at both ends. Tried and set aside: a cross (reads as a close button), a lone slash (reads as a tilted minus), a separate white ring (crowds the slash). A black version was drawn as an alternative.
  - progress: a black disc with the spinner inside it, the same drawing as wait (below) with a disc of radius 9. The arc alone is the group `turn`, centred on the disc at (15, 25), with the same turn as wait.
  - alias: a black disc with a white curved arrow, 2.1 pt lines. help: a black disc with a white question mark, 2.2 pt line, and its dot. context-menu: a black disc with three white 1.6 pt lines, 7.5 pt long, at y = 21, 25 and 29.
  - dnd-ask: a black disc with a white ellipsis, three 2 pt dots on whole points. It says, as a menu item's ellipsis does, that a question follows the drop. A question mark is help's.
  - History: before, copy and not-allowed had a large badge under the arrow and progress a spinner over its right wing, two different ways of showing a sign. A first version of this family cut the arrow's tail off and set the disc at (15, 16) in its place; the owner found its position odd beside the plain arrow, and asked for the Mac's way: the arrow unchanged and the disc on its centre line. That disc was 11.25 pt across in all; the owner found it far smaller than the Mac's ("the circles under the pointer are WAY too small"), and it was set at the Mac's proportion (round 7).
- **Shadow.** Every kind has a very subtle shadow: 1 pt down, a 1.5 pt blur (CSS's radius, a Gaussian of 0.75 pt), black at 22% (owner, round 7: "I think the default cursor could also have a very subtle shadow"; all kinds have it so that the set stays consistent). The Mac's arrow's shadow, measured on its 2x picture, reaches 1 pt above the shape and 3 pt below, with an alpha of 24% at 1 pt from the edge; 1 pt down, a 2 pt blur at 33% gives the same numbers on our arrow, so ours is lighter and tighter than the Mac's. The shadow is not part of any drawing: it is a parameter of the set (`shadow` in `sets.mjs`). On our desktop the renderer draws it under the cursor's shape ([D83](../../decisions/D083-cursors-are-vector-drawings-the-compositor-draws.md)); for pictures (the review page, an X11 cursor theme) the build bakes it in (`withShadow` in `fetch.mjs`). It changes neither the hot spot nor the box; each box leaves room for it.
- **Accent.** The arc of wait and progress and the disc of copy are painted with the gradient `accent`, one named colour in each SVG (`<linearGradient id="accent"><stop stop-color="#f0b100"/>`). The build reads the accent from the design tokens (`--color-accent` in `kit/design/theme.css`, the light value) and puts it in place of the default, so a different accent recolours them without new drawings. The page shows the theme's accent and two others.
- **Busy cursors.** The design is GNOME's busy spinner (Adwaita's), chosen by the owner and drawn anew from measurements, not from its files; the accent takes the place of its white arc. A black disc inside a 1 pt white edge; inside it a neutral grey track (`#828282`) whose radius is 0.5875 of the disc's and whose width is 0.2375 of it (Adwaita's proportions); on the track an arc of the accent, a third of a turn long (115 degrees), the track's width, with round ends and no fade. One drawing at two sizes: wait is the spinner alone, a disc 20 pt across (22 pt with its edge; Adwaita's is 18, Windows's busy ring 19.5), hot spot at its centre (14, 14) in a 28 pt box; the progress badge's disc is 18 pt (20 with its edge). Round 6's wait was 18 pt; the owner found it too small, and 20, 22 and 24 pt were shown side by side. progress is a pointer with a sign: the spinner in the family's disc (above).
- **How it turns** ([D83](../../decisions/D083-cursors-are-vector-drawings-the-compositor-draws.md)). Each busy cursor is one SVG; its moving part is the group `turn`, drawn unrotated, with its centre in `data-centre` ((14, 14) for wait, (15, 25) for progress). Its metadata (`metadata.json` for the generated wait, `progress.json` beside the drawn progress) gives the turn: `{ "group": "turn", "period_ms": 960, "direction": "clockwise", "easing": "linear" }`, one turn in 0.96 s at constant speed (Adwaita's own: 60 frames of 16 ms, 6 degrees a frame). What the renderer needs: to rotate one group of a vector drawing about a point by an angle that is a function of time (angle = 360 × t / period, linear, no easing, no entrance), at the display's rate. The review page has no renderer, so its build makes 60 frames per turn by rotating the group.
- **At 36 and 48 px** (1.5x and 2x) the same drawing is rendered larger. At 1.5x whole-point edges fall on half pixels and are slightly soft.

### How good the drawings are

The arrow and the hands, drawn by hand, are the set's best drawings; the arrow matches the Mac's in size and the hands, without a white outer edge since round 9, are a point or so larger than its hands. The pointers with a sign now carry a disc at the Mac's proportion; at 1x the signs are clear, the spinner's grey track is soft and the question mark's curve is a little lumpy. At 1x the fist's tucked thumb has barely a pixel of white inside it, and the pointing hand's folded fingertips read as steps; both are clear at 2x. The resize heads are smaller than the Mac's resize cursors (19 × 10 against 23 × 14, which includes the Mac's divider bar between its heads). The diagonals, now the horizontal pair turned, read as two heads pointing apart at 1x and 2x, but at 1x they are softer than the straight pair and their white edge is grey on dark grounds. The generated symbols match the Mac's sizes but are plainer and heavier than the hand-drawn kinds.

## Rerunning

```sh
node kit/design/cursors/ours/draw.mjs                  # remakes our set's generated SVGs
node kit/design/cursors/fetch.mjs --out build/t093-page # every set; --only id,id for a few
```

The script downloads each set's archive into `build/cursors/dl/`, checks it against the SHA-256 pinned in `cursors/sets.mjs`, takes out the cursor folder, reads the Xcursor files (`cursors/xcursor.mjs`), and writes the page: `index.html`, `page.js`, `data.js`, and one PNG sprite per set and scale under `img/`. Sets shipped as SVG (elementary, Volantes, capitaine, ours) are rendered with resvg, pinned at 2.6.2 by `cursors/tools/package-lock.json` and installed with `npm ci` into `build/cursors/tools`; since that is a Linux binary, the script runs in a Linux machine (an OrbStack machine), with Node 22 or later and a `tar` that reads `.tar.xz` and `.tar.bz2`. Nothing is installed on the Mac. The numbers in the table come from its last lines of output.

macOS's cursors, on a Mac (the coordinator's, or the macOS test VM), before the page is built:

```sh
mkdir -p build/cursors
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcrun swiftc -O kit/design/cursors/macos-cursors.swift -o build/cursors/macos-cursors
build/cursors/macos-cursors build/cursors/macos
```

`fetch.mjs` shows them when `build/cursors/macos/index.json` exists; `--no-macos` leaves them out.

Windows's cursors are a second reference row, built only from files supplied locally: `--windows DIR` points at a copy of the stock `C:\Windows\Cursors` folder (its Windows Default, aero, files), read by `cursors/wincur.mjs`; the repository holds no link to them, and like Apple's they never enter a tracked file, a commit or CI. The 1x, 1.5x and 2x rows show each file's 32, 48 and 64 px images (Windows at 100%, 150%, 200%). Windows has no file for text or crosshair (built into the system) and no cursor at all for context-menu, cell, vertical-text, alias, copy, grab, grabbing, zoom-in, zoom-out, all-scroll or dnd-ask.

| File | What it does |
| --- | --- |
| `cursors/sets.mjs` | Each set: archive URL, SHA-256, the folder inside it, licence, maker, group |
| `cursors/ours/` | Our set: `drawn/` (by hand), `generated/` and `draw.mjs`, which draws the generated kinds |
| `cursors/tools/` | The pinned rasterizer (`package.json`, `package-lock.json`) |
| `cursors/fetch.mjs` | Fetches, checks, reads, writes the page; prints coverage, shared pictures, animation and sizes |
| `cursors/xcursor.mjs` | Reads Xcursor files; writes and reads PNG |
| `cursors/wincur.mjs` | Reads Windows `.cur` and `.ani` files, for the optional Windows row |
| `cursors/macos-cursors.swift` | Reads macOS's cursors through `NSCursor` into `build/` |
| `cursors/page.html`, `cursors/page.js` | The page and its views |

## Not verified

- The look at 1.5x of the sets without a 36 px size is what libXcursor would pick (the nearest size: 32 for Bibata, apple_cursor, Phinger and Yaru). A compositor that scales SVG would do better for Phinger.
- Whether a browser applies a cursor image's hot spot in 1x or 2x units with `image-set()`. The "try it" pads give the 1x coordinates. Whether cursors made from `image-set()` work in every browser was not tested (headless browsers do not draw the pointer). The pads fall back to the 1x image.
- Frame counts were measured only for the fetched archives. Simp1e, Catppuccin, Rose Pine, Oreo and DMZ were not fetched.
- For elementary, Volantes and capitaine we rendered their SVGs ourselves with resvg; their own build (Inkscape or their scripts) may differ slightly in anti-aliasing.
- Our set was seen only in rendered PNGs on the page and enlarged, never as the real pointer on a Linux desktop; how the drawings look when the compositor draws them (D83) is unchecked.
- Whether GNOME 51 loads third-party `cursors_scalable` themes; Phinger's release notes say so.
- Which licence KDE means for the Breeze cursor drawings.
- How the gnome-shell SVG Adwaita differs in drawing from 51.0's.
