// Set by <Toolbar>: the controls inside are in a window's toolbar. In an inactive window macOS
// dims a toolbar's controls (measured on macOS 27: a toolbar button's symbol drops to about a
// third of its contrast, a search field's text to about half; fills and the search field's
// magnifier stay). Ours take the secondary ink there, all of them, and nowhere else (T862, D250:
// no text or icon that can be used is fainter than that).
import { createContext, useContext } from "react";

export const InToolbar = createContext(false);
export const useInToolbar = () => useContext(InToolbar);
