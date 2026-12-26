// The window around a page's header (T545): four ways to bring the window's lights, the toolbar's
// buttons over the sidebar and the header together.
//   - Toolbar: the header is in the window's bar, with the buttons and the search field, and the panel
//     starts under it, as in Files (owner, 2026-12-26: "Can we have another option where the panel is not
//     full height, and we put the header above it, in the toolbar, with search and/or buttons in that
//     same bar?").
// And three with the header in the content, after the owner (2026-12-23): "It might be a sign that our
// system doesn't work as-is and that we need to either do away with the content panel look, or that we
// need to lower the traffic lights and toolbar icons to match the header."
//   - Panel: the unified layout as Settings and Messages have it. The content is a rounded panel 8 pt in
//     from the window's edges, up to its top, and the window's bar is 44 pt, its lights and buttons
//     centered 22 pt from the top. A header taller than 28 pt has its title under that line.
//   - Lowered: the same panel, and a bar as tall as puts its lights and buttons on the header's middle.
//   - No Panel: the content reaches the window's top, end and bottom edges, a hairline between it and
//     the sidebar. The bar is as tall as the header, so everything is on one line in the middle of both.
//     Set aside for now (owner, 2026-12-26: "I'm not sure that I want to support two app layout").
import { barMetrics, TOOLBAR_INSET } from "@rouge-kit/components";
import { underHeader, type HeaderLook } from "./headerLook.ts";

//
// Types.
//

/** The four patterns put to the owner: Back alone and the title (A), Back and Forward joined and
 *  the title (B), the path of crumbs (C), Back named after the parent with the title centered (D). */
export type HeaderPattern = "back" | "history" | "path" | "parent";

export type WindowShape = "toolbar" | "panel" | "lowered" | "full";

/** The measures a window takes from its shape and its header's look, in points. */
export interface WindowShapeMetrics {
  /** The window's bar: its height, and the first light's center from the window's start edge. */
  readonly bar: { readonly height: number; readonly lightCentre: number };
  /** The content's top edge: from the window's when it is drawn over the bar, else from the bar's bottom. */
  readonly inset: number;
}

/** What the bar holds when the header is in it, and how tall it is. */
export interface ToolbarLook {
  /** In points. 44 is every window's (windowFrame.tsx). */
  readonly height: number;
  readonly titleAt: "start" | "center";
  readonly searchAt: "sidebar" | "toolbar";
  readonly hasActions: boolean;
}

export interface Arrangement {
  readonly id: "centered" | "search" | "files";
  readonly label: string;
  readonly note: string;
  readonly pattern: HeaderPattern;
  readonly toolbar: ToolbarLook;
}

/** What an app's window takes to show the header of this design round. */
export interface HeaderPreview {
  readonly look: HeaderLook;
  readonly shape: WindowShape;
  /** For the Toolbar shape alone. */
  readonly toolbar: ToolbarLook;
}

//
// Constants.
//

export const SHAPES: readonly { readonly value: WindowShape; readonly label: string; readonly note: string }[] = [
  { value: "toolbar", label: "Toolbar", note: "As in Files: the header is in the window's toolbar, and the panel starts under it." },
  { value: "panel", label: "Panel", note: "As it is: the lights and the toolbar's buttons stay at the window's top, above the header's line." },
  { value: "lowered", label: "Lowered", note: "The same panel, with the lights and the toolbar's buttons brought down to the header's line." },
  { value: "full", label: "No Panel", note: "The content reaches the window's edges, and everything at the top is on one line." },
];

/** The height of the large controls a window's toolbar has (scale.ts). */
const TOOLBAR_CONTROL = 28;

/** Ways to fill the bar, put to the owner with the pattern each goes with. All are 44 pt tall. */
export const ARRANGEMENTS: readonly Arrangement[] = [
  {
    id: "centered",
    label: "Title Centered",
    note: "Back names the parent, the title is centered on the window, and the search field stays in the sidebar.",
    pattern: "parent",
    toolbar: { height: 44, titleAt: "center", searchAt: "sidebar", hasActions: true },
  },
  {
    id: "search",
    label: "Title Centered, With Search",
    note: "The same, with the search field in the toolbar. In a small window it narrows.",
    pattern: "parent",
    toolbar: { height: 44, titleAt: "center", searchAt: "toolbar", hasActions: true },
  },
  {
    id: "files",
    label: "As in Files",
    note: "Back and Forward, then the title; the buttons and the search field at the end.",
    pattern: "history",
    toolbar: { height: 44, titleAt: "start", searchAt: "toolbar", hasActions: true },
  },
];

//
// Functions.
//

export const shapeMetrics = ({ shape, toolbar }: HeaderPreview, look: HeaderLook): WindowShapeMetrics => {
  // The first light stays on the corner's diagonal, as far from the start edge as from the top
  // (windowFrame.tsx).
  if (shape === "toolbar") {
    return { bar: { height: toolbar.height, lightCentre: toolbar.height / 2 }, inset: 0 };
  }
  const inset = shape === "full" ? 0 : TOOLBAR_INSET;
  if (shape === "panel") {
    return { bar: barMetrics(TOOLBAR_CONTROL), inset };
  }
  const height = look.height + 2 * inset;
  return { bar: { height, lightCentre: height / 2 }, inset };
};

/** The look as drawn in a shape: but for the panel, the toolbar's line is the header's middle. In the
 *  toolbar its buttons are a toolbar's, large and with their background. */
export const lookInShape = ({ shape, look }: HeaderPreview): HeaderLook => {
  if (shape === "toolbar") {
    return { ...look, line: "header", controlSize: "large", backFill: "filled" };
  }
  return shape === "panel" ? look : { ...look, line: "header" };
};

/** The style of the list or page in the content: it starts under the header, unless the header is in
 *  the toolbar and nothing scrolls under it. */
export const contentInShape = ({ shape }: HeaderPreview, look: HeaderLook) => (shape === "toolbar" ? undefined : underHeader(look));
