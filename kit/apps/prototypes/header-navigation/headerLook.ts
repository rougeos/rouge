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

/** What scrolls under the header: blurred to the header's edge; blurred less and less toward it, with
 *  no edge; faded out, with no bar at all; or covered. */
export type HeaderMaterial = "blur" | "soft" | "fade" | "solid";

export interface HeaderLook {
  readonly titlePlace: TitlePlace;
  /** In points. */
  readonly titleSize: number;
  readonly titleWeight: TitleWeight;
  /** In points, from the card's top. */
  readonly height: number;
  readonly placement: HeaderPlacement;
  /** The header's buttons: 24 pt (regular) or 28 pt (large, as in a window's toolbar). */
  readonly controlSize: "regular" | "large";
  readonly material: HeaderMaterial;
  /** The backdrop blur's radius, in points. */
  readonly blur: number;
  /** How much of the card's own color lies over the blur, 0 to 1. */
  readonly tint: number;
}

export type LookId = "first" | "toolbar" | "heading" | "page";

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
    note: "The window title's text on the line of the window's lights: a 28 pt header with 2 pt above Back.",
    look: { titlePlace: "header", titleSize: 13, titleWeight: "600", height: 28, placement: "card", controlSize: "regular", material: "blur", blur: 12, tint: 0.8 },
  },
  {
    id: "toolbar",
    label: "Toolbar: 16 pt",
    note: "A toolbar's 28 pt Back with the same 12 pt above, below and beside it, and the title a little larger than the page's text.",
    look: { titlePlace: "header", titleSize: 16, titleWeight: "600", height: 52, placement: "card", controlSize: "large", material: "soft", blur: 16, tint: 0.7 },
  },
  {
    id: "heading",
    label: "Heading: 20 pt",
    note: "The title as the page's heading, on the edge of the panels below it.",
    look: { titlePlace: "header", titleSize: 20, titleWeight: "600", height: 60, placement: "column", controlSize: "large", material: "soft", blur: 16, tint: 0.7 },
  },
  {
    id: "page",
    label: "In the Page: 26 pt",
    note: "The title large at the top of the page; it scrolls away, and the header then shows it small.",
    look: { titlePlace: "page", titleSize: 26, titleWeight: "700", height: 52, placement: "card", controlSize: "large", material: "soft", blur: 16, tint: 0.7 },
  },
];

/** A title's text at a size, on the design's own step of line (kit/design/theme.css: 13 on 16 to
 *  20 on 24). */
export const titleText = (size: number, weight: TitleWeight) => ({ size, lh: Math.round(size * 1.2), weight: Number(weight) });

/** The text of the header's title: the look's, or 14 pt semibold when the page has the large one. */
export const headerText = (look: HeaderLook) => (look.titlePlace === "page" ? titleText(14, "600") : titleText(look.titleSize, look.titleWeight));
