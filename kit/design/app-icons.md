# App icons: construction and three directions

Status: **a draft** (task T224; written 2026-12-18). The owner chose direction (c), the bold symbol with depth (2026-12-18: "so far Option C is by far the best. But I'm not the biggest fan of the colors. Settings grey is too dark, browser is a weird color. Also, the folder icon looks off."); a second round changes only those three things and proposes the palette below. The rest is not decided. The owner asked for "a set of high quality SVG icons for the core apps", "a more rich style than the minimalist icons", with "different color" per app "to make it easier to tell apart". These are the apps' own icons (the dock, the app grid, the launcher, the window switcher), not the line glyphs of the icon set (D68). Three directions are drawn for four apps (Files, Settings, Mail, Browser) and shown on a private review page; the owner picks one, and the rules for the chosen one replace this draft.

Every icon is our own drawing. No other system's or product's icon is copied, traced or closely imitated, and none carries a trademark or a logo; the browser's icon is a generic globe.

## What our renderer can draw

- **Today:** the renderer (our fork of Rune, built with its default features) rasterizes color SVG with resvg 0.50, both as images and as color icons (gradients, clips, masks, opacity, filters). The framework does not expose it yet: its `icon` element takes one path and tints it with one color (`crates/backend-rune/src/icons.rs`), and there is no image or vector element in the protocol (`crates/core/src/protocol.rs`). So an app icon cannot be drawn by an app today.
- **Until it can:** the icons ship as SVG masters, and the build rasterizes them with resvg at the version the renderer uses (0.50), so a picture made at build time and one the renderer draws later are the same.
- **What is missing**, for the framework's coordinator: an element that draws a color SVG (or a picture) at a size, and the rule that its source is a file shipped with the app.

## Allowed SVG features

Measured on 2026-12-18: eleven test drawings, each exercising one feature, drawn at 256 px by resvg 0.50 and by headless Chromium agree within 0.3 to 0.6% RMS (a difference of antialiasing, not of drawing).

- **Elements:** `svg`, `defs`, `g`, `path`, `rect`, `circle`, `ellipse`, `linearGradient`, `radialGradient` (with a focal point and a transform), `stop`, `clipPath`, `mask` (luminance, plain shapes), `filter`.
- **Filter primitives:** `feGaussianBlur`, `feOffset`, `feFlood`, `feComposite`, `feMerge`, for shadows and frost only. Every filter has `filterUnits="userSpaceOnUse"` and an explicit region that contains the whole result. At most four an icon.
- **Attributes:** fills, strokes with an explicit width, `opacity`, `fill-opacity`, `stop-opacity`, transforms; gradients always in `userSpaceOnUse`.
- **Not allowed:** `text`, `image`, `use`, `symbol`, `pattern`, `marker`, `foreignObject`, CSS (`style`, `class`), `currentColor`, blend modes, `objectBoundingBox` gradients, the `fr` attribute, dashes, animation, and any filter primitive not listed. `feColorMatrix` was tried and dropped: macOS's own SVG drawing (CoreSVG, used by `sips`) ignores every filter, and nothing in the set needs it.

## The construction (shared by all three directions)

- **Canvas:** 1024 by 1024, transparent outside the base.
- **The base:** a square 832 units wide at 96..928 on both axes, with the corners of our `corner-continuous` class (tokens.md, "Corners"): at a nominal radius of 208, each corner a quarter of the superellipse with exponent 2^1.5, spanning 260 units along each edge. 208 on 832 is the dock tile's ratio (12 on 48). Its path, fitted with four cubic segments a corner (within 0.16 units of the curve):

  ```
  M96 356C96 319.8 96.37 283.31 103.9 247.9C111.43 212.49 126.91 178.11 152.51 152.51C178.11 126.91 212.49 111.43 247.9 103.9C283.31 96.37 319.8 96 356 96L668 96C704.2 96 740.69 96.37 776.1 103.9C811.51 111.43 845.89 126.91 871.49 152.51C897.09 178.11 912.57 212.49 920.1 247.9C927.63 283.31 928 319.8 928 356L928 668C928 704.2 927.63 740.69 920.1 776.1C912.57 811.51 897.09 845.89 871.49 871.49C845.89 897.09 811.51 912.57 776.1 920.1C740.69 927.63 704.2 928 668 928L356 928C319.8 928 283.31 927.63 247.9 920.1C212.49 912.57 178.11 897.09 152.51 871.49C126.91 845.89 111.43 811.51 103.9 776.1C96.37 740.69 96 704.2 96 668L96 356Z
  ```

- **Every icon uses the base and never breaks its outline**, so that the set reads as one family in a dock and at 16 px; only the base's own shadow is drawn outside it.
- **The base's shadow:** the base in black at 30%, 10 units down, blurred by 12.
- **Light:** one light, from above and a little in front; shadows fall straight down.
- **The subject** fits about 600 by 600 units at the center. No line or gap that carries meaning is thinner than 40 units (more than a pixel at 32 px); details that are only finish may fade at small sizes but must not clot.
- **One hue per app:** the base or the subject takes it; the hue's top and bottom stops are a top-to-bottom gradient.

| App | Hue | Top | Bottom |
|---|---|---|---|
| Files | blue | `#5AAEFF` | `#1E62DE` |
| Settings | graphite | `#A3A9B2` | `#555B66` |
| Mail | orange | `#FFB54F` | `#EE6A1A` |
| Browser | teal | `#3EE0C6` | `#0C93A6` |

The palette is ours, beside the interface's tokens: the interface keeps its single warm accent, and the app icons are where several hues live. The other apps' hues are chosen with the full set.

## The palette, as a rule (proposed in round 2)

The owner found the first colors uneven: the Settings grey too dark and the browser's teal "a weird color". Measured in OKLCH, the grey's tile ended at a lightness of 0.47 with almost no chroma, the darkest and dullest of the four, and the teal turned 32 degrees of hue from top to bottom, from a mint green to a cyan, which none of the others did. So every tile is now derived by one rule, written in OKLCH (lightness L from 0 to 1, chroma C, hue H in degrees), so that no tile is much darker or duller than its neighbours:

- **The gradient:** vertical, from the top of the tile to its bottom, with stops at 0, 0.42 and 1 (top, middle, bottom). The tile also has the same glow, sheen and rim in every icon.
- **Lightness:** the bottom stop's lightness is set per hue, between 0.50 and 0.80, at about the lightness where that hue is most saturated (yellows high, blues low); the top is 0.19 lighter (0.15 for warm hues).
- **Chroma:** 0.19 at the bottom (less where the hue cannot reach it: cyans and greens), 0.85 of that at the top. Neutral tiles stay at or under 0.015.
- **Hue:** for cool hues the top turns 6 degrees back and the bottom 4 degrees forward; for warm hues (under 110) the top turns toward yellow, up to 22 degrees and never past 92, because a warm hue that is only lightened goes pale and pink. No tile turns more than 26 degrees in all.
- **Neutrals:** Settings is a light silver (bottom at 0.68), not a dark grey. Terminal is the one dark tile (bottom at 0.30), on purpose and for the owner to judge.
- **The symbol's colors follow the tile:** its side, the tint of its face, the cast shadow and the inner shade are derived from the tile's hue and chroma by fixed lightness steps (`build/app-icons/tools/recolor.py` holds them while this is a draft), so a tile can be recolored without redrawing.
- **The accent:** no tile takes the interface's accent. A tile is a fixed color and must not change when the user picks another accent; Calculator's amber and Notes' yellow happen to sit near the default amber, which is acceptable.

Proposed hues for the first set (stops as computed by the rule; neighbours on the wheel are about 25 degrees apart, and apps whose hues are close have very different symbols):

| App | Hue | H | Top | Middle | Bottom |
|---|---|---|---|---|---|
| Calendar | red | 25 | `#F88344` | `#EE6142` | `#D33A3C` |
| Mail | orange | 48 | `#FEB75E` | `#FE953C` | `#EF6C05` |
| Calculator | amber | 75 | `#FFD754` | `#FDB900` | `#E39A01` |
| Notes | yellow | 95 | `#FCDD62` | `#EBC72C` | `#DFBB02` |
| Agents | lime | 125 | `#CFE963` | `#ADD334` | `#7AB307` |
| Messages | green | 150 | `#81E281` | `#4BCC67` | `#07A75D` |
| Passwords | sea green | 172 | `#6CD9AF` | `#31C29A` | `#0C9C83` |
| Tasks | cyan | 205 | `#60DDE2` | `#1EC4D0` | `#029EB0` |
| Browser | sky | 232 | `#7BD9FE` | `#29C1F9` | `#0A9AD7` |
| Files | blue | 262 | `#509CFE` | `#357EF3` | `#2D54D3` |
| Software | indigo | 282 | `#828FFE` | `#7171EC` | `#6047C8` |
| Videos | violet | 305 | `#B68EFE` | `#A66EE8` | `#8F45C0` |
| Music | magenta | 332 | `#E187E4` | `#D066CA` | `#B43B9E` |
| Photos | pink | 355 | `#FF92C9` | `#F36AAC` | `#D3407E` |
| Settings | silver | 255 | `#CED5DC` | `#B5BBC3` | `#9399A1` |
| Terminal | graphite | 260 | `#5C6168` | `#464B52` | `#2A2E36` |

Mail keeps the drawing that the owner saw; its stops differ from the rule's by less than 0.01 in lightness.

## Round 2 choices (2026-12-18)

- **Settings:** four greys from the present one to a light silver: S2, a mid grey, recommended. A white gear loses contrast on a light silver tile (S3, a very light gear with a darker side, washes out at 32 px), and a graphite gear (S4) breaks the family's white symbol.
- **Browser:** teal, sky, indigo, violet and green, judged as rows of the four icons together at 56 and 32. Sky recommended, with Files made one step deeper and more indigo (bottom stop from L 0.53 to 0.50, H 261 to 266) so that the two blues stay apart; green separates most, but would take Messages' hue.
- **The folder:** three constructions, drawn by the outside agent: a classic closed folder, a slightly open one with the front leaning forward over a dark inside, and one soft silhouette after the interface's own folder glyph with its front as a raised panel. The soft silhouette recommended: it is the only one whose shape alone reads as a folder at 16 px.

## The three directions

- **(a) Dimensional object.** One polished object per app (a folder with papers, a gear, an envelope, a globe), in the app's hue with soft gradients for its volume, a thin specular highlight on its top edge and a contact shadow, on a base tinted lightly with the same hue.
- **(b) Paper and glass.** Flat layers stacked with soft shadows on a richly colored base; one layer of each icon is frosted glass, through which the layers beneath show blurred.
- **(c) Bold symbol with depth.** One heavy symbol, cut from a solid white material with a visible side and a cast shadow, on a deep base of the app's hue with a soft glow.

## How they were made

Drawn by an outside drawing agent from self-contained briefs (this construction, the palette, the feature list, one direction), in a scratch folder that names nothing of ours. Each result was judged as pictures rendered by resvg 0.50 at 256, 128, 64, 48, 32 and 16 px on light and dark grounds, and corrected with coordinates, radii and colors. The candidate SVGs and the review page stay in the gitignored `build/app-icons/` until the owner has chosen.

Four rounds, 2026-12-18:

- **Round 1.** (a) close to the bar, but its globe's bands read as a ball's seams and its pale tile vanished on light grounds. (b) the glass read as a grey sheet. (c) flat white pictograms: the minimalist look the owner asked to leave.
- **Round 2.** (a) a stronger tile, larger objects, an elliptical contact shadow, a real globe. (b) frost made from a blurred copy of what lies beneath, clipped to the sheet: it reads as glass, but white blurred over white made mud. (c) each symbol became a slab with a visible side, a cast shadow and inner walls in its cuts.
- **Round 3.** (a) the globe's bands clipped to the sphere. (b) the glass tinted with the app's hue. (c) the envelope's flap became a raised slab of its own.
- **Round 4.** (a) the folder's papers raised so that they read. (b) the browser redrawn as a globe with a glass lens (it had read as a dome on a plinth). (c) the flap given its own tone, so the envelope is not a blank card at 32 and 16.
- **Repaired by hand** after the drawing agent missed it twice: in (b), the letter removed from the blurred copy behind the envelope's glass pocket (it bloomed into a white glow), and a light rim on the globe so that its edge reads against the tile.

What it showed at 16 px: (c) holds best, (a) holds with small subjects, and (b)'s glass is lost (its browser becomes a dark disc).
