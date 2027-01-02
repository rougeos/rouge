# Display scale: how the desktop handles high-density screens

Research for task T268. The owner asked for full support of high-density ("HiDPI") displays, and
for the ways of doing it to be laid out so that they can choose: "I know some DEs do fractional
scaling, whereas others do the macOS approach of 2x scaling and then scale down of the resulting
image." This document lays out those ways with what each costs, from what other systems do and
from measurements of our own renderer. It decides nothing. Section 11 holds the questions that are
the owner's, and section 10 our recommendation.

**Status, 2027-01-01.** For now the sizes offered are resolutions real screens have, drawn larger and
shrunk, with 1440x900 the default on the M1 Air (D285, task T3204, not built yet). Exact drawing
stays beside it.

**Status, 2026-12-22.** The owner compared the two ways on a real screen and chose exact drawing for now; drawing at 2 and shrinking stays behind the switch, and the choice is not shown in Settings (D208, "Refined 2026-12-22").

**Status (T292).** Stage 1 is built: a scale per output, whole numbers first. The default from the
screen's density (D208) with whole steps, `--scale`, the control socket's `scale` and
`set_scale`, every surface told its scale, and a change at run time without a restart (the
compositor's README, "Display scale"). Stage 2 is built: the scales between 1 and 2 drawn both
ways, the exact way and the shrink way (the macOS way, (b1)), with a switch between them at run
time (`--scale-way`, `set_scale`'s `way`), and D208's nudging. Both were read by two outside
reviewers; what they found is fixed and checked (the README's `scale_review`), among it the shrink
way's picture now kept between frames with its own damage, and bounded by the renderer's own
largest texture. What is left for the owner is to compare the two ways on a real screen. After a change of
scale, a window fitted to the smaller room goes back to its place and size when the room allows
(T361, the README's "Display scale"), and two windows side by side meet at a fractional scale too
(6.4).

It is written for a reader who has not seen the conversations behind it. Sources were read in
December 2026. Claims are marked **(D)** when documented by the vendor (release notes, protocol
text, source code), **(O)** when observed by others (bug reports, forum posts, blog posts) or by
us, and **(I)** when inferred by us.

## 1. In short

- **The scale.** A screen's *scale* is how many device pixels the desktop uses for one point (our
  unit of layout; Wayland calls it a logical pixel). At scale 2 a 13 pt label is 26 pixels high.
  A 13-inch panel of 2560×1600 wants about 2; a 13.5-inch panel of 2256×1504 wants about 1.5; a
  27-inch 4K screen about 1.5; a 27-inch 2560×1440 screen 1. Scales between 1 and 2 are
  *fractional*.
- **Two ways to reach a fractional scale.**
  - *Draw at the exact scale*: the app draws 1.5 pixels per point, and the compositor shows its
    pixels one for one.
  - *Draw at the next whole scale and shrink*: the app draws at 2, and the shrinking to 1.5 is
    done either by the compositor for each window, or once for the whole screen (macOS).
- **What the industry does in late 2026.** Every major Linux desktop now does the first for apps
  that can and the second for the rest:
  - GNOME 50 made this its default in March 2026, after eight years as an experiment.
  - KDE Plasma has done it since 5.27 (2023).
  - COSMIC, sway, Hyprland and niri do it too.
  - macOS alone draws everything at 2 and shrinks the whole screen. Its apps only ever see scale 1
    or 2. The default setting of a 13-inch MacBook Air is, as far as we know, such a shrunk mode.
- **What we measured on our own renderer (section 8).**
  - *Sharpness.* Drawn at exactly 1.5, our interface is sharper than the same drawn at 2 and
    shrunk with the filter a compositor really uses (GPU bilinear). At 1.5 the shrunk text keeps
    about 80% of the native edge contrast, at 1.75 about 75%. A better filter (Lanczos-3) closes most of the gap but adds
    halos and is not what compositors use.
  - *Pixel grid.* Native 1.5 puts text baselines on whole pixels and draws a 1 pt line as one
    crisp pixel. Shrunk, the same line is two soft rows.
  - *Cost.* Drawing at 2 for a 1.5 screen draws 1.78 times the pixels, at 1.25 it draws 2.56
    times, and it needs that much more memory for every window. On our CPU painter a full redraw
    of a 1200×800 point window cost 1.5 to 1.6 times as much at 2 as at 1.5, before the
    compositor's shrinking, which was not measured.
- **Recommendation (section 10).** The mix in (d) of section 5, which is the industry's way:
  - *Our apps and apps that can.* They draw at the exact scale.
  - *Wayland apps that cannot.* They draw at the next whole scale, and the compositor shrinks
    each window as it composes. It never shrinks the whole screen.
  - *Scales offered.* Only scales at which the screen's size divides evenly into points.
  - *X11 apps.* They are given real pixels and scale themselves.
  - *Our own interface.* It is fitted to whole pixels at 1.25, 1.5 and 1.75 as it is today at 1
    and 2.

## 2. The cases to get right

| Case | Example | Scale it wants | What can go wrong |
| --- | --- | --- | --- |
| A 2x laptop panel | 2560×1600 at 13 inches (about 230 pixels per inch) | 2 | Nothing new: every toolkit does 2 well. |
| Panels between 1x and 2x | 2256×1504 at 13.5 inches (about 200 ppi) wants 1.5; 2880×1920 at 13.5 inches (256 ppi) wants 1.75 or 2; a 27-inch 4K screen (163 ppi) wants 1.5; a 24-inch 4K (184 ppi) wants 1.75 | 1.25 to 1.75 | Soft text and lines; gaps of one pixel between windows and panels; apps the wrong size; more power and memory if drawn at 2 and shrunk. |
| A plain 1x screen | 27-inch 2560×1440 (109 ppi), 24-inch 1920×1080 | 1 | Soft icons and thin text at 1x (the icon fitting of T041 is for this). |
| Two screens of different density | The laptop at 1.5 beside a 1x desktop screen | 1.5 and 1 | A window dragged across must change scale: it is drawn at one scale and shown on both. It is too large or blurry on one side, or it jumps when it crosses. |
| A scale changed while apps run | The person moves from "default" to "more space" | Any | Every window redraws at the new scale. Apps that cannot change scale while running are stuck blurry or the wrong size until restarted. |

The first machines (spec 02, section 10.8) span all of these:
- *MacBook Air.* Its 2560×1664 panel defaults on macOS, as far as we know, to "looks like 1470×956", that is 1.74 (O; not confirmed from Apple).
- *Framework 13.* Its 2256×1504 panel wants 1.5; the newer 2880×1920 panel wants 1.75 or 2.
- *Mac mini.* It takes whatever external screen it is given.
- *Desktop.* Its 2560×1440 screen is at 1.

So fractional scales are the normal case on our own hardware, not the exception.

## 3. How a Wayland client learns its scale

- **Whole scales.** `wl_output.scale` is an integer. Since Wayland 1.22 (April 2023), the newer
  `wl_surface.preferred_buffer_scale` lets the compositor tell each surface which whole scale to
  draw at (D: protocol XML). An app attaches a buffer of twice its size and says so with
  `wl_surface.set_buffer_scale(2)`.
- **Fractional scales.** `wp_fractional_scale_v1` (wayland-protocols 1.31, November 2022; still
  in "staging" in 1.50, October 2026) sends each surface a preferred scale counted in 120ths
  (180 = 1.5) (D).
  - *How a client uses it.* The app draws a buffer of its size times the scale, keeps its buffer
    scale at 1, and uses `wp_viewporter` to tell the compositor the size the buffer stands for:
    a 100×50 surface at 1.5 attaches a 150×75 buffer with a viewport destination of 100×50.
  - *Rounding.* For toplevels the protocol rounds half away from zero. Rounding is left
    undefined for subsurfaces (D).
- **The known flaw: logical coordinates are integers.**
  - *Where it comes from.* Window sizes and positions travel as whole points. At 1.5 a window of
    1003 points is 1504.5 pixels, so either the app or the compositor rounds.
  - *What it causes.* One-pixel gaps between a maximized window and a panel, subsurfaces off by
    a pixel, and blur when the compositor stretches a buffer by a fraction of a pixel to fit.
  - *What others say.* A KDE developer called these integer coordinates "the source of all evil
    with fractional scaling" (blog, October 2024) (O). KDE bug 475325 reports blur whenever the
    size divided by the scale is not whole (O).
  - *A newer protocol.* `xx_fractional_scale_v2`, an experimental protocol merged in April 2026,
    lets client and compositor speak in pixels for a surface. KWin has it for Plasma 6.7. Smithay
    and the toolkits do not (D).
  - *The way around it that we can take now.* Offer only scales at which the screen's pixel size
    divides into whole points (section 5, option e).
- **Window frames.** There is no scale on `xdg_toplevel`. Each surface gets its own preferred
  scale, so the compositor chooses which scale a window that straddles two screens is told
  (section 6.2).

## 4. The kinds of client, and what each can do (late 2026)

| Client | Draws at a fractional scale? | Since | Notes |
| --- | --- | --- | --- |
| **Ours** (the framework's renderer, on its windowing library, winit) | Yes, through `wp_fractional_scale_v1` and viewporter | winit 0.28 | Our headless test sessions run at 1.5 by default; the measurements in section 8 are at 1.25, 1.5 and 1.75. |
| **GTK 4** | Yes | 4.12 (cairo); GL renderer by default since 4.14 (2024) | Since 4.16, text has no horizontal hinting and subpixel positioning; buffer sizing fixes in 4.17.6 (2025); "snap contents to device pixel boundaries" for fractional scales in 4.23 (May 2026) (D: GTK NEWS). Users still report some blur (GTK issues #6590, #6730) (O). |
| **GTK 3** | No: whole scales only | — | At 1.5 it draws at 2 and is shrunk (O). Many current apps are still GTK 3. |
| **Qt 6** | Yes | 6.5 (2023) | Turns off horizontal hinting when the device pixel ratio is not 1; reports of thin or distorted fonts at fractional scales with 6.9 (KDE bugs 492918, 511126) (D, O). |
| **Qt 5** | No | — | Drawn at the next whole scale and shrunk (KDE bug reports) (O). |
| **Chromium, Electron** | Yes | Chromium: shipped in M128 behind a flag, on by default in current Chromium. Electron 38 (2025): native Wayland by default | Chrome 140 made native Wayland the automatic choice (D, O). The exact Chromium version where fractional scale turned on by default is not confirmed. |
| **Firefox** | Yes | Firefox 146 (December 2025), by default; opt-in since 118 | Mozilla enabled it because it "saves rendering resources" (D: bug 1997907). |
| **SDL** | SDL3: yes, for windows that ask for high pixel density; SDL2: has the protocol since late 2022 | — | A window that does not ask is drawn at 1 and scaled by the compositor. The hint `SDL_HINT_VIDEO_WAYLAND_SCALE_TO_DISPLAY` makes it 1:1 instead (D: SDL wiki). |
| **Java (JetBrains IDEs)** | Native Wayland since the 2026.1 IDEs | — | Fractional costs a lot with software rendering; Vulkan by default from 2026.3 (O: vendor blog). Plain OpenJDK apps still go through Xwayland (I). |
| **Wine** | Wayland driver: fractional since Wine 11.12 (June 2026) | — | The X11 driver still takes precedence when both are available (D: Wine release notes). |
| **X11 apps through Xwayland** | Only by being told a larger screen and scaling themselves (section 7) | — | Otherwise drawn at 1 and stretched. |
| **Games and fullscreen video** | Usually draw at a resolution they choose, often the screen's own | — | Best shown 1:1 on a hardware plane, with no compositing at all (section 6.6). |

## 5. The options

What a person sees, for each kind of client, under each way of handling a scale of 1.5. "Sharp"
means pixels shown one for one; "soft" means drawn at 2 and shrunk; "stretched" means drawn at 1
and enlarged (clearly blurry).

| | Ours | Fractional-capable Wayland apps | Whole-scale-only Wayland apps | X11 apps | Games, video |
| --- | --- | --- | --- | --- | --- |
| **(a) Whole scales only** | Sharp at 1 or 2 | Sharp at 1 or 2 | Sharp at 1 or 2 | Stretched or tiny, by setting | Sharp |
| **(b) The macOS way** | Soft | Soft | Soft | Soft or stretched | Soft unless special-cased |
| **(c) Fractional per client, compositor scales the rest** | Sharp | Sharp | Soft | Stretched, or sharp if they scale themselves | Sharp |
| **(d) The mix (industry today)** | Sharp | Sharp | Soft | Sharp if they scale themselves (most do), else tiny | Sharp, on a plane where possible |
| **(e) (d) with only "even" scales and our interface fitted** | Sharp and on the pixel grid | Sharp, no one-pixel gaps | Soft | As (d) | As (d) |

### (a) Whole scales only

- **How it works.** The person picks 1 or 2 (or 3). A 13.5-inch 2256×1504 panel at 2 gives a
  desktop of 1128×752 points: too small to work in. At 1 it gives 2256×1504 points with tiny
  text. To make the interface larger or smaller, the interface's own size changes (option e2
  below), not the scale.
- **What a person sees.** Everything sharp, every toolkit right, X11 apps right at 1 and
  stretched at 2.
- **Cost.** None beyond drawing at the screen's size.
- **Complexity.** The least. The compositor never scales a client, and nothing rounds.
- **What breaks.** The screens in the middle: the person gets "too big" or "too small" on the
  most common laptop panels.
- **Who ships it.** GNOME by default until March 2026. GNOME 49 and Hyprland still refuse scales
  that do not divide the screen evenly.

### (b) The macOS way: everything drawn at 2 and the screen shrunk

- **What macOS does.** When the person picks a "looks like" size, the window server lays the
  desktop out at that size in points and draws it into a backing store at twice that size in
  pixels. That store is then resampled to the panel's real resolution.
  - *Examples.* A 4K panel at "looks like 2560×1440" draws 5120×2880 and shrinks it to
    3840×2160. A 2560×1600 panel at "looks like 1680×1050" draws 3360×2100 (O: consistent
    third-party write-ups).
  - *What apps see.* Only scale 1 or 2: Apple's high-resolution guidelines say the backing scale
    factor is "always a whole number" (D).
  - *What Apple does not say.* It does not document the filter it uses, or whether the
    resampling runs on the GPU or in the display engine. It says only that "using a scaled
    resolution may affect performance" (D: support article).
  - *Other screens.* Screens below 4K get no high-density modes at all by default on Apple
    Silicon (O).
  - *Text.* It has been drawn without subpixel antialiasing since 2018; macOS "font smoothing"
    is now a slight thickening of the glyphs (O: Mozilla bug 1472593).
- **Two forms of it on Linux.**
  - *(b1) Whole screen.* As macOS does: the compositor composes everything (windows, its own
    frames, shadows, blur) into an offscreen buffer at 2x the desktop's size, then shrinks that
    buffer to the panel in one pass.
  - *(b2) Per window.* Every client is told scale 2. The compositor composes directly at the
    panel's resolution and shrinks each window's buffer as it draws it. This was GNOME's
    experimental mode for apps that could not do better (its "logical layout" mode, which gives
    each client the next whole scale) (D: Mutter).
- **What a person sees.** Everything slightly soft, uniformly; the same proportions at every
  scale, so a 1 pt line is 1.5 pixels wide at 1.5 (soft, but the same weight as at 2).
  - *Our measurement (section 8).* At 1.5, 13 pt text shrunk with GPU bilinear keeps about 80% of
    the native edge contrast, and a 1 pt border becomes two soft rows instead of one crisp one.
  - *Lower scales.* At 1.25, the factor is 0.625 and a single bilinear tap starts to drop
    detail: hairlines lose 40% of their contrast.
  - *How it looks overall.* macOS users rarely complain at 1.74 on a MacBook Air because the
    panel is dense. On a 4K 27-inch screen at "looks like 2560×1440", softness is the common
    complaint (O).
- **Cost.**
  - *Pixels and memory.* Every app draws (2/s)² times the pixels: 2.56× at 1.25, 1.78× at 1.5,
    1.31× at 1.75. Every window's buffers need that much more memory. A full-screen window on a
    4K screen at 1.5 is 5120×2880, 59 MB per buffer, against 33 MB; with two or three buffers a
    window, that is 50 to 75 MB more for each full-screen window.
  - *(b1)'s extra pass.* It adds an offscreen buffer of the same 2x size (59 MB for that screen,
    times two or three) and a full extra pass each frame: compose into 2x, then read it all back
    and write the panel.
  - *Battery.* No one has published a controlled power measurement of this (section 8.3). Apple
    warns about performance, and Firefox and GNOME moved away from it to save resources.
- **Complexity.**
  - *Compositor.* Low for (b2), which is (a) plus a scale applied while composing. Moderate for
    (b1): an offscreen target and its damage tracking at 2x.
  - *Our renderer.* None: we already draw at 2.
- **What breaks.**
  - *Direct scanout.* A full-screen game or video at the panel's resolution can no longer go
    straight to a display plane: under (b1) everything goes through the offscreen pass, which
    costs battery exactly when the person watches a film. Under (b2) a full-screen client is
    sized for 2x and must be shrunk.
  - *Screenshots.* They are at 2x of the desktop, larger than the screen, or shrunk once more.
  - *Apps that size by pixels* (games, X11 apps) see a screen that does not exist.
  - *Our own crispness work.* Label positions and icons fitted to pixels at 1x would never be
    shown one for one on a fractional screen.
- **Who ships it.** macOS. On Linux (b2) only as a fallback for clients that cannot do better.
  Nobody ships (b1) for every client.

### (c) True fractional scale per client, the compositor scaling the rest

- **How it works.** Each surface is told its exact scale through `wp_fractional_scale_v1`.
  - *Clients that can.* They draw at the exact scale; the compositor shows their buffer one for
    one.
  - *Clients that cannot.* They draw at 1 (they ignore the protocol and the whole-scale hint),
    and the compositor stretches them, or they draw at the whole scale the compositor advertises
    on `wl_output` (Smithay rounds a fractional output scale *up* there) and the compositor
    shrinks them.
  - *The compositor itself.* It composes at the panel's resolution, and its own pieces (frames,
    shadows, cursors) are drawn at the exact scale.
- **What a person sees.** Sharp for capable clients and ours; soft for the others.
- **Cost.** The least of the fractional options: each app draws only the pixels shown. A
  full-screen client exactly the panel's size can go to a plane.
- **Complexity.**
  - *Compositor.* Rounding everywhere: window positions in whole points land on half pixels,
    and the compositor must round placements consistently so that a window's content, its frame
    pieces, its shadow and its corner mask meet on the same pixel. Damage regions must be
    rounded outward, and hit-testing works in fractional pixels.
  - *Our renderer.* Already works. The pixel fitting we do at 1 and 2 must be extended
    (section 9.2).
- **What breaks.** The integer logical coordinates of section 3 (gaps, a pixel of blur when a
  buffer is stretched to fit), unless the offered scales avoid them.
- **Who ships it.** In this pure form, the first versions of wlroots (0.17, 2023) and sway 1.9.
  Every system that does it today also has (d)'s handling of X11 apps.

### (d) The mix, by kind of client (where the industry is)

- **How it differs from (c).**
  - *Fallback clients.* Whole-scale-only clients are always told the next whole scale (through
    `wl_surface.preferred_buffer_scale` = ceil(s), and `wl_output.scale` = ceil(s)) and shrunk.
    They are never drawn at 1 and stretched, so they are soft rather than blurry.
  - *X11 apps.* Xwayland is set up so that X11 apps see real pixels and scale themselves
    (section 7), instead of being stretched.
  - *Full-screen.* Full-screen clients at the panel's size are shown 1:1.
  - In practice (c) and (d) differ only in these choices for the clients that cannot do
    fractional; for capable clients they are the same.
- **Who ships it.**
  - *GNOME 50 (March 2026).* "Fractional scaling … now enabled by default" (D: release notes).
    In its logical layout a client gets ceil(s) unless it speaks `wp_fractional_scale_v1`;
    shrinking uses linear filtering (D: Mutter issue 1135). X11 apps scale themselves at
    ceil(max scale) and are shrunk (D: Mutter merge request 3567).
  - *KDE Plasma.* Since 5.27 (February 2023). Qt 5 and GTK 3 apps are shrunk from ceil(s). X11
    apps "apply scaling themselves" by default, at the largest screen's scale, fractional
    allowed (D: KWin source). Since 6.3 (February 2025) KWin "makes a stronger effort to snap
    things to the screen's pixel grid" (D: release notes).
  - *COSMIC* (Epoch 1, December 2025). Fractional by default, with X11 apps descaled to the
    primary screen's scale. A per-desktop switch, "Optimize for applications" or "Optimize for
    fullscreen/gaming", sets how X11 apps are handled (D: cosmic-comp source).
  - *sway, Hyprland, niri.* Fractional for Wayland apps. X11 apps are stretched (sway), or set
    by hand (Hyprland's `force_zero_scaling`), or handled by xwayland-satellite at the smallest
    screen's density (niri) (D: their documentation).
- **What a person sees.** As in the table. This is what anyone coming from another Linux desktop
  expects.
- **Cost.** As (c), plus the larger buffers of the whole-scale-only apps that are open (1.78× at
  1.5).
- **Complexity.** As (c), plus the Xwayland scaling of section 7 when Xwayland comes.

### (e) Refinements worth the owner's attention

- **(e1) Offer only scales that divide the screen evenly.**
  - *The rule.* A scale is offered only if the panel's width and height divided by it are whole
    points.
  - *Examples.* For 2256×1504, 1.5 gives 1504×1002.67: not exact. 1.504 (= 2256/1500) gives
    1500×1000 exactly and looks the same, so it is offered as "150%". For 3840×2160 at 1.5:
    2560×1440 exactly.
  - *What it fixes.* Full-screen and maximized windows then fill the screen exactly, with no
    one-pixel gaps, and there is no stretch to fit.
  - *Who does it.* GNOME 49 now offers only such scales (users noticed 166% offered instead of
    150% on some panels) (O). Hyprland warns about any scale that does not divide the resolution
    (D). niri rounds borders and gaps to physical pixels (D).
  - *Cost.* None.
  - *One wrinkle.* Since the protocol counts in 120ths, the scale must also be a whole number of
    120ths for clients to hear it exactly: 1.5 (180) and 1.25 (150) are, but 2256/1500 is not.
    So the choice is between a scale that is exact for the protocol and one that is exact for
    the screen. The protocol's own rounding (sizes half away from zero) settles which pixel is
    lost; this has to be tried on each target panel (I).
- **(e2) Our own interface fitted to whole pixels at the scales we offer.**
  - *Today.* Label positions (`lower` in the control scale), icons and hairlines are fitted at
    1 and 2.
  - *What it adds.* Fitting at 1.25, 1.5 and 1.75 too makes our interface the crispest on those
    screens. The figures are in section 8.
  - *Steps to favor.* Quarter steps are friendlier to a design on a 4 pt grid. At 1.25, 4 pt is
    5 pixels; at 1.5, 2 pt is 3 pixels; at 1.75, 4 pt is 7 pixels.
- **(e3) Changing the interface's size instead of the scale.**
  - *How.* Keep the scale whole (1 or 2) and offer "larger" and "smaller" through the
    interface's own point size (text and control sizes from a table, as the control scale
    already has: small, regular, large).
  - *Gains.* Perfectly sharp at every size.
  - *Costs.* It works only for our apps. Every other toolkit has its own text-scaling setting,
    most of them partial, so a GTK app would not follow.
  - *Where it fits.* A good complement (an accessibility "text size", as macOS and phones offer),
    not a replacement for fractional scale.
- **(e4) A macOS-style choice in Settings.** Whatever the mechanism, the person can be shown
  "looks like 1504×1000" choices with pictures ("larger text" to "more space"), each mapped to an
  exact scale under (e1). This is a matter of the Settings app, not of the compositor.

## 6. The compositor's side

### 6.1 Outputs and scale

- **Today.** The compositor has one output, given its scale on the command line
  (`--scale`, 0.25 to 8). It answers `wp_fractional_scale_v1` with that output's scale for every
  surface, once, when the surface asks.
- **What full support needs.**
  - *Several outputs*, each with its own scale.
  - *Each surface's preferred scale recomputed* when it enters or leaves an output and when an
    output's scale changes. Smithay gives the pieces: `with_fractional_scale(...)
    .set_preferred_scale`, `send_surface_state`, and a "primary scanout output" for each surface.
  - *Whole-scale fallbacks.* `wl_surface.preferred_buffer_scale` set to ceil(s) for clients that
    do not bind the fractional protocol.

### 6.2 A window across two screens

- **What each system does.**
  - *macOS.* Draws the window at the scale of the screen that has more than half of it (D: Apple
    guidelines).
  - *KWin.* Uses the screen under the window's center (D: source).
  - *Mutter.* Uses the highest scale among the screens the window touches (D: source).
  - *wlroots.* Uses the highest scale of all screens the surface is on (D: source).
  - *Smithay's default.* Moves a surface to a new primary output when its visible area there is
    at least twice that on the current one (D: source).
- **What we would choose (I).**
  - *Which scale.* The highest scale of the screens the window touches while it is dragged
    (sharp on the dense screen, shrunk on the other). Once it is dropped, the scale of the
    screen that holds most of it. This avoids a redraw at each crossing during the drag.
  - *Our window frames.* A window's frame pieces (bar, buttons, title, shadow, corner mask) are
    made by the painter at one scale. A window on two screens needs its pieces at both scales,
    or at the higher one shrunk on the other. Pieces are keyed by scale in 120ths already, so
    asking for a second set is a cache entry, not a design change.
- **What macOS also does.** By default macOS shows a window only on the screen with most of it,
  during and after a drag (screens have separate Spaces) (O). That is a choice of window
  behaviour for D172, not of scale.

### 6.3 The painter's pieces, cursors, shadows

- **Painter's pieces.** They are already asked for at the output's scale in 120ths and placed in
  logical coordinates rounded to pixels (`src/frames.rs`, `src/decorations.rs`). Under (c), (d)
  and (e) that is right. Under (b) they would be asked for at 2.
  - *Rounding.* The rounding of a piece's place must match the rounding of the window's content.
    Smithay rounds element positions to whole physical pixels. A slice placed from a size
    computed in logical points (`place_slices` divides pixel sizes by the scale and rounds) can
    be a pixel off at 1.5. This needs a test at each offered scale.
- **Corners.** A window drawn through a viewport (every fractional client) kept square corners
  until the GLES path clipped in a shader (README, "Shadows and rounded corners"). Under (c), (d)
  and (e), our own apps use a viewport at every fractional scale. So the shader clip was
  necessary, not optional, before fractional scales are offered. It is built (T377): on GLES
  every window is cut in a shader, whatever its buffer. Since T563 pixman cuts them the same,
  from what it draws there itself.
- **Cursors.**
  - *Today.* The built-in arrow is drawn at the ceiling of the output's scale (`cursor::arrow`).
  - *With fractional scales.* The vector cursors of T106 should be rasterized at the exact
    scale. `cursor-shape-v1`, which the compositor has, lets it draw every named cursor itself
    at any scale (D: protocol). This is what GNOME 48, KDE and wlroots moved to.
  - *Client cursor surfaces.* They come at the client's buffer scale and are scaled like any
    surface.
- **Shadows.** The painter's nine-slice shadow is a smooth gradient. Any scale suits it, and
  stretching its middle slices costs nothing in sharpness.

### 6.4 Hit-testing, damage and rounding

- **Pointer positions.** They are already fractional points (`Point<f64, Logical>`); hit-testing
  against windows in whole points is unchanged.
- **Damage.** It is tracked in physical pixels by Smithay's damage tracker, given the output's
  fractional scale. A damaged rectangle in points must be rounded *outward* to pixels, or a row
  of stale pixels stays on screen.
- **Placement.** The rule we would adopt (I): a window's top-left corner is placed on a whole
  device pixel, so that its content is never resampled by half a pixel. Its point position is
  then the pixel position divided by the scale, which needs `xx_fractional_scale_v2` to tell the
  client exactly. Until then, positions in whole points at 1.5 land on whole pixels only for
  even points, so the compositor rounds them. What is built is that rounding, and a rest beside
  the place where a window meets another; the next part says why, and what it leaves.

#### Two windows side by side at a fractional scale (T361)

A window's place is a whole number of points. Its content is drawn from that
place rounded to a pixel (half up), and is as many pixels as the client's buffer. A client that
draws at the exact scale makes its buffer its width in points times the scale, rounded. The two
roundings are made apart, so a window's right edge in pixels is not always where its right edge
in points falls.

A worked example at 1.5:

- Window A is at x = 349 points and 101 points wide. Its left edge is 523.5 pixels, drawn from
  524. Its buffer is 151.5 pixels rounded, 152. So it covers pixels 524 to 675, and its right
  edge is pixel 676.
- Window B is placed at A's right edge in points, x = 450. That is 675 pixels exactly, so B is
  drawn from 675.
- Column 675 is drawn by both: B covers A's last column, an overlap of one pixel.
- No place in whole points puts B at 676. One lands at 1.5 on a pixel 3k (an even
  point) or 3k + 2 (an odd point, rounded up), never on 3k + 1, and 676 is 3 × 225 + 1.

At 1.5 every rounding is of a whole or a half, so the mismatch is an overlap, never a gap. At
1.25 and 1.75 the fractions are quarters, and the two roundings can also fall short of the one
made on the sum: a gap of one pixel as well as an overlap.

The point that a drag leaves between two windows (T451) had the same fault: 1 pixel in one place
and 2 in another.

**What is built** (`src/meet.rs`). The place stays in whole points, and beside it the compositor
keeps a rest: the pixels a window is drawn from where its place alone would have it. It is none,
but for a window 0 points from another one's facing edge, or the gap of a drag. Then it is what
makes that distance the same number of pixels everywhere: in the example B has a rest of one
pixel, and is drawn from 676. One function sets it, before a frame, for each window that has
moved or taken another size, or whose screen has taken another scale. Everything drawn of a
window goes by it, and so does what is under the pointer. No client is told and nothing is
written, as xdg-shell never tells a window its place.

**What it leaves:**

- A drag still goes by whole points, so at 1.5 by one pixel and by two in turn.
- A window between two others that leave it a pixel too much or too little meets the one to its
  left, or above it.
- A window meets the others where they are when it is moved. One that has its place already
  does not follow another that takes a new size beside it: the one that changed meets it.
- In a row of several each adds what it is off by, so the last is drawn a few pixels from its
  place in points. The pointer counts from where it is drawn.
- A window's size in pixels is still its points, rounded. Where that is up, the middle of its last
  pixel can be past its end in points, and a press there is not the window's, as for any window
  before this.

**The full way, not taken**: every place held in device pixels, in points those pixels over the
scale. A drag would go by pixels. But some 70 readers of a window's place in 15 files would start
from a fraction, and Smithay's space holds whole points, so the compositor would keep its own
places beside it; the cascade, the modes' places and a change of scale would choose pixels too.
What a person sees of it, beyond the edges that meet, is a drag that goes by even steps.

### 6.5 Scale changed while running

- **Clients that speak the fractional protocol.** They get a new `preferred_scale` and redraw;
  ours do so through winit.
- **Whole-scale clients.** They get a new buffer scale or are shrunk differently.
- **X11 apps.** Most cannot change scale without a restart (section 7).
- **During the change.** The compositor shows each window's last buffer stretched until the new
  one comes, so there is no blank frame. This is the same mechanism as a resize.

### 6.6 Full-screen games and video

- **Under (a), (c), (d), (e).** A full-screen client whose buffer is the panel's size goes to a
  display plane with no composition. This is the cheapest way to show a film. Games that render
  below the panel's resolution are scaled by the plane where the hardware can, or by the
  compositor.
- **Under (b1).** Never, unless full-screen is special-cased to leave the 2x path.
- **X11 games.** They change resolution through XRandR, which Xwayland fakes with a viewport: a
  game that asks for 1920×1080 gets a window scaled to fill the screen (D: Xwayland). Under
  section 7's "apps scale themselves", the game sees the panel's real resolution and can render
  natively.

### 6.7 Screenshots, recording, the lock screen and the start-up picture

- **Screenshots and recording.** At the panel's resolution under (c), (d) and (e): what is
  captured is what is shown.
  - *Under (b).* The natural capture is the 2x buffer, larger than the screen.
  - *A window capture (D161: with its shadow, a PNG).* Under (c) to (e) it is the window's
    buffer at the screen's scale. Capturing a window at 2x for a sharper PNG on a 1.5 screen
    would mean asking the app to draw once at 2: possible for our apps, not for others.
- **The lock screen and the start-up picture.** These are ours. They are drawn at the screen's
  exact scale like any of our surfaces.
  - *The start-up picture.* It is drawn before any app runs and may be made ahead of time at
    each offered scale, or at 2 and shrunk once.
  - *The lock screen.* It must be right on every screen at once, each at its own scale.

## 7. X11 apps through Xwayland

- **Today.** The compositor has no Xwayland yet ("Not in it yet"), so this is about the design
  when it comes. Xwayland has one scale for all X11 apps: X11 has no notion of a window's scale.
- **The ways.**
  - *(x1) Stretched.* X11 apps draw at 1 and the compositor scales them up: right size, blurry at
    1.5 and 2. sway does this, as did GNOME before 50 and KDE's "Scaled by the system".
  - *(x2) Real pixels; apps scale themselves.* Xwayland is told the screen in device pixels, and
    the desktop sets the X11 scale hints (`Xft.dpi` = 96 × scale, `GDK_SCALE` and the like, over
    XSETTINGS). GTK, Qt, Electron and most current X11 apps then draw sharp and at the right
    size; old apps that ignore the hints come out small.
    - *KDE.* Its default, at the largest screen's scale (D).
    - *COSMIC.* Its default, at the primary screen's scale, applied with Smithay's
      `set_client_scale`, the per-client coordinate mapping made for this (D).
    - *GNOME 50.* Its default, at ceil(max scale) then shrunk (D).
    - *niri.* Through xwayland-satellite, at the smallest screen's (D).
  - *(x3) A per-app or per-desktop choice.* COSMIC offers "Optimize for applications" (x2) or
    "Optimize for fullscreen/gaming". A true per-app choice would need one Xwayland per scale,
    which no one ships (O: a KDE contributor, 2026).
- **The shared limit.** On two screens of different density, (x2) is right on one and off on the
  other.
- **Games.**
  - *Under (x2).* An X11 game sees the panel's real resolution and renders natively when full
    screen, which is what players want.
  - *Under (x1).* It renders at the logical size and is stretched.
  - *Wine and Proton.* Wine's Wayland driver avoids Xwayland altogether and has fractional
    support since 11.12. Valve's Proton still defaults to X11 as far as we could tell.
- **Xwayland's own HiDPI mode.** Its `-hidpi` flag (24.1, 2024) is for rootful mode only and is
  not what desktops use (D).
- **What we would do (I).** (x2) at the scale of the screen with the most density, with the
  XSETTINGS hints set, as KDE and COSMIC do. Then an opt-out per app ("this app draws too
  small"), done by running that app stretched under a second, rootful Xwayland if anyone asks
  for it. This matters less than for the other desktops: our app model is Flatpak, where most
  apps are GTK, Qt or Electron and speak Wayland.

## 8. Measurements on our own renderer

All pictures and figures come from our renderer drawing the same canvas entries at each scale.
- *Pictures.* The Mac's off-screen snapshot (`kit-canvas snapshot` through `snapshot-mac`, the
  renderer's headless host on the GPU, our Linux text rasterizer).
- *Frame times.* The Linux CPU painter in the framework's test container on the remote build
  machine (headless sway, which speaks `wp_fractional_scale_v1`).
- *Image processing.* Python with Pillow and NumPy in a Linux build machine.
- *Where the pictures are.* Under the main checkout's gitignored `build/t268/` (not committed).

### 8.1 Pictures: native against drawn at 2 and shrunk

- **Entries drawn** (light and dark), at scales 1, 1.25, 1.5, 1.75, 2 and 3:
  - the Tasks app's window ("Prototypes/Tasks/Tasks");
  - the button sizes ("Components/Button/Button sizes");
  - the text ladder ("Foundations/Type/Text");
  - the window corners, the icons, and the marks on the accent.
- **What is compared.** For 1.25, 1.5 and 1.75, the native picture is compared with the scale-2
  picture shrunk to the same scale in two ways:
  - **GPU bilinear**: one bilinear sample at each panel pixel's center, which is what a
    compositor does when it draws a 2x buffer onto the panel with linear filtering and no
    mipmaps (GNOME uses linear filtering for this; D: Mutter issue 1135). It filters in the
    buffer's encoded (sRGB) values, as compositors do.
  - **Lanczos-3**: a much better filter that averages every source pixel under each panel pixel.
    It is shown for comparison only: no compositor uses it per frame.
- **What the contact sheets show.** For each scale, ten crops magnified six times with
  nearest-neighbor (so pixels show), native | bilinear | Lanczos-3:
  - 13 pt text in primary, secondary and dark;
  - a text field's 1 pt border and corner;
  - a checkbox and its label;
  - a folder icon and its label;
  - the window's corner with its shadow and buttons;
  - a divider;
  - a button;
  - a bordered box.

"Edge energy" is the mean squared difference between neighboring pixels in a crop, against the
native crop's (1.00 = as much edge contrast as native; lower = softer). It is a sharpness figure,
not a verdict: Lanczos-3 can score above 1 because its overshoot adds halos.

| Crop | 1.25 bilinear | 1.25 Lanczos-3 | 1.5 bilinear | 1.5 Lanczos-3 | 1.75 bilinear | 1.75 Lanczos-3 |
| --- | --- | --- | --- | --- | --- | --- |
| 13 pt text | 0.94 | 0.96 | 0.80 | 0.94 | 0.73 | 0.96 |
| 13 pt text, dark | 0.94 | 1.06 | 0.80 | 0.99 | 0.78 | 1.01 |
| 13 pt text, secondary | 0.91 | 0.94 | 0.80 | 0.94 | 0.78 | 0.96 |
| Text field border | 0.92 | 0.99 | 0.83 | 1.01 | 0.79 | 1.03 |
| Checkbox and label | 0.90 | 0.94 | 0.82 | 0.97 | 0.73 | 0.93 |
| Folder icon and label | 0.97 | 1.08 | 0.80 | 1.01 | 0.79 | 1.06 |
| Window corner | 0.85 | 0.79 | 0.79 | 0.83 | 0.81 | 0.90 |
| Divider | 0.61 | 0.54 | 0.75 | 0.84 | 0.58 | 0.82 |
| Button | 0.91 | 1.01 | 0.81 | 1.01 | 0.73 | 0.98 |
| Bordered box | 0.84 | 0.89 | 0.78 | 0.93 | 0.76 | 0.96 |

What the eye sees in the magnified crops:

- **Text.**
  - *At 1.5 and 1.75.* Native and shrunk text have the same shapes. Shrunk, the stems are a
    little wider and grayer (bilinear), or crisp with light halos in dark mode (Lanczos-3).
  - *At 1.25.* Shrunk text is visibly *heavier* than native. The native 1.25 text is lighter,
    being drawn from outlines at 16 pixels to the em.
  - *Stem profile.* Across the "H" of 13 pt text at 1.5, the native stem is one dark pixel (25)
    with a partial one (80 or 198) beside it. Shrunk with bilinear it is one slightly lighter
    pixel (37) with partial neighbors.
- **A 1 pt line.**
  - *Native, at 1.25, 1.5 and 1.75.* Our renderer draws a 1 pt border as **exactly one device
    pixel**, crisp, at full color. It is two pixels at 2 and three at 3; the width is floored to
    whole pixels.
  - *Shrunk from 2.* The same border is two rows: at 1.5 one at full color and one at about
    half.
  - *What it means.* Native lines are crisper, but proportionally thinner at fractional scales:
    0.8 pt at 1.25, 0.67 pt at 1.5, 0.57 pt at 1.75. Shrunk lines keep their weight and lose
    their edge. This is a design choice for the owner (question 4).
- **Text baselines.**
  - *Every scale from 1 to 3.* The last row of ink on the baseline of a control's label is a
    whole row, with nothing below it (`build/t268/baselines.json`). The renderer puts text on
    whole device pixels vertically at every scale, not only at 1 and 2.
  - *What is fitted only at 1 and 2.* The *position* of a label within its control (the `lower`
    values were measured there). At 1.5 a label can sit up to half a device pixel off the
    center that was intended.
- **Corners and shadows.** Shadows look the same in all three, as expected of smooth gradients.
  Window corners are equally smooth. Native is a little crisper on the window's one-pixel edge.

### 8.2 Frame cost on the CPU painter

- **How it was measured.** A window of 1200×800 points was drawn on the CPU painter, the one our
  apps use where there is no GPU. The content was a 10,000-row list (the framework's list bench,
  `kit/tests/bench/lists.py --tab template`), scrolled by two scripts:
  - *wheel:* about 55 separate wheel steps, each a full redraw of the list;
  - *fling:* about 280 frames of momentum.
  
  The run used headless sway in the framework's Linux test container on the remote build
  machine, with a load average below 1.1. It alternated four rounds of 1.5 and 2, each script
  twice a round, so 8 runs of each script at each scale.
- **What each figure is.**
  - *Frame work:* the interface thread's own time for a frame (update and encode), the median
    over the run.
  - *Paint CPU:* the CPU time of the painter's worker threads per second of the script. Both
    scales drew the same number of frames in the same time, so its ratio is the ratio per frame.
  - *PSS:* the app's proportional memory at the end of the run.

| 1200×800 pt window | Scale 1.5 (native) | Scale 2 (the macOS way, before any shrinking) | 2 against 1.5 |
| --- | --- | --- | --- |
| Pixels drawn for a full frame | 1800×1200 = 2.16 million | 2400×1600 = 3.84 million | 1.78× |
| One buffer (4 bytes a pixel) | 8.6 MB | 15.4 MB | +6.8 MB a buffer |
| Frame work, wheel steps (median of 8 runs) | 4.3 ms | 6.4 ms | 1.48× |
| Paint CPU, wheel steps (median of 8 runs) | 8.8 ms/s | 14.3 ms/s | 1.63× |
| Frame work, fling (median of 8 runs) | 4.3 ms | 4.2 ms | 1.0× |
| Paint CPU, fling (median of 8 runs) | 27.1 ms/s | 32.4 ms/s | 1.20× |
| App's memory (PSS), wheel / fling | 188 / 202 MB | 194 / 208 MB | +6 MB |

- **Full redraws cost close to the pixel ratio.** For the wheel steps, the app's own drawing
  costs 1.5 to 1.6 times as much at 2 as at 1.5, near the 1.78 ratio of pixels.
- **Scrolled frames cost less.** During a fling the cost moves much less (1.0 to 1.2 times),
  which suggests that the painter redraws only part of the window while it scrolls. That reason
  was not checked in the renderer's source.
- **None of this is the compositor's cost.** The macOS way also pays for shrinking every frame
  (section 8.3), on top of these figures.
- **An earlier run discarded.** It covered every scale from 1 to 2 at 800×600 and 1400×900
  points, three runs each, and its frame figures were bimodal. Runs at the same scale differed
  by a factor of two, with no pattern by scale, while the machine's load moved between 0.1 and
  4.6. It is kept in `build/t268/remote-frames.log` and not used.
- **What this does not settle.** These are CPU figures. On a GPU the app's drawing is much
  cheaper, and the difference shows mostly as memory bandwidth and power, which section 8.3 says
  was not measured.

### 8.3 What was not measured

- **The compositor's cost of shrinking.** That is the cost of (b1)'s extra pass and of (b2)'s
  scaled composition, on a real GPU, in time and in power.
  - *Why not.* The compositor's GPU path has run only on a virtual GPU and on the lab's desktop
    card; neither is a laptop on battery, and the lab machine is for short tests.
  - *Estimate (I).* At 1.5 on a 4K screen, a full-screen redraw under (b1) reads 59 MB and
    writes 33 MB more each frame, about 5.5 GB/s at 60 Hz while everything moves. Composition
    happens only where something changed, so an idle desktop costs nothing either way.
  - *How to measure it.* Battery drain on the Framework 13 at 1.5 with a scrolling page, native
    against 2x shrunk, once the compositor runs there (section 10).
- **Our renderer on the GPU at each scale.** The Mac snapshot is on the GPU, but its timing is
  not a frame's. GPU frame times at each scale on Linux hardware are not measured.
- **Other toolkits' sharpness.** GTK, Qt, Chromium and Firefox were not drawn here; their
  behavior is from their documentation and reports (section 4).
- **macOS's real filter.** Apple does not document it. Our "macOS way" pictures use GPU
  bilinear, which is what a Linux compositor would use; macOS may do better, which the Lanczos-3
  column brackets.
- **No one else has published a controlled power or frame-time comparison** of native
  fractional against 2x shrunk, on any system, as far as we could find: only qualitative
  statements by Apple, Mozilla and GTK's developers.

## 9. What it means for our own code

### 9.1 The compositor

Under the recommendation, in the order the work would come:

1. **Several outputs, each with its own scale.** Hot-plug, and a scale chosen per screen with a
   default from its density (spec 02's monitors line, D171: screens already connected do not
   flash when another is plugged in).
2. **Each surface's preferred scale kept current.** Fractional for clients that bind the
   protocol, `preferred_buffer_scale` = ceil(s) for the rest. Recomputed on output enter and
   leave, on a scale change, and on a drag across screens (section 6.2).
3. **The offered scales** computed per screen under (e1).
4. **Corners and shadows for viewported surfaces.** The GLES clip in a shader (section 6.3),
   needed before any fractional scale is offered to our own apps. Built (T377).
5. **Rounding rules written down and tested at 1, 1.25, 1.5, 1.75 and 2.** A window's origin on
   a whole pixel; frame pieces and content meeting on the same pixel; damage rounded outward.
   The headless checks already take `--scale`; they would run at each offered scale.
6. **Painter pieces per scale.** Two sets while a window spans screens; dropped when no screen
   uses that scale.
7. **Cursors** at the exact scale (T106's vector cursors), with `cursor-shape-v1` for named
   shapes.
8. **Xwayland**, when it comes: (x2) through Smithay's `set_client_scale` and XSETTINGS
   (section 7).
9. **Screen capture** at the panel's resolution, window capture at the window's buffer.

### 9.2 The renderer and the component library

- **Already right at any scale.**
  - Drawing is vector, so everything is drawn for the device.
  - Text baselines land on whole device pixels (measured, 8.1), and the caret and selection are
    rounded to device pixels by the same rule (`kit/docs/caret.md`).
  - Borders are whole device pixels (measured).
  - Our test sessions already run at 1.5.
- **Fitted only at 1 and 2, and what it looks like at 1.5.**
  - *Control labels' vertical position* (`lower` in `kit/packages/components/src/scale.ts`).
    Measured at 1 and 2 only. At 1.5 the glyphs are still on whole pixels, but a label may sit
    half a device pixel above or below where it was meant to. Extending the measurement of T212
    to 1.25, 1.5 and 1.75 gives a `lower` per scale (or a rule that holds at all quarter
    scales).
  - *Icons fitted at 1x* (T041, not built yet: waiting on the owner's choice of candidate). The
    same fitting could run at 1.25, 1.5 and 1.75. At those scales a 14 pt icon is 17.5, 21 or
    24.5 pixels, so the icon's own grid no longer meets the pixel grid. Fitting would move stems
    by up to half a pixel, as at 1x.
  - *Hairlines.* A 1 pt line is one pixel at every scale below 2 (measured). The design
    question is whether it should become two pixels from 1.75 (rounding instead of flooring), so
    that its weight stays closer to the rest of the interface (question 4).
- **Not yet checked at fractional scales.** Backdrop blur (the blur's radius in pixels scales,
  its cost with the square of the scale), the web view (`kit/docs/web-view.md`: one texel per
  device pixel, so a fractional scale needs Chromium told the same scale), and images (a 2x
  image drawn at 1.5 is shrunk by the renderer: its filter decides how sharp photos and app
  icons look).

### 9.3 Text

- **What our renderer does on Linux.** Its own rasterizer (`FontSmoothing::WindfoilChromium`):
  the exact box coverage of each glyph's outline, no dilation, Chromium's text gamma, pens on
  quarter pixels horizontally and whole pixels vertically. Inter carries no hints, so it is
  drawn from its outlines at any scale. A hinted face runs its vertical hints where its `gasp`
  table asks.
- **What this means at fractional scales.** It is what GTK 4.16 and later and Qt 6 do there:
  vertical-only hinting or none, subpixel positioning horizontally, grayscale.
- **Stem darkening.** FreeType's stem darkening is meant only with gamma-correct blending, which
  Linux toolkits do not do by default (D: FreeType). Our Chromium-style gamma serves the same
  end.
- **The measured result.** Text at 1.25 is lighter natively than shrunk from 2 (8.1). If the
  owner finds native 1.25 too light, a slight weight added at low pixel sizes is the lever, the
  way macOS's font smoothing thickens text. We already have that path for the macOS weights.

## 10. Recommendation

**(d) with the refinements (e1) and (e2): each client at its exact scale where it can, the
compositor shrinking each window of the rest, only scales that divide the screen evenly, and our
own interface fitted to whole pixels at the scales we offer.**

1. **It is the sharpest for what the person mostly looks at.** Our apps, the shell, and the
   modern toolkits that every Flatpak app uses (GTK 4, Qt 6, Chromium, Electron, Firefox) are
   shown one for one.
   - *Measured.* Text and borders are visibly crisper than the macOS way at 1.5 and 1.75. The
     shrunk pictures keep 73% to 83% of the native edge contrast with the filter a compositor
     uses.
   - *For the owner's care for crispness.* It is the only option in which our pixel fitting
     (labels, icons, hairlines) reaches the screen.
2. **It costs least.** Apps draw only the pixels shown. Under the macOS way they would draw
   1.78× the pixels at 1.5, 2.56× at 1.25, and hold that much more memory in every window.
   Full-screen video and games can go to a display plane. Power is the one thing the project
   does not compromise on (D119), and the macOS way spends it on every frame of every app.
3. **It is what people coming from any other Linux desktop expect**, and it is now GNOME's
   default as well as KDE's and COSMIC's. GTK 3 and Qt 5 apps look the same here as anywhere
   else: soft at fractional scales, never stretched.
4. **(e1) removes most of fractional scaling's known faults** (gaps, a pixel of stretch) at no
   cost, until `xx_fractional_scale_v2` is in Smithay and the toolkits.
5. **The macOS way's real strength is uniformity**: everything equally soft, and the same
   proportions at every scale. We get the proportions with (e2) and the hairline choice of
   question 4. The softness we do not need to copy.

**What would change the recommendation.**
- *A power measurement.* If one on the Framework 13 shows the shrinking pass is negligible and
  the owner prefers the uniform look, (b2) for every client is a small change from (d): tell
  every client ceil(s).
- *Owner preference for the macOS look.* If the owner, looking at the contact sheets on the
  target panel, prefers the shrunk look, the same applies.

**What it implies as work** (for the plan, once chosen):
- *Compositor.* Section 9.1, items 1 to 7 before fractional scales are offered by default, 8 and
  9 when Xwayland and capture come.
- *Framework.* `lower` and the hairline rule at 1.25, 1.5 and 1.75; the icon fitting (T041)
  extended to those scales if the owner wants icons fitted there.
- *Measurement.* A power measurement on the first laptop with a real GPU.

## 11. Questions for the owner

1. **For apps that can draw at any scale (ours among them), which way?**
   - (a) Each draws at the exact scale and is shown one for one (recommended; GNOME 50, KDE,
     COSMIC).
   - (b) The macOS way for every app: drawn at 2 and shrunk, uniformly soft, about 1.8 times the
     drawing and memory at 1.5.
   - (c) Exact scale for our own apps only, the macOS way for every other app.
2. **Which scales does the person get to choose from?**
   - (a) Only scales at which the screen divides into whole points, shown as "looks like"
     sizes (recommended).
   - (b) Any scale in steps of 5% or 1/120, as KDE offers.
   - (c) Only 1 and 2, with the interface's own size ("larger", "smaller") for everything in
     between.
3. **X11 apps (when Xwayland comes), which default?**
   - (a) They are given real pixels and scale themselves: sharp, but an old app may come out
     small (recommended; KDE's and COSMIC's default).
   - (b) The compositor stretches them: right size, blurry.
   - (c) A switch in Settings between the two, as COSMIC has ("optimize for applications" or
     "for games").
4. **A 1 pt line at fractional scales.**
   - (a) Always one crisp device pixel below 2, as today: crisp, but thinner relative to the
     rest at 1.5 and 1.75.
   - (b) Rounded to the nearest whole pixels: one at 1.25 and 1.5, two at 1.75; crisp, closer
     to the design's weight.
   - (c) The exact width, soft (1.5 pixels at 1.5), as the macOS way gives.

The pictures to judge these by are in `build/t268/` of the main checkout (not committed): one
contact sheet a scale, `s1.25/contact-1.25.png`, `s1.5/contact-1.5.png` and
`s1.75/contact-1.75.png`, best seen at 100% on any screen since every pixel is magnified six
times. Beside them are the full pictures: `tasks.light.native-1.5.png` against
`tasks.light.from2x-bilinear.png`, which show the real thing only on a screen at that density
with the picture at one image pixel per screen pixel.
