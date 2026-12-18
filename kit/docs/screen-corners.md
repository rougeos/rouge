# Screen corners: notes for the shell's compositor

A look to try (T133), not a decision: the whole desktop rounded at the corners with the windows'
continuous curve, black outside them as a laptop panel's bezel, and the top bar adapted. It is
tried in the canvas, in the entry "Materials: the desktop's menu bar and dock"
(`apps/prototypes/materials/corners.tsx`), where it is a mask over the example. Square is the
default, there and everywhere.

## What the canvas shows

- **Screen corners**: Square, 10, 16 or 22 points. The curve is the renderer's continuous corner
  (a quarter superellipse of 1.25 r, exponent 2^1.5), the one windows, menus and the dock use.
- **Top bar**:
  - *Items clear the curve*: the bar as today (full width, 28 pt, same material); only its
    first and last items move in from the ends, so that each clears the curve by at least its
    own distance from the top edge, and never nearer than today's 16 pt. At 10 pt nothing moves,
    at 16 the items move 2 pt, at 22 about 9 pt. This is the classic Mac menu bar on a display
    with rounded corners.
  - *On the corner's centre*: the bar as tall as the corner (twice the radius, at least 28 pt),
    its items on the horizontal line through the corner's centre, and no nearer the side than
    the radius.
  - *Floating strip*: the bar inset 6 pt from the top and the sides, rounded concentric with
    the screen (its radius the screen's less 6, at most half its height), a hairline all round.
- **Case**: the windows as they start; dragged into the bottom corners (simply clipped); a window
  filling the screen under the bar with its own corners (18 pt: at 10 and 16 a crescent of
  wallpaper shows between its corner and the screen's; at 22 the screen hides it) or with the
  screen's (the window's bottom corners taken by the screen's curve).

## Questions for the real thing

Each of these is open; none is answered here.

- **Where are the corners drawn?** Above every surface, as the compositor's last layer, so that
  no app, full-screen or not, can draw into them? Over the lock screen and the login screen too?
  Over a full-screen video or game: masked, or square to the panel's edge (the panel's own
  corners cut it anyway on a laptop whose glass is rounded)?
- **Screenshots, recordings and screen sharing**: are the black corners left out (the picture
  square, as the apps drew it), as one would expect when the bezel is hardware? What does a
  screenshot of a full-screen window show at its corners?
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
