// Facts about each set that are not measured from the drawings: licence, releases, distribution.
// Checked on 2026-12-15 from each project's repository (licence file at the version named), its
// GitHub releases and contributors, and the npm registry. Release counts are stable versions
// published in the 12 months to that date.

export const facts = {
  'lucide-ours': {
    licence: 'ISC (Lucide); our twins are derived drawings under the same terms', licenceUrl: 'https://github.com/lucide-icons/lucide/blob/main/LICENSE', ok: true,
    release: 'Lucide 1.92.0, 2026-12-15; twins: our first drafts, 2026-12-15', cadence: '110 (Lucide)', contributors: '491 (Lucide)',
    styles: 'Lucide outline; filled twins drawn by us for the 36 shape concepts here', sizes: 'One drawing on a 24 grid',
    dist: 'Lucide SVG files; our twins as SVG paths built from an editable construction per icon',
    guide: 'Lucide\'s design principles and specification; our twin rules in lucide-filled/README.md',
  },
  'lucide-adj': {
    licence: 'ISC (Lucide); our changes and twins are derived drawings', licenceUrl: 'https://github.com/lucide-icons/lucide/blob/main/LICENSE', ok: true,
    release: 'As Lucide + our fills, with three optical corrections', cadence: '110 (Lucide)', contributors: '491 (Lucide)',
    styles: 'As Lucide + our fills; plus and cross lengthened, chat bubble raised', sizes: 'One drawing on a 24 grid',
    dist: 'As Lucide + our fills', guide: 'As Lucide + our fills',
  },
  'tabler-ours': {
    licence: 'MIT (Tabler); our three twins are derived drawings', licenceUrl: 'https://github.com/tabler/tabler-icons/blob/main/LICENSE', ok: true,
    release: 'Tabler 3.59.0, 2026-12-14; three twins drawn by us', cadence: '26 (Tabler)', contributors: '121 (Tabler)',
    styles: 'Tabler outline and filled; our twins for share, users and volume', sizes: 'One drawing on a 24 grid',
    dist: 'Tabler SVG files; our three twins as SVG paths', guide: 'As Tabler; our twin rules in lucide-filled/README.md',
  },
  lucide: {
    licence: 'ISC (icons derived from Feather: MIT)', licenceUrl: 'https://github.com/lucide-icons/lucide/blob/main/LICENSE', ok: true,
    release: '1.92.0, 2026-12-15', cadence: '110', contributors: '491',
    styles: 'One outline style; stroke width is a parameter', sizes: 'One drawing on a 24 grid',
    dist: 'SVG files (lucide-static), icon font, framework packages',
    guide: 'Yes: design principles, a specification and editor templates in the repository',
  },
  ph: {
    licence: 'MIT', licenceUrl: 'https://github.com/phosphor-icons/core/blob/main/LICENSE', ok: true,
    release: '@phosphor-icons/core 2.1.1, 2024-03-29', cadence: '0', contributors: '10',
    styles: 'Thin, light, regular, bold, fill, duotone', sizes: 'One drawing on a 256 grid per weight',
    dist: 'SVG files per weight (@phosphor-icons/core), web fonts, framework packages, Figma plugin',
    guide: 'No written guide found; Figma plugin and source file only',
  },
  tabler: {
    licence: 'MIT', licenceUrl: 'https://github.com/tabler/tabler-icons/blob/main/LICENSE', ok: true,
    release: '3.59.0, 2026-12-14', cadence: '26', contributors: '121',
    styles: 'Outline (stroke width is a parameter); filled for about 1,400 icons', sizes: 'One drawing on a 24 grid',
    dist: 'SVG files (@tabler/icons), web font, sprite, framework packages',
    guide: 'Grid and stroke stated (24 grid, 2 px stroke); no full drawing guide found',
  },
  'material-symbols': {
    licence: 'Apache-2.0', licenceUrl: 'https://github.com/google/material-design-icons/blob/master/LICENSE', ok: true,
    release: 'Fonts updated continuously; npm material-symbols 0.51.0, 2026-12-11', cadence: '42 (npm)', contributors: '32',
    styles: 'Outlined, rounded, sharp; fill 0 to 1; weight 100 to 700; grade -25 to 200', sizes: 'Optical size axis 20 to 48 in the variable font; static SVGs at 20, 24, 40, 48',
    dist: 'Variable fonts with four axes; static SVGs in the Google repository and npm (@material-symbols/svg-100 to -700)',
    guide: 'Yes: Material Design icon guidelines (grid, keylines, live area, optical size)',
  },
  fluent: {
    licence: 'MIT', licenceUrl: 'https://github.com/microsoft/fluentui-system-icons/blob/main/LICENSE', ok: true,
    release: '@fluentui/svg-icons 1.1.348, 2026-12-09', cadence: '32', contributors: '83',
    styles: 'Regular and filled (some icons also light and colour)', sizes: 'Drawn separately at 10, 12, 16, 20, 24, 28, 32, 48 (not every icon at every size)',
    dist: 'SVG files per size and style (repository, @fluentui/svg-icons), fonts, framework packages',
    guide: 'Yes: Fluent 2 iconography guidance (sizes, stroke, metaphors)',
  },
  heroicons: {
    licence: 'MIT', licenceUrl: 'https://github.com/tailwindlabs/heroicons/blob/master/LICENSE', ok: true,
    release: '2.2.0, 2024-11-18', cadence: '0', contributors: '34',
    styles: 'Outline (24), solid (24), mini solid (20), micro solid (16)', sizes: 'Solid drawn separately at 24, 20 and 16; outline only at 24',
    dist: 'SVG files (heroicons), React and Vue packages',
    guide: 'None published',
  },
  ri: {
    licence: 'Apache-2.0 up to 4.8.0; Remix Icon License v1.0 from 4.9.0 (January 2026)', licenceUrl: 'https://github.com/Remix-Design/RemixIcon/blob/master/License', ok: 'frozen',
    release: '4.9.1, 2026-01-29 (shown here: 4.8.0, the last Apache release)', cadence: '3', contributors: '16',
    styles: 'Line and fill', sizes: 'One drawing on a 24 grid',
    dist: 'SVG files, icon font, npm (remixicon)',
    guide: 'None found',
  },
  ion: {
    licence: 'MIT', licenceUrl: 'https://github.com/ionic-team/ionicons/blob/main/LICENSE', ok: true,
    release: '8.1.1, 2026-11-19', cadence: '2', contributors: '63',
    styles: 'Outline, filled, sharp', sizes: 'One drawing on a 512 grid',
    dist: 'SVG files, web component (ionicons)',
    guide: 'None found',
  },
  bi: {
    licence: 'MIT', licenceUrl: 'https://github.com/twbs/icons/blob/main/LICENSE', ok: true,
    release: '1.13.2, 2026-10-08', cadence: '1', contributors: '48',
    styles: 'One style; a "-fill" twin for about 670 icons', sizes: 'One drawing on a 16 grid',
    dist: 'SVG files, sprite, icon font (bootstrap-icons)',
    guide: 'None published',
  },
  iconoir: {
    licence: 'MIT', licenceUrl: 'https://github.com/iconoir-icons/iconoir/blob/main/LICENSE', ok: true,
    release: '7.12.2, 2026-11-04', cadence: '4', contributors: '25',
    styles: 'Regular (stroke width is a parameter); solid for 288 icons', sizes: 'One drawing on a 24 grid',
    dist: 'SVG files, framework packages, CSS, Figma file',
    guide: '24 grid stated; Figma community file; no written drawing guide found',
  },
  solar: {
    licence: 'CC BY 4.0 (attribution required)', licenceUrl: 'https://creativecommons.org/licenses/by/4.0/', ok: true,
    release: 'No source repository or versioned releases (Figma community file by 480 Design)', cadence: 'n/a', contributors: 'n/a',
    styles: 'Linear, outline, broken, bold, line duotone, bold duotone', sizes: 'One drawing on a 24 grid',
    dist: 'Figma file; Iconify JSON; third-party npm packages',
    guide: 'None found',
  },
  carbon: {
    licence: 'Apache-2.0', licenceUrl: 'https://github.com/carbon-design-system/carbon/blob/main/LICENSE', ok: true,
    release: '@carbon/icons 11.93.0, 2026-12-02', cadence: '23', contributors: '725 (whole Carbon repository)',
    styles: 'One outline style; about 160 "-filled" twins', sizes: 'Drawn on a 32 grid, exported at 16, 20, 24, 32',
    dist: 'npm @carbon/icons (SVG and JS descriptors), framework packages',
    guide: 'Yes: Carbon icon design guidelines with grid and keyline templates',
  },
  hugeicons: {
    licence: 'MIT for the free package (Stroke Rounded only); every other style is paid (Pro, commercial licence)', licenceUrl: 'https://github.com/hugeicons/hugeicons/blob/main/LICENSE.md', ok: true,
    release: '@hugeicons/core-free-icons 4.5.0, 2026-12-10', cadence: '21', contributors: '4',
    styles: 'Free: stroke rounded only. Pro: 11 styles including solid', sizes: 'One drawing on a 24 grid',
    dist: 'npm package of JS path data (@hugeicons/core-free-icons); no plain SVG files in the free package; Figma plugin',
    guide: 'None published',
  },
  mingcute: {
    licence: 'Apache-2.0 for Core Regular and Core Filled; other styles are MingCute Pro (commercial)', licenceUrl: 'https://github.com/Richard9394/MingCute/blob/main/LICENSE', ok: true,
    release: 'v4.0.0 tag, 2026-11; @mingcute/icons 3.1.0, 2026-11-04', cadence: '3', contributors: '7',
    styles: 'Free: Core Regular and Core Filled (2,263 each). Pro: Cute, Sharp and more Core weights', sizes: 'One drawing on a 24 grid',
    dist: 'SVG files, icon font, npm (@mingcute/*), Figma plugin',
    guide: 'Grid and stroke stated (24 grid, 2 px); editable source; no full guide found',
  },
};

// The author's ranking, shown on the page as an opinion.
export const opinion = `<b>Between Lucide with our fills and Tabler</b> (the two the owner kept): the measurements are close, and the choice is between Lucide's larger, more even drawing (with every filled twin ours to draw and maintain) and Tabler's catalogue (three times the outlines and 1,400 filled icons already drawn, at the same 2 px stroke). If our working set of icons is a few hundred and we are willing to own its twins, Lucide plus our fills is viable: the 36 drafts here kept their footprint to within 0.2 px and are as even in weight as the best complete sets. If breadth and less drawing matter more, Tabler, with our twins only where it lacks one. Either way, apply the plus and cross correction.

<b>My earlier ranking among all the sets</b>, before the owner set aside Material ("too Google") and Fluent ("too Microsoft"): 1. Fluent, the only set drawn separately for 16 and 20 px with complete twins; 2. Phosphor, complete twins and real weights, but no release since March 2024; 3. Material Symbols, complete twins and a variable font. MingCute has complete free twins but a paid tier beside them.

<b>On Lucide.</b> Measured, Lucide does not centre worse than the others (spread 0.11 / 0.14 px, one icon off by more than half a pixel: the play triangle). What sets it apart is proportion: its shapes fill more of the box than any other set (91%) and carry the most ink, while its cross and plus span only 59 and 66% of the box, so those read small and the shapes heavy; that matches the glyphs the reference redrew.`;

// The Lucide-with-our-fills against Tabler comparison, shown in its own section.
export const versus = `The owner's two remaining candidates. Both are drawn the same way: 2 px strokes with round caps and joins on a 24 grid, the stroke width a parameter. Lucide has no filled icons, so every twin here is ours; Tabler has 1,407 filled icons, about a quarter of its outlines, and lacked three of the 36 shapes on this page, which we drew by the same method.

<b>Measured, they are close.</b> Centring is equally good (one icon off by more than half a pixel in each: the play triangle). Lucide draws its shapes larger and more evenly (91% of the box, range 84 to 93, against Tabler's 84%, range 66 to 93), so at the same nominal size Lucide looks about a size bigger and heavier (outline coverage 25% against 23%; filled 47% against 39%). Both draw the plus and cross at the same span (66 and 59% of the box), so the complaint about Lucide's small plus and cross applies equally to Tabler; "Lucide, adjusted" shows the fix. The spread of filled weight is the same (about 0.23 of the mean), as even as Phosphor's and MingCute's.

<b>Catalogue and project.</b> Tabler has about 5,600 outlines against Lucide's about 2,200 (Iconify counts), and 1,407 filled icons against none. Lucide is busier: 110 releases and 491 contributors in its history against Tabler's 26 releases in the year and 121 contributors. Of Tabler's outlines, 25% have a filled twin: a third of the base icons, but only 7% of the modifier variants (the -off, -plus, -x, -check versions), 9% of brand logos and none of the letters, numbers, currency and math symbols; most of its square-, circle-, hexagon- and layout- framed icons have one. A desktop's working set would still need some twins drawn for Tabler, but far fewer than for Lucide.

<b>Weight and animation.</b> Because both are strokes, the outline weight can be set to any value (the reference used 1.75 at 14 to 16 px) and changed per size; and an outline can be animated by drawing its strokes on (trimming the path), which filled icons cannot. The filled twins are areas at a fixed weight: ours are generated from the 2 px footprint and would be regenerated at another weight by the same construction (one parameter); Tabler's own filled icons are drawn at 2 px and would no longer match a thinner outline exactly. A state change from outline to filled is a cross-fade, not a stroke animation, in either set.`;
