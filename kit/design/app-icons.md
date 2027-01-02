# App icons

Status: **the style is chosen, and the set of fourteen in [app-icons/](app-icons/) is the owner's starting point** (task T224; since 2026-12-18): "Full set is still a little generic, but works as a starting point. I'll tweak further later on." (2026-12-26). Files has its own (T869); the other apps take theirs as they come. The owner asked for "a set of high quality SVG icons for the core apps", "a more rich style than the minimalist icons", with "different color" per app "to make it easier to tell apart". Three directions were drawn; the owner chose the bold symbol with depth ("so far Option C is by far the best"), then, after a second round on its colors and its folder, the four icons recommended here ("Recommended set is a good start. Let's move on to the other apps.", 2026-12-20). These are the apps' own icons (the dock, the app grid, the launcher, the window switcher), not the line glyphs of the icon set (D68).

This document is the style, written so that anyone can draw the next icon in it. Every icon is our own drawing: no other system's or product's icon is copied, traced or closely imitated, none carries a trademark or a logo, and none holds text.

## The style in one paragraph

One heavy symbol, cut from a solid white material and seen from the front and a little from above, stands on a tile of the app's own color. The symbol shows its side below its face, casts a soft shadow on the tile, and has its holes cut through so that their inner walls show. The tile is a rounded square with our continuous corners, lit from above. Every app has one hue, and every tile is derived from its hue by the same rule, so that no tile is much darker or duller than its neighbors.

## The tile

- **Canvas:** 1024 by 1024, transparent outside the tile.
- **The shape:** a square 832 units wide at 96..928 on both axes, with the corners of our `corner-continuous` class (tokens.md, "Corners"): at a nominal radius of 208, each corner a quarter of the superellipse with exponent 2^1.5, spanning 260 units along each edge. 208 on 832 is the dock tile's ratio (12 on 48). Its path, four cubic segments a corner (within 0.16 units of the curve):

  ```
  M96 356C96 319.8 96.37 283.31 103.9 247.9C111.43 212.49 126.91 178.11 152.51 152.51C178.11 126.91 212.49 111.43 247.9 103.9C283.31 96.37 319.8 96 356 96L668 96C704.2 96 740.69 96.37 776.1 103.9C811.51 111.43 845.89 126.91 871.49 152.51C897.09 178.11 912.57 212.49 920.1 247.9C927.63 283.31 928 319.8 928 356L928 668C928 704.2 927.63 740.69 920.1 776.1C912.57 811.51 897.09 845.89 871.49 871.49C845.89 897.09 811.51 912.57 776.1 920.1C740.69 927.63 704.2 928 668 928L356 928C319.8 928 283.31 927.63 247.9 920.1C212.49 912.57 178.11 897.09 152.51 871.49C126.91 845.89 111.43 811.51 103.9 776.1C96.37 740.69 96 704.2 96 668L96 356Z
  ```

- **Every icon uses this tile and never breaks its outline**; only the tile's own shadow is drawn outside it.
- **The tile's shadow:** the tile in black at 30%, 10 units down, blurred by 12 (standard deviation).
- **The fill:** a vertical gradient from the tile's top to its bottom, with stops at 0, 0.42 and 1 (top, middle, bottom), whose colors come from the rule below.
- **On the fill, the same in every icon:** a soft radial glow of the hue's light tint behind the symbol (opacity 0.35, radius about 380, centered 60 units above the middle), a faint diagonal sheen (white at 10% in the top-left corner, fading to nothing by the center), and a thin rim of light along the top edge.

## The tile's color: the rule

Written in OKLCH (lightness L from 0 to 1, chroma C, hue H in degrees), because equal steps there look equal.

- **Lightness:** the bottom stop's lightness is set per hue, between 0.50 and 0.80, at about the lightness where that hue is most saturated (yellows high, blues low). The top stop is 0.19 lighter (0.15 for warm hues). The middle stop sits at 42% of the way.
- **Chroma:** 0.19 at the bottom, or less where the hue cannot reach it (cyans, sea greens); 0.85 of that at the top. A neutral tile stays at or under 0.015.
- **Hue:** for a cool hue the top turns 6 degrees back and the bottom 4 forward. For a warm hue (H under 110) the top turns toward yellow by up to 22 degrees, never past H 92, because a warm hue that is only lightened goes pale and pink. No tile turns more than 26 degrees in all. (The first browser tile turned 32 degrees, from mint to cyan, and read as "a weird color".)
- **Neutral tiles:** Settings is a deep silver (bottom at L 0.56). The first Settings tile ended at 0.47, the darkest and dullest of the set, and the owner found it "too dark".
  The next one, chosen on 2026-12-18, ended at 0.68, and faded into the dock: a contrast of 1.3 with the dock's light material at its worst wallpaper, where Files has 2.5. Today's has 2.0 in light and 3.8 in dark, and its gear 2.8 on the tile, where it had 1.9. The dock's material is in `kit/apps/prototypes/materials/wallpaper-tint.ts`.
  Its chroma is 0.018, a little over the limit above. A warm gray was tried and turned brown.
- **White tiles:** not every app needs a strong color ("I don't think every app should have a strong accent color in icon", the owner, 2026-12-23). Calendar, Photos, Notes and Music stand on white ("White tiles: Calendar, Photos, Notes, Music. Not cosmos.", the same day): the fill goes from white to about L 0.925, neutral, and the object on it carries the color.
  A white tile keeps its edge on a light desktop by its own shadow (black at 24%) and a line of black at 7%, 3 units wide, inside its outline; the rim of light is left out, since it does nothing on white. The symbol's shadow is a neutral grey.
- **The Browser's tile** is a night sky, the one tile that is a scene and not a hue: from a dusk blue to a deep indigo (bottom at L 0.30), behind a globe that goes from day to night.
- **The accent:** no tile takes the interface's accent. A tile is a fixed color and must not change when the user picks another accent.
- **Telling apps apart:** neighboring hues on the wheel are about 25 degrees apart; two apps whose hues are close must have symbols that differ at 16 px.

The tiles of the set, as drawn:

| App | Tile | Top | Middle | Bottom | The owner's word |
|---|---|---|---|---|---|
| Files | blue | `#529CFC` | `#377EF3` | `#2D54D3` | tile chosen; the symbol moved up since, in the set taken as a starting point |
| Settings | deep silver | `#A7AFB7` | `#8E96A0` | `#6E757F` | "Let's go with two steps deeper for now." |
| Mail | orange | `#FFB54F` | `#F87F21` | `#EE6A1A` | chosen |
| Browser | night sky | `#3860AC` | `#2C4195` | `#231E6C` | round 6: "Day and night"; without its white fringe: "improved version is much better" |
| Calendar | white | `#FFFFFF` | `#F4F7FB` | `#E3E6EC` | "Medium, as recommended"; its clips: "Let's go with the day's grey" |
| Notes | white | the same | | | "Firm, as recommended" |
| Music | white | the same | | | round 6: "Red" |
| Photos | white | the same | | | "Pale blue sky" |
| Messages | green | `#81E281` | `#4BCC67` | `#07A75D` | round 6: "Centered" |
| Videos | violet | `#B68EFE` | `#A66EE8` | `#8F45C0` | round 6: "Stack of clips" |
| Store | indigo | `#828FFE` | `#7171EC` | `#6047C8` | round 6: "Flat" |
| Passwords | sea green | `#6CD9AF` | `#31C29A` | `#0C9C83` | round 5: the key kept |
| Terminal | graphite | `#5C6168` | `#464B52` | `#2A2E36` | round 5: "good for now" |
| Agents | near black | `#3A3D44` | `#2B2E34` | `#181A21` | round 5: kept "for now" |

Hues worked out by the rule and free for the next apps:

| Hue | H | Bottom L | Top | Middle | Bottom |
|---|---|---|---|---|---|
| red | 25 | 0.58 | `#F88344` | `#EE6142` | `#D33A3C` |
| amber | 75 | 0.74 | `#FFD754` | `#FDB900` | `#E39A01` |
| yellow | 95 | 0.80 | `#FCDD62` | `#EBC72C` | `#DFBB02` |
| lime | 125 | 0.70 | `#CFE963` | `#ADD334` | `#7AB307` |
| cyan | 205 | 0.64 | `#60DDE2` | `#1EC4D0` | `#029EB0` |
| sky | 232 | 0.65 | `#7BD9FE` | `#29C1F9` | `#0A9AD7` |
| magenta | 332 | 0.56 | `#E187E4` | `#D066CA` | `#B43B9E` |
| pink | 355 | 0.60 | `#FF92C9` | `#F36AAC` | `#D3407E` |

## The symbol

- **Size and place:** about 600 by 600 units, centered on x 512, its visual center near y 500; its side and shadow fall below that.
- **Material:** the face is a vertical gradient from white to a very pale tint of the tile's hue (L 0.965). A 4-unit inner highlight runs along the face's upper edges and a soft inner shade (the hue's bottom color at 12%) along its lower edges.
- **Depth:** the side is the face's silhouette repeated 28 units lower, in a light tint of the hue (from L 0.88 at its top to 0.80 at its bottom; on a neutral tile, darker, so that it still shows). A hole or cut through the symbol shows that side as an inner wall along its top edge.
- **Raised parts** (an envelope's flap, a folder's front, a calendar's header) are a second, thinner slab on the face: a side 10 to 18 units tall, a soft shadow on the face below it, and a face one step tinted, so that it separates.
- **The cast shadow:** the whole symbol in a deep shade of the hue (L 0.22 below the tile's bottom), at 50%, 22 units down, blurred by 20.
- **Heaviness:** no part narrower than 56 units and no cut narrower than 44 units. No fine lines, no texture, no text, letters or digits.
- **One symbol per icon.** Generic and our own: a folder, a gear, an envelope, a globe.

## Precision: what the first four keep

The owner judged the twelve icons drawn after the first four "too childish and not precise enough" (2026-12-22). They were drawn in the same material, on the same tiles, with the same depth; what differed is the drawing. Rules 1 to 8 are what Files, Settings, Browser and Mail keep and the twelve broke, found by rendering all sixteen side by side at 256, 64, 32 and 16 and measuring each symbol. A new icon is checked against each of them before it is shown.

1. **One object, one outline.** Each of the four is one real object whose outline alone names it: a folder, a gear, an envelope, a globe.
   Loose pieces read as clip art: two bubbles (Messages), a big and a small star (Agents), a chevron beside a bar (Terminal), four separate signs (Calculator), rows of boxes and bars (Tasks).
2. **Detail by cut and by slab, never by ink.** Inside the outline, the four show detail only by holes cut through (the gear's center, the globe's gaps) and by raised slabs one step tinted (the envelope's flap, the folder's front).
   None draws colored marks on the white. The twelve did: the calendar's red dots, the photo's pink picture, the note's yellow lines, the clapperboard's violet stripes, the cube's violet faces, the cyan checks. Colored marks on white make a sticker.
   One exception, the owner's: a mark that would be printed on the real thing is drawn flat, as print (the asterisk on the Store's bag, "like if it was printed on the bag", 2026-12-23). It is one path in the tile's color, with no side, shadow or highlight.
3. **Sized on keylines, by mass.** The four fill the same keylines: a round symbol 560 across (the globe, the gear), a landscape one 600 by 420 (the envelope), a near-square one about 550 by 500 (the folder); a portrait one is 440 by 580. Face and side together never pass 600 in either direction.
   Measured face and side: the four 548 to 596 wide and 416 to 556 tall; Messages was 612 wide, Software 624 tall, Calendar 604 tall. A shape that fills its box (a square, a lock's body) is drawn smaller than one that does not (a ring).
4. **One weight.** Bars are about 48 to 64 units wide (the globe's ring and meridians are 46 to 49), cuts 44 to 56.
   Terminal's strokes were 72 units with round ends, a third heavier than the globe's, across a chevron 452 tall that with its bar spanned the whole keyline: white on its dark tile, it read as "too big".
5. **Big corners outside, tight corners inside, geometric curves.** An outline's corners are about a tenth of the body (56 on the envelope's 600); the inner corners of cuts are 6 to 12 (the globe's slots have 6). Curves are circles, arcs and ellipses; straight edges are straight.
   Puffy shapes read as toys: the music note's heads larger than a real note's on heavy stems, the star's concave sides, bubbles drawn as blobs.
   One exception, the owner's: a stroke drawn as a stroke (the terminal's prompt) keeps round ends and a rounded point ("I prefered the rounded shapes of current", 2026-12-23), at the weight of rule 4.
6. **Seen from the front, at a real object's proportions.** The four are drawn flat, with only the fixed 28-unit side for depth, at their object's own proportions (an envelope's 10 to 7).
   Perspective (the cube seen from a corner), a tilted part (the clapperboard's open arm) and cartoon proportions break the set's single point of view.
7. **A current, literal object.** A folder, a gear, an envelope and a globe are what people already use for these things.
   A clapperboard is a film-set prop that few people handle, a cube does not say "store", and a sparkle is the generic decoration of anything automatic; none of them names its app.
8. **At most three levels of detail.** The folder has a back and a front; the envelope a body and a flap; the gear its teeth and its hole; the globe its ring, meridians and parallels.
   The first calendar had two rings, a header and nine dots in two colors: at 32 it was noise.

9. **No two translucent layers combine.** Every translucent layer (an opacity, a translucent gradient, a blur) is one effect drawn once: the cast shadow of the whole symbol is one element, the shade and the highlight of a surface are one element each, and nothing translucent is drawn twice over the same pixels.
   Round 4 broke it without meaning to: its highlight was drawn as "the whole tile minus the symbol" by winding, so wherever two shapes of one symbol overlapped (a note's stems on its heads, a key's shaft on its ring, a screen's stand) the overlap filled white. The owner saw it as shapes that "overlap and combine in a way that looks glitchy".
   Built this way instead: a highlight is the shape itself, white, under a luminance mask that removes the shape moved 4 units down, so overlaps inside one shape change nothing; a hole is one closed outline, and two holes never overlap; a symbol's pieces overlap only inside one path under the nonzero rule. Where two colors must meet, the second is an opaque color computed from the blend, not a second translucent layer.
   The check is [app-icons/check.py](app-icons/check.py): it renders each translucent layer's visible effect (the pixels that change when that layer is taken out), and reports two layers of one role whose effects meet. The sixteen masters of round 3, the first four among them, had none; thirteen of round 4's candidates had one each, all of them that highlight.

10. **Centered by measure.** An icon is not called centered until it has been measured on its drawn silhouette (the face and its side), from the tile's center: the middle of its bounding box, and the center of its mass with holes counted as filled.
    A symbol heavier on one side (a key, a note, a robot's antenna) cannot have both at zero. It is placed so that the point halfway between the two is within 12 units of the center, and its box within 20, on both axes.
    A hole in a face (a play triangle) has its centroid on the face's center; it is not moved for the wall that shows inside it.
    The check is the same script. It was written after round 5, where a leftover number put the message bubble 22 units to the right and the owner saw it before anyone had measured it; it also found the first four's folder 14 units low.
11. **Icons that hold the same kind of thing are drawn as a pair.** Calendar and Notes are both a page with a bar on top and details on it. Their bar and details share one tint of the tile's hue, at the same contrast against the paper, raised by the same amount ("We need this and calendar to be somewhat aligned in terms of style", the owner, 2026-12-23).
    The contrast is read from the drawn pixels at 64 and 32, straight down through the details, the same way for both, and only inside the details: a sample that runs past the end of a short line into bare paper reads too low (round 5 reported 3.0 for lines that were at 6.6).
12. **Looked up before it is recommended.** Before an icon is recommended, its shape is looked up against public marks: those of the same kind of app first, then developer tools and well-known brands. The review names the nearest one found and what differs, and says which marks could not be seen.
    The rule comes from round 6: a planet and its moon on an open orbit was recommended for the browser, and was almost shape for shape the logo of a known app framework. A look is not a trademark search, and is not called one.
13. **No two colors on one edge.** A shape is never laid over another of a different color with the same outline: at an edge pixel both are half there, and the lower one shows through as a fringe, all the way round, the more the smaller the icon.
    The browser's globe was a white ball with a night-blue ball exactly on it, and its highlight was white. At 32 to 64 px its edge pixels were up to 74 steps of 255 lighter than both the tile and the globe beside them; the owner saw "a little white fringe outline visible around the sphere" in the dock (2026-12-24).
    So the lowest shape has the color of what is seen at its edge, and a highlight on a dark shape is a lighter tint of that shape's color, not white. To check: the icon drawn at 56 beside its large drawing averaged down to 56; they look the same.

To check a new icon: render it at 64, 32 and 16 between Files and Mail, on light and dark. If it is the one that catches the eye, by weight, by size or by color inside the white, it breaks one of these.

## Where an icon is shown

One control of the library, `AppIcon`, draws an app's icon in every place (T2330; the owner, 2026-12-28: "Let's make sure we have a single control shared by dock/store/etc to show app icons so they have the same look everywhere."). A place says which app and how large, and nothing else. `size` is the side of the icon's box; our tile is 832 of 1024 of it.

- **Every icon has our tile's shape and our one shadow**, whoever made the app (T2392; the owner's direction of 2026-12-28 is that no icon is see-through or uncut, and the formal question is still open). The rule is in one place, `decodeAppIcon`, and is told from the picture once:
  - **A full square**, opaque into all four corners, is scaled into the tile (the owner, of the store, T508: "Make sure the app icons use curvature continuity, like our dock icons.").
  - **A picture opaque over our whole tile** is cut to it: ours, the store's catalog's (a tile from 72 to 952 with a radius of 140, its symbol within 96 to 928), and another maker's tile with smaller corners, which loses them. A disc that reaches the edges of its box is opaque over our tile too, and is cut to it. What it drew outside the tile, its own shadow too, goes.
  - **Any other picture** (round, a bare drawing, a small tile, a wide one, a full square with a hole in it) is shown whole at 80% of the tile's side, on a plain tile: #ebecef in light, #3a3b40 in dark, where it has a `line-2` hairline inside its edge (T3124).
- **An app with no icon** has the same plain tile with the sign of a window.
- **An app that does not answer** has its tile darkened, with a spinner that stands still after 10 s. Other marks (a badge, a dot, the dock's running mark) are the place's.
- **A table's row** draws its app's icon as every other place does (a column's `app`, T2337): the same tile, shadow and plate, at the row's 16 pt, where the tile is 13 pt. In a disabled row, and in an absent one (an app that was removed and whose data was kept), tile, shadow and plate fade to half together, selected or not. A table's rows are a template and hold no control that reads, so the table reads the pictures itself and draws them with the same part `AppIcon` does.
- **`useAppIcons` gives pictures alone**, with no tile under them, no shadow and no plate: it is for a place that draws a picture itself, such as a list's 16 pt rows. A place that can hold a control uses `AppIcon`, and a table uses its `app`.
- **A small place** is decoded at its own size up to 20 pt; above that places share pictures of 48 and 96 pt.
- **The first frame** (T2462). An icon that the program keeps, at any size, is in the first frame of what shows it. A program that has just started keeps none: each comes from the base's confined decoder, two at a time, so what is shown right away (the dock at sign-in, a new window's rows) has the plate first and the icons as they come. A place that knows what it will show has them read ahead (`readAppIconsAhead`), as the launcher and the app switcher do. A canvas entry draws pixels it has, never a file with `Image`, which is decoded beside the frames ([images.md](../docs/images.md)).

## Sizes and what changes when small

The icons are drawn once, at 1024, and shown at 256, 128, 64 and 56 (the dock), 48, 32 and 16.

- **At 64 and up** every detail is meant to be seen.
- **At 32** the face, the side and the shadow still read as depth; inner highlights and shades are only finish and may vanish. This is what the minimum widths above are for: 56 units are 1.75 px at 32.
- **At 16** only the silhouette and the tile's color carry the icon: the symbol's outline alone must say what it is, and two icons may not be told apart by detail. Cuts narrower than 64 units close up and must not matter. The folder was redrawn for this: of three folders, only the one whose outline carries the tab and the shoulder read as a folder at 16.
- **Neighbors must differ in outline, not only in hue.** Two cases from the first set: a to-do symbol drawn as a check in a ring read at 16 as the browser's globe (both a white ring on a blue-green tile), and a package seen from the front read as the folder (both a white rectangle on a blue tile). The to-do list became rows of boxes and bars, and the package a cube seen from a corner, whose outline is a hexagon.
- **No separate small drawings for now.** If an icon fails at 16 or 32, the first fix is to its master; a hand-tuned small master (`name.16.svg`) is the last resort, not a habit.
- Every icon is judged with its neighbors, at 64, 32 and 16, on light and dark grounds and in a dock: the family either holds there or it does not.

## The files

- **One SVG an app**, [app-icons/](app-icons/)`<app id>.svg`, 1024 square: the drawing an app has as its `icon` (`kit.icon` in its `package.json`). `kit-react package` puts it in the app's Flatpak, and `kit-react service-files` in the image, as the scalable icon; no other size is kept in the repository.
- **An icon is changed here, then copied over the app's own.** The app's file has to be in its own folder (`apps/files/icon.svg`), so there are two; a test of the commands (`kit/packages/cli/test/service-files.test.mjs`) fails while they differ, and says which file to copy.
- **The ids** follow D227. `com.rougeos.Files` exists. The other thirteen (Settings, Browser, Mail, Calendar, Messages, Photos, Notes, Music, Videos, Passwords, Store, Terminal, Agents) are the names these files propose; each app's own `package.json` settles its id, and the file is renamed with it.
- **The check:** `RESVG=<resvg 0.50> python3 app-icons/check.py` judges what a program can: the allowed features, the four sizes at scales 1 and 2, rule 9 and rule 10. It is run on a new or changed icon before anyone looks at it, and it does not replace looking.

## What our renderer draws

- The framework's `Image` element draws an app icon from its file, at the size it is shown ([../docs/images.md](../docs/images.md)). Behind it the renderer reads SVG with a reader of its own since its foundations were rewritten; it was resvg 0.50 when the style was first written.
- Measured on 2026-12-23: the fourteen files drawn by `Image`, off screen on macOS, at 16, 32, 64 and 128 at scales 1 and 2, on light and dark. All fourteen draw, with every shape, mask and highlight where resvg 0.50 puts it.
  The mean difference of a pixel from resvg is 0.6 to 1.0 steps of 255 at 128 px and up, and 1.6 to 2.9 at 64 px and below, where up to 2.9% of an icon's pixels differ by more than 24 steps.
- **Small shadows are harder in our renderer.** Its blur is three passes of a box whose width is the deviation times 1.88, rounded, so a deviation under 0.8 pixels blurs nothing. No shadow of an icon is blurred at 32 px and below, and at 64 px only the symbol's cast shadow is, a little.
  It shows as a thin darker line under a symbol at 32 (Mail, Videos, Photos). The cure is in the renderer (a true Gaussian for small deviations, as resvg does), not in the icons.
- Not measured: the same on Linux, and the icons in the dock and the launcher themselves.

## Allowed SVG features

Measured on 2026-12-18, with the renderer of that day: eleven test drawings, each exercising one feature, drawn at 256 px by resvg 0.50 and by headless Chromium agree within 0.3 to 0.6% RMS (a difference of antialiasing, not of drawing).

- **Elements:** `svg`, `defs`, `g`, `path`, `rect`, `circle`, `ellipse`, `linearGradient`, `radialGradient` (with a focal point and a transform), `stop`, `clipPath`, `mask` (luminance, plain shapes), `filter`.
- **Filter primitives:** `feGaussianBlur`, `feOffset`, `feFlood`, `feComposite`, `feMerge`, for shadows and frost only. Every filter has `filterUnits="userSpaceOnUse"` and an explicit region that contains the whole result. At most four an icon.
- **Attributes:** fills, strokes with an explicit width, `opacity`, `fill-opacity`, `stop-opacity`, transforms; gradients always in `userSpaceOnUse`.
- **Not allowed:** `text`, `image`, `use`, `symbol`, `pattern`, `marker`, `foreignObject`, CSS (`style`, `class`), `currentColor`, blend modes, `objectBoundingBox` gradients, the `fr` attribute, dashes, animation, and any filter primitive not listed. `feColorMatrix` was tried and dropped: macOS's own SVG drawing (CoreSVG, used by `sips`) ignores every filter, and nothing in the set needs it.

## How the icons are drawn

By an outside drawing agent from self-contained briefs (this style, the tile's colors, the feature list, the symbol), in a scratch folder that names nothing of ours, with the finished icons as examples. Each result is judged as pictures rendered by resvg 0.50 and corrected with coordinates, radii and colors. Elements carry ids by role (`NAME-base`, `NAME-glow`, `NAME-side`, `NAME-face`, `NAME-shadow`, and `NAME-PART-side`, `NAME-PART-face` for raised parts), so that a tile can be moved to another hue by a script without redrawing its symbol; the colors of the side, the face's tint and the shadows follow the tile's hue and chroma by the fixed lightness steps above.

## History

- **2026-12-18, three directions** for Files, Settings, Mail and Browser, four rounds each: (a) a glossy dimensional object on a pale tinted tile, (b) paper and glass, flat layers with frosted sheets, (c) the bold symbol with depth. The owner chose (c).
- **2026-12-18, round 2 of (c):** four greys for Settings (the mid grey chosen), five colors for the browser shown as rows of the four together (sky chosen, with Files one step deeper toward indigo so that the two blues stay apart), three folders (the soft silhouette after the interface's folder glyph chosen), and this palette.
- **2026-12-20:** the twelve other apps of the first set drawn in the style, in two rounds (the second redrew the to-do and package symbols, which collided with the browser and the folder at 16, the clapperboard's bar and the calendar's grid), and judged together at 64, 32 and 16 and in a dock. The palette stays proposed; Terminal's dark tile, Calculator's amber beside Notes' yellow, and the four blue-green hues are shown with alternatives.
- **2026-12-22:** the owner kept the first four and found the twelve "too childish and not precise enough", with a remark on each; Tasks and Calculator left the set for now ("we don't need them for now"). The rules under "Precision" were written from that comparison, and the ten others redrawn against them, two or three candidates each, in a fourth review round.
- **2026-12-23:** the owner's answer to round 4 asked for a review of every icon for overlaps; rule 9 was written from it, with its check, and the faulty highlight was rebuilt with a mask. Terminal keeps rounded strokes, by the owner's choice (rule 5).
- **2026-12-23, round 5 answered:** Photos (a white tile, a solid sun), Music (a red note on white, for now), Passwords (the key), Terminal (rounded, "good for now") and Agents (a robot's head with one visor slot, "for now") were kept; Messages was found off center. Rules 10 and 11, the white tiles and the exception to rule 2 were written from that answer. Round 6 redraws Calendar and Notes as a pair, Messages, Videos, the Store's asterisk and the Browser, and suggests which others could be white.
- **2026-12-23, round 6 reviewed before it was shown:** the browser's recommended symbol was found to be close to another product's logo and was redrawn, with ringed planets left out for the same reason. Rule 12 was written from it.
- **2026-12-23, round 6 answered:** the owner chose Calendar's medium grey, the firm Notes, the centered Messages, the red Music, the stack of clips for Videos, the flat asterisk for the Store, the globe from day to night for the Browser, and which four tiles are white. Of Photos: "we need a bit more contrast between background and sky. Maybe blue sky? Or we need a stronger shadow. Let's see options."
- **2026-12-23, round 7 asked:** four treatments of Photos (a blue sky recommended), and whether the whole set goes in. The fourteen files were prepared under the app ids while that waits.
- **2026-12-24, round 7 answered in part:** Photos has the pale blue sky; Calendar stays medium and Notes firm. Two remarks: the Calendar's white clips "are not every visible at smaller size. Could we add a little outline? Or make them slightly darker?", and the white fringe around the browser's globe. Round 8 makes the clips the gray of the days, and rebuilds the globe without the white under it (rule 13).
- **2026-12-26, round 8 answered:** "Calendar: Let's go with the day's grey." "Cosmos: improved version is much better." (the browser's globe) "Full set is still a little generic, but works as a starting point. I'll tweak further later on." The files are as they were shown; what changes next starts from a remark of the owner's.
- **2026-12-28, Settings alone:** in the dock, the owner found that the "Settings icon is the only one that lacks contrast a little". A first round of five new drawings was turned down: "I didn't ask for a radical new design. Keep what we have today, just tweak the background and give me options."
  The second kept the gear as it was, on five tiles: today's silver with a darker edge, one step deeper, two steps deeper, a blue-gray and a slate blue. The owner: "Let's go with two steps deeper for now." Only the tile and its glow changed.
