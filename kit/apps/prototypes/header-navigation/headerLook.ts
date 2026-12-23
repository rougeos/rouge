// What a page's header looks like, as one value (T545): the page's title (where it is, its size
// and weight), the header (its height, where its controls start, how large they are) and what the
// content does as it scrolls under it. The canvas entry's panel changes each part while the window
// is shown (headerControls.tsx), after the owner (2026-12-23): "I don't think that header
// font/size/position works. Let's start with that. Make sure to have controls in the toolbar to the
// left of the content so that we can evaluate options".

//
// Types.
//

/** In the header, beside Back; or large at the top of the page, scrolling away with it, and small
 *  in the header once it has gone under. */
export type TitlePlace = "header" | "page";

export type TitleWeight = "500" | "600" | "700";

/** Where the header's controls start: the card's edge, or the edge of the page's column. */
export type HeaderPlacement = "card" | "column";

/** The line the header's title and controls are centered on: the window's toolbar's (its lights and
 *  the button over the sidebar), or the header's own middle. */
export type HeaderLine = "toolbar" | "header";

/** What scrolls under the header: blurred to the header's edge; blurred less and less toward it, with
 *  no edge; faded out, with no bar at all; or covered. */
export type HeaderMaterial = "blur" | "soft" | "fade" | "solid";

export interface HeaderLook {
  readonly titlePlace: TitlePlace;
  /** In points. */
  readonly titleSize: number;
  readonly titleWeight: TitleWeight;
  readonly line: HeaderLine;
  /** In points, from the card's top. */
  readonly height: number;
  readonly placement: HeaderPlacement;
  /** The header's buttons: 24 pt (regular) or 28 pt (large, as in a window's toolbar). */
  readonly controlSize: "regular" | "large";
  /** The header's buttons on a gray background, as a toolbar's are, or their icons alone until pressed. */
  readonly backFill: "filled" | "plain";
  readonly material: HeaderMaterial;
  /** The backdrop blur's radius, in points. */
  readonly blur: number;
  /** How much of the card's own color lies over the blur, 0 to 1. */
  readonly tint: number;
}

export type LookId = "first" | "line" | "below" | "heading" | "page";

export interface NamedLook {
  readonly id: LookId;
  readonly label: string;
  readonly note: string;
  readonly look: HeaderLook;
}

//
// Constants.
//

export const LOOKS: readonly NamedLook[] = [
  {
    id: "first",
    label: "As It Was: 13 pt",
    note: "On the toolbar's line, 13 pt, with a filled 24 pt Back 2 pt from the card's top.",
    look: { titlePlace: "header", titleSize: 13, titleWeight: "600", line: "toolbar", height: 28, placement: "card", controlSize: "regular", backFill: "filled", material: "blur", blur: 12, tint: 0.8 },
  },
  {
    id: "line",
    label: "On the Toolbar's Line: 16 pt",
    note: "The title and Back on one line with the window's lights and the toolbar's button. Back has no fill, so it does not crowd the card's top; the room is under them.",
    look: { titlePlace: "header", titleSize: 16, titleWeight: "600", line: "toolbar", height: 40, placement: "card", controlSize: "large", backFill: "plain", material: "soft", blur: 16, tint: 0.7 },
  },
  {
    id: "below",
    label: "Below It: 16 pt",
    note: "Iteration 3's: 12 pt above, below and beside a filled Back, which puts the title 12 pt under the toolbar's line.",
    look: { titlePlace: "header", titleSize: 16, titleWeight: "600", line: "header", height: 52, placement: "card", controlSize: "large", backFill: "filled", material: "soft", blur: 16, tint: 0.7 },
  },
  {
    id: "heading",
    label: "Heading: 20 pt",
    note: "The title as the page's heading, in a 60 pt header with 16 pt above and below its buttons.",
    look: { titlePlace: "header", titleSize: 20, titleWeight: "600", line: "header", height: 60, placement: "column", controlSize: "large", backFill: "filled", material: "soft", blur: 16, tint: 0.7 },
  },
  {
    id: "page",
    label: "In the Page: 26 pt",
    note: "Back on the toolbar's line and the title large at the top of the page; it scrolls away, and the header then shows it small on that line.",
    look: { titlePlace: "page", titleSize: 26, titleWeight: "700", line: "toolbar", height: 40, placement: "card", controlSize: "large", backFill: "plain", material: "soft", blur: 16, tint: 0.7 },
  },
];

/** The fade under a header that has no bar: its length, and how far under the header it ends, in points. */
const FADE = 24;
const FADE_REACH = 8;

/** A title's text at a size, on the design's own step of line (kit/design/theme.css: 13 on 16 to
 *  20 on 24). */
export const titleText = (size: number, weight: TitleWeight) => ({ size, lh: Math.round(size * 1.2), weight: Number(weight) });

/** The text of the header's title: the look's, or 14 pt semibold when the page has the large one. */
export const headerText = (look: HeaderLook) => (look.titlePlace === "page" ? titleText(14, "600") : titleText(look.titleSize, look.titleWeight));

/** The style of the list or page that scrolls under the header: it starts under it, and with the
 *  Fade look it runs out there itself. */
export const underHeader = (look: HeaderLook) => ({
  pt: look.height,
  ...(look.material === "fade" ? { fade: true, fade_s: FADE, fade_e: 0, fade_inset_s: look.height - FADE + FADE_REACH } : {}),
});
