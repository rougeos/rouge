# Windows tinted by the wallpaper (T612)

**State: built** (T612, T816, D238). How it works now is in [protocol.md](../protocol.md), "The
window's material".

An exploration for a design round with the owner. What the round settled is on `main` since
2026-12-23: the tint (T816, T815, D238) and the window's double line (T622). This note is the round's
record.

**What was settled.** The owner, 2026-12-23, in the round: "Ok for: Whole picture. Strong. Chrome.
Material."

- The tint is the whole picture's mean colour, at the strongest step (30% of its hue and chroma, the
  surface's lightness kept), on the window's chrome only, with the material.
- These are the entry's first state. The other options stay in its panel.

**What was tried next.** The owner, in the same message: "in dark mode there's what looks like a double
border, light and dark. I like that effect. Can we try having the same effect in light mode?" That
is section 6.

The owner, 2026-12-22: "have an agent explore the same "tint windows with wallpaper" option that
macOS has. That would help make our window background material look less grey all the time".

What is here:

- what macOS's option does, from public sources only, and what could not be established;
- the candidates built in the canvas (TSX only, canvas-only code; no library component changed);
- how text reads on each, as numbers;
- what each candidate would ask of the compositor and the framework, and what the chosen one asked
  (section 7).

The entries are in the canvas's Lab/Materials group: "Wallpaper tint: choose" and "Wallpaper tint: the
tones" (`apps/prototypes/materials/wallpaperTint.canvas.tsx`).

## 1. What macOS does

Clean room: Apple's own words and what third parties wrote from outside. No code, table or asset
of theirs. Each point says where it comes from.

**Where the colour comes from.** Apple, WWDC 2018, "Introducing Dark Mode" (session 210, its
published transcript):

- "we take a sample of the desktop portion that is behind the window", "derive a average color for
  that area", and "blend that average color with a gray, which then becomes the window background
  color".
- So it is the part under the window, not the whole picture.
- One colour for the whole window. A third-party developer's article from 2018 (mackuba.eu, "Dark
  Side of the Mac", part 1) describes it the same way: "the average color of the desktop area behind
  the window", applied "uniformly across the whole window".

**When it changes.** The same session: "This background color is dynamic, so as the user moves the
window around the screen, the color will update itself so that the window always stays in sync with
the wallpaper portion that was behind it." The third-party article: the colour "can literally
change as you move the window around the screen".

**Which surfaces take it.** The same session:

- the window background, the under-page background and the content background: "all of these are
  now dark in the dark appearance but also have that wallpaper tinting effect";
- controls only through their own translucency: "the controls also get a little bit of that going
  through them also due to the control's opacity".

Press reports from 2020 (MacRumors, on the macOS 11 beta) say it "only applies to windows, and not
other elements of the interface like side bars". A 2018 test reported by a third party says the
same of the file manager's sidebar. A sidebar there is a translucent material of its own, so it
shows the wallpaper through its blur anyway.

**Light and dark.**

- Apple's 2018 session presents it as part of the dark appearance.
- The 2020 press reports say turning it off "does not change the way that windows look in Light
  Mode".
- Apple's Mac User Guide (Appearance settings) describes the setting as "Allow colors from the
  desktop picture to subtly tint certain window areas, such as toolbars or status bars" (macOS 11),
  and today as "Tint window background with wallpaper color". It does not say which appearance.

**How strong.** Apple says "subtly". The third-party article says "very slightly". There is no
published number.

**How to turn it off.**

- From 2018 the only way was the graphite accent colour, which also took the accent's colour away:
  "we offer the Graphite Mode so that they can disable the color tinting altogether".
- macOS 11 added its own switch, on by default.

**How an app gets it.** "For the most part, it comes completely automatically by using system
views". An app that sets the system's background colours gets it. Reading those colours' values
gives no tint: "if you were to read the RGB values of these colors, they would not include the
desktop tint". The third-party article adds that an app drawing with those colours itself loses it.
So the tint is applied where the system draws the background, not stored in the colour.

**With the materials.** Apple's reason is the gap between a translucent sidebar, which shows the
wallpaper, and the opaque part of the window beside it, which would not. The session says neutral
greys "have a tendency to have a color temperature" that can clash with the desktop picture, a
clash "magnified" next to a translucent sidebar. Tinting the opaque part closes that gap.

### What could not be established

- How much of the sample goes into the grey: no weight, curve or limit is published.
- In which colour space the average and the blend are taken.
- How often it is sampled while a window moves, and whether a fast drag lags.
- Whether "the desktop portion" means only the wallpaper, or also windows and icons behind.
- What happens with several displays, a window across two of them, or a wallpaper that changes over
  the day.
- Whether it still applies in light on the versions after the glass redesign. The help text no
  longer names an appearance; nobody we found says it changed.
- How it works with "Reduce transparency".

## 2. The candidates in the canvas

**"Wallpaper tint: choose"** is the Materials desktop's two windows, Files and Messages, at its
size (1200 × 760 points). They move by their title bars, as in the Materials desktop example. They
sit over one of six wallpapers, and a panel at the top end switches the following:

- **Wallpaper**:
  - Warm: a dusk;
  - Cold: ice and water;
  - Vivid: saturated magenta, orange, violet, blue and green;
  - Gray: fog over concrete;
  - Night: a dark photo of a harbour with a few warm lights;
  - Bright: a bright photo, a shore in the sun.

  These are smooth fields of colour drawn as thin bands of gradients (`wallpaper-tint.ts`,
  `wallpaperField.tsx`). The canvas has no image element yet, and nothing downloaded is used.
- **Tint from**:
  - None: the chrome as it is today;
  - Whole picture: the mean colour of the whole wallpaper;
  - Under the window: the mean of the part under each window, taken again at each move. This is a
    heavily blurred, low-resolution sample: 24 × 16 points over the window's rectangle, averaged
    in linear light.
- **Strength**: Subtle, Medium, Strong.
- **Tinted**: Chrome, or Chrome and content.
- **Windows**: Material (over a blur of the wallpaper, as T530 will draw it) or Opaque (the chrome
  tone, as a window is drawn where the blur is not offered).

Light and dark are the canvas's own appearance switch. The panel shows each window's sample.

**"Wallpaper tint: the tones"** is the opaque chrome's tone for each wallpaper, light and dark side
by side. It shows each tone untinted, tinted by the whole picture at each strength, and tinted at
the strongest by the part under a window in the top start quarter and in the bottom end quarter.
Each swatch shows the contrast of primary and secondary text on it.

**How the tint is made.**

- The surface keeps its lightness and takes a share of the sample's hue and chroma, in Oklab.
- The shares are 10%, 20% and 30%.
- A grey chrome becomes a grey leaning to the wallpaper, exactly as light or as dark as before, so
  text keeps its contrast.
- A near-grey wallpaper (Gray, Night, Bright) gives a near-grey tint. That is the honest result,
  not a fault.

This departs from macOS on purpose: macOS blends its sample with a grey, which also moves the
lightness. A white wallpaper makes dark windows lighter, a dark one darker. Keeping the lightness
keeps every contrast number of the theme as it is, and a lightness that moves with the wallpaper
can be added later if the owner wants it.

**Content panels** take half the chrome's share, so the white card stays nearly white. The
library's card has no tint yet, so in this preview a 3% wash over the card stands in for it. The
card's text takes that wash too, which a real tint would not; at 3% the difference is a tenth or
two of contrast (section 3).

**With the material**, the fill's base colour is tinted and keeps its opacity (80%, 76% in dark).
The blur behind already carries the wallpaper's colour, so the tint adds to it. Over Vivid, Strong
in light reads as plainly pink.

## 3. Legibility

The numbers below are for the strongest step (30%), over the most saturated wallpaper, Vivid. For
Under the window, the sample is the most saturated of a 700 × 420 point window's positions, every 20
points across the screen and partly past its edges: #d52fb3. Whole picture's sample is #af67b7.

Text is black or white at 90% (primary) and 58% (secondary), as the theme's. The contrast is WCAG's
ratio, as `legibility.ts` takes it. The material's numbers are the worst over a backdrop of each
of Vivid's 20 colours in turn. A uniform backdrop is its own blur, so this is exact for such a
backdrop and the bound for a busy one.

Light, primary / secondary:

| Candidate | Opaque chrome | Material chrome, worst | Content card | The preview's wash |
| --- | --- | --- | --- | --- |
| None | 14.2 / 5.0 | 12.8 / 4.8 | 17.6 / 5.3 | 17.6 / 5.3 |
| Whole picture | 14.1 / 5.0 | 12.2 / 4.7 | 17.2 / 5.3 | 16.4 / 5.1 |
| Under the window | 13.8 / 4.9 | 11.7 / 4.6 | 16.6 / 5.3 | 16.5 / 5.1 |

Dark, primary / secondary:

| Candidate | Opaque chrome | Material chrome, worst | Content card | The preview's wash |
| --- | --- | --- | --- | --- |
| None | 14.5 / 6.6 | 7.4 / 4.1 | 16.4 / 6.9 | 16.4 / 6.9 |
| Whole picture | 14.6 / 6.6 | 7.7 / 4.2 | 16.5 / 6.9 | 15.4 / 6.6 |
| Under the window | 14.7 / 6.5 | 8.0 / 4.3 | 16.5 / 6.9 | 15.5 / 6.7 |

What they say:

- No candidate breaks text contrast. Because the lightness is kept, a tint moves primary text by at
  most 0.5 and secondary text by at most 0.1 on the opaque chrome.
- On the material in light, secondary text goes from 4.8 to 4.6 at the strongest step, still above
  4.5.
- The material in dark is under 4.5 for secondary text over a saturated backdrop already untinted
  (4.1). The tint does not cause that, and makes it slightly better (4.3), because the tinted fill
  is a little closer to the backdrop's luminance. It is the material's own question (T530, T061).
- The preview's wash costs up to a point of primary contrast and 0.3 of secondary text in the
  content card. A real tint costs neither (the "Content card" column).

## 4. What each candidate would ask of our desktop

Not built. On our desktop the wallpaper is drawn by a client of the shell (a layer surface,
[specs/02-desktop-environment.md](../../../specs/02-desktop-environment.md)). The compositor
composites it, and the material's blur (`rouge_material_v1`, T530) is drawn by the compositor under
a client's own translucent fill.

**None** asks nothing.

**Whole picture:**

- *Who knows the colour.* The compositor, from the wallpaper layer's buffer. It reduces the
  buffer to its mean once, when the wallpaper commits a new picture. A wallpaper that changes over
  the day is sampled again at most every few seconds. The shell's wallpaper client could instead
  announce the colour itself, but then the colour is only as true as that client.
- *How an app's window learns it* (section 7 has a way in which no app does). An event on a surface of ours, "the tint is now #rrggbb", sent
  when the colour changes and when the window enters another output. This could be an addition to
  `rouge_material_v1` or a protocol of its own. The framework's backend receives it and gives it to
  the theme.
- *One colour per output.* Each output has its own wallpaper and its own mean. A window across two
  outputs takes the one it is mostly on.
- *Per frame while a window moves.* Nothing, unless the window changes output.
- *What the framework needs* (section 7 has a smaller way for the chrome alone). A colour token whose value comes from the system at run time, not
  from `design/theme.css` alone. The chrome tone (`bg-chrome`), the material's base
  (`bg-material`) and, with content, `bg-window-content` would be drawn as "this tone tinted by the
  system's colour, at this share". The style resolvers (JS and Rust) and the renderer
  (`rougeos/rune`) resolve a token to fixed light and dark values today. A third input, kept by
  the renderer and applied when it paints, is new work in all three. It is what macOS does too:
  the tint is applied where the background is drawn, not stored in the colour. The share and the
  switch to turn it off would be system values (T556's proposal).
- *An app that is not ours* (a GTK, Qt, Chromium or X11 app) gets nothing. It draws its own
  chrome. That is the same as on macOS, where only apps using the system's views get it.

**Under the window** asks everything that Whole picture asks, and also:

- *Per window position.* The compositor takes the mean of the wallpaper under each window: a
  low-resolution copy of the wallpaper made once (64 × 40 is plenty), and a summed-area table over
  it, so that each mean costs the same for any size of window.
- *Per frame while a window moves.* One mean per moving window per frame in the compositor, then
  an event to the client, then the client paints its chrome again in the new colour. The colour
  arrives a round trip after the move, so it trails the window by a frame or more. Because it is a
  mean over a large area, it changes slowly and the lag should not show, but it is an assumption
  until it is measured. A window that is only moved today needs no new frame from its app. With
  this candidate, the app paints again in every frame of the move.
- *What the app learns.* A colour that follows the window's place on the screen tells the app a
  little about where its window is, which Wayland keeps from clients on purpose. It is coarse, but
  it should be weighed.
- *A way without the round trip.* The compositor could tint the material's blur itself, under the
  client's fill. Under an 80% fill that is a fifth of its strength, it does nothing for opaque
  chrome, and it is the compositor changing what a client asked for. Not recommended.

**With the content panels**, either candidate needs the same token on the content's card, at its
smaller share. Nothing more is asked of the compositor.

## 5. The recommendation, as it was put to the owner

The owner took its source and its surfaces, and chose Strong and the material (above).

**Whole picture, Medium, chrome only.** It does what the owner asked: the windows stop being grey
over a coloured wallpaper, and they stay grey over a grey one. It costs one colour per output and
nothing while a window moves. It tells an app nothing about its window's place.

Under the window is what macOS does, and it makes two windows over a gradient differ from each
other. It costs a repaint of every moving window in every frame, and the colour of a moving window
would trail it.

Content panels: not at first. On macOS they are tinted in dark only, and our white card is the
part that should stay neutral for an app's own content.

The opaque chrome matters most. It is what a window is drawn with until the compositor blurs
behind windows (T530), and wherever the blur is not offered.

## 6. The window's edge: the double line, tried in light

**Built** (T622, on `main` since 2026-12-23): every window has both lines, in the theme's colors
(`--window-outline`, `--color-window-rim`; kit/design/theme.css). What follows is how it was before, and
how the light one was chosen. The comparison's entry and its switch are gone from the canvas.

In dark, a window's edge was two lines, both the theme's:

- outside, 1 pt of black at 90% (85% without focus): the first layer of `shadow-window`;
- inside, 0.5 pt of white at 20%: the frame's own ring, `line-2`.

In light the outside line was transparent and the inside one black at 20%, so there was one line. Over
the Gray wallpaper it had nearly the wallpaper's own tone and was lost. Over another light window it was
thin.

That was the window as the canvas drew it. An app's window on the real desktop had less: its frame drew
no line, and the compositor asked for the light shadow in both appearances, which had none either. So
it had no line at all, in light or in dark.

The entry put the same two lines in light, dark outside and light inside, beside the one line:

- outside, 1 pt of black at 22%;
- inside, 0.5 pt of white at 90%, in place of today's black one;
- the same with and without focus.

A dark gray (#666666 at 60%) was tried beside the black, at the owner's asking: firmer over a light
window, and a thin gray line over a dark wallpaper where the black one vanishes. The owner kept the
black (2026-12-23: "Let's go for the 22% option we already had."). It is also the closer to macOS,
whose line in light adds about 16% to its shadow (kit/design/tokens.md).

It showed both over Warm, over Gray and over another light window (the case of T622). On a near-white
chrome the inside line hardly shows, since white has nowhere lighter to go; the outside line does the
separating there. On a tinted chrome both show. In dark nothing changes.

## 7. What the chosen one asks, to ship it

**Built**, on `main` since 2026-12-23: the compositor's half in T816, the framework's in T815. What
follows is the plan as it was written before; where the two differ, `kit/docs/protocol.md` ("The
window's material") and `desktop/compositor/README.md` are right.

**Who learns the wallpaper's color: no app.** The first version of this section had the compositor send
the color to every window, which then tinted its own fill. In one sentence, what that would tell: any
app, one that is not ours included, would learn the average color of the user's wallpaper on the
display its window is on, and each change of it, which is not the picture but is enough for two apps to
guess that they run for the same person.

It is not needed. The app tells the compositor the fill it would have painted, and the compositor paints
it, tinted. Nothing goes back to the app, and the protocol's sentence stays true as it is: "Nothing of
what is behind a surface is ever sent to any client."

**1. The protocol and the compositor.**

- The mean is taken once, when the wallpaper's picture is made or changes, one per output. With the
  wallpaper drawn by the compositor from a picture (T810) the picture is there to read.
- `rouge_material_v1`, version 2: one request, `set_fill`, with a color and its opacity, kept until the
  surface's next commit as the rectangles are. The compositor draws that fill over the blur and under
  the surface, cut as the material is: 30% of the way to the mean in hue and chroma, in Oklab, the
  fill's own lightness and opacity kept.
- The fill is drawn whether the blur is or not (turned off, not offered, or past the compositor's
  bounds). The app has painted nothing there, so a fill left out would be a hole in the window. It is
  therefore an element of its own, outside the blur's bounds.
- A new wallpaper, or a window moved to another display, changes the fill in the compositor alone, with
  no fade, as the wallpaper itself changes (T810). No app is woken.
- Any app can reach this protocol, so the change goes to both outside readers before it merges.

**2. The framework.**

- The element an app's window marks already (`isWindowMaterial`, the frame of the unified layout) has its
  resolved background told with its rectangle, `bg-material` or `bg-chrome` as today, and leaves it
  unpainted. Everything else of the window is drawn over it as before.
- Only where the compositor offers version 2. Elsewhere the app paints the fill itself, untinted: today's
  look.
- Only for a marked element that lands at once where it is laid out, as the window's frame does. One that
  moves on a curve is told a frame late, and would show a hole for that frame: it paints its own fill.
- An app's own picture of its window (the inspector's `snapshot`) no longer has the chrome's fill in it. A
  check that judges the chrome reads the compositor's picture.

**What was considered and left:** the compositor shifting the blurred backdrop under a fill that the app
still paints, with no change in the apps. The fill is 76 to 80% opaque, so the backdrop would have to move
three to four times as far as the result, and it runs out of range. Computed over the six wallpapers, it misses
the chosen tone by up to 3 of 255 on average and 9 at worst, where the tint itself is 7 to 14 on the
three colorful ones. It also shows nothing in the opaque form.

**3. Checks.** On the compositor's picture: the tinted fills in light and dark against this note's numbers,
with a wallpaper given by the check; the same with the blur off; no hole on the first frame, while the
window is resized, and past the blur's bounds; and nothing sent to the app when the wallpaper changes.

The order: the wallpaper's picture (T810), then the compositor's half, then the framework's, which turns
the tint on for our apps.

**Not covered by what the owner chose:**

- The title bars the compositor draws for other toolkits' windows (`barPiece.tsx`) are an opaque tone, not
  the material. They stay gray beside tinted windows unless the painter is asked for them in the tint.
- Menus, popups, the menu bar and the dock are the same material (D226). "Chrome" was chosen for
  windows; these stay untinted until it is said otherwise.
- A setting to turn the tint off, as macOS has.

## 8. Open

- Settled since: the double line (the owner, 2026-12-23: "Yes, double line."), black at 22% in light
  (section 6), built on the real windows by T622; and "Let's go to ship the tint".
- Whether light and dark take the same share of the tint.
- Whether a lightness that follows the wallpaper (macOS's way) is wanted on top.
- Whether the switch to turn it off is a setting of its own, as on macOS since version 11.
- **The search field on a tinted bar.** The library's field has two forms, and only one lets the tint
  through.
  - `base` is opaque (`surface-2`, `#262626` in dark): a neutral gray on the tinted bar, beside buttons
    that take the tint.
  - `light` has a see-through fill (`fill-2`, white at 12% in dark) and takes it as the buttons do.
    Focused, it turns opaque like the other.
  - Files and Tasks have `light` on their bars already. The Messages prototype and the test app's window
    have `base`.
  - "Wallpaper tint: choose" shows both in dark: `light` in Files' bar, `base` in Messages' side pane.
  - The question: whether a field on a window's chrome is always `light`, so that no app has to choose.
