// Who hears that a menu of the desktop's bar is open or closed again, by its title (T1639: the bar
// over an app in full screen stays while one is).
import { createContext } from "react";

export const BarMenuContext = createContext<((title: string, isOpen: boolean) => void) | undefined>(undefined);
