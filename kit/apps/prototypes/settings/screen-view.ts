// Which way the Screen page is laid out, and which screen it shows (T372): three ways to compare. The
// window owns both (settings.tsx), as its tabs and its Back button follow them.
import { createContext } from "react";

/** `page`: the arrangement, and the chosen screen's settings under it. `tabs`: a tab for all of them and
 *  one for each. `list`: a row for each, that is gone into. */
export type ScreenLook = "page" | "tabs" | "list";

export interface ScreenView {
  readonly look: ScreenLook;
  readonly shownId: string | undefined;
  readonly onShow: (id: string | undefined) => void;
}

export const ScreenViewContext = createContext<ScreenView>({ look: "page", shownId: undefined, onShow: () => {} });
