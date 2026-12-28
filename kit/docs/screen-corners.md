# Screen corners: notes for the shell's compositor

A look to try (T133), not a decision: the whole desktop rounded at the corners with the windows'
continuous curve, black outside them as a laptop panel's bezel, and the top bar adapted. It is
tried in the canvas, in the entries "Desktop: global menu bar and dock (compare)" and "Materials:
the desktop's menu bar and dock", where it is a mask over the example (the corners, the mask and
the bar's fits are shared: `apps/prototypes/desktop/screen-corners.ts`; the Materials entry's
cases: `apps/prototypes/materials/cornersDesktop.tsx`). Square is the default in the canvas.

## In the compositor

On by default since 2026-12-28 (the owner): the area under the bar has all four corners rounded at
the windows' radius, 18 points with the continuous curve. A window that takes the whole screen, the
lock's cover and the sign-in screen are whole. How it is drawn and set is in
`desktop/compositor/README.md`, "The desktop's rounded corners".

## Direction

The owner, having tried it (2026-12-18): "That's not bad. I think we might do it by default on
some laptops, especially on macs that already have their top corners rounded." A direction, not a
decision: "might".

## What the canvas shows

- **Screen corners**: Square, 10, 16 or 22 points. The curve is the renderer's continuous corner
  (a quarter superellipse of 1.25 r, exponent 2^1.5), the one windows, menus and the dock use.
- **Top bar**:
  - *Items clear the curve*: the bar as today (full width, 28 pt, same material); only its
    first and last items move in from the ends, so that each clears the curve by at least its
    own distance from the top edge, and never nearer than today's 16 pt. At 10 pt nothing moves,
    at 16 the items move 2 pt, at 22 about 9 pt. This is the classic Mac menu bar on a display
    with rounded corners.
  - *On the corner's center*: the bar as tall as the corner (twice the radius, at least 28 pt),
    its items on the horizontal line through the corner's centre, and no nearer the side than
    the radius.
  - *Floating strip*: the bar inset 6 pt from the top and the sides, rounded concentric with
    the screen (its radius the screen's less 6, at most half its height: 4, 10 and 14 at 10, 16
    and 22), a hairline all round. At 22 it is already a capsule.
  - *Capsule* (asked for by the owner): the floating strip with fully round ends, its radius half
    its height (14), drawn as the library's pill controls are (a radius of half the height on a
    continuous corner, which the renderer draws as a superellipse of the half height, exponent
    2.14, not a half circle). Its gap to the screen's edges is 6 pt, or the screen's radius less
    14 where that is more, so it is concentric only at 22 (gap 8); at 10 and 16 the screen's
    corner is tighter than the capsule's end and the gap opens towards the corner (at 16 a
    concentric gap would be 2 pt, too tight against the edge). Its items keep the bar's 16 pt from
    the ends, which clears the round end by more than their distance from the strip's top. Both
    strips' hairline is line-2 (the window's edge) rather than line-1, which hardly showed over
    the material.
  - *Black bar* (asked for by the owner): a black band edge to edge, the bar's height, its text
    and status in the dark appearance's inks (white at 90% and at 58%; the open menu title on
    white at 12%), and no hairline; the wallpaper, the windows and the dock live in an area under
    it with continuous corners of the screen's radius at all four corners. The screen's own top
    corners are inside the black band, as on a laptop whose panel has a black strip around its
    camera: the picture reads as a rounded desktop under a black band. The bar's items still
    clear the screen's curve (the glass is round there). A window dragged up to the bar is cut by
    the area's top corner where it meets the side; a window filling the area under the bar has
    the same choice as on the plain bar (its own corners or the area's). The dock is inside the
    area. The controls drawn in the Materials bar (the window material's segmented control) keep
    the appearance's own look on the band; a real bar holds menus and status, not controls.
- **Case**: the windows as they start; dragged into the bottom corners (simply clipped); a window
  filling the screen under the bar with its own corners (18 pt: at 10 and 16 a crescent of
  wallpaper shows between its corner and the screen's; at 22 the screen hides it) or with the
  screen's (the window's bottom corners taken by the screen's curve).

## Judgment of the five fits

1. *Items clear the curve*: the bar as it is, the top row fully used; only its ends move, and
   only when the curve needs it. The classic Mac menu bar on a rounded display.
2. *Black bar*: the most hardware-like; it makes the rounding read as the desktop's own shape and
   hides the physical top corners, which suits a panel whose top corners are round and bottom
   ones square only if the area's bottom corners follow the panel (see below). It costs the
   translucent bar.
3. *Capsule*: cleaner than the floating strip; it reads as a dock at the top and gives up 6 to
   8 pt of height and the wallpaper above it.
4. *Floating strip*: concentric, but its radius changes with the screen's, so it looks different
   on every panel.
5. *On the corner's center*: a 44 pt bar at 22 is heavy, and the geometry is not read by the eye.

## Questions for the real thing

Each of these was open when the look was tried. The compositor answers the first (above the windows
and under the bar, not over the lock or the sign-in screen, not over full screen) and the pointer's
(it passes over, and a press reaches what is under it); the rest are open.

- **Where are the corners drawn?** Above every surface, as the compositor's last layer, so that
  no app, full-screen or not, can draw into them? Over the lock screen and the login screen too?
  Over a full-screen video or game: masked, or square to the panel's edge (the panel's own
  corners cut it anyway on a laptop whose glass is rounded)?
- **Screenshots, recordings and screen sharing**: are the black corners left out (the picture
  square, as the apps drew it), as one would expect when the bezel is hardware? What does a
  screenshot of a full-screen window show at its corners?
- **A panel's own corners**: how would the compositor know a built-in panel's corner radius,
  and which of its corners are round? On a Mac's built-in panel the top corners are physically
  rounded and the bottom ones are not, so rounding all four in software would round two corners
  the glass does not; the honest version rounds the top two at the panel's radius (with the
  black bar, the area's top corners) and leaves the bottom square, or rounds the bottom ones by
  choice, as a look, not as a mask of the glass. Is the radius read from the firmware or the
  panel's data, kept in a table of known panels, or a setting?
- **Per display**: on the built-in panel only, off on external displays ("maybe only on
  laptops")? How is a display known to be built in (the connector type, eDP against
  HDMI/DisplayPort; a panel listed in the firmware's tables; a list of known panels with their
  real corner radius)? Is the radius per panel, read or measured, rather than one value? What
  happens when a laptop's lid is closed and only an external display is used?
- **The pointer**: does it pass over the masked corner (drawn above the mask, so it is never
  lost), and can it rest there? Hit testing in the canvas is rectangular: a press in the black
  corner still reaches the window under it. Should it?
- **Hot corners**: if the desktop gets them, is the trigger the corner of the rectangle (where
  the pointer stops) or of the curve?
- **Windows at the corners**: a window maximized or snapped to a bottom corner meets the
  screen's curve. Does it take the screen's radius at the corners it touches (its frame and its
  content card concentric with it), or keep its own and let the mask cut it? A window's corner
  is 18 pt today: below that screen radius a crescent shows (see the case above).
- **The top bar**: which fit, and is the bar's end inset derived from the panel's radius (the
  rule above) or a fixed value per device?
- **Cost per frame**: four small masks drawn as a last pass (a few hundred pixels each) and
  damaged only when something under them changes, or a clip of the whole scene (the canvas's
  mask is a clip of the whole desktop, which puts it in a layer)? The four masks are the obvious
  choice; how they meet direct scan-out of a full-screen surface (a mask on top forbids it,
  unless the display's hardware planes draw it) is the question.
