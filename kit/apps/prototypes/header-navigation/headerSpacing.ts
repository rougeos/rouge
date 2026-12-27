// What the header's design round still tries (T545), as one value: the room between the toolbar's buttons
// and the content panel's own room above and below what it holds. The canvas entry's panel changes them
// while the window is used (headerControls.tsx). When the owner has chosen, they are plain classes.

//
// Types.
//

export interface HeaderSpacing {
  /** Between two buttons of the toolbar, in points. */
  readonly buttonGap: number;
  /** Above and below what the content panel holds, in points. */
  readonly panelInset: number;
}

//
// Constants.
//

/** The library's toolbar has 10 (owner, 2026-12-27: "They're a little far from each other."). */
export const BUTTON_GAP = 6;

/** As much above and below as each app has at the sides: 24 beside Settings' groups, 16 beside the
 *  messages (owner, the same day: "In the content panel: More y padding."). */
export const SETTINGS_INSET = 24;
export const MESSAGES_INSET = 16;
