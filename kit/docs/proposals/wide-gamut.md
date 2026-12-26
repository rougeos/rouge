# Wide-gamut (P3) color (T531)

**State: a study and a proposal. Nothing is built and no token has changed.**

The owner, 2026-12-22: "we might want P3 color space when possible, which means defining the
colors accordingly", and: "we will need to support color profiles, for image professionals."

**How claims are marked.** **(R)** read in source, **(C)** computed, **(D)** another project's
public documentation or source, **(N)** not verified. Nothing here was tried on a screen. The
renderer was read at the commit `kit/Cargo.toml` pins (`5a8a5e42`), Smithay at the compositor's.

## In short

- **P3 gives our greens, reds and violets something. It gives our yellow accent very little.**
  Grays, surfaces, lines and text have no hue, so they gain nothing.
- **The renderer can already draw P3** on a surface that holds it. Kit never asks for one.
- **The colors are cut before they reach it, by us:** every token becomes 8-bit sRGB.
- **The compositor knows nothing of color.** That matters even before any P3 color exists: it
  may show our sRGB colors wrongly on a P3 screen (section 4).
- **Proposal:** a token says one color, which may lie outside sRGB. What an sRGB screen shows is
  derived from it, and a token may state that value itself where it must not move.
- **8 bits are enough for P3.** The window need not grow.

## 1. What a person would see

How far each color could go in P3 at the same OKLCH lightness and hue **(C)**. ΔE is the
distance in Oklab; about 0.02 is where a difference starts to be noticed (the figure CSS uses).

| Color | Light | ΔE | Dark | ΔE |
| --- | --- | --- | --- | --- |
| `accent` | `#f0b100` | 0.025 | `#d08700` | 0.022 |
| `positive` | `#18864b` | 0.062 | `#3fb950` | 0.121 |
| `danger` | `#c53a3a` | 0.077 | `#f85149` | 0.076 |
| `warning` | `#9a6700` | 0.017 | `#d29922` | 0.031 |
| `status-violet` | `#8250df` | 0.085 | `#a371f7` | 0.034 |
| `notice-text` | `#e17100` | 0.023 | `#ffd230` | 0.037 |

[The pairs, side by side](wide-gamut-pairs.svg): each color today touching its P3 limit. A
screen that is not P3, or a viewer without `color(display-p3 …)`, shows both halves alike.

![Each accent and status color in sRGB and at its P3 limit](wide-gamut-pairs.svg)

- These are **limits, not proposals**. The dark `positive` at its limit is close to neon.
- The accent sits on sRGB's edge already, and P3 barely reaches further at yellow. The same
  holds for `accent-active`, `warning` in light and the orange of `syntax-number` in light.
- Among the syntax inks, the dark string green (0.204) and the light function blue (0.157) have
  the most room.
- The Tailwind palette underneath is written in OKLCH: 89 of its 273 colors are outside sRGB
  and are cut today **(C, R)**. Only 4 are cut by more than 0.02.
- Pictures gain most: a P3 photograph shows its own colors (section 3 says where it is cut).

## 2. The tokens' form

### Where a color is cut today

| Step | What happens |
| --- | --- |
| `kit/design/theme.css` | Hex and `rgb()`. `oklch()` is read; `color()` is not **(R)** |
| Class compiler, twice (`crates/style-resolve/src/css.rs`, `packages/style/src/resolve/values.mjs`) | Each channel clamped to 0..1 and written as `#rrggbbaa` **(R)** |
| Core (`crates/core/src/style/values.rs`) | `Color` is four bytes, "an sRGB colour" **(R)** |
| Backend (`crates/backend-rune/src/paint.rs`) | `rune::Color::srgba_u8` **(R)** |
| Renderer | 32-bit floats, linear, values outside sRGB kept **(R)** |

### Three ways

**A. One color, sRGB derived (recommended).**

```css
/* before */
--color-danger: light-dark(#c53a3a, #f85149);

/* after */
--color-danger: light-dark(oklch(55.49% 0.1984 24.98), oklch(66.51% 0.2588 26.96));
/* optional: what an sRGB screen shows, where the derived value is not wanted */
--color-danger--srgb: light-dark(#c53a3a, #f85149);
```

- `oklch()` or `color(display-p3 r g b)`. Hex still means sRGB and is the same on every screen.
- **Derived** means: keep lightness and hue, lower the chroma until it fits (CSS Color 4's gamut
  mapping, which the renderer already has as `oklch_mapped`) **(R)**.
- **An sRGB screen** shows `#ce2a31` and `#ff3132` here without the second line, and today's
  colors with it **(C)**. So making a color richer on P3 also moves it on sRGB unless the token
  says otherwise. That is the point to watch.
- Every hex in the theme comes back identical from OKLCH written to four decimals (53 of 53)
  **(C)**, so rewriting the form alone changes no pixel.

**B. Both written.** The hex stays and a second token adds the P3 value
(`--color-danger--p3`). An sRGB screen cannot change by accident. But every rich color is two
decisions kept in step by hand, and nothing is derived, which is what was asked.

**C. Nothing written: P3 derived from sRGB** by a rule (the same share of P3 that the color has
of sRGB; `danger` would move by ΔE 0.022 and 0.054). No token changes, but a rule picks the
colors instead of a person.

### With A

- **Light and dark:** `light-dark()` as today, each side any form.
- **An app developer** writes what they write now (`text-danger`, `bg-accent/50`), or
  `bg-[color(display-p3_0_0.8_0.4)]`. Nothing asks them what screen is there.
- **The core** carries both values, P3 and sRGB, and picks by the surface it draws on. So a
  window moved between screens needs no view to run again.
- **Contrast checks run on both values.** P3 changes luminance a little at equal OKLCH
  lightness: the light `positive` at its limit falls from 4.61:1 to 4.49:1 on white, under
  4.5:1 **(C)**. `accent-ink` stays right (9.1:1 either way).
- **Translucency shifts slightly** if a P3 surface blends its encoded values as ours does now:
  `accent-tint` and `selection` on white by ΔE 0.015 and 0.020, a half-clear color over another
  color by up to 0.036 **(C)**. Black, white and gray fills over a gray do not move.

## 3. The renderer

| Question | Answer |
| --- | --- |
| Color types | Linear floats. `Color::p3`, `oklch_wide`, `oklch_mapped` exist **(R)** |
| A wide surface | `App::wide_color(true)`: 16-bit float, "extended sRGB", linear blending unless asked otherwise. On Apple, an opaque window may use a 4-byte 10-bit format **(R)** |
| macOS today | The window is tagged sRGB by default, so our colors are right on a P3 Mac, only not richer **(R)** |
| Linux today | An 8-bit surface; anything outside sRGB is cut **(R)** |
| Images with a profile | Display P3 is kept and tagged. Other profiles are converted to sRGB and cut **(R)** |
| Gradients | The GPU's mixes the floats. The CPU painter's dither clamps to sRGB **(R)** |
| Blur and effects | Some shaders clamp to 0..1 (`blur_atlas.wgsl`; our gold) **(R)**; which of ours meet them **(N)** |
| The two painters | The CPU painter (no graphics card, window frames, pictures of views) writes 8-bit sRGB **(R)** |

What stands between this and P3 on the screen:

- **A fault to fix:** where a surface blends encoded values, a P3 image is clamped on the way
  (`shader.wgsl`, `image_texel`, through an `srgb_encode` that clamps) even on a wide surface.
  The fit-to-size decoders also convert P3 to cut sRGB (`rune-image`, `cover.rs`,
  `contain.rs`); whether kit's picture element passes through them **(N)**.
- **On Linux the wide surface is not reachable as written.** Mesa's Vulkan offers the extended
  linear space only if the compositor claims `extended_target_volume`, and the extended
  *encoded* space never; it offers 8-bit **Display P3** if the compositor names those primaries
  ([Mesa's Wayland code](https://gitlab.freedesktop.org/mesa/mesa/-/blob/main/src/vulkan/wsi/wsi_common_wayland.c),
  read in a mirror of its current source) **(D)**. Nvidia's driver **(N)**, the Mesa in our
  image **(N)**. The renderer never picks a Display P3 surface by itself **(R)**.
- **So the patch we would carry** is a "draw for Display P3" target: convert every color from
  linear sRGB to linear P3 just before it is encoded, images too, into the same 8-bit surface.
  It keeps our blending, costs no memory, and serves the CPU painter alike.

## 4. The compositor, and what it asks of the base

**What happens on a P3 screen today.** The compositor composes in 8-bit formats only
(`udev.rs`, `color_formats`) and converts nothing **(R)**. Neither it nor Smithay's display
code at our pin sets any color property of the screen (`Colorspace`, the color matrix, the
gamma tables) **(R)**. So our sRGB values reach the screen unchanged, with the kernel's
defaults. What follows depends on the screen: one that expects its own wide primaries shows
them oversaturated; one that emulates sRGB shows them right. Only a P3 panel tells which: its
EDID's primaries (the compositor's `display_properties`, T537) and a look at, or a measurement
of, an sRGB red. The base has read no such screen yet; the lab's is a capture device (T529).

**The standard protocol**, [color-management-v1](https://wayland.app/protocols/color-management-v1) **(D)**:

- A client may describe each surface's color space; an undescribed one should be taken as sRGB.
- The compositor must offer the perceptual intent and accept what it advertised. It chooses
  which primaries and transfer functions it names; ICC files are optional.
- It tells each surface the description it would prefer (the screen's), and says when that
  changes. How it converts and blends is its own business.

**Smithay at our pin has nothing for it** ([its module
list](https://github.com/Smithay/smithay/blob/ffdc374943c718644d915d22828615eb45843488/src/wayland/mod.rs))
**(R)**, and I found no upstream pull request **(N)**. So the protocol's server side is ours to
write. The GLES renderer takes a shader of ours per texture **(R)**; the software (pixman)
renderer cannot, and stays sRGB.

**Drawing windows of different spaces together.** Compose in the screen's space and convert
each surface into it as it is drawn (decode, a 3×3 matrix, encode):

- **Nothing of sRGB is lost on a P3 screen**, but 8 bits round: almost half of sRGB colors come
  back one step off (ΔE 0.006 at most) **(C)**.
- **P3 on an sRGB screen is cut.** The client's own sRGB value is not sent, so the compositor
  maps it.
- **A converted window cannot go straight to a display plane** unless the plane converts itself.
- The wallpaper, the window frames' pieces and the material are content like any other and are
  converted too.

**Profiles for image professionals.** A profile per screen (ICC, read with lcms2, already in
the image: T529) becomes the last conversion in the same shader, a matrix and curves or a small
lookup table. An app that manages its own color is told that profile as the preferred
description, tags its surface with it, and passes through untouched.

**From the base:** what T529 already lists (the screen's EDID, the properties each driver has,
10-bit output, a place for profiles). Nothing new for the first steps; no color daemon.

## 5. Other toolkits' apps

They get the derived sRGB values. The portal's accent is defined as sRGB
([Settings portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html))
**(D)**, and the Qt file T482 names takes sRGB numbers **(N)**. GTK 4's CSS reads `color()` and
`oklch()` ([its property page](https://docs.gtk.org/gtk4/css-properties.html)) **(D)**, so the
stylesheet of T482 could say more later; whether it then draws P3 **(N)**.

## 6. Memory and bandwidth

A 2880 × 1800 surface **(C)**:

| Format | One buffer | Three | Written whole at 60 / 120 Hz |
| --- | --- | --- | --- |
| 8-bit or 10-bit, 4 bytes (today) | 19.8 MiB | 59.3 MiB | 1.24 / 2.49 GB/s |
| 16-bit float, 8 bytes | 39.6 MiB | 118.7 MiB | 2.49 / 4.98 GB/s |

- **P3 does not need a wider format.** 8-bit Display P3 has steps about as fine as 8-bit sRGB.
- The renderer's ready-made wide surface is the 8-byte one: up to +59 MiB a full-screen window.
  On a Mac an opaque window can use 4 bytes; a translucent one cannot.
- The screen's own buffer stays 4 bytes. Converting in the draw adds no buffer; blending in
  linear light through a float image would add one of 39.6 MiB.

## 7. The order of the work

| Step | Gives | Needs |
| --- | --- | --- |
| 1. Tokens can say P3: both compilers read `color()`, keep OKLCH uncut, derive sRGB; core carries both; contrast checks on both | The form, with no pixel changed (checked) | Nothing. **Can be done now** |
| 2. macOS windows in P3, and the image fault fixed | The colors can be judged on a real P3 screen, and chosen in a design round | 1; the memory measured |
| 3. The compositor converts sRGB to the screen's space | Right colors on a wide screen | A P3 panel to read and look at (T529) |
| 4. color-management-v1, and kit's Display P3 target | P3 on our desktop | 1, 3; a renderer patch |
| 5. A profile per screen, its setting, apps told | What image professionals asked | 3, 4; T529's places |

Step 3 is worth doing whatever is decided about colors.

## 8. The owner's question

**On a P3 screen, should our own colors get richer, and may sRGB screens change with them?**

1. Richer on P3 only: sRGB screens keep today's colors exactly. The new values are picked in a
   design round on a Mac. (Lean.)
2. Richer on both: one color per token, and sRGB shows the nearest it can, which is more
   saturated than today.
3. Keep our colors as they are: build the form, so that apps and pictures can use P3.

The lean is 1 because it risks nothing that looks right today. Expect to see it in green, red
and violet, hardly at all in the yellow accent.
