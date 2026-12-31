# Gaps: the reference look against our styling vocabulary

How far the reference app's look is from what our build-time class compiler and our renderer can draw today, measured on 2026-12-15.

## Method

- **Classes:** every distinct class (with its variants and arbitrary values) in the styled-component templates of the reference's generic core components and its design package: 272 class strings, from 25 components (product-specific components excluded; see inventory.md). Classes written outside the templates (in a few global style sheets) are covered by the plain-CSS table below.
- **Compiler:** the build-time Tailwind compiler of the React proof (spec 02, section 10.22), at the head of branch `spike/react-rune`, with Tailwind 4.3.5, run in a Linux build machine. Each class was resolved on its own against our [theme.css](theme.css) (imported with its values inlined), exactly as the compiler resolves a component's classes. Three of the reference's own utility names were written with ours first (`text-solid` for its opaque-text utility, `popup-blur` for its popup backdrop filter, `window-no-drag` for its drag-region opt-out).
- **Renderer:** what Rune has, from spec 02 sections 10.20 and 10.22 and the `spike/kit-rune` and `spike/react-rune` READMEs. Rune's source was not read for this; where its README is silent, the table says "not known".
- **Groups:**
  - **A, maps today:** the compiler produces a style with no warning (notes say where it is lossy).
  - **B, the renderer has it, only the table is missing:** a mapping-table change in the compiler.
  - **C, needs a feature:** something added to our style properties or to the core (named in the note).
  - **D, depends on CSS selectors, cascade or the headless library's DOM attributes, and is re-expressed:** the note says how (a variant prop, a paint state, a core primitive, an extra child).
  - **E, cannot be done as written:** and is not needed.

## Counts

| Group | Classes | Share |
| --- | --- | --- |
| A, maps today | 174 | 64% |
| B, table missing | 21 | 8% |
| C, needs a feature | 33 | 12% |
| D, re-expressed | 42 | 15% |
| E, not needed | 2 | 1% |
| **Total** | **272** | |

What maps today is the bulk of the box model and paint: flex layout, spacing, fixed sizes, every colour token in light and dark (as `light-dark()` pairs), radii, borders, opacity, the text scale with whole-pixel line heights, weights, alignment, truncation, translation by pixels, backdrop blur, hover and pressed fills, the focus ring (when its width and colour are in the same set), and transitions as springs.

**Silent mistakes found** (the compiler gives a style and no warning, and the style is wrong): `max-w-[calc(100vw-2rem)]` becomes 68 px (`100vw` is read as 100 px); `inset-x-0` drops the right inset, so the element does not stretch; the overshoot curve of the switch became a spring (at first with no bounce, later with the matching bounce, which still has another shape: half-way at 59 ms instead of 37, its peak at 170 ms instead of 157, still moving at 300 ms; fixed under T147, a curve that leaves 0..1 now plays exactly); Tailwind's two-part shadows keep only the larger part; `focus-visible:` and `focus-within:` both become plain focus of the element; transition property lists are ignored, so everything that changes animates. The first two should become errors until the features exist.

Our own tokens checked the same way: `shadow-dialog`, `backdrop-material`, `bg-scrim`, `text-code-xs`, the accent ramp and every colour pair map; `shadow-floating` does not (its inset hairline: "inset shadows"); named durations cannot be classes (Tailwind has no theme namespace for them); `ease-spring` maps to a spring with no bounce, losing its point.

## The short list of additions

Ordered by how many classes each covers; together the first eleven cover 77 of the 98 classes that do not map today. The remaining 21 need nothing new in the core: they are rewritten in the component (pill radii as compound variants of size and shape, the preview frame as an extra child, the optical lift as a pixel translation, inline layout as a flex row, disabled controls ignoring input), apart from container queries (3), window drag regions (1) and shared menu columns (2), which are in the plain-CSS list.

| # | Addition | Classes | Where | What it buys |
| --- | --- | --- | --- | --- |
| 1 | Map what the renderer already has: grid tracks and placement, parameterised enter and exit transitions (scale 0.98, separate in and out timing and curves), fractional insets, per-side borders, dashed borders, the image element, the popup blur token, overshoot curves played exactly (done under T147, not as springs) | 21 | compiler table, image element in the host | Dialog motion, menus' columns, banner rules, drop frame, images, the switch's feel |
| 2 | Component states as paint states: open (expanded), checked, highlighted, selected, invalid, set by core primitives and usable as variants (`open:`, `checked:`, `highlighted:`) | 11 | core and compiler | Every trigger's open look, menu highlight, switch on, without a view run per change |
| 3 | Units and insets: window-relative units, right and bottom insets, percentage minimum and maximum sizes, translation by a share of the element's own size | 8 | style properties | Dialog and preview sizing, overlays anchored to bottom and right edges; removes the silent mistakes |
| 4 | Icon slot: a component sets its icons' size and stroke, inherited by the icon element | 7 | core (inherited icon style) | Every button, menu, banner and card icon |
| 5 | Scroll element properties: scroll bar visibility, overscroll bounce and chaining, an edge fade that grows with the scroll offset | 6 | core scroll element | Popups, tab strips, every long list |
| 6 | Colour in paint states: text and icon colour may change on hover and press without a view run (today only fill, border colour and scale may) | 5 | renderer (Rune) or core | The resting-secondary, hover-primary ink of nearly every button and icon button |
| 7 | Overlay layer and positioning values: named layers instead of z-index, overlay placement instead of fixed position, the space left in the window and the trigger's width as values a popup can use | 5 | core | Menus, selects, tooltips, dialogs |
| 8 | Text field properties: placeholder colour, caret colour, growing with content between line counts, focus-within for a frame around a field | 5 | core text element | Fields and text areas |
| 9 | Text: underline with an offset, balanced wrapping with the box shrunk to its longest line (done: `text-balance`, T1602), a fade at the end of truncated text | 4 | text element | Links, tooltips, overflow labels |
| 10 | Inherited text tone: a surface sets solid or translucent ink for its subtree | 3 | core (inherited text style) | Fields, dialogs, tooltips; else each text names its solid colour |
| 11 | Continuous (superellipse) corners, with the radius scale that keeps them reading the same | 2 | renderer | Every rounded shape of the look; 2 classes but the whole character |

Also needed, from the plain CSS below rather than from classes: tokens that differ in dark and are not colours (the disabled fade); several shadows on one element and an inset hairline (`shadow-floating`); keyframed loops (opacity waves) and a gradient fill on text (shimmer); the selection colour; one-layer opacity for icons; window materials and drag regions.

## Plain CSS the look relies on

| What | Used for | Group | How in our framework |
| --- | --- | --- | --- |
| Theme custom properties on the root | Every token | A | Resolved at build time from theme.css |
| Dark palette by a colour-scheme media query | Dark mode | A for colours, C for others | Colours as `light-dark()` pairs; non-colour tokens (the disabled fade) need mode-dependent tokens in the compiler |
| Corner shape `superellipse()` under a feature query, with a radius scale variable | Continuous corners | C | Renderer feature (addition 11) |
| Utilities that reset inherited text variables (opaque and translucent text) | Ink on solid surfaces | D | Explicit `-solid` colours, or an inherited text tone (addition 10) |
| Icon mask plus relative colour syntax | Translucent icons composited as one layer | C | Icon element draws strokes opaque and applies opacity to the layer |
| `user-select: none` on the body, `text` on fields | No accidental selection in the UI | A | The renderer's selectable property, off by default |
| `::selection` colour | Accent-tinted selection | C | A selection colour in the text style (the `selection:` variant does not map) |
| An SVG backdrop filter (dilate, Gaussian blur, alpha boost) | The popup frost | B | The renderer's backdrop blur at 30 px; the work-around for the web engine is not needed |
| A fixed overlay root with isolation and pass-through pointer input | Portals | D | The core's overlay layer |
| Root isolation and a z-index ladder | Stacking | D | Named layers (addition 7) |
| `-webkit-app-region: drag` and opt-outs | Window drag regions | C | Window-frame primitive |
| View transitions with keyframes | Step changes inside a window | B | The renderer's enter, exit and push transitions |
| `@starting-style` and the headless library's starting and ending style attributes | Dialog and scrim in and out | B | Enter and exit transitions with retention (presence) |
| `@keyframes` for an opacity wave | Activity dots | C | Keyframed loops (the renderer's loops are fixed kinds: spin, pulse, slide) |
| Gradient clipped to text, animated | Shimmer | C | Gradient fill on text, plus a loop |
| Masks of linear gradients, mask compositing, animated registered properties, scroll-driven animation timelines, scroll padding | Scroll edge fade | C | A scroll-element edge fade, or a gradient overlay driven by a scroll-linked value, which the React proof already does for opacity and offset |
| `::before` and `::after` pinned with sticky positioning and negative margins, scroll-driven | Scroll glaze over opaque backgrounds | C and D | Overlay children of the scroll element, driven by scroll-linked values |
| `color-mix()` in Oklab for accent shades | Hover and pressed accent | A now (precomputed), C if the accent can change at run time | The core derives shades |
| `prefers-reduced-motion` | Stopping loops | A | The renderer applies reduced motion itself |
| `interpolate-size` and transitions to automatic sizes | A panel morphing between sizes | B | The renderer's layout animation with springs |
| Data and ARIA attribute variants from the headless library | Open, checked, highlighted, disabled looks | D | States as paint states (addition 2) |
| Container queries | A card's layout by its own width | C | Container-size variants, or a size-reading hook setting a variant |
| `lh` units for minimum and maximum heights | Text area line bounds | C | Line counts on the text field (addition 8) |
| `group-hover` with named groups, `group-has-[:focus-visible]` | Revealing actions on hover or keyboard focus (outside the core) | C | Hover groups exist (partly mapped); focus-within on a group does not |
| Subgrid | Menu columns shared across rows and groups | C | Shared column tracks, or the menu measures its widest cells and sets widths (D) |
| Window vibrancy under the page (platform setting, not CSS) | The window's material | C | Window materials: per-platform; behind-window blur on our OS needs a compositor protocol (spec 02, 10.20) |

## The full table

Class as written with our names; group; the components that use it (our names); the compiler's finding or the re-expression.

| Class | Group | Used by | Note |
| --- | --- | --- | --- |
| `absolute` | A | drop-zone |  |
| `active:bg-accent-active` | A | icon-button |  |
| `active:bg-danger/15` | A | icon-button |  |
| `active:bg-fill-3` | A | button, card, icon-button |  |
| `active:bg-fill-4` | A | button, icon-button |  |
| `active:bg-inverse/70` | A | button |  |
| `backdrop-blur-md` | A | drop-zone |  |
| `bg-accent` | A | icon-button |  |
| `bg-amber-50/80` | A | banner |  |
| `bg-black/25` | A | dialog |  |
| `bg-fill-1` | A | card |  |
| `bg-fill-2` | A | button, icon-button, keycap, text-input |  |
| `bg-fill-4` | A | switch |  |
| `bg-material` (was `bg-frosted-2`) | A | popup-surface |  |
| `bg-inverse` | A | button |  |
| `bg-surface-1` | A | dialog, tooltip |  |
| `bg-surface-1/85` | A | drop-zone |  |
| `bg-surface-2` | A | text-area, text-input |  |
| `bg-transparent` | A | text-area |  |
| `bg-white` | A | switch |  |
| `block` | A | overflow-label, switch, text-area, text-input |  |
| `border` | A | text-area, text-input |  |
| `border-0` | A | text-area |  |
| `border-0.5` | A | popup-surface, tooltip |  |
| `border-2` | A | drop-zone |  |
| `border-[0.5px]` | A | dialog |  |
| `border-accent` | A | drop-zone |  |
| `border-amber-500/20` | A | banner |  |
| `border-danger` | A | text-input |  |
| `border-line-0` | A | text-area, text-input |  |
| `border-line-1` | A | popup-surface, tooltip |  |
| `border-line-2` | A | dialog |  |
| `border-transparent` | A | text-input |  |
| `cursor-default` | A | button-base, popup-surface, switch | the renderer sets the cursor by role; an arrow on controls is what we want |
| `dark:bg-amber-950/60` | A | banner |  |
| `dark:bg-surface-1/60` | A | dialog |  |
| `dark:bg-surface-2` | A | dialog, tooltip |  |
| `dark:border-line-2` | A | tooltip |  |
| `dark:text-amber-300` | A | banner |  |
| `disabled:bg-fill-4` | A | icon-button |  |
| `disabled:opacity-disabled` | A | button, icon-button, text-area, text-input |  |
| `disabled:text-secondary` | A | icon-button |  |
| `duration-140` | A | dialog | a spring of the same duration; property lists are ignored |
| `duration-150` | A | dialog | a spring of the same duration; property lists are ignored |
| `duration-250` | A | switch | a spring of the same duration; property lists are ignored |
| `ease-out` | A | dialog | a spring of the same duration; property lists are ignored |
| `flex` | A | banner, button-base, card, image, layout, popup-surface, select, shortcut-tooltip |  |
| `flex-1` | A | banner, drop-zone, empty-state |  |
| `flex-col` | A | layout |  |
| `flex-row` | A | layout |  |
| `focus-visible:ring-2` | A | button-base, switch | maps as plain focus; keyboard-only focus is not distinguished |
| `focus-visible:ring-accent/50` | A | button-base, switch | maps as plain focus; keyboard-only focus is not distinguished |
| `focus:bg-surface-2` | A | text-input |  |
| `focus:border-danger` | A | text-input |  |
| `focus:border-line-2` | A | text-input |  |
| `font-medium` | A | card, keycap |  |
| `font-semibold` | A | dialog |  |
| `gap-0.5` | A | card, keycap |  |
| `gap-1` | A | banner, keycap, select, toolbar-group |  |
| `gap-1.5` | A | button, shortcut-tooltip |  |
| `gap-2` | A | button-group, card, dialog |  |
| `gap-2.5` | A | drop-zone |  |
| `gap-3` | A | empty-state |  |
| `h-4` | A | keycap, switch |  |
| `h-5` | A | card |  |
| `h-auto` | A | image |  |
| `h-full` | A | banner, card, empty-state, image |  |
| `hover:bg-accent-hover` | A | icon-button |  |
| `hover:bg-danger/10` | A | icon-button |  |
| `hover:bg-fill-2` | A | button, card, icon-button |  |
| `hover:bg-fill-3` | A | button, icon-button |  |
| `hover:bg-inverse/80` | A | button |  |
| `inline-flex` | A | command-button, keycap, switch | a flex row; there is no inline layout |
| `inset-0` | A | dialog, popup-surface |  |
| `items-center` | A | banner, button-base, button-group, card, drop-zone, empty-state, image, keycap, popup-surface, select, shortcut-tooltip, switch, toolbar-group |  |
| `items-start` | A | card |  |
| `justify-center` | A | button-base, drop-zone, empty-state, image, keycap |  |
| `justify-end` | A | dialog |  |
| `leading-none` | A | keycap |  |
| `leading-snug` | A | card |  |
| `max-w-72` | A | tooltip |  |
| `min-h-0` | A | text-area |  |
| `min-w-0` | A | banner, button, card, layout, overflow-label, popup-surface, select |  |
| `min-w-4` | A | keycap |  |
| `ml-3` | A | popup-surface |  |
| `mr-2` | A | banner, popup-surface |  |
| `mr-px` | A | banner |  |
| `mt-2` | A | dialog |  |
| `mt-3` | A | dialog |  |
| `mt-4` | A | dialog |  |
| `mx-1` | A | popup-surface |  |
| `outline-none` | A | button-base, dialog, popup-surface, switch, text-area, text-input |  |
| `overflow-hidden` | A | image-preview, overflow-label |  |
| `overflow-x-hidden` | A | popup-surface, text-area | clips both axes |
| `p-0.75` | A | icon-button |  |
| `p-1` | A | icon-button |  |
| `p-1.5` | A | icon-button |  |
| `p-2` | A | drop-zone, icon-button |  |
| `p-3` | A | card |  |
| `pb-1` | A | popup-surface |  |
| `pb-4` | A | dialog |  |
| `pb-[3.5px]` | A | text-input |  |
| `pb-[4.5px]` | A | button, text-input |  |
| `pb-[5.5px]` | A | button, text-input |  |
| `pb-[6.5px]` | A | button |  |
| `pl-3.25` | A | banner |  |
| `pl-8` | A | popup-surface |  |
| `pr-1.25` | A | banner |  |
| `pr-2` | A | text-area |  |
| `pt-1.5` | A | popup-surface |  |
| `pt-3.5` | A | dialog |  |
| `pt-[2.5px]` | A | text-input |  |
| `pt-[3.5px]` | A | button, text-input |  |
| `pt-[4.5px]` | A | button, text-input |  |
| `pt-[5.5px]` | A | button |  |
| `px-1` | A | keycap |  |
| `px-1.5` | A | button |  |
| `px-2` | A | button, text-area, text-input, tooltip |  |
| `px-2.5` | A | button, popup-surface |  |
| `px-3` | A | button |  |
| `px-3.5` | A | popup-surface |  |
| `px-4` | A | dialog |  |
| `px-6` | A | empty-state |  |
| `py-0.5` | A | button, switch |  |
| `py-1` | A | popup-surface, tooltip |  |
| `py-1.25` | A | popup-surface |  |
| `py-1.5` | A | text-area |  |
| `py-10` | A | empty-state |  |
| `relative` | A | drop-zone, image-preview, switch |  |
| `rounded` | A | keycap |  |
| `rounded-4xl` | A | dialog |  |
| `rounded-b-xl` | A | drop-zone |  |
| `rounded-full` | A | icon-button, switch |  |
| `rounded-lg` | A | button, icon-button, popup-surface, text-area, text-input, tooltip |  |
| `rounded-md` | A | drop-zone, icon-button |  |
| `rounded-xl` | A | card, image-preview, popup-surface |  |
| `shadow-[0_24px_80px_rgb(0_0_0/0.32),0_8px_24px_rgb(0_0_0/0.18)]` | A | dialog | lossy: of the two shadows only the larger is kept |
| `shadow-lg` | A | popup-surface | lossy: of Tailwind's two shadows only the larger is kept |
| `shadow-sm` | A | switch | lossy: of Tailwind's two shadows only the larger is kept |
| `shadow-xs` | A | tooltip |  |
| `shrink-0` | A | banner, card, empty-state, icon-button, switch, toolbar-group |  |
| `size-12` | A | empty-state |  |
| `size-5` | A | drop-zone |  |
| `text-amber-600` | A | banner |  |
| `text-center` | A | empty-state |  |
| `text-clip` | A | overflow-label |  |
| `text-danger` | A | dialog, icon-button |  |
| `text-left` | A | card |  |
| `text-on-inverse` | A | button |  |
| `text-primary` | A | button, card, drop-zone, icon-button, popup-surface, text-area, text-link |  |
| `text-right` | A | popup-surface |  |
| `text-secondary` | A | button, card, dialog, icon-button, image, keycap, popup-surface |  |
| `text-sm` | A | banner, button, card, dialog, drop-zone, empty-state, text-area, text-input |  |
| `text-tertiary` | A | empty-state, icon-button, popup-surface |  |
| `text-tertiary/65` | A | empty-state |  |
| `text-white` | A | icon-button |  |
| `text-xl` | A | dialog |  |
| `text-xs` | A | button, card, dialog, keycap, popup-surface, text-area, text-input, tooltip |  |
| `transition-[scale,opacity]` | A | dialog | a spring of the same duration; property lists are ignored |
| `transition-colors` | A | card, switch | a spring of the same duration; property lists are ignored |
| `transition-opacity` | A | dialog | a spring of the same duration; property lists are ignored |
| `transition-transform` | A | switch | a spring of the same duration; property lists are ignored |
| `translate-x-0.5` | A | switch |  |
| `translate-y-[0.5px]` | A | select |  |
| `truncate` | A | banner, select |  |
| `w-5.5` | A | switch |  |
| `w-9.5` | A | switch |  |
| `w-auto` | A | image |  |
| `w-full` | A | card, empty-state, image, text-area, text-input |  |
| `w-lg` | A | dialog |  |
| `w-max` | A | popup-surface |  |
| `w-sm` | A | dialog |  |
| `whitespace-nowrap` | A | button, keycap, overflow-label, popup-surface |  |
| `wrap-anywhere` | A | tooltip | wraps at the element width |
| `border-dashed` | B | drop-zone | dashed borders (the renderer has them; not mapped) |
| `border-y-[0.5px]` | B | banner | per-side borders (the renderer has them; not mapped) |
| `col-start-1` | B | image, popup-surface | grid (the renderer's layout has it; not mapped) |
| `col-start-2` | B | popup-surface | grid (the renderer's layout has it; not mapped) |
| `col-start-3` | B | popup-surface | grid (the renderer's layout has it; not mapped) |
| `col-start-4` | B | popup-surface | grid (the renderer's layout has it; not mapped) |
| `data-ending-style:duration-120` | B | dialog | enter and exit transitions exist in the renderer; the table has only fixed presets, not a scale of 0.98 or separate in and out timing |
| `data-ending-style:ease-in` | B | dialog | enter and exit transitions exist in the renderer; the table has only fixed presets, not a scale of 0.98 or separate in and out timing |
| `data-ending-style:opacity-0` | B | dialog | enter and exit transitions exist in the renderer; the table has only fixed presets, not a scale of 0.98 or separate in and out timing |
| `data-ending-style:scale-[0.98]` | B | dialog | enter and exit transitions exist in the renderer; the table has only fixed presets, not a scale of 0.98 or separate in and out timing |
| `popup-blur` | B | popup-surface | the reference's SVG backdrop filter: our `backdrop-material` utility maps to the renderer's backdrop blur and saturation |
| `ease-[cubic-bezier(0.34,1.4,0.64,1)]` | A | switch | played exactly over its duration (T147); colours take the duration without the overshoot |
| `grid` | B | image, popup-surface | grid (the renderer's layout has it; not mapped) |
| `grid-cols-[max-content_minmax(max-content,1fr)_max-content_max-content]` | B | popup-surface | grid (the renderer's layout has it; not mapped) |
| `grid-rows-[minmax(0,1fr)]` | B | popup-surface | grid (the renderer's layout has it; not mapped) |
| `left-1/2` | B | dialog | fractional insets (the renderer has them; not mapped) |
| `object-cover` | B | image | the image element (the renderer has images; not built) |
| `row-start-1` | B | image, popup-surface | grid (the renderer's layout has it; not mapped) |
| `starting:opacity-0` | B | dialog | enter and exit transitions exist in the renderer; the table has only fixed presets, not a scale of 0.98 or separate in and out timing |
| `starting:scale-[0.98]` | B | dialog | enter and exit transitions exist in the renderer; the table has only fixed presets, not a scale of 0.98 or separate in and out timing |
| `top-1/2` | B | dialog | fractional insets (the renderer has them; not mapped) |
| `-translate-x-1/2` | C | dialog | translation by a share of the element's own size; or centre with layout (D) |
| `-translate-y-1/2` | C | dialog | translation by a share of the element's own size; or centre with layout (D) |
| `@container` | C | card | container queries; or a size-reading hook that sets a variant (D) |
| `@xs:flex-row` | C | card | container queries; or a size-reading hook that sets a variant (D) |
| `@xs:gap-2` | C | card | container queries; or a size-reading hook that sets a variant (D) |
| `[--scroll-fade-y-size:--spacing(1)]` | C | popup-surface | a scroll edge fade: a mask, or a gradient overlay bound to the scroll offset, as a scroll-element property |
| `[corner-shape:superellipse(1.1)]` | C | button, switch | continuous (superellipse) corners |
| `window-no-drag` | C | dialog, popup-surface | window drag regions: a window-frame primitive in the core |
| `bottom-0` | C | drop-zone | right and bottom insets |
| `caret-accent` | C | text-area, text-input | caret colour of the text field |
| `caret-danger` | C | text-input | caret colour of the text field |
| `col-span-full` | C | popup-surface | shared column tracks across rows (subgrid); or the menu measures its columns (D) |
| `field-sizing-content` | C | text-area, text-input | a field that grows with its content, between line bounds: text field property |
| `focus-within:border-line-3` | C | text-area | treated as focus of the element itself; needs a focus-within state (a descendant has focus) |
| `grid-cols-subgrid` | C | popup-surface | shared column tracks across rows (subgrid); or the menu measures its columns (D) |
| `hover:text-danger` | C | icon-button | colour cannot change in a hover paint state (only fill, border colour, scale); needs colour in paint states, or a view run on hover |
| `hover:text-on-inverse` | C | button | colour cannot change in a hover paint state (only fill, border colour, scale); needs colour in paint states, or a view run on hover |
| `hover:text-primary` | C | button, icon-button | colour cannot change in a hover paint state (only fill, border colour, scale); needs colour in paint states, or a view run on hover |
| `hover:text-secondary` | C | icon-button, text-link | colour cannot change in a hover paint state (only fill, border colour, scale); needs colour in paint states, or a view run on hover |
| `hover:text-white` | C | icon-button | colour cannot change in a hover paint state (only fill, border colour, scale); needs colour in paint states, or a view run on hover |
| `inset-x-0` | C | drop-zone | the right inset is dropped silently; needs right and bottom insets |
| `mask-[linear-gradient(to_right,black_calc(100%-(--spacing(3))),transparent)]` | C | overflow-label | a fade at the end of truncated text: a mask, or a text-overflow fade property (built for one line: `truncate-fade`, T315) |
| `max-h-[90vh]` | C | image | window-relative units (vh, vw) |
| `max-w-[90vw]` | C | image | window-relative units (vh, vw) |
| `max-w-[calc(100vw-2rem)]` | C | dialog | silently wrong today: `100vw` is read as 100 px (68 px result); needs window-relative units |
| `max-w-full` | C | overflow-label | percentage min and max sizes |
| `overscroll-contain` | C | popup-surface | scroll-element properties: scroll bar visibility, bounce, chaining |
| `overscroll-none` | C | popup-surface | scroll-element properties: scroll bar visibility, bounce, chaining |
| `scroll-fade-y` | C | popup-surface | a scroll edge fade: a mask, or a gradient overlay bound to the scroll offset, as a scroll-element property |
| `scrollbar-none` | C | popup-surface | scroll-element properties: scroll bar visibility, bounce, chaining |
| `text-balance` | C | tooltip | balanced wrapping and shrink-wrapping to the longest line (the tooltip measures this itself in the reference); there since T1602 |
| `underline` | C | text-link | underline as a text decoration, with an offset |
| `underline-offset-2` | C | text-link | underline as a text decoration, with an offset |
| `[&_svg]:h-full` | D | empty-state | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[&_svg]:shrink-0` | D | button | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[&_svg]:size-3.5` | D | banner, button, icon-button, popup-surface | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[&_svg]:size-4` | D | card, icon-button | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[&_svg]:stroke-1` | D | empty-state | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[&_svg]:stroke-[1.75]` | D | icon-button | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[&_svg]:w-full` | D | empty-state | styles a child icon: the component passes icon size and stroke to its icon slot (a context or a prop) |
| `[--button-pill-radius:12px]` | D | button | a custom property set per size: compound variants (size and rounded) with our pill radius tokens |
| `[--button-pill-radius:14px]` | D | button | a custom property set per size: compound variants (size and rounded) with our pill radius tokens |
| `[--button-pill-radius:16px]` | D | button | a custom property set per size: compound variants (size and rounded) with our pill radius tokens |
| `after:[corner-shape:inherit]` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `after:absolute` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `after:border-2` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `after:border-line-1` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `after:inset-0` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `after:pointer-events-none` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `after:rounded-[inherit]` | D | image-preview | a pseudo-element: becomes an extra child that the component draws |
| `align-middle` | D | keycap | inline layout: a flex row centres it |
| `aria-expanded:bg-accent-active` | D | icon-button | the popup primitive's open state: a variant prop (`$isOpen`) or a new paint state |
| `aria-expanded:bg-fill-3` | D | button, icon-button | the popup primitive's open state: a variant prop (`$isOpen`) or a new paint state |
| `aria-expanded:bg-fill-4` | D | button, icon-button | the popup primitive's open state: a variant prop (`$isOpen`) or a new paint state |
| `aria-expanded:bg-inverse/70` | D | button | the popup primitive's open state: a variant prop (`$isOpen`) or a new paint state |
| `aria-expanded:text-on-inverse` | D | button | the popup primitive's open state: a variant prop (`$isOpen`) or a new paint state |
| `aria-expanded:text-primary` | D | button, icon-button | the popup primitive's open state: a variant prop (`$isOpen`) or a new paint state |
| `data-anchor-hidden:invisible` | D | tooltip | state owned by the core primitive (highlighted item, checked switch): a variant prop or a new paint state |
| `data-checked:bg-accent` | D | switch | state owned by the core primitive (highlighted item, checked switch): a variant prop or a new paint state |
| `data-checked:translate-x-3.5` | D | switch | state owned by the core primitive (highlighted item, checked switch): a variant prop or a new paint state |
| `data-disabled:opacity-disabled` | D | popup-surface, switch | state owned by the core primitive (highlighted item, checked switch): a variant prop or a new paint state |
| `data-highlighted:not-data-disabled:bg-fill-2` | D | popup-surface | state owned by the core primitive (highlighted item, checked switch): a variant prop or a new paint state |
| `disabled:pointer-events-none` | D | button-base | a disabled control takes no input in the core; nothing to style |
| `fixed` | D | dialog, popup-surface | positioned by the overlay layer, not by the element |
| `focus:text-solid` | D | text-input | inherited text tone set by a cascade: each text names `text-*-solid` or `text-*`, or the core gains an inherited text tone (C) |
| `max-h-(--available-height)` | D | popup-surface | values the popup-positioning primitive supplies (space left in the window, the trigger's width) |
| `min-w-(--anchor-width)` | D | popup-surface | values the popup-positioning primitive supplies (space left in the window, the trigger's width) |
| `optical-correction` | D | banner, popup-surface, tooltip | the reference's own utility: write `-translate-y-[0.5px]`, which maps |
| `overflow-y-auto` | D | popup-surface, text-area | the scroll element, not a class |
| `placeholder:text-tertiary` | D | text-area, text-input | a pseudo-element: becomes a placeholder colour property of the text field |
| `rounded-(--button-pill-radius)` | D | button | a custom property set per size: compound variants (size and rounded) with our pill radius tokens |
| `text-solid` | D | dialog, text-input, tooltip | inherited text tone set by a cascade: each text names `text-*-solid` or `text-*`, or the core gains an inherited text tone (C) |
| `text-translucent` | D | text-input | inherited text tone set by a cascade: each text names `text-*-solid` or `text-*`, or the core gains an inherited text tone (C) |
| `z-overlay` | D | popup-surface, tooltip | named layers: overlays go to the core's overlay layer; inside a layer, tree order |
| `z-raised` | D | drop-zone | named layers: overlays go to the core's overlay layer; inside a layer, tree order |
| `resize-none` | E | text-area | not needed: our multi-line field has no resize grip |
| `transition-color` | E | switch | not a Tailwind class (the reference's typo); has no effect there either |
