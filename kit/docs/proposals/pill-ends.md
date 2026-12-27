# A smoother, longer end for pills (T347)

**State: built** (T347): the utility `corner-smoothing-*`, with one value.

The proposal written for the design round, kept as its record. The owner, 2026-12-21, in the
system overlays round (T344): "I'm not fully satisfied with the shape of the pill though, the
rounded corners are still too sharp (nor enough curvature continuity), and they could be a little
more elongated."

**What was settled.** The owner, 2026-12-22, in the round: "Let's go with 0.25 for the bigger
black pills. Let's keep what we had before for the rest."

- The utility is `corner-smoothing-*`, theme values only, and the one value is named for its
  place: `corner-smoothing-bar-pill` (`--corner-smoothing-bar-pill: 0.25` in `design/theme.css`).
  The run and the exponent stay linked (run 1 + s, exponent 2 + 2s: 1.25 and 2.5); the round's
  separate knobs did not ship.
- It is on the overlay's pill and the now-playing pill (`nowPlayingGrowth.tsx`), and on the liquid
  overlay's pill, whose scene draws the same end from the same theme value
  (`kit_core::theme::bar_pill_end`), so the hand-over from the scene to the element shows no step.
  Every other pill keeps `rounded-full` as it was.
- The carrier stayed the tagged radius of the round (the section on an explicit carrier below was
  not taken): it changes no format, and an element without it takes the old path everywhere. The
  renderer's patch and its note are in `kit/patches/rune/` ("Shapes: a pill's longer, smoother
  end"), with what it leaves as the plain pill.
- Checked by `packages/components/test/pill-ends.mjs` (design/tokens.md, "The bar's black pills").

What follows is the proposal as it was written for the round.

## How a pill's end is drawn today

`corner-continuous` sets the renderer's continuous-corner flag; the element's radii then reach
the shaders negated (a negative radius means continuous). One function draws the curve,
`sd_continuous(p, half, r)`, copied in every place that draws or clips a shape: the WGSL of the
render core (`clip.wgsl` in `rune-render`, `rune-paint` and `rune-fx`), the glass and light
shaders (`rune-light`), the video surface (`rune-media`), and the CPU painters (`cpu_boot/shade.rs`,
`rune-light/src/cpu.rs`, `rune-ref`). Fill, border, crisp shadow (since T168), layer clip and
child clip (`pack_clip_radii`) all go through it. Hit testing is rectangular and ignores corners.

- A corner below the pill: a quarter of |x|^n + |y|^n = 1 with n = 2^1.5 (2.83), running 1.25 r
  along each edge.
- A pill (r at least half the shorter side, m): each corner runs exactly m on both axes with
  n = 2^1.1 (2.14). The liquid scene copies it (`PILL_EXPONENT`).
- What limits the run: every path clamps the radius to m before the curve is drawn, so nothing
  can run further than m along the long edge. A smaller radius gives the boxier 2.83 corner, not
  a longer one.

Why it reads sharp: n = 2.14 is nearly a circle. Its curvature is zero only exactly at the
straight edge and climbs to about 0.9 of the circle's within the last few percent of the curve:
for the eye that is the same jump in curvature a half circle has. Measured along the curve (tip
to edge, curvature in units of 1/m): 0.39 · 0.88 · 1.03 · 1.12 · 1.03 · 0.89 · 0.74 · 0.39.

## The established models

- **Corner smoothing** (as design tools define it, after the continuous corners of phone
  interfaces): a smoothing s from 0 to 1 makes the corner start (1 + s) r from the corner along
  each edge instead of r; the corner becomes a circular arc of 90°·(1 − s) between two
  transition curves (cubic Béziers standing in for clothoids, whose curvature grows with length)
  that carry the curvature from zero at the edge up to the arc's. On a pill the short side has no
  room, so the extra run goes along the long side only: the end gets longer.
- **Superellipse corners** (CSS `corner-shape: superellipse(K)`, n = 2^K): one exponent for both
  axes; n > 2 gives zero curvature at the edges but also at the corner's middle; a pill's tip
  flattens as n grows, which is why today's pill uses 2.14.
- **An elliptical corner with its own exponent per axis**: |x / ex|^nx + |y / ey|^ny = 1. Near
  the edge the curve leaves the straight line as x^nx (nx = 3: curvature grows linearly with
  length, as a clothoid's does); with ny = 2 the tip is round and its curvature continuous across
  the axis.

The design tools' model has no closed implicit form, so a shader would have to find the distance
to Bézier pieces: costly in every path. The third is implicit and costs what today's curve costs.

## The proposal

A pill's end as |x / (L m)|^nx + |y / m|^2 = 1 per quarter, with one style value, the **corner
smoothing** s (0 to 1, as the design tools' term): the run L = 1 + s and nx = 2 + 2s. With
nx = 2L the tip's curvature is always the half circle's (1/m), the end runs (1 + s) m along the
long edge, and the curvature falls smoothly to zero at the edge. Along the curve, tip to edge:

- s = 0.5 (run 1.5 m, nx 3): 1.00 · 1.02 · 1.09 · 0.97 · 0.47 · 0.19 · 0.06 · 0.01
- s = 1 (run 2 m, nx 4): 1.00 · 1.04 · 1.16 · 0.68 · 0.17 · 0.03 · 0.00 · 0.00

The run is clamped to half the long side (a short pill keeps what room it has). It applies to a
fully rounded continuous element only; a smaller corner is unchanged. For the design round the
canvas gives the run and the exponent as two separate knobs (with "linked" as the default) so the
owner can leave the line if they want; the value written by a developer stays one number unless
the owner's choice needs two.

**How it reaches the shaders without a new instance field.** The instance is a fixed 128 bytes
with no free word, and clip radii are packed into one word. A pill's radius carries no
information (it is always m), so a smoothed pill sends a tagged radius: a negative f32 whose
exponent is exactly 2^30 (no real radius) and whose mantissa holds the run and the exponent.
Small additions (a ring's offset, a shadow's spread) round back to the same value; a scale by a
power of two keeps the mantissa; anything else falls back to today's pill, never to garbage.
`sd_continuous` decodes the tag before the clamp; `pack_clip_radii` keeps it.

- **Kit**: `cornerSmoothing` in kit-core's `Style` and the protocol, a utility next to
  `corner-continuous` (`corner-smoothing-50`, `corner-smoothing-[0.6]`), and in
  `kit/crates/backend-rune` only, `El::pill_smoothing(...)`. Nothing else names the renderer.
- **Renderer (fork patch)**: the El's value, the places that negate radii for continuous corners
  (primitives, layers, cold rings, crisp shadow) encode it, `pack_clip_radii`, and the decode in
  every copy of `sd_continuous` (five WGSL files, three CPU painters).
- **Cost**: two more `pow` in a pill's end, only when tagged. The WGSL source changes, so on
  macOS the precompiled Metal libraries no longer match: the renderer compiles the changed
  shaders at start-up until they are regenerated (nothing regenerated in the round; phase 2).
- **Absent, nothing moves**: without the value the radius is negated as today and the shaders
  take the old branch bit for bit; pictures must not change.
- **Risks to read in phase 2**: a radius packed to 16 bits or quantized (mixed clip corners) loses
  the tag and draws today's pill; blurred shadows keep circular corners as today; culling sees a
  large extent (conservative).

## The round's patch, and what it leaves to phase 2

The tagged radius is the round's carrier only (the coordinator: accepted for the round, not for
phase 2). The round's renderer commit is on a fork branch of its own (`round-pill-ends`), never
under what `main` pins. It draws the smoothed end in the fill, the border, the crisp shadow, the
element's own rounded clip and an ancestor's. Phase 2's work, if the shape is kept:

- the focus ring's and the outline's own radii (they draw today's pill around a smoothed one);
- backdrop blur and effect slots, native materials, layer composites (`LayerSpec`'s clip);
- blurred shadows (circular corners under every continuous shape today);
- the liquid scene's pill (`PILL_EXPONENT` in `kit/crates/core/src/liquid.rs`), kept in step;
- the utility (`corner-smoothing-*`) in both style resolvers, its conformance lines, the
  pictures at both scales, and the Metal libraries at the port's gate.

The canvas entry shows only fills, borders and outlines, none of which needs the list above.

## Phase 2: an explicit carrier

What exists (read on the pin and on the port of upstream's head, `patched-2026-12-21`): the
instance is 128 bytes, eight words, all in use, on both; the children's clip radius is one packed
word (a uniform f32, or a tag with four 7-bit lanes: full). Upstream's head still has all eight
copies of the corner function, in moved crates: `clip.wgsl` in `rune-render-core`, `rune-paint`
and `rune-fx`; `common.wgsl` and `glass.wgsl` in `rune-light`; `video.wgsl` in
`rune-media-surface`; the CPU painter in `rune-cpu-boot`; `rune-light`'s CPU reference; `rune-ref`.

- **One shape for every pill, as constants.** If the owner's end is meant for every pill (likely:
  it is the look's capsule), it needs no carrier: the pill branch of `sd_continuous` takes the
  chosen run and exponent as constants beside `CONTINUOUS_PILL_N`, as today's pill does. The
  smallest and most explicit change; every pill's pictures move, on purpose, and no element can
  choose another end.
- **Spare bits.** The kind (`params[1]`) is an f32 with 20 low bits always zero, which could carry
  a profile for fills, borders and shadows, but every reader of the kind would mask it, and the
  children's clip word has none: clips would still need a tag. Not cleaner than the round's.
- **A second word.** A 144-byte instance: a vertex-layout and ABI change in every pipeline, the
  Metal libraries' layout hash, 12.5 % more instance bandwidth on every frame, for one value.
- **A side table.** A small storage buffer of corner profiles indexed per instance: still needs
  an index in the instance, plus a binding in every pipeline that draws corners.

So: constants if one end serves all pills; otherwise the tagged radius, written as a documented
encoding of `rune-paint` (one place that encodes, one that tests the round trip) rather than a
trick, is the least change. The coordinator decides with the owner's answer.

## The other pills, in the round

The entry's second section, "Other pills with this end", shows the library's other pill-shaped
things at their real sizes, today's end beside the new one, on the same controls. None of these
components takes a style from its caller where its shape is drawn, so every one is a stand-in
drawn in the entry with the component's own size, fill and label:

- the pill button, regular (76 by 24 pt) and large (88 by 28), `button.tsx` with `isPill`;
- the switch's track (38 by 20, off and on) and its thumb (22 by 16, without its shadow, which the
  round's patch does not reach), `switch.tsx`;
- the slider's track (4 pt high), `slider.tsx`;
- the list badge with one digit (16 by 16) and three (about 28 by 16), `list.tsx`;
- a plain short pill (40 by 16).

The search field and the segmented control are not pills today (corners of 9 pt on 24 pt), so
they are not shown.

A short pill: the run is held to half the width, so a pill shorter than 1 + s times its height
loses its straight edge, and the two ends meet in an oval with flatter sides. That is the thumb
from s of about 0.4, the three-digit badge from 0.75 and the track from 0.9. A shape as wide as
high (the one-digit badge) is held on its long axis only, so it is no longer a circle under the
new end: with s = 0.5 it is a rounded square, exponent 3 across and 2 down. If the end is to serve
every pill, phase 2 has to decide what such shapes get (most likely today's end, or the end
scaled evenly on both axes).

The entry's "Short pills" switch shows one answer, eased to a circle (its default): each shape's
smoothing is held by its own proportion, s_eff = min(s, long side / short side - 1), with the
length and the exponent brought down together. A square then keeps a true circle (length 1,
exponent 2), a pill twice as long as high or longer gets the full value, and in between the end
grows evenly with no jump. In the round this is done in the entry's stand-ins only: the backend
(`kit/crates/backend-rune/src/paint.rs`) turns the style into the element's run and exponent before
layout, so it does not know the element's size. The place that does is the renderer's own
`continuous_radius(v, pill_end, w, h)`, which receives the size, so in phase 2 the easing is a few
lines there, in the fork's patch.
