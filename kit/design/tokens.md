# Design tokens

Every token the generic components of the reference app use, with light and dark values, under our own names. [theme.css](theme.css) holds the same values in Tailwind v4 `@theme` form; this file says where each is used and why. Measurements are in px at scale 1. Where a value is Tailwind's default it says so.

Status: taken from the reference app's look on 2026-12-15 (D60). Nothing here is decided beyond that starting point; the open points are at the end and in [README.md](README.md).

## How the colours work

The palette is small and almost entirely neutral. Three ideas carry it:

- **Opaque surfaces, translucent everything else.** Surfaces are solid greys. Fills, lines and text are black (light) or white (dark) at an opacity, so the same token reads correctly over a surface, over a tint, or over the window's blurred material.
- **Interaction is a ladder of fills.** A control's background steps up one rung per state: rest, hover, pressed. A selected control starts one rung higher, so its hover and pressed states are one rung higher too. An open popup's trigger looks pressed.
- **One accent.** A warm yellow, used sparingly: the switch when on, the focus ring, the caret of an emphasised field, selected text, the drop target's frame, and the primary icon button. The primary text button is not accented: it is the monochrome inverse (near-black in light, near-white in dark).

Dark mode is not an inversion. Lines and text keep their opacity steps in white; fills step wider (white on near-black reads fainter than black on white at the same opacity). What cannot be used fades by the same 40% in both (T862, D250; it was 65% in dark, where a disabled button read like ordinary gray text).

## Colours

### Surfaces

| Token | Light | Dark | Used for |
| --- | --- | --- | --- |
| `surface-1` | `#ffffff` | `#121212` (Oklch 18% grey) | Main content; tooltips in light; dialogs in light; the drop target's veil (at 85%) |
| `surface-2` | `#fafafa` | `#262626` | Text fields; dialogs and tooltips in dark |
| `surface-3` | `#f5f5f5` | `#2b2b2b` | Wells cut into a surface (code blocks, inset cards) |
| `chrome` | `#e5e5e5` | `#181818` | The unified window's toolbar and sidebar, round its content card (window-content): the material made opaque over the content's colour in dark, a gray in light so that the white buttons on it stand out (T185), until the compositor can blur behind a window (T530; T061) |
| `window-content` | `#ffffff` | `#040404` | A window's content card (`WindowContent`, unified layout) only; its 80% form is a bar over that content (Messages' header) |
| `material` | `#f2f2f2` at 84% | `#1b1b1b` at 85% | The material, always with `backdrop-material` (below): menus and popups, the shell's menu bar and dock, panels and plates of the shell, bars and sidebars with something of their own behind them |

### Fills (translucent; interaction ladder)

| Token | Light | Dark | Typical role |
| --- | --- | --- | --- |
| `fill-1` | black 3% | white 5% | Resting card |
| `fill-2` | black 6% | white 12% | Hover; resting base button; highlighted menu item; key caps; selected icon button at rest |
| `fill-3` | black 10% | white 17% | Pressed; open trigger; selected item in a list |
| `fill-4` | black 15% | white 22% | Pressed base button; switch track when off |
| `fill-5` | black 22% | white 30% | Pressed switch track when off (ours) |

### Controls on a window's material (T185)

Buttons, icon buttons and joined buttons on the unified window's chrome (its bar and its sidebar,
not its content card), and the segmented control there. Opaque in light, translucent in dark, as
AppKit's control surface before macOS 26 (white in light, white at about 25% in dark; T185's
canvas entry, "Buttons on a material", gives the sources). The owner's choice, 2026-12-22.

| Token | Light | Dark | Role |
| --- | --- | --- | --- |
| `material-control` | `#ffffff` | white 25% | At rest; the joined buttons' shape; the dark segmented track |
| `material-control-pressed` | `#e6e6e6` | white 35% | Pressed, open, a toggle on |
| `material-control-on-pressed` | `#d9d9d9` | white 45% | A toggle on, pressed |
| `material-segment` | `#ffffff` | white 20% | The selected segment |

### Lines

| Token | Light | Dark | Used for |
| --- | --- | --- | --- |
| `line-0` | black 7% | white 10% | 1 px separators; resting text-field border |
| `line-1` | black 10% | white 10% | 0.5 px hairlines on popups and tooltips; 2 px frame around an opaque preview image |
| `line-2` | black 20% | white 20% | Emphasised borders: dialog edge, focused text field, tooltip edge in dark, the floating surface's hairline |
| `line-3` | black 40% | white 40% | Strongest: a focused multi-line field's frame |
| `window-rim` | white 90% | white 20% | The light line just inside a window's edge, 0.5 pt (T622) |

### Text

Text is translucent by default (`text-primary`, `-secondary`, `-disabled`) and the first two have opaque twins (`-solid`) that match it over `surface-1`. The reference switches a whole subtree to the opaque set on solid surfaces (fields, dialogs, tooltips) because translucent ink lets a solid grey show through and reads slightly off; over materials and tints the translucent set keeps contrast constant.

| Token | Light | Dark |
| --- | --- | --- |
| `primary` | black 90% | white 90% |
| `secondary` | black 58% | white 58% |
| `secondary-material` | black 58% | white 68% |
| `disabled` | black 36% | white 36% |
| `empty` | black 75% | white 75% |
| `empty-icon` | black 65% | white 65% |
| `primary-solid` | `#1a1a1a` | `#e7e7e7` |
| `secondary-solid` | `#6b6b6b` | `#9b9b9b` |

What each name is for (the owner, 2026-12-27, T862: "These colors need to be standard tokens, not just arbitrary values used in components."; the record is [D250](../../decisions/D250-text-has-two-grays.md)):

- `text-primary`: what is read first. A label, a name, content, an action's words.
- `text-secondary`: the one gray. What supports it (a detail, a date, a count, a section's title, a menu's shortcut, a placeholder, an empty list's words) and an icon at rest; not an icon button's, which is primary (T180).
- `text-secondary-material`: the same gray on the see-through material, where the other falls to 3.8 to 1 in dark over a white window and this one keeps 4.5. The library's components take it by themselves, in a menu and on a window's bar and sidebar. Write it only for words of your own that stand on `bg-material`.
- `text-disabled`: words alone that cannot be used. A control or a row has `isDisabled`, which fades it whole: it is not given this color by hand.
- `text-empty`, `text-empty-icon`: the words and the icon of a pane with nothing in it. `EmptyState` draws them; nothing else takes them (T951).
- `text-primary-solid`, `text-secondary-solid`: the first two on an opaque surface, where the translucent ones would let it show through.

Words are never in the accent (the owner, 2026-12-26: "I don't think we should use the accent as text for now. Let's go with black/white."): an action's words are primary, and a count on the accent is `on-accent`. Icons, marks and fills keep it. `packages/components/test/text-colors.test.mjs` refuses a text color that has no name here, and the accent on words.

There is no third gray and no placeholder's gray. They read nowhere (2.0 to 2.7 to 1), and a third gray that reads is black at 54% or more, which is the second one.

### Accent, inverse, status

| Token | Light | Dark | Notes |
| --- | --- | --- | --- |
| `accent` | `#f0b100` | `#d08700` | Tailwind yellow-500 in light, yellow-600 in dark |
| `accent-active` | `#956c00` | `#805100` | 30% black |
| `on-accent` | white | white | Icon on the primary icon button; the check and the radio dot (the ink on the accent is a choice put to the owner: canvas "Marks on the accent: choose") |
| `knob` | white | white | The switch thumb |
| `focus-ring` | accent at 50% | accent at 50% | 2 px ring, no offset. The owner's choice (2026-12-16): an opaque, darker ring tried for contrast (`#b47a00`, 3.7:1 on white) was "way too strong". At 50% it is 1.4:1 on white and 2.5:1 on the dark window, below the 3:1 usually asked of a focus indicator; accepted for now, to be looked at again in the accessibility pass (D56) |
| `accent-ink` | `#1a1a1a` | `#1a1a1a` | Text and icons on the accent where the accent is a fill under text (a focused selected row in the `accent` selection look of lists, tables and sidebars, T127). Chosen per accent by contrast ([accent.md](accent.md)): white when it reaches 4.5:1, else this near-black (9.1:1 on the light accent, 5.9:1 on the dark) |
| `on-accent-ink` | white | white | Text on a fill of `accent-ink`: the unread count's capsule in a list's selected row. White when `accent-ink` is dark, else `#1a1a1a` |
| `accent-tint` | accent at 25% | `#d08700` at 30% | A selected row in the Tint selection look (T127), under primary text (4.5:1 or more over the chrome and the content, measured in `test/selection-look.test.mjs`) |
| `selection` | accent at 35% | accent at 35% | Selected text background, replacing the system highlight; its corners are square |
| `inverse` | `#1a1a1a` | `#f0f0f0` | Primary button, indicator dots; 80% on hover, 70% pressed |
| `on-inverse` | white | `#1a1a1a` | Text on the inverse |
| `positive` | `#18864b` | `#3fb950` | Success |
| `danger` | `#c53a3a` | `#f85149` | Destructive, invalid, errors |
| `danger-label` | `#c53a3a` | `#ff8a84` | A red button's words (`variant="danger"`) on `fill-2`: 4.6:1 on a light dialog, 4.6:1 on a dark one |
| `danger-label-pressed` | `#a82a2a` | `#ffbab6` | The same pressed, on `fill-4`: 4.9:1 light, 4.5:1 dark |
| `warning` | `#9a6700` | `#d29922` | Pending, caution |
| `status-violet` | `#8250df` | `#a371f7` | A fourth status hue; the reference uses it for one product state, renamed here |
| `notice-fill` | `#fffbeb` at 80% | `#461901` at 60% | Banner background (amber) |
| `notice-line` | `#fe9a00` at 20% | same | Banner hairlines |
| `notice-text` | `#e17100` | `#ffd230` | Banner text and icon |
| `scrim` | black 25% | `#121212` at 60% | Behind a dialog |

These are our own accent's values. The rows from `accent` to `selection`, but for `knob`, follow the accent a person chooses: the core makes them from it by the rule in [accent.md](accent.md), which gives these values for ours. The notice tokens are ours: the reference writes Tailwind's amber scale directly in its banner.

Destructive tints: the danger icon button uses `danger` at 10% on hover and 15% pressed, with `danger` text.

### Syntax (ours)

Code's ink by kind of token, used by the code view (`CodeView`, T148) on `surface-3`, the code well. Ours: the reference app colours no code. Each reaches 4.5:1 on `surface-3` in its appearance (WCAG contrast ratio, computed from the solid values); none is yellow, which is the accent's.

| Token | Light | On `#f5f5f5` | Dark | On `#2b2b2b` | For |
| --- | --- | --- | --- | --- | --- |
| `syntax-plain` | `#1a1a1a` | 16.0:1 | `#e7e7e7` | 11.5:1 | Names, JSX text, anything else |
| `syntax-keyword` | `#a8216f` | 6.2:1 | `#f28cc4` | 6.3:1 | Keywords, `true`, `false`, `null`, `self` |
| `syntax-string` | `#1f7034` | 5.6:1 | `#8fd19e` | 7.9:1 | Strings, template strings, characters |
| `syntax-number` | `#9c4a00` | 5.7:1 | `#f2ad6b` | 7.4:1 | Numbers; names in capitals (constants) |
| `syntax-comment` | `#6b6b6b` | 4.9:1 | `#9b9b9b` | 5.1:1 | Comments |
| `syntax-type` | `#0b6878` | 5.9:1 | `#6fcfdb` | 7.8:1 | Capitalized names (types, components), Rust's primitive types and lifetimes |
| `syntax-function` | `#2952b3` | 6.5:1 | `#93b6ff` | 7.0:1 | A name called or declared as a function; Rust macros |
| `syntax-tag` | `#b02a1f` | 6.0:1 | `#ff9187` | 6.5:1 | JSX tag names |
| `syntax-attribute` | `#7442b8` | 6.0:1 | `#c9a8ff` | 7.1:1 | JSX attributes; Rust attributes (`#[...]`) |
| `syntax-punctuation` | `#5e5e5e` | 6.0:1 | `#b3b3b3` | 6.8:1 | Brackets, operators, separators |

## Type

### Families

| Role | Reference | Ours (proposal) |
| --- | --- | --- |
| UI text | The platform's UI font through the generic stack (`ui-sans-serif, system-ui, sans-serif`): on macOS that is San Francisco | Platform UI font on macOS and Windows; on our OS, an open font the owner chooses (see "Fonts") |
| Code, keys, figures | `ui-monospace, monospace`: SF Mono on macOS | Platform monospace on macOS and Windows; an open monospace on our OS |

No custom or bundled font is used by the reference. Weights used: 400, 500 (`medium`: card labels, key caps), 600 (`semibold`: dialog titles).

### Scale

| Token | Size / line | Notes |
| --- | --- | --- |
| `text-xs` | 13 / 16 | The workhorse: buttons, fields, menu items, tooltips, shortcuts, group labels, errors. Larger than Tailwind's 12 |
| `text-sm` | 14 / 17 | Compact and extra-large buttons, banner, empty state, card label |
| `text-base` | 16 / 20 | Tailwind default; not used by the core components |
| `text-lg` | 18 / 21 | |
| `text-xl` | 20 / 24 | Dialog title |
| `text-code-xs` | 12 / 15 | Monospace at the xs step: one pixel smaller ("Line heights") |
| `text-code-sm` | 13 / 16 | Monospace at the sm step |

Line heights are lengths, never ratios, and each is macOS's for the font and the size (D98; below). Exceptions: key caps use line height 1 (`leading-none`), card descriptions 1.375 (`leading-snug`), and the display sizes from `text-2xl` up keep Tailwind's ratios. Letter spacing is never set (platform default). Text is never transformed to upper case.

### Line heights

A line of text is as tall as macOS makes it for the same font and size (D98; the owner, 2026-12-18, after comparing the two scales live in the canvas: "Yeah the new line heights are good"). Every line height given in points follows it, wherever it is written: a token, the control scale (`scale.ts`: 12/15, 13/16), a component's own numbers (`leading-[15px]` beside `text-[12px]`, for instance). A size that is not in the table is measured the same way, or computed from the font's metrics with the rule below, before it is used.

AppKit's line for a font is its ascender and its descender, each rounded to a whole point. That held to the point for every size we measured, read four ways: the layout manager's `defaultLineHeight(for:)`, the baseline pitch of a three-line text view, its first line fragment, and a text field's cell. Measured on 2026-12-18 in the macOS test VM (macOS 27.0.1, scale 1) with `tests/bench/appkit/lines.swift`, on our own font files (T212). `packages/components/test/line-heights.test.mjs` holds the theme's tokens and the control scale to this table.

| Size (pt) | Inter | Monospace | Before D98 (D62's scale) |
| --- | --- | --- | --- |
| 10 | 12 | | |
| 11 | 14 | 13 | 14 (Messages' time stamps), 16 (the code view's badge, list badges) |
| 12 | 15 | 15 | 16 (the small controls, list subtitles); code 18 (`text-code-xs`) |
| 13 | 16 | 16 | 18 (`text-xs`, the regular controls); code 20 (`text-code-sm`) |
| 14 | 17 | 17 | 20 (`text-sm`, the large controls then) |
| 15 | 19 | | |
| 16 | 20 | | 24 (`text-base`) |
| 18 | 21 | | 28 (`text-lg`) |
| 20 | 24 | | 28 (`text-xl`) |
| 24 | 29 | | |
| 28 | 34 | | |
| 36 | 44 | | 40 (`text-4xl`, a ratio, kept) |

For Inter the rule is round(size × 1984 / 2048) + round(size × 494 / 2048).

The monospace column is what that rule gave Fira Code, the first monospace font (round(size × 1800 / 1950) + round(size × 600 / 1950)), and it is what the system's monospace has too. It was kept when Commit Mono took Fira Code's place (D492), so that no layout moved. By Commit Mono's own metrics (round(size × 0.9) + round(size × 0.2)) the lines would be 12 at 11 pt, 13 at 12, 15 at 13 and 16 at 14. The system font, for comparison: 11/13, 12/15, 13/16, 14/17, 16/18, 20/23.

**Behind the code font (D492).** What Commit Mono lacks is drawn in Noto Sans Mono, and what that lacks too in DejaVu Sans Mono: named in that order (`--font-mono`). An app reads Commit Mono at its start, and the two behind it when it first draws code text or a terminal; no other monospace family of the system. Line heights and columns do not change for such a character. Noto Sans Mono has no italic, so its letters are slanted by the program in italic text; DejaVu has regular and bold alone, so its signs take the nearer of the two at medium and semibold.

Several of these lines are an odd number of points, so in a control of even height the line starts on a half point. Each control size moves its label by a small measured amount (`lower` in `scale.ts`: small 0.375 pt down, regular and large 0.125 down) that keeps the glyphs on whole device pixels at scales 1 and 2, the control on a whole or a half point; how it was measured is in `scale.ts`.

**Optical correction.** Single-line labels inside controls (menu item labels and shortcuts, tooltip text, banner message) are nudged up by 0.5 px, because cap-height centring sits low in a box centred on the line. A select's chevron is nudged down 0.5 px.

**With Inter, no nudge.** The nudge corrects the reference's system font, whose capitals sit low in a centred line. Inter's do not: at 13 / 18 (the line before D98) its cap band (cap top to baseline) is centred in the line box to within a device pixel, so the nudge would put labels 0.5 to 0.75 px high (measured in our snapshots at scale 2). With Inter, buttons use even padding (4 / 4 at 26 px, 5 / 5 at 28 px, 6 / 6 at 32 px) and labels are not nudged; the paddings below are the reference's.

## Spacing and sizing

Which space goes where, and the set it is taken from, is in [spacing.md](../docs/spacing.md) (T454); the table below holds measures, some of which predate it and move to it family by family. Sizes that matter:

| What | Measure |
| --- | --- |
| Control scale (owner, 2026-12-15: the same sizes for every control) | One table for every row-height control (button, icon button, text input and area, select trigger, segmented control; checkbox and radio rows take its height, text and box): per size small, regular (the default) and large, the height, radius, text and line, side padding, icon, icon-to-label gap and box. It lives in `packages/components/src/scale.ts` (`SCALE`; switching scale is that one line). **B is in use** (owner, 2026-12-16: "the macOS sizes of 20/24/28, with the 20 controls at font 12px"): small 20 high, radius 7, 12 pt text on a 15 pt line, 6 pt sides, 12 pt icon, 4 pt gap; regular 24, radius 9, 13 / 16, 8 pt sides, 14 pt icon, 6 pt gap; large 28, radius 10, 13 / 16, 10 pt sides, 16 pt icon, 6 pt gap (14 / 17 until 2026-12-27: the owner, T1601, "Let's standardize on 13. Including everywhere for large controls I suppose." and "Go for 13 everywhere then.", so that a toolbar's text is the sidebar's and the table's). Each line is macOS's for the size (D98), which is also the font's own line, the one macOS sets a field's text on; each label and each field's text is moved by the size's `lower` (0.375, 0.125 and 0.125 pt) to keep its glyphs on whole device pixels ("Line heights" above). In a text field (text input, text area, search field) the caret and a line's selection highlight are the line box, so caret, highlight and line are one height (T207; the owner, 2026-12-18, on a selection over several lines at 13 on 18: "Yes so I think we need to match carret + selection + line height. The question then is whether we should lower the line height on inputs, including textareas, right? Let's try it and see how it feels.", then "Could we match the macOS line heights at a same given font size?" and "ANd revert the carret/selection changes, so that they again match line height."). A single-line field keeps its height, its line centred and moved by `lower` as a label is (`fieldInset`); a text area is 2 to 3 pt shorter a line than on the earlier lines (three lines at regular: 62 pt, not 68) (kit/docs/caret.md, "Selection"). Checkbox and radio boxes follow the text, not the platform (macOS 27 draws them at 14, 16 and 18 pt, measured, which the owner found too big at regular and large): 12 pt at small, 14 at regular and 16 at large; the check mark is the box less 2 pt and the radio's dot 3/7 of it. The owner kept this scale (T035); the other candidates, removed from the code and the canvas since (T145), were: **A** 22 / 26 / 32 (the review's proposal, nearest the reference); **C** 16 / 20 / 28 with 11 / 13 / 13 pt text (classic AppKit, macOS 11 to 15, measured). Replaces the reference's per-component sizes (button 24/26/28/32 with 14 px text at 24, icon button 20 to 32, fields 26/28/32). A control given no size takes the size of where it is (`ControlSizeContext` in `scale.ts`): large in a dialog (the owner, 2026-12-21, T286), the window's toolbar size in a toolbar, regular in a popover and everywhere else; a size written out wins |
| Rounded (pill) button | radius half the height, same sides |
| Icon button | a square of the control height, the icon centred; stroke 1.75 |
| Text area frame | 6 px top and bottom, 8 px sides; grows from 1 to 16 lines by default |
| Switch | track 38 × 20 px; thumb 22 × 16 px (a wide pill), inset 2 px, travels 12 px |
| Menu and select row | as tall as a control of the menu's size (regular: 24 px, 4 px top and bottom around a 16 px line; T125); the size's side padding and corner (8 px and radius 9 in a menu; T454); inset 4 px from the popup edge; popup padding 4 px top and bottom |
| Menu columns | icon 14 px + 8 px gap; label; shortcut with 32 px lead; check 14 px with 12 px lead |
| Group label | as far in as item text (12 px in a menu), 6 px top, 4 px bottom |
| Tooltip | 8 px sides, 4 px top and bottom, max width 288 px, 2 px from the trigger, 8 px from window edges |
| Key cap | 16 px high, min 16 px wide, 4 px sides, radius 6 (`rounded`), 13 px medium text, 2 px between keys of a chord, 4 px between chords |
| Dialog | 384 px wide (wide: 512), never wider than the window less 32 px; 20 px on every side (T454); title (one line), then 10 px, description on a line of 19 (T1612), 12 px, body (12 px gaps; 12 px under a title with no description), 20 px, actions (8 px gaps, right-aligned); large controls (T286) |
| Card | 12 px padding, 8 px gap, icon 16 px in a 20 px line box, label/description gap 2 px |
| Empty state | 24 px sides, 40 px top and bottom, 12 px gap, icon 48 px with stroke 1 |
| Drop target | veil inset 8 px; frame 2 px dashed, radius 8, gap 10, icon 20 px |
| Button group | 8 px gap; toolbar group 4 px gap; ours, joined buttons (T126): one shape of the control's height and corner, members abutting a 1 pt separator half the control's height |
| Toolbars and tab bars (outside the core) | 5 px padding, 4 px gaps |
| Window toolbar (ours, T126) | the toolbar inset, 8 pt, above and below the controls and between the last one and the window's end edge, as round the unified layout's card: the bar is the controls' height + 16 (44 with the toolbar's large controls, 40 with regular) |

## Corners

| Token | Value | Typical use |
| --- | --- | --- |
| `rounded` | 6 | Key caps |
| `rounded-md` | 8 | Tiny and small icon buttons; drop frame; list rows in pickers |
| `rounded-lg` | 10 | Buttons, icon buttons, fields, tooltips, menu rows |
| `rounded-xl` | 12 | Popups, cards, preview images, the drop veil's lower corners |
| `rounded-2xl` | 14 | A section's panel (settings and forms); floating panels (outside the core) |
| `rounded-3xl` | 16 | (defined; unused by the core) |
| `rounded-4xl` | 20 | Dialogs |
| `rounded-window` | 18 | A window's corners (the window frame) |
| `rounded-window-card` | 10 | The unified window layout's content card: the window radius less its 8 inset |
| `rounded-full` | pill | Switch, rounded buttons and icon buttons |

Nested radii are concentric: a 10 px row inset 4 px inside a 12 px popup, roughly.

**The window's corner** (T014, measured 2026-12-16 in the macOS 27.0.1 test VM at scale 1). AppKit gives every window a 16 pt corner: titled, with a unified toolbar (with and without a sidebar), full-size content, a compact toolbar, active or not; top and bottom corners are the same. Its outline, read from the window's own mask (the outermost pixel row left out: it is lighter, a hairline), is a continuous corner: our superellipse (exponent 2√2, 1.25 r long) fits it best at r = 17.8, within 0.2 pt everywhere, so the token is 18. At r = 16 ours would be 1.3 pt off, and a circle fits no better than 0.43 pt (at 16.8). What sits in the corner, measured on the same windows:

| | macOS 27 | Ours |
|---|---|---|
| Title bar, no toolbar | 32 pt; the close button's centre 16 from the top and 16 from the left | 38 pt; the close light's centre 19 and 19. The desktop's bar over an app that has no frame of ours (T828, the owner: "Go for 32."): 32 pt; 16 and 16 |
| With a toolbar | 52 pt; the close button's centre 26 and 26 | 44 pt (28 pt controls, 8 above and below; T126, the owner: "the same space above and below the controls that we have on the sides"); 22 and 22, centred on the controls |
| The last toolbar item | 8 pt from the window's right edge and from its top | 8 pt from the right edge, the top and the bottom of the bar |
| A list's scroll bar at the bottom corner | the knob stops 10.5 pt above the bottom | `max(3, r − 5.5)`, 12.5 pt at 18 (`docs/scrolling.md`, "The corner's clearance") |

The window's controls sit on the corner's diagonal, as far from the side as from the top, centred in the bar; that follows the bar's height, not the radius, on macOS as here.

**Continuous corners.** Where the engine supports it, every radius above is drawn as a superellipse (exponent 1.5) and enlarged by 1.25 so it reads the same size; pills use a gentler superellipse (1.1). On engines without it, plain arcs at the listed values. This is a large part of the look's softness (gaps.md).

Exactly, as `corner-continuous` draws it: at a nominal radius r, each corner is a quarter of the superellipse |x|^n + |y|^n = 1 with n = 2^1.5 (about 2.83; the 1.5 is CSS's `superellipse()` parameter, the base-2 logarithm of the exponent), spanning 1.25 r along each edge and clamped to half the shorter side. When r reaches half the shorter side (a pill), the corner spans that half with n = 2^1.1 (about 2.14). With n above 2 the curvature falls to zero where the curve meets the straight edge, so the outline is curvature-continuous. At 45 degrees the curve sits 0.272 r in from the corner (a circular arc of radius r: 0.293 r). A ring or a border around such a shape grows its nominal radius by its offset divided by 1.25 (a pill stays a pill), so it stays even. Checked by `packages/components/test/corners-vs-reference.mjs` against an exact rendering.

**The bar's black pills** (T347; the owner, 2026-12-22: "Let's go with 0.25 for the bigger black pills. Let's keep what we had before for the rest."). The overlay's pill and the now-playing pill that grow out of the black bar take `corner-smoothing-bar-pill` (`--corner-smoothing-bar-pill: 0.25`, a smoothing s) beside `rounded-full corner-continuous`: each end of the pill is |x / (L m)|^n + |y / m|^2 = 1 with m half the height, L = 1 + s = 1.25 and n = 2 + 2s = 2.5. The end runs 1.25 times the half height along the long edge, its curvature growing from nothing there, and its tip keeps the half circle's roundness. It applies only while the radius is a pill's; a smaller radius draws the corner above. Every other pill keeps the pill end above. Checked by `packages/components/test/pill-ends.mjs` on the entry "Pill ends (compare)".

## Borders

1 px for fields and separators; 0.5 px hairlines for anything floating (popups, tooltips, dialogs, banner rules); 2 px for the preview frame and the dashed drop frame. Hairlines are physical half-pixels: at scale 1 they rely on the engine's antialiasing.

## Shadows and elevation

Every shadow token has a light value and a dark value (T142). The light values are Tailwind's defaults and our own, unchanged, but the window's two, which were sized against macOS's in T155. Values are offset x, offset y, blur, spread and colour, in points.

| Level | Token | Light | Dark | Used by |
| --- | --- | --- | --- | --- |
| 0 | none | | | Everything in the content plane |
| 1 | `shadow-2xs` | 0 1 black 5% | 0.5 outline black 60%, 0 1 black 25% | (none yet) |
| 1 | `shadow-xs` | 0 1 2 black 5% | 0.5 outline black 60%, 0 1 2 black 30% | Tooltip; the segmented control's selected segment |
| 1 | `shadow-material-control` | 0 0.5 1 black 25% | inset 0 0.5 white 15% (a top edge), 0 0.5 1 black 25%; no outline | Controls on a window's material (T185) |
| 1 | `shadow-sm` | 0 1 3 black 10%, 0 1 2 −1 black 10% | 0.5 outline black 60%, 0 1 3 black 40% | Switch thumb; the slider's knob in dark |
| 2 | `shadow-md` | 0 4 6 −1 black 10%, 0 2 4 −2 black 10% | 1 outline black 60%, 0 3 6 −1 black 40%, 0 1 3 −1 black 30% | (none yet) |
| 2 | `shadow-menu` | 0 4 12 black 12%, 0 1 3 black 8% | 1 outline black 85%, 0 3 10 black 40%, 0 1 3 black 30% | Menus, selects' lists, popovers |
| 2 | `shadow-lg` | 0 10 15 −3 black 10%, 0 4 6 −4 black 10% | 1 outline black 70%, 0 6 12 −2 black 45%, 0 2 4 −1 black 35% | Cards that lift |
| 2 | `shadow-xl` | 0 20 25 −5 black 10%, 0 8 10 −6 black 10% | 1 outline black 70%, 0 12 20 −4 black 50%, 0 4 8 −3 black 35% | (none yet) |
| 3 | `shadow-floating` | inset 0.5 hairline black 20%, 0 24 72 black 28%, 0 8 24 black 16% | inset 0.5 hairline white 20%, 1 outline black 85%, 0 16 48 black 50%, 0 4 12 black 35% | Floating panels over content |
| 4 | `shadow-dialog` | 0 24 80 black 32%, 0 8 24 black 18% | 1 outline black 90%, 0 16 56 black 55%, 0 4 14 black 40% | Dialogs |
| 4 | `shadow-window` | 1 outline (`--window-outline`, black 22%), 0 18 41 black 42% | 1 outline black 90%, 0 18 41 black 73% | The active window (sized against macOS's, T155) |
| 3 | `shadow-window-inactive` | the same outline, 0 7 17 black 24% | 1 outline black 85%, 0 7 17 black 49% | An inactive window (sized against macOS's, T155) |

An "outline" is a `0 0 0 N` layer: a ring N points wide just outside the surface's edge.

**Why dark is different.** In dark, a black shadow on a dark ground barely shows. macOS deals with this with a dark outline just outside the raised surface, a light rim just inside its edge, and a darker shadow. We measured this in the macOS test VM (macOS 27.0.1 at 1x, with a window's own capture and with a native menu over a mid-gray ground):

- A key window's shadow, by opacity below its bottom edge:
  - light: 42% at 1 px, 31% at 2, 28% at 8, 22% at 16, 10% at 32, gone by 64;
  - dark: a near-opaque 1 px outline (98%), then 56% at 2, 49% at 8, 39% at 16, 18% at 32. This is the same extent as light, about 1.8 times as opaque.
- A window that is not key, in dark: about twice its light shadow, and gone by 24 px.
- A dark window's edge pixel is lighter than its inside: 70 against 43 at the bottom, 78 against 52 at the top. That is the light rim.
- A native menu's shadow is short in both appearances (gone by about 20 pt). In dark it is only a little stronger than in light; a near-black 1 px outline does most of the separating.

Our dark values follow that measurement:

- **Outline.** Each token gets a dark outline outside the edge: 0.5 pt for the small ones, 1 pt from `md` up.
- **Lift.** The lift is darker and tighter than in light.
- **Rim.** The light rim is the surface's own hairline, which every raised surface already has in dark (`border-line-2` or `ring-line-2`).
- **Window.** The window's dark values were T127's until T155, which sized them against macOS's own (below, "The window's shadow against macOS's"). They are the tokens' dark values, with no special case in `windowFrame.tsx`.

**A window's edge is two lines, in both appearances** (T622; the owner, 2026-12-23: "Yes, let's double in both light and dark."). A dark line 1 pt wide just outside the edge, and a light one half a point wide just inside it (`window-rim`). In light the outside line is faint, since a window is much lighter than its line there; in dark it is nearly solid, since a faint one barely changes a dark ground. macOS has the same two strengths (above, and T155's figures below).

- The outside line is in the window's shadow, so every window whose shadow our compositor draws has it. Light's color is one variable, `--window-outline`, in both window tokens; the shadow the compositor makes itself, when it has no piece, has the same color (a test keeps the two equal). Black at 22% is the owner's choice (2026-12-23: "Let's go for the 22% option we already had."), over a gray at 60%, which showed on a dark wallpaper too but read as a drawn gray outline there.
- The inside line is drawn by what draws the frame: `WindowFrame`, the compositor's title bar, and, for an app's own window that our compositor frames, the framework, over the app's content. Where the platform frames the window (macOS) there is none of ours, and a window that fills the screen has neither line.
- An app's own window tells the compositor whether it is drawn light or dark, and the compositor asks for the shadow, its line and the buttons in that appearance (T812). A window with the compositor's title bar does not say it yet: its bar and shadow are light's. Under a title bar of the compositor's, the inside line stops at the bar.

**How a token switches.** Only a layer's colour can switch with the appearance (`light-dark()`); offsets and blurs cannot. So a token lists its light layers and its dark layers, each transparent in the other appearance. The backend skips a layer that is transparent in the appearance being drawn, so each appearance draws only its own layers, at the cost they had before. One consequence: a shadow colour utility (`shadow-red-200`) recolors every layer, the other appearance's included. Do not pair one with these tokens; write the shadow out instead.

**Measured** with `packages/components/test/shadows-elevation.mjs`, on the canvas entry "Shadows: every elevation, before and after". It shows each token before T142 and after, on a dark ground (#1e1e1e), a wallpaper's mid blue (#5b7fae), and another window's surface. The numbers below are how many levels (0 to 255) darker the ground is right outside the surface's bottom edge, before → after, at scale 1:

| Dark | dark ground | wallpaper | over a window |
| --- | --- | --- | --- |
| `shadow-xs` | 0 → 3 | 1.9 → 10.7 | 1 → 3 |
| `shadow-sm` | 1 → 4 | 5.9 → 17.4 | 1 → 6 |
| `shadow-menu` | 3 → 10 | 12.5 → 40.5 | 4 → 12 |
| `shadow-lg` | 3 → 12 | 13.5 → 48.4 | 4 → 15 |
| `shadow-floating` | 6 → 13.4 | 24.1 → 54.8 | 7.9 → 16.6 |
| `shadow-dialog` | 6 → 13.8 | 25.6 → 55 | 7.9 → 16.8 |

In light, every token draws the same pixels as before on all three grounds. (The window's values were changed afterwards, in T155, dark first and then light: see below.) The dark ground has only about 30 levels to give, so the outline separates there mostly through the light rim inside it.

**The window's shadow against macOS's** (T155). The owner found the dark window shadows too small beside macOS's; the light ones were then sized the same way, when the owner chose them (2026-12-22: "Keep dark, and take the proposed light too; We'll tweak further later."). Measured in the macOS test VM (macOS 27.0.1 at 1x): a titled AppKit window captured with its shadow, which a window capture keeps as alpha, selected (key) and with a second window taking the selection. Ours measured the same way, on the snapshot of the canvas entry "Window shadows: macOS's size, before and after" (each window alone on white), by `packages/components/test/shadows-window-macos.mjs`. Opacity of the shadow below the window's bottom edge, at 2, 4, 8, 16, 24, 32, 48 and 64 pt, and where it falls under 2%:

| | macOS | ours before T155 | ours now |
| --- | --- | --- | --- |
| Dark, selected | .56 .54 .49 .39 .27 .18 .05 .01; 55 pt | .56 .49 .42 .35 .30 .25 .15 .08; 88 pt | .58 .56 .51 .40 .28 .18 .05 .01; 56 pt |
| Dark, not selected | .34 .31 .22 .06 .01 0 0 0; 20 pt | .36 .29 .25 .17 .11 .05 .01 0; 41 pt | .36 .32 .23 .07 .01 0 0 0; 21 pt |
| Light, selected | .32 .31 .28 .22 .16 .10 .03 .01; 52 pt | .33 .31 .28 .23 .17 .14 .09 .05; 83 pt | .33 .32 .29 .23 .16 .10 .03 0; 51 pt |
| Light, not selected | .16 .15 .11 .03 .01 0 0 0; 17 pt | .10 .08 .05 .01 0 0 0 0; 13 pt | .18 .16 .11 .04 0 0 0 0; 18 pt |

On macOS the sides carry about 60% of the bottom's opacity and the top about 20% (a downward offset), and the first pixel outside the edge is a rim: 95 to 98% in dark (86 to 90% for a window not selected), 20 to 42% in light. One blurred layer, no spread, fits each macOS profile within 0.002 (root mean square, every pixel to 100 pt): dark selected 0 18 41 at 73%, not selected 0 7 17 at 49%; light selected 0 18 41 at 42%, not selected 0 7 17 at 24%. So our dark window shadows are now the 1 pt outline (macOS's rim, which still earns its place: it is the edge on a dark ground) and that one layer, and our light ones that one layer alone (macOS's light rim, 20 to 42%, is not drawn: the window's own hairline is the edge on a light ground). Our dark shadow before was not smaller than macOS's: it reached further (88 pt against 55) but was fainter near the window, and the window not selected had twice macOS's reach, so the step from the selected window to the others was weak. Now both are as large and as dark as macOS's, and the step is macOS's: 56 pt against 21.

What else macOS changes with the selection (measured, ours not changed): the window controls turn gray; the title's ink goes from about 158 to 93 (dark, on a 39 bar); the content a level darker (32 to 30); the light rim inside the edge from about 61 to 55 at the top and 54 to 48 at the bottom (dark); the outside rim from 98% to 90%.

The light window shadow was as far from macOS's as the dark one had been: it reached 83 pt against 52, and the window not selected was fainter than macOS's. It is now the layer the same fit gives (0 18 41 at 42%, and 0 7 17 at 24%), within .02 of macOS's at every distance measured; so the selected window's shadow is smaller than before (51 pt against 83) and the other window's darker and a little larger (18 pt against 13). Since both appearances now use the same offsets and blurs, the largest reach of a window shadow is 59 points in both (it was 104 in light), and the compositor asks each window's shadow piece with room for 59 points (`SHADOW_REACH_MAX`, `desktop/compositor/src/frames.rs`).

Its cost: none measured. Dragging a window of the Materials desktop (`tests/bench/window_drag.py`, pressed on the title bar's empty part), median per frame, before and after T155, interleaved runs:

| Painter | Case | before (ms) | after (ms) |
| --- | --- | --- | --- |
| CPU (remote machine), scale 1 | dark, encode | 48.4, 50.6, 50.0 | 48.5, 48.9, 50.3 |
| CPU, scale 2 | dark, encode | 109.7, 110.4, 109.9 | 107.5, 108.9, 108.9 |
| CPU, scale 1 | light, encode | 48.1, 48.0, 48.1 | 48.3, 47.9, 47.5 |
| GPU (macOS test VM, Metal, 1x) | dark, the interface thread's time per frame | 3.3, 4.1, 4.1 | 3.0, 4.1, 4.2 |
| GPU, 1x | light, the same | 3.3, 3.3, 3.3 | 3.3, 3.3, 3.5 |

On the GPU every frame of the drag came at 16.7 ms (60 a second) before and after; the VM reports no GPU time of its own and has no scale 2. At rest a window draws no frames.

The light values (2026-12-22) cost less than light's before: one layer instead of two, reaching 59 points instead of 104. The same drag on the CPU painter (remote machine, the Materials app built with each theme in turn, interleaved, light, median encode per frame):

| Painter | Case | before (ms) | after (ms) |
| --- | --- | --- | --- |
| CPU (remote machine), scale 1 | light, encode | 23.27, 23.46, 22.91 | 21.54, 21.78, 22.12 |
| CPU, scale 2 | light, encode | 55.76, 56.12, 55.45 | 52.07, 53.59, 51.85 |

(These are lower than the table above's, taken on 2026-12-18 with another build of the renderer and the app; only each row's before and after compare.) The GPU painter was not measured for the light change: it draws the same kind of shadow, one layer over a smaller area instead of two, so there is nothing for it to lose. The compositor's shadow piece is smaller too: 309 pixels a side at scale 2 and radius 18 instead of 489, 0.38 MB instead of 0.96.

**Cost.** A shadow costs about the same in both appearances. The geometries are no larger in dark, and the other appearance's layers are not drawn. On the Materials desktop, dragging a window on the CPU painter, the median encode per frame was the same before and after, interleaved runs in dark (T142):

| Scale | before (ms) | after (ms) |
| --- | --- | --- |
| 1 | 82.8, 94.5, 136.4 | 83.1, 92.2, 135.8 |
| 2 | 379, 387, 400 | 350, 365, 405 |

The build machine was loaded during these runs (load 3 to 7), so read each before/after pair together rather than the absolute numbers.

Elevation is carried by three things together: the hairline, the shadow, and (for popups) the material.

## Blur and materials

- **The material** (the owner's choice: the look in T061, 2026-12-22; its color and opacity in T1604, 2026-12-27): `bg-material` (`#f2f2f2` at 84%, `#1b1b1b` at 85%) over `backdrop-material`, a 30 pt blur of what is behind with its saturation raised 2.4 times, so that a busy backdrop shows through as colour and not as gray. One token and one utility for every surface that uses it; the blur and the saturation are never set apart. It replaces `frosted-1` and `frosted-2` (and `blur-popup`).
- **Bars over a window's content** (Messages' header): the content's own colour at 80%, `bg-window-content/80`, over a 12 px blur, so that at rest the bar is the content.
- **What a material needs behind it:** the blur is of the window's own drawing. Menus, popups, a bar over scrolling content and the shell's menu bar and dock have something of their own behind them. A window's chrome does not: until the compositor can blur behind a window (T530), a real window's chrome is opaque (`chrome`), and only the canvas's desktop example, which draws its wallpaper itself, shows windows on the material.
- **Cost:** on the CPU painter a window whose chrome is the material draws in about 20 to 24 ms a frame against 10 to 12 opaque (1200 by 760, scale 1, `tests/bench/window_drag.py --chrome`).
- **Veils:** the drop target uses `surface-1` at 85% with a 12 px blur (`blur-md`).
- **Window:** on macOS the whole window sits on the system's "under window" vibrancy, so the window background is transparent and the sidebar shows the desktop through it. Bars and popups are tuned to read over that.

## Layers (z-order)

Named rungs, never raw numbers; within a rung, tree order decides.

| Rung | Value | What |
| --- | --- | --- |
| `raised` | 10 | Lifted over siblings: an icon over a field, pinned chrome over scrolled content, the drop veil |
| `chrome` | 30 | Window chrome over panel content: dividers, resize handles |
| `overlay` | 50 | Escapes its container: menus, selects, tooltips, dialogs, a peeking sidebar |

All overlays render into one overlay root per window, above the app root, which passes pointer input through except where a popup is.

## Motion

**The standard set** (D229, 2026-12-23): six purposes, each a spring with no bounce, as tokens `--motion-appear` 250 ms (`-out` 200), `--motion-move` 400 (`-out` 300), `--motion-resize` 300, `--motion-state` 200, `--motion-follow` 300, `--motion-dismiss` 400 (`-out` 250), and classes of the same names; what each is for and how to write it is in [docs/motion.md](../docs/motion.md). New motion takes the set. The table below is what the components use today; they move onto the set place by place, and the switch keeps its motion.

The motion is quick and quiet: fades and a 2% scale for things that appear, colour cross-fades for state, springs only where something changes shape or position, and an overshoot only on the switch's thumb, played as the exact curve rather than as a spring.

| What | Duration | Curve |
| --- | --- | --- |
| Hover colour changes (cards, small floating buttons) | 100 ms (cards: Tailwind's 150 ms default) | ease |
| Most controls (buttons, icon buttons, menu rows) | none: state changes are instant | |
| Popup (menu, select, tooltip) open and close | none in the core: they appear and disappear at once | |
| Dialog in | 150 ms, opacity 0 → 1 and scale 0.98 → 1 | ease-out `cubic-bezier(0, 0, 0.2, 1)` |
| Dialog out | 120 ms, the reverse | ease-in `cubic-bezier(0.4, 0, 1, 1)` |
| Scrim in / out | 140 ms ease-out / 120 ms ease-in | |
| Switch thumb | 250 ms, the same turning on and off | overshoot `cubic-bezier(0.34, 1.4, 0.64, 1)` (`ease-overshoot`), played exactly: 50% of the travel at 37 ms, 90% at 87 ms, 5.3% past its rest at 157 ms (0.63 px of its 12 px), at rest at 250 ms |
| Switch track colour | 250 ms, the same turning on and off | no overshoot: a colour must not pass the accent |
| A surface changing size or shape (floating panels) | 300 ms | `cubic-bezier(0.22, 0.61, 0.36, 1)`, or the springs below |
| Spinner | 1 s per turn, linear | |
| Text shimmer (loading text) | 1.4 s loop, linear | a highlight band at 40% sweeping across |
| Activity dots | 650 ms loop | opacity 15% → 82% → 15%, staggered |
| Step transitions inside a window | 140 ms out, 180 ms in | cross-fade |

**Springs.** A change of size or place takes the standard's `--motion-resize`, and an element that appears or leaves with no spring of its own the standard's `--motion-appear` (T291). The two springs before the set stay as tokens: `spring-expand` (damping 0.75: overshoots about 3%, 90% in 155 ms), used by nothing in the library now, and `spring-settle` (damping 0.85: overshoot under 1%, 90% in 180 ms), the animated number's own, both at a response of 0.35 s. The reference samples them into easing curves for the web engine; for a spring engine they are response and bounce (`--spring-expand: 0.35 0.25`, `--spring-settle: 0.35 0.15`).

**Reduced motion:** loops (shimmer, dots) stop; the reference does not otherwise change transitions.

**Exit animations are kept** even when the component that owned the overlay has already gone: the reference retains the leaving element until its transition ends. Our core needs this as a primitive (animation presence).

## Cursor, selection and focus

- **Cursor:** the arrow everywhere, controls included (`cursor-default`); no pointing hand on buttons. The I-beam only in text; a resize or drag shape where something is resized or dragged (`cursor-*`, `packages/style/README.md`, "Pointer shapes").
- **Selection:** text is not selectable by default anywhere in the UI; fields are, and content areas opt in. Selected text uses `selection` (accent at 35%) instead of the system highlight. Its highlight has square corners everywhere, in fields and in selectable text (T207; the owner, 2026-12-22: "Let's not round text selection."; [docs/caret.md](../docs/caret.md), "Selection"). That is a constant of the core (`theme::SELECTION_RADIUS`), not a token, so that no theme rounds it again.
- **Caret:** the insertion point of every text field, matched to macOS (measured: [docs/caret.md](../docs/caret.md)). Plain properties in `theme.css`, read by the core, not classes: `--caret-width` 2px, `--caret-radius` 1px (fully round ends), `--caret-extent` 1 (the whole line box, centred; a smaller number is a share of it, `1.21em` a height in em), and the blink: `--caret-on` 500ms, `--caret-fade-out` 150ms, `--caret-off` 200ms, `--caret-fade-in` 150ms, `--caret-fade-steps` 4 (each fade in four held steps), solid while typing and for fade-in + on after any key. `--caret-ink` is `var(--color-accent)` (macOS's accent caret), or `currentColor` (the field's text colour); a field's `caret-*` class still wins. A system asking for no blinking or for reduced motion gets a solid caret.
- **Focus:** one treatment for every component (owner, 2026-12-15: the field's own focus look was "very different from the yellow glow on the other components"): a 2 px `focus-ring`, no offset, following the control's shape. Controls show it for keyboard focus only (focus-visible); text fields show it however focus arrived, as on classic macOS, and their border does not change. A field whose value is refused has a `danger` border, and its ring is `danger` at 50% (owner, 2026-12-27 and 2026-12-28, T887 and T1900; components.md, section 7). This replaces the reference's field treatment (the border darkening from `line-0` to `line-2`), which came from the reference app and not from the owner. Defined once in `packages/components/src/focus.ts`; checked by `test/style-rules.test.mjs` and measured by `test/checks.mjs`. Menu rows show keyboard position as the same `fill-2` highlight as hover. When focus is restored after a popup or dialog closes, it is restored without showing the ring.
- **Disabled:** 40% opacity, the same in light and dark, and no input (T862, D250). A thing with parts fades whole with `opacity-disabled`: a control, a row of a list, a table or a sidebar, a menu's item, so that its count or its shortcut stays as much lighter than its label as it was. Words alone, in a line of text or in one segment of a control, take `text-disabled`, which is primary faded by the same amount. Nothing else changes colour when disabled.
  Its contrast is low on purpose, and is not a fault to repair: a label reaches about 2.4 to 1 in light and 3.0 in dark, a menu item's shortcut about 1.8 and 2.2, always fainter than its own label. It is meant to look out of reach, and the contrast guidance (WCAG 2, 1.4.3) leaves inactive controls out.

## Fonts and icons, and their licences

| Asset | Reference uses | Licence | Can we ship it? |
| --- | --- | --- | --- |
| UI font | San Francisco (SF Pro), via the system font stack | Apple's licence: for use on Apple platforms only | Not on our OS. On macOS we use the system font without shipping it |
| Monospace | SF Mono, via the stack | Same | Same |
| Icons | Lucide (lucide.dev), stroke icons on a 24 px grid, drawn at 14 to 16 px with stroke 1.75 (48 px with stroke 1 in empty states); a few glyphs redrawn so they sit optically level (a plus and a cross with longer strokes, a smaller filled square, a speech bubble moved up, a folder with a corner plus) and one brand mark | ISC (permissive; keep the copyright notice). The redrawn glyphs are the reference's own; we would redraw ours. Brand marks have their owners' trademark terms | Yes: Lucide can be shipped with its notice |
| Filled icons | Lucide shapes drawn with fill and no stroke | ISC | Yes |

Translucent icons are composited as one layer (the strokes are drawn opaque and the whole icon faded), so crossing strokes do not darken where they overlap.

## Open points

- **The font on our OS** (owner): candidates that can be shipped include Inter, Geist, IBM Plex Sans and Noto Sans (all under the SIL Open Font Licence), with a matching monospace (Geist Mono, JetBrains Mono, IBM Plex Mono). Metrics differ from San Francisco; the 13 / 18 scale should be checked against whichever is chosen.
- **The accent** (owner): which accents a person is offered (T1530; the colors made from each are the core's, [accent.md](accent.md)).
- **Contrast:** secondary text is 4.6 to 5.3 to 1 in light and 4.7 to 6.9 in dark on every opaque surface of ours, where small text needs 4.5 (T862). What cannot be used is below that on purpose ("Disabled", above). Of the edges the review found faint, the owner took the stronger edge on the window lights only (T124); the others stay as they are.
- **High contrast and increased-contrast modes** are not covered by the reference.
