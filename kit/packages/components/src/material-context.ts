// Set by the window frame (windowFrame.tsx): the controls inside are on the window's chrome, the
// unified layout's material behind its bar and its sidebar, and not on its content card, a popover
// or a dialog, which set it back. On the material, buttons, icon buttons, joined buttons and the
// segmented control take the look the owner chose in T185 (2026-12-22: "Ok. Ship it."): in light
// an opaque white with a short shadow, in dark a translucent white that brightens when pressed,
// with a faint light top edge and no dark ring (the `material-control` tokens, design/theme.css).
// An app does not set it: the chrome does.
import { createContext, useContext } from "react";

export const OnMaterial = createContext(false);
export const useOnMaterial = () => useContext(OnMaterial);
