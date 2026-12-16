// Set by <Toolbar>: the controls inside are in a window's toolbar. In an inactive window macOS
// dims a toolbar's controls (measured on macOS 27: a toolbar button's symbol drops to about a
// third of its contrast, as our tertiary ink; a search field's text to about half, as our
// secondary; fills and the search field's magnifier stay), so these controls take `inactive:`
// ink there and nowhere else.
import { createContext, useContext } from "react";

export const InToolbar = createContext(false);
export const useInToolbar = () => useContext(InToolbar);
