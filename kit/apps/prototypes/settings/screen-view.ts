// Which screen the Screen page has been gone into (T372). The window owns it (settings.tsx), as its
// header and its Back button follow it.
import { createContext } from "react";

export interface ScreenView {
  readonly shownId: string | undefined;
  readonly onShow: (id: string) => void;
}

export const ScreenViewContext = createContext<ScreenView>({ shownId: undefined, onShow: () => {} });
