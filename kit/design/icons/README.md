# Icon sets compared

Lucide is to be replaced (D62): it has no filled icons, and its icons do not sit consistently next to each other, which is why the reference app redrew several of them. The owner picks the new set from a comparison (Q81). This folder holds that comparison in prose and the scripts that produced its numbers. The visual comparison is a single HTML page built by the same scripts (see "Rerunning"); it is not committed.

Status: research, 2026-12-15, kept as a record. The owner has since decided (D68): Lucide, with filled twins we draw ourselves and our own overrides, shipped as `@rouge-kit/icons` (`kit/packages/icons`). The rest of this page is the comparison that led there.

## What was compared

Fourteen sets: the thirteen candidates in the brief plus MingCute, which was added because it offers a complete free pair (regular and filled) under Apache-2.0. Apple's SF Symbols is excluded: its licence limits it to Apple platforms.

Each set was judged on 53 concepts a desktop needs (folder, file, search, settings, close, check, plus, chevrons, arrows, trash, edit, copy, share, star, bell, user, lock, home, calendar, clock, play, microphone, send, chat, paperclip, sidebar, window, terminal, wifi, battery, volume, sun, moon, eye, filter, refresh, info, warning and others; the full list and the icon picked in each set are in [measure/concepts.mjs](measure/concepts.mjs)). Of these, 36 are shapes that enclose an area and should have a filled twin; 17 are pure strokes (cross, check, plus, minus, chevrons, arrows, more, link, refresh, download, upload, paperclip, wifi) where the outline serves for both states.

## Measurements

Every icon was rendered with resvg at 16 and 20 px (and at ten times that for geometry), black on transparent, without hinting. Numbers below are at 16 px. Spreads are standard deviations across icons; lower means more consistent.

| Set | Concepts | Filled twins | Same outline | Off-centre > 0.5 px | Centre spread x / y (px) | Mass spread y (px) | Shape size | Weight (coverage %) | Line at 16 (px) | Crisp at 16 / 20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Lucide | 53 | 0 / 36 | – | 1 | 0.11 / 0.14 | 0.54 | 91% ± 3 (84–93) | 25.4 ± 4.6 | 1.46 | 27 / 34% |
| Phosphor | 53 | 36 / 36 | 36 | 5 | 0.27 / 0.26 | 0.44 | 81% ± 6 (75–99) | 18.4 ± 3.0 | 1.09 | 18 / 23% |
| Tabler | 53 | 33 / 36 | 32 | 1 | 0.16 / 0.14 | 0.48 | 84% ± 5 (66–93) | 23.1 ± 4.1 | 1.47 | 27 / 35% |
| Material Symbols | 53 | 36 / 36 | 35 | 1 | 0.16 / 0.12 | 0.61 | 84% ± 8 (57–91) | 23.0 ± 5.6 | 1.44 | 31 / 36% |
| Fluent | 53 | 36 / 36 | 36 | 2 | 0.23 / 0.19 | 0.48 | 81% ± 7 (70–94) | 17.5 ± 3.8 | 1.10 | 27 / 29% |
| Heroicons | 52 | 35 / 35 | 35 | 1 | 0.06 / 0.14 | 0.51 | 86% ± 6 (63–94) | 16.1 ± 4.0 | 1.11 | 15 / 22% |
| Remix Icon 4.8.0 | 53 | 36 / 36 | 36 | 3 | 0.18 / 0.18 | 0.49 | 84% ± 7 (59–94) | 23.4 ± 5.4 | 1.43 | 27 / 33% |
| Ionicons | 52 | 35 / 35 | 34 | 0 | 0.03 / 0.04 | 0.67 | 88% ± 6 (69–94) | 17.9 ± 5.2 | 1.11 | 18 / 26% |
| Bootstrap Icons | 53 | 29 / 36 | 28 | 1 | 0.10 / 0.20 | 0.82 | 100% ± 11 (56–100) | 22.2 ± 6.7 | 1.11 | 30 / 26% |
| Iconoir | 52 | 14 / 35 | 14 | 0 | 0.08 / 0.08 | 0.64 | 90% ± 9 (65–98) | 16.1 ± 4.8 | 1.08 | 12 / 23% |
| Solar | 53 | 36 / 36 | 32 | 0 | 0.08 / 0.08 | 0.49 | 90% ± 2 (81–90) | 17.2 ± 3.6 | 1.09 | 6 / 24% |
| Carbon | 53 | 17 / 36 | 15 | 0 | 0.11 / 0.16 | 0.61 | 88% ± 6 (63–94) | 19.1 ± 3.7 | 1.10 | 35 / 21% |
| Hugeicons (free) | 53 | 0 / 36 | – | 0 | 0.04 / 0.06 | 0.52 | 90% ± 6 (69–90) | 16.1 ± 3.5 | 1.09 | 6 / 24% |
| MingCute | 53 | 36 / 36 | 35 | 2 | 0.15 / 0.15 | 0.46 | 84% ± 5 (66–86) | 22.4 ± 4.3 | 1.46 | 28 / 36% |

What the columns mean:

- **Filled twins:** of the shape concepts the set has, how many have a filled drawing. **Same outline:** of those, how many keep the outline's footprint (every edge of the ink's box within 0.5 px).
- **Off-centre** and **centre spread:** the ink's bounding box (pixels at least half covered, on the 10x render) against the icon box, over all 53 concepts. Deliberate optical corrections count: most sets move the play triangle right by 0.7 to 1.5 px, and that is often the one off-centre icon.
- **Mass spread y:** the vertical spread of the ink's centre of mass over the shapes. A speech bubble or a bell whose mass sits low shows here.
- **Shape size:** the larger side of the ink's box over the box, over the shapes: median, spread and range. Zero spread is not the goal (circles should run a little larger than squares), but a wide range means some shapes look much smaller than others.
- **Weight:** the share of the box covered by ink, over the shapes. **Line:** twice the ink's area over its perimeter, which equals the stroke width for thin strokes. Two families appear: about 1.45 px at 16 (a 2 px stroke on a 24 grid: Lucide, Tabler, Material, Remix, MingCute) and about 1.1 px (a 1 to 1.5 px stroke: everything else).
- **Crisp:** of the pixels touched by ink, the share at least 90% opaque. Low numbers mean blurred edges: 1 px lines centred on pixel edges (Solar, Hugeicons, Iconoir at 16).

### What the numbers say

- **Lucide does not centre worse than the others.** Its centre spread (0.11 / 0.14 px) is mid-pack and its one off-centre icon is the play triangle. What sets it apart is proportion: its shapes fill more of the box than any other set (91%, very evenly) and carry the most ink (25% coverage against 16 to 23%), while its cross and plus span only 59% and 66% of the box. Crosses and pluses read small next to heavy shapes, which matches the glyphs the reference redrew (a longer plus and cross). Its chat bubble's mass sits 0.46 px low at 16 px, which matches the reference moving the bubble up; most sets' bubbles sit about as low.
- **Complete filled pairs on the same outline:** Phosphor, Fluent, Heroicons, Remix and MingCute (all 36 shapes, 35 or 36 on the same footprint), Material Symbols (36, 35), Ionicons (35 of 35), Solar (36, of which 32 on the same footprint: some bold drawings differ). Partial: Tabler (33), Bootstrap (29), Carbon (17), Iconoir (14). None: Lucide, and Hugeicons' free tier.
- **The most even sizing** is Solar (shapes 81 to 90% of the box); Phosphor's and MingCute's ranges are also narrow. Bootstrap Icons draw edge to edge on a 16 grid (shapes reach 100%), so at a given size they look a size larger than the rest.
- **The most off-centre icons** are in Phosphor (5 of 53 by more than half a pixel: folder-open, check, lock, play, send).
- **Only Fluent is drawn separately for small sizes in both styles** (50 of the 53 concepts have a 16 px drawing; all have 20 px). Heroicons has separate 20 and 16 px drawings of its solid style only; Material Symbols has an optical-size axis in its variable font (20 to 48), not measured here; everyone else scales one drawing.

## The projects

| Set | Licence (link) | Can we ship and modify it? | Latest release | Releases in 12 months | Contributors | Styles | Drawings (outline / filled) | Small sizes | Distribution |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Lucide | [ISC; Feather-derived icons MIT](https://github.com/lucide-icons/lucide/blob/main/LICENSE) | Yes, with notices | 1.92.0, 2026-12-15 | 110 | 491 | One outline style; stroke is a parameter | 2,278 / 0 | One 24 grid drawing | SVG files, font, framework packages |
| Phosphor | [MIT](https://github.com/phosphor-icons/core/blob/main/LICENSE) | Yes | core 2.1.1, 2024-03-29 | 0 | 10 | Thin, light, regular, bold, fill, duotone | 1,527 / 1,525 | One 256 grid drawing per weight | SVG per weight, fonts, packages |
| Tabler | [MIT](https://github.com/tabler/tabler-icons/blob/main/LICENSE) | Yes | 3.59.0, 2026-12-14 | 26 | 121 | Outline (stroke is a parameter); filled for about 1,400 | 5,594 / 1,407 | One 24 grid drawing | SVG, font, sprite, packages |
| Material Symbols | [Apache-2.0](https://github.com/google/material-design-icons/blob/master/LICENSE) | Yes, with notices | npm material-symbols 0.51.0, 2026-12-11 (fonts updated continuously) | 42 (npm) | 32 | Outlined, rounded, sharp; fill, weight 100 to 700, grade, optical size axes | 2,715 / 2,690 (outlined style) | Optical-size axis; static SVGs at 20, 24, 40, 48 | Variable fonts, static SVGs |
| Fluent UI System Icons | [MIT](https://github.com/microsoft/fluentui-system-icons/blob/main/LICENSE) | Yes | @fluentui/svg-icons 1.1.348, 2026-12-09 | 32 | 83 | Regular, filled (some light, colour) | 2,936 / 2,967 at 20 px | Drawn at 10, 12, 16, 20, 24, 28, 32, 48 | SVG per size and style, fonts, packages |
| Heroicons | [MIT](https://github.com/tailwindlabs/heroicons/blob/master/LICENSE) | Yes | 2.2.0, 2024-11-18 | 0 | 34 | Outline 24, solid 24, solid 20, solid 16 | 324 / 324 | Solid drawn at 20 and 16 | SVG, React, Vue |
| Remix Icon | [Remix Icon License v1.0 from 4.9.0](https://github.com/Remix-Design/RemixIcon/blob/master/License); Apache-2.0 up to 4.8.0 | 4.8.0 only (see below) | 4.9.1, 2026-01-29 | 3 | 16 | Line, fill | 1,539 / 1,539 | One 24 grid drawing | SVG, font, npm |
| Ionicons | [MIT](https://github.com/ionic-team/ionicons/blob/main/LICENSE) | Yes | 8.1.1, 2026-11-19 | 2 | 63 | Outline, filled, sharp | 595 / 562 | One 512 grid drawing | SVG, web component |
| Bootstrap Icons | [MIT](https://github.com/twbs/icons/blob/main/LICENSE) | Yes | 1.13.2, 2026-10-08 | 1 | 48 | One style; `-fill` twin for about 670 | 1,414 / 670 | One 16 grid drawing | SVG, sprite, font |
| Iconoir | [MIT](https://github.com/iconoir-icons/iconoir/blob/main/LICENSE) | Yes | 7.12.2, 2026-11-04 | 4 | 25 | Regular (stroke is a parameter); solid for 288 | 1,394 / 288 | One 24 grid drawing | SVG, packages, CSS |
| Solar | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) (480 Design, Figma community file) | Yes, with attribution | No repository or versioned releases | n/a | n/a | Linear, outline, broken, bold, line duotone, bold duotone | 1,735 / 1,719 (linear / bold) | One 24 grid drawing | Figma, Iconify JSON, third-party npm |
| Carbon | [Apache-2.0](https://github.com/carbon-design-system/carbon/blob/main/LICENSE) | Yes, with notices | @carbon/icons 11.93.0, 2026-12-02 | 23 | 725 (whole Carbon repository) | One outline style; about 160 `-filled` | 2,639 / 150 | Drawn on a 32 grid, exported at 16 to 32 | npm (SVG and JS descriptors) |
| Hugeicons | [MIT for the free package](https://github.com/hugeicons/hugeicons/blob/main/LICENSE.md) | Free tier only: stroke rounded | @hugeicons/core-free-icons 4.5.0, 2026-12-10 | 21 | 4 | Free: stroke rounded only. Pro (paid): 11 styles including solid | 6,140 / 0 (free) | One 24 grid drawing | npm of JS path data; no plain SVG files in the free package |
| MingCute | [Apache-2.0](https://github.com/Richard9394/MingCute/blob/main/LICENSE) for Core Regular and Core Filled | Yes, with notices | v4.0.0 tag (2026-11); @mingcute/icons 3.1.0, 2026-11-04 | 3 | 7 | Free: Core Regular and Core Filled. Pro (commercial): Cute, Sharp, other weights | 2,263 / 2,263 | One 24 grid drawing | SVG, font, npm, Figma plugin |

Drawing counts are entries in the Iconify data for the outline and filled styles (they include some deprecated aliases, so they can exceed a project's own count); release counts are stable npm versions in the 12 months to 2026-12-15, contributor counts are GitHub's.

### Licences

- **Remix Icon changed licence.** Versions up to 4.8.0 are Apache-2.0. From 4.9.0 (January 2026) the repository ships the "Remix Icon License v1.0", which allows use and modification inside a larger product but forbids distributing the icons as a standalone pack and forbids using them "to create, distribute, or sell a competing icon library or icon set, even if the Icons are modified". The npm package's metadata still says Apache-2.0 at 4.9.1, but the licence file inside it is the new one. A framework that publishes its icon set as part of an open-source toolkit could be read as distributing an icon set, so the current version is not safe for us. 4.8.0 stays usable under Apache-2.0 for ever, but frozen: no new icons from upstream. The page and the numbers here use 4.8.0.
- **Hugeicons** is MIT only for its free package, which has one style (stroke rounded). Its filled and other styles are paid. With no filled twins, it cannot meet the first requirement.
- **MingCute** is Apache-2.0 for Core Regular and Core Filled, which is all we would use; its other styles are a commercial "Pro" tier.
- **Solar** is CC BY 4.0: shipping and modifying are allowed with attribution; it has no source repository, so updates come only through its Figma file and third parties.
- **Apache-2.0** sets (Material, Carbon, MingCute, Remix 4.8.0) need the licence and any NOTICE carried with the icons; ISC and MIT need the copyright notice. All are compatible with an MIT-licensed operating system that ships them as separately licensed assets.
- Brand marks inside any set (logos) carry their owners' trademark terms whatever the set's licence.

No candidate was dropped outright; Remix Icon is kept at its last Apache version with the caveat above.

## How each would be consumed

Our framework draws vectors itself, so what matters is plain path data for an outline and a filled variant per icon, ideally at 16 and 20 px, and a way to draw our own icons in the same style.

| Set | Path data we can take | Strokes or outlines | Per-size drawings | Published drawing guidance |
| --- | --- | --- | --- | --- |
| Lucide | SVG files | Strokes (we would expand or stroke at draw time) | No | Yes: design principles, specification, editor templates in the repository (`docs/contribute/icons`) |
| Phosphor | SVG per weight (`@phosphor-icons/core`) | Outlines (filled paths) | No; weights instead | No written guide found; Figma plugin |
| Tabler | SVG files | Strokes; filled icons are outlines | No | Grid and stroke stated (24 grid, 2 px stroke); no full guide found |
| Material Symbols | Static SVGs per style, weight, fill and optical size (Google repository), or instances cut from the variable font | Outlines | Optical size 20 is the small-size drawing | Yes: Material Design icon guidelines (grid, keylines, optical size) |
| Fluent | SVG per name, size (16, 20, 24...) and style | Outlines | Yes, 16 and 20 for most icons | Yes: Fluent 2 iconography guidance |
| Heroicons | SVG files | Outline style is strokes; solid is outlines | Solid only | None |
| Remix 4.8.0 | SVG files | Outlines | No | None found |
| Ionicons | SVG files | Mixed strokes and outlines on a 512 grid | No | None found |
| Bootstrap | SVG files | Outlines | Drawn for 16 | None |
| Iconoir | SVG files | Strokes | No | 24 grid stated; Figma file |
| Solar | Iconify JSON or Figma export | Linear is strokes, bold is outlines | No | None found |
| Carbon | SVG from `@carbon/icons` | Outlines | Scaled from 32 | Yes: Carbon icon design guidelines with grid and keyline templates |
| Hugeicons | JS path arrays in the free npm package | Strokes | No | None |
| MingCute | SVG files | Outlines | No | 24 grid and 2 px stroke stated; editable sources; no full guide found |

Sets that ship strokes (Lucide, Tabler, Iconoir, Heroicons outline, Hugeicons, Solar linear) let us change the line weight but need our renderer to stroke paths with round caps and joins, or a build step that expands them. Sets that ship outlines are ready to fill, at a fixed weight.

## My ranking (opinion, not a decision)

1. **Fluent UI System Icons.** The only set drawn separately at 16 and at 20 px in both styles, with a filled twin on the same outline for every shape concept, about 2,900 icons per style, MIT, released every few weeks, and published guidance for drawing our own. Its 1 px line suits 13 px text. Against it: it reads as Windows 11, and its centring spread is mid-pack.
2. **Phosphor.** Complete twins on identical outlines, the calmest look of the complete sets, and real weights that let us tune the line to Inter. Against it: no release since March 2024, ten contributors, and the most off-centre icons in this sample.
3. **Material Symbols.** Complete twins, Apache-2.0, the largest catalogue, and a variable font whose fill, weight, grade and optical-size axes could drive state changes directly. Against it: an unmistakably Google look, the heaviest line of the complete sets, and the widest spread of shape sizes among them.

Runners-up: MingCute (complete twins and tight sizing, but seven contributors and a paid tier beside the free one), Tabler (closest to Lucide and very active, but 3 of 36 twins missing) and Solar (the most even sizing and centring, but blurred 1 px lines at 16 px, CC BY, and no repository).

## Lucide with our fills, and Tabler

After the first comparison the owner kept two candidates: Lucide, with filled twins we draw ourselves, and Tabler (Material read as "too Google", Fluent as "too Microsoft", and MingCute's paid tier cannot be redistributed). [lucide-filled/](lucide-filled/README.md) holds our drafts: a filled twin for each of the 36 shape concepts, built from Lucide's own geometry with Skia's path operations from a short, editable construction per icon; a "Lucide, adjusted" variant with three optical corrections (longer plus and cross, chat bubble raised 0.75); and twins for the three Tabler shapes that lack one (share, users, volume). The comparison page shows both sets next to each other and adds them everywhere a set appears. (Lucide with our twins was chosen, D68; three of the twins, copy, share and calendar, have since been redrawn for small sizes: [lucide-filled/README.md](lucide-filled/README.md).)

Rules for the twins: same 24 grid and footprint as the outline (the outline's 2 px stroke with round caps and joins, filled in); interior details cut through the fill at 2 on the grid (1.33 px at 16 px); parts inside the fill knocked out with a 1.5 gap; rays, waves and handles kept as strokes; details that would clog dropped. Judgement calls are in `lucide-filled/twins.mjs` and on the page.

Measured at 16 px:

| | Lucide + our fills | Tabler + our 3 fills |
| --- | --- | --- |
| Filled twins of the 36 shapes | 36 (all ours) | 36 (33 Tabler's, 3 ours) |
| Largest twin shift, any edge of the ink box | 0.2 px | 0.6 px (one of Tabler's own) |
| Off-centre by more than 0.5 px | 1 (play) | 1 (play) |
| Centre spread x / y | 0.11 / 0.14 px | 0.16 / 0.14 px |
| Shape size | 91% ± 3 (84–93) | 84% ± 5 (66–93) |
| Plus / cross span | 66% / 59% (adjusted: 75% / 67%) | 66% / 59% |
| Outline ink coverage | 25.4 ± 4.6% | 23.1 ± 4.1% |
| Filled ink coverage | 47.7 ± 10.9% | 39.4 ± 9.5% |
| Outline icons / filled icons upstream | about 2,200 / 0 | about 5,600 / 1,407 |
| Releases in 12 months, contributors | 110, 491 | 26, 121 |

For comparison, the filled coverage of the other complete sets: Phosphor 40.2 ± 8.0, MingCute 39.2 ± 8.8, Heroicons 37.1 ± 10.5, Fluent 35.7 ± 12.9, Material 34.1 ± 11.3. Our Lucide twins are the heaviest because Lucide's shapes are the largest, and their spread relative to the mean (0.23) is as even as Phosphor's (0.20) and MingCute's (0.23).

**Tabler's filled coverage.** Of Tabler's 5,594 outline icons, 1,375 (25%) have a filled twin. A third of the base icons have one, but only 7% of the modifier variants (`-off`, `-plus`, `-x`, `-check` and similar, 1,864 icons), 9% of brand logos (35 of 395), and none of the letters, numbers, currency or math symbols; most framed icons (`square-`, `circle-`, `hexagon-`, `layout-`) have one.

**Weight and animation.** Both sets are 2 px strokes on a 24 grid with the stroke width a parameter, so the outline weight can be set per size (the reference used 1.75) and outlines can be animated by drawing their strokes on. Filled twins are areas at a fixed weight: ours can be regenerated at another weight by rerunning the construction; Tabler's own filled icons are drawn at 2 px and would not match a thinner outline exactly.

**How long a full set would take by this method.** The tooling now exists; the 36 twins took about an hour and a half of drafting and review, including several redos. Most desktop icons are a fill plus a few cuts and take a few minutes each; perhaps one in six needs a real decision (open shapes, overlapping parts, people) and one in fifteen a designer. For a working set of about 300 icons, expect two to four days of agent drafting with rendered reviews, then a designer's pass of a day or two over the doubtful ones. With Tabler, only the icons in our set that lack a twin (perhaps half of them, going by the share above) need drawing.

## What was not done

- Material Symbols were measured at optical size 24 (static SVGs, weight 400). The 20 px optical size, which is what the font would use at our sizes, was not measured.
- Each set was measured at its default weight only. The page lets you switch weights by eye.
- Concept picks are mine; where a set names a thing differently (Fluent's filter is three lines; Solar's and Carbon's share is a network glyph) the numbers for that concept compare different drawings.
- Drawing guidance was checked from the repositories; the guidance on design-system websites (Material, Fluent, Carbon) was not read in detail.

## Rerunning

The scripts are in [measure/](measure/). They read Iconify's JSON packages, which hold each set's own SVG paths with normalised metadata, and use resvg through `@resvg/resvg-js`.

```sh
mkdir -p ~/icons/pkgs && cd ~/icons/pkgs && npm init -y
npm install @resvg/resvg-js @fontsource/inter canvaskit-wasm \
  @iconify-json/{lucide,ph,tabler,material-symbols,material-symbols-light,fluent,heroicons,ri,ion,bi,iconoir,solar,carbon,hugeicons,mingcute}
node <repo>/kit/design/icons/lucide-filled/build.mjs ~/icons/pkgs ~/icons/local   # our twins and sets
cd <repo>/kit/design/icons/measure
node measure.mjs ~/icons/pkgs ~/icons/out/measure.json     # numbers; prints a line per set
node page.mjs ~/icons/pkgs ~/icons/out/measure.json template.html <out>/index.html
```

| File | What it does |
| --- | --- |
| `concepts.mjs` | The 53 concepts, which are pure strokes, and the icon each set uses for each |
| `load.mjs` | Loads an Iconify set and resolves a concept to its outline and filled drawings |
| `measure.mjs` | Renders each icon at 16 and 20 px (and 10x) with resvg and computes the numbers above |
| `facts.mjs` | Licences, releases and distribution, checked by hand, and the ranking text |
| `page.mjs`, `template.html` | Build the comparison page: one self-contained HTML file with inline SVG and Inter |

Our own sets (Lucide + our fills, Lucide adjusted, Tabler + our 3 fills) are built first by `../lucide-filled/build.mjs` into a folder that `load.mjs` reads from `ICONS_LOCAL` (default: `<pkgDir>/../local`).

Pin the package versions when rerunning for comparison: the numbers above used the Iconify data current on 2026-12-15 (for example Fluent 1.1.348, Tabler 3.58.0, Phosphor 2.1.1, Remix Icon 4.8.0). No icon files are committed.
